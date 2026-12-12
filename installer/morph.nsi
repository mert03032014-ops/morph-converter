; Morph kurulum dosyası — yönetici izni istemez, sadece bu kullanıcıya kurar.
; Derleme: makensis /DVER=0.3.1 installer\morph.nsi  (önce dist\Morph klasörü hazırlanmalı)
Unicode true
!ifndef VER
  !define VER "0.5.0"
!endif
Name "Morph"
OutFile "..\dist\Morph-Setup-${VER}.exe"
InstallDir "$LOCALAPPDATA\Programs\Morph"
RequestExecutionLevel user
SetCompressor /SOLID lzma
Icon "..\src-tauri\icons\icon.ico"
UninstallIcon "..\src-tauri\icons\icon.ico"
VIProductVersion "${VER}.0"
VIAddVersionKey /LANG=0 "ProductName" "Morph"
VIAddVersionKey /LANG=0 "ProductVersion" "${VER}"
VIAddVersionKey /LANG=0 "FileVersion" "${VER}"
VIAddVersionKey /LANG=0 "FileDescription" "Morph Setup"
VIAddVersionKey /LANG=0 "LegalCopyright" "MIT License"
!include "MUI2.nsh"
!define MUI_ICON "..\src-tauri\icons\icon.ico"
!define MUI_UNICON "..\src-tauri\icons\icon.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\Morph.exe"
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Turkish"
!insertmacro MUI_LANGUAGE "English"

Section "Kur"
  SetOutPath "$INSTDIR"
  File "..\dist\Morph\Morph.exe"
  File /nonfatal "..\dist\Morph\WebView2Loader.dll"
  SetOutPath "$INSTDIR\bin"
  File "..\dist\Morph\bin\sfx-stub.exe"
  SetOutPath "$INSTDIR\tarifler"
  File "..\tarifler\ornek.toml"
  SetOutPath "$INSTDIR"
  File "/oname=LICENSE.txt" "..\LICENSE"
  WriteUninstaller "$INSTDIR\Kaldir.exe"
  CreateShortcut "$SMPROGRAMS\Morph.lnk" "$INSTDIR\Morph.exe"
  ExecWait '"$INSTDIR\Morph.exe" --install-menu'
  !define UK "Software\Microsoft\Windows\CurrentVersion\Uninstall\Morph"
  WriteRegStr HKCU "${UK}" "DisplayName" "Morph"
  WriteRegStr HKCU "${UK}" "DisplayVersion" "${VER}"
  WriteRegStr HKCU "${UK}" "Publisher" "Morph"
  WriteRegStr HKCU "${UK}" "DisplayIcon" "$INSTDIR\Morph.exe"
  WriteRegStr HKCU "${UK}" "UninstallString" '"$INSTDIR\Kaldir.exe"'
  WriteRegDWORD HKCU "${UK}" "NoModify" 1
SectionEnd

Section "Uninstall"
  ExecWait '"$INSTDIR\Morph.exe" --uninstall-menu'
  Delete "$SMPROGRAMS\Morph.lnk"
  RMDir /r "$INSTDIR"
  RMDir /r "$LOCALAPPDATA\Morph\engines"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Morph"
  DeleteRegKey HKCU "Software\Morph"
SectionEnd
