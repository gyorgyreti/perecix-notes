!macro NSIS_HOOK_POSTINSTALL
  ; Frissítéskor a program útvonala nem változik, ezért a futó Intéző a régi ikont mutatná tovább:
  ; SHCNE_ASSOCCHANGED, SHCNF_FLUSH – minden ikont újratölt.
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0x1000, p 0, p 0)'
!macroend
