; Gives .voigic files their own icon. Tauri's file association uses the app icon; this hook runs
; after it and points the file type at voigic-file.ico, which the bundle installs beside voigic.exe.
; The uninstaller removes the whole file type key, the icon with it.
!macro NSIS_HOOK_POSTINSTALL
  WriteRegStr SHELL_CONTEXT "Software\Classes\voigic voice recipe\DefaultIcon" "" "$INSTDIR\voigic-file.ico"
  ; Tells Explorer that file associations changed, so it shows the new icon at once.
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
!macroend
