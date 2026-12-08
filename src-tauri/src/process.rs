//! Running the providers' own command-line tools without a console window and with a hard time limit.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// A resolved way to start a tool: a native executable, or a Windows `.cmd` shim run through `cmd /C`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Launcher {
    Native(PathBuf),
    Shim(PathBuf),
}

impl Launcher {
    pub fn command(&self, args: &[&str]) -> Command {
        let mut command = match self {
            Self::Native(path) => Command::new(path),
            Self::Shim(path) => {
                let mut command = Command::new("cmd");
                command.arg("/D").arg("/C").arg(path);
                command
            }
        };
        command
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        command
    }
}

/// Finds `name` on PATH, preferring a native `.exe` over `.cmd`/`.bat` shims.
pub fn find_on_path(name: &str) -> Option<Launcher> {
    let path = std::env::var_os("PATH")?;
    let dirs: Vec<PathBuf> = std::env::split_paths(&path).collect();
    let native = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    };
    if let Some(found) = dirs
        .iter()
        .map(|dir| dir.join(&native))
        .find(|candidate| candidate.is_file())
    {
        return Some(Launcher::Native(found));
    }
    if cfg!(windows) {
        for extension in ["cmd", "bat"] {
            let file = format!("{name}.{extension}");
            if let Some(found) = dirs
                .iter()
                .map(|dir| dir.join(&file))
                .find(|candidate| candidate.is_file())
            {
                return Some(Launcher::Shim(found));
            }
        }
    }
    None
}

pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
}

/// Runs a command to completion and returns its standard output, or None on failure or timeout.
pub fn run_with_timeout(command: Command, limit: Duration) -> Result<String, String> {
    run_with_input(command, None, limit)
}

/// Like `run_with_timeout`, but writes `input` to the child's standard input first.
pub fn run_with_input(
    mut command: Command,
    input: Option<Vec<u8>>,
    limit: Duration,
) -> Result<String, String> {
    if input.is_some() {
        command.stdin(Stdio::piped());
    }
    let mut child = command
        .spawn()
        .map_err(|error| format!("could not start: {}", error.kind()))?;
    if let (Some(input), Some(mut stdin)) = (input, child.stdin.take()) {
        // A separate thread, so a child that never reads cannot block us past the limit.
        thread::spawn(move || {
            let _ = stdin.write_all(&input);
        });
    }
    let mut stdout = child.stdout.take().ok_or("no output")?;
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut text = String::new();
        let result = stdout.read_to_string(&mut text).map(|_| text);
        let _ = sender.send(result);
    });
    match receiver.recv_timeout(limit) {
        Ok(Ok(text)) => {
            let status = wait_briefly(&mut child);
            if status.is_none() {
                // Output is complete but the tool keeps running: do not leave it behind.
                stop(&mut child);
            }
            if status == Some(false) && text.trim().is_empty() {
                return Err("exited with an error".into());
            }
            Ok(text)
        }
        Ok(Err(_)) => {
            stop(&mut child);
            Err("unreadable output".into())
        }
        Err(_) => {
            stop(&mut child);
            Err(format!("timed out after {} s", limit.as_secs()))
        }
    }
}

/// A line-based JSON-RPC conversation over a child's stdin and stdout.
pub struct LineSession {
    child: Child,
    stdin: Option<std::process::ChildStdin>,
    lines: mpsc::Receiver<String>,
    deadline: Instant,
}

impl LineSession {
    pub fn start(mut command: Command, limit: Duration) -> Result<Self, String> {
        command.stdin(Stdio::piped());
        let mut child = command
            .spawn()
            .map_err(|error| format!("could not start: {}", error.kind()))?;
        let stdin = child.stdin.take();
        let stdout = child.stdout.take().ok_or("no output")?;
        let (sender, lines) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        Ok(Self {
            child,
            stdin,
            lines,
            deadline: Instant::now() + limit,
        })
    }

    pub fn send(&mut self, line: &str) -> Result<(), String> {
        let stdin = self.stdin.as_mut().ok_or("input closed")?;
        stdin
            .write_all(line.as_bytes())
            .and_then(|()| stdin.write_all(b"\n"))
            .and_then(|()| stdin.flush())
            .map_err(|_| "could not write to the tool".to_string())
    }

    /// Returns the next output line, or an error when the time limit is reached.
    pub fn next_line(&mut self) -> Result<String, String> {
        let left = self.deadline.saturating_duration_since(Instant::now());
        self.lines.recv_timeout(left).map_err(|error| match error {
            mpsc::RecvTimeoutError::Timeout => "timed out".to_string(),
            mpsc::RecvTimeoutError::Disconnected => "the tool closed unexpectedly".to_string(),
        })
    }
}

impl Drop for LineSession {
    fn drop(&mut self) {
        // Closing stdin lets the server exit cleanly; the kill is a fallback.
        self.stdin.take();
        if wait_for(&mut self.child, Duration::from_millis(1500)).is_none() {
            stop(&mut self.child);
        }
    }
}

fn wait_briefly(child: &mut Child) -> Option<bool> {
    wait_for(child, Duration::from_secs(2))
}

fn wait_for(child: &mut Child, limit: Duration) -> Option<bool> {
    let end = Instant::now() + limit;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Some(status.success()),
            Ok(None) if Instant::now() < end => thread::sleep(Duration::from_millis(25)),
            _ => return None,
        }
    }
}

/// Ends the child and everything it started. A `.cmd` shim runs the real tool as a grandchild,
/// so killing only the direct child would leave the tool (and its open pipe) running.
fn stop(child: &mut Child) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = Command::new("taskkill")
            .args(["/T", "/F", "/PID", &child.id().to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(0x0800_0000)
            .status();
    }
    let _ = child.kill();
    let _ = child.wait();
}
