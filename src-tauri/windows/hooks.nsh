; Before QuotaDeck is removed, hand Claude Code its status line back (the user's own one if it was
; chained), so Claude Code never points at a program that no longer exists. Skipped during an
; update, which reinstalls the same program at the same path.
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --claude-disconnect'
  ${EndIf}
!macroend
