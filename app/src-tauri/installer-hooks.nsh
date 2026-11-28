; What the Prism Survey uninstaller removes besides the program (decision 86). Tauri's installer puts this macro at the
; end of its uninstall section.
;
; With "delete the application data" ticked, the settings and the pairing token go, and nothing else: the folder also
; holds the person's add-ons, corrections and benchmark answer keys, which stay. The folder itself goes only if nothing
; is left in it. Nothing is removed while an update replaces the program, and Documents is never touched.

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    SetShellVarContext current
    Delete "$APPDATA\Prism Survey\settings.json"
    Delete "$APPDATA\Prism Survey\reference-manager.token"
    RMDir "$APPDATA\Prism Survey"
  ${EndIf}
!macroend
