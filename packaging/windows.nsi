Unicode True
!include "MUI2.nsh"
Name "MedLedger"
OutFile "..\out\MedLedger-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\MedLedger"
RequestExecutionLevel user
SetCompressor /SOLID lzma
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
Section "MedLedger"
  SetOutPath "$INSTDIR"
  File /r "..\release\MedLedger-win-x64\*.*"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\MedLedger.lnk" "$INSTDIR\MedLedger.exe"
  CreateShortcut "$DESKTOP\MedLedger.lnk" "$INSTDIR\MedLedger.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MedLedger" "DisplayName" "MedLedger"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MedLedger" "UninstallString" '$"$INSTDIR\Uninstall.exe$"'
SectionEnd
Section "Uninstall"
  Delete "$SMPROGRAMS\MedLedger.lnk"
  Delete "$DESKTOP\MedLedger.lnk"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MedLedger"
  RMDir /r "$INSTDIR"
  ; Clinic data is outside INSTDIR and is intentionally retained.
SectionEnd
