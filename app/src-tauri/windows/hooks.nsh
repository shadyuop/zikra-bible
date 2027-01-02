; Until alpha 4 the app was called Zikra Bible, and Windows would keep both. This gives the new name its shortcuts,
; which an update doesn't make by itself, and removes the old app. Progress is in another folder and stays.
Var OldUninstaller
Var OldFolder
Var WasUpdate

!macro NSIS_HOOK_POSTINSTALL
  ReadRegStr $OldUninstaller HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Zikra Bible" "UninstallString"
  ${If} $OldUninstaller != ""
    StrCpy $WasUpdate $UpdateMode
    StrCpy $UpdateMode 0
    ${If} ${FileExists} "$SMPROGRAMS\Zikra Bible.lnk"
      Call CreateOrUpdateStartMenuShortcut
    ${EndIf}
    ${If} ${FileExists} "$DESKTOP\Zikra Bible.lnk"
      Call CreateOrUpdateDesktopShortcut
    ${EndIf}
    StrCpy $UpdateMode $WasUpdate
    ; Without the quotes around it.
    StrCpy $OldFolder $OldUninstaller -1 1
    ${GetParent} $OldFolder $OldFolder
    ; "_?=" makes the installer wait for it, and then it can't remove itself.
    ExecWait '$OldUninstaller /S _?=$OldFolder'
    Delete "$OldFolder\uninstall.exe"
    RMDir "$OldFolder"
  ${EndIf}
!macroend
