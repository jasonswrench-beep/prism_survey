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

; Shortcuts on an update. A hub, an app's own update, or anything that runs this installer with /UPDATE installs over a
; program it finds already there, and Tauri's installer then keeps the shortcuts that exist but makes none. A program whose
; folder was there without any shortcut would stay without a Start menu entry or a desktop icon (Prism Codebook 0.1.1 did,
; 2026-12-12). So when neither shortcut exists after an update, both are made, as a first installation makes them. A
; shortcut the person removed while the other remains is not put back, and /NS still means no shortcuts. The same block is
; in each of the suite's Tauri installers.
!macro SUITE_SHORTCUTS_AFTER_UPDATE
  ${If} $UpdateMode = 1
  ${AndIf} $NoShortcutMode <> 1
  ${AndIfNot} ${FileExists} "$DESKTOP\${PRODUCTNAME}.lnk"
  ${AndIfNot} ${FileExists} "$SMPROGRAMS\${PRODUCTNAME}.lnk"
  ${AndIfNot} ${FileExists} "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk"
    ; Tauri's own functions make the shortcuts, so they are the same as a first installation's. They make nothing in
    ; update mode, so it is set aside while they run.
    StrCpy $UpdateMode 0
    Call CreateOrUpdateStartMenuShortcut
    Call CreateOrUpdateDesktopShortcut
    StrCpy $UpdateMode 1
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  !insertmacro SUITE_SHORTCUTS_AFTER_UPDATE
!macroend
