!macro NSIS_HOOK_POSTINSTALL
  ; The app's path does not change during an update, so the running Explorer would go on showing the old icon:
  ; SHCNE_ASSOCCHANGED, SHCNF_FLUSH reloads every icon.
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0x1000, p 0, p 0)'
!macroend
