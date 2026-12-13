Unicode True
!include "MUI2.nsh"
!cd "${__FILEDIR__}"
Name "MedLedger Native Preview"
OutFile "..\out\MedLedger-Native-Preview-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\MedLedger Native Preview"
RequestExecutionLevel user
SetCompressor /SOLID lzma
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Section "Install"
  SetOutPath "$INSTDIR"
  File "target\release\medledger-native.exe"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateDirectory "$SMPROGRAMS\MedLedger Native Preview"
  CreateShortcut "$SMPROGRAMS\MedLedger Native Preview\MedLedger Native Preview.lnk" "$INSTDIR\medledger-native.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MedLedgerNativePreview" "DisplayName" "MedLedger Native Preview"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MedLedgerNativePreview" "UninstallString" '$"$INSTDIR\Uninstall.exe$"'
SectionEnd

Section "Uninstall"
  Delete "$SMPROGRAMS\MedLedger Native Preview\MedLedger Native Preview.lnk"
  RMDir "$SMPROGRAMS\MedLedger Native Preview"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MedLedgerNativePreview"
  Delete "$INSTDIR\medledger-native.exe"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  ; Test data in APPDATA remains available for export and must be removed manually.
SectionEnd
