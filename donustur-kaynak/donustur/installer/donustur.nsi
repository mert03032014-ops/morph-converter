; Dönüştür kurulum dosyası — yönetici izni istemez, sadece bu kullanıcıya kurar.
Unicode true
!define VER "0.3.1"
Name "Dönüştür"
OutFile "..\Donustur-Kurulum-${VER}.exe"
InstallDir "$LOCALAPPDATA\Programs\Donustur"
RequestExecutionLevel user
SetCompressor /SOLID lzma
Icon "..\src-tauri\icons\icon.ico"
UninstallIcon "..\src-tauri\icons\icon.ico"
!include "MUI2.nsh"
!define MUI_ICON "..\src-tauri\icons\icon.ico"
!define MUI_UNICON "..\src-tauri\icons\icon.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\Donustur.exe"
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Turkish"
!insertmacro MUI_LANGUAGE "English"

Section "Kur"
  SetOutPath "$INSTDIR"
  File "..\dist\Donustur\Donustur.exe"
  File "..\dist\Donustur\WebView2Loader.dll"
  SetOutPath "$INSTDIR\bin"
  File "..\dist\Donustur\bin\sfx-stub.exe"
  SetOutPath "$INSTDIR\tarifler"
  File "..\tarifler\ornek.toml"
  SetOutPath "$INSTDIR"
  File "/oname=LICENSE.txt" "..\LICENSE"
  WriteUninstaller "$INSTDIR\Kaldir.exe"
  CreateShortcut "$SMPROGRAMS\Dönüştür.lnk" "$INSTDIR\Donustur.exe"
  ExecWait '"$INSTDIR\Donustur.exe" --install-menu'
  !define UK "Software\Microsoft\Windows\CurrentVersion\Uninstall\Donustur"
  WriteRegStr HKCU "${UK}" "DisplayName" "Dönüştür"
  WriteRegStr HKCU "${UK}" "DisplayVersion" "${VER}"
  WriteRegStr HKCU "${UK}" "Publisher" "Dönüştür"
  WriteRegStr HKCU "${UK}" "DisplayIcon" "$INSTDIR\Donustur.exe"
  WriteRegStr HKCU "${UK}" "UninstallString" '"$INSTDIR\Kaldir.exe"'
  WriteRegDWORD HKCU "${UK}" "NoModify" 1
SectionEnd

Section "Uninstall"
  ExecWait '"$INSTDIR\Donustur.exe" --uninstall-menu'
  Delete "$SMPROGRAMS\Dönüştür.lnk"
  RMDir /r "$INSTDIR"
  RMDir /r "$LOCALAPPDATA\Donustur\engines"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Donustur"
  DeleteRegKey HKCU "Software\Donustur"
SectionEnd
