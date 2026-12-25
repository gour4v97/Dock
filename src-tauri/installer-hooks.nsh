; Tauri's installer ends a running Dock without its clean-up, which would leave the Windows
; taskbar on auto-hide and the dock's screen space reserved. Ask it to quit first.
; Without a running Dock this returns at once.
!macro QUIT_DOCK
  ${If} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    DetailPrint "Closing ${PRODUCTNAME}..."
    nsExec::Exec /TIMEOUT=10000 '"$INSTDIR\${MAINBINARYNAME}.exe" --quit'
    Pop $R9
    ; The running copy has restored the taskbar by now; give it time to exit.
    Sleep 1000
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro QUIT_DOCK
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro QUIT_DOCK
!macroend

; The installer removes the autostart entry itself, but not Windows' on/off state for it.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" "${PRODUCTNAME}"
  ${EndIf}
!macroend
