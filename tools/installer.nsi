; Souffle installer: a single file, no administrator rights.
; It holds the x64 and ARM64 builds and installs the one made for this PC, so an update can never be the wrong one.
; makensis -DVERSION=x.y.z -DSOURCE=folder -DARM=folder -DSORTIE=file.exe tools/installer.nsi
; The installer itself is 32-bit: the only kind that starts on every Windows 10 and 11, ARM included
Target x86-unicode
!include MUI2.nsh
!include FileFunc.nsh
!include LogicLib.nsh
!include x64.nsh
; -DESSAI_ARM: takes the ARM path on any PC, to test the way back to x64
!ifdef ESSAI_ARM
!define SurArm '1 = 1'
!else
!define SurArm '${IsNativeARM64}'
!endif
; /MAJ: started by Souffle to update itself, waits for it to close then reopens it
Var Maj
Name "Souffle"
OutFile "${SORTIE}"
InstallDir "$LOCALAPPDATA\Programs\Souffle"
InstallDirRegKey HKCU "Software\Souffle" "Dossier"
RequestExecutionLevel user
ManifestDPIAware true
SetCompressor /SOLID lzma
BrandingText "Souffle ${VERSION}"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Souffle"
VIAddVersionKey "FileDescription" "Installateur de Souffle"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "GPL-3.0-or-later"
!define MUI_ICON "..\assets\souffle.ico"
!define MUI_UNICON "..\assets\souffle.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "..\assets\installateur.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "..\assets\installateur.bmp"
!define MUI_ABORTWARNING
!define DESINSTALLE "Software\Microsoft\Windows\CurrentVersion\Uninstall\Souffle"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\Souffle.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_COMPONENTS
!insertmacro MUI_UNPAGE_INSTFILES
!macro L N FR EN ES DE IT PT
LangString ${N} ${LANG_FRENCH} "${FR}"
LangString ${N} ${LANG_ENGLISH} "${EN}"
LangString ${N} ${LANG_SPANISH} "${ES}"
LangString ${N} ${LANG_GERMAN} "${DE}"
LangString ${N} ${LANG_ITALIAN} "${IT}"
LangString ${N} ${LANG_PORTUGUESEBR} "${PT}"
!macroend
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "German"
!insertmacro MUI_LANGUAGE "Italian"
!insertmacro MUI_LANGUAGE "PortugueseBR"
!insertmacro L S_BUREAU "Raccourci sur le bureau" "Desktop shortcut" "Acceso directo en el escritorio" "Desktop-Verknüpfung" "Collegamento sul desktop" "Atalho na área de trabalho"
!insertmacro L S_DONNEES "Supprimer aussi mes données (favoris, historique, mots de passe)" "Also delete my data (favorites, history, passwords)" "Eliminar también mis datos (favoritos, historial, contraseñas)" "Auch meine Daten löschen (Favoriten, Verlauf, Passwörter)" "Elimina anche i miei dati (preferiti, cronologia, password)" "Excluir também meus dados (favoritos, histórico, senhas)"
!insertmacro L S_OUVERT "Souffle est ouvert. Ferme-le, puis clique sur Réessayer." "Souffle is running. Close it, then click Retry." "Souffle está abierto. Ciérralo y pulsa Reintentar." "Souffle läuft noch. Schließe es und klicke auf Wiederholen." "Souffle è aperto. Chiudilo e premi Riprova." "O Souffle está aberto. Feche-o e clique em Repetir."
!macro FERME U
Function ${U}attendFermeture
  encore:
  FindWindow $0 "Souffle"
  StrCmp $0 0 libre
  MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(S_OUVERT)" /SD IDCANCEL IDRETRY encore
  Abort
  libre:
FunctionEnd
!macroend
!insertmacro FERME ""
!insertmacro FERME "un."
Function .onInit
  StrCpy $Maj 0
  ${GetParameters} $R0
  ClearErrors
  ${GetOptions} $R0 "/MAJ" $R1
  IfErrors +2
  StrCpy $Maj 1
FunctionEnd
Function attendMaj
  StrCpy $1 0
  encore:
  FindWindow $0 "Souffle"
  StrCmp $0 0 0 patiente
  ClearErrors
  Delete "$INSTDIR\Souffle.exe"
  IfErrors 0 fini
  ; Ten seconds later, only a window driven by an AI can still be using it: it is set aside further on
  IntCmp $1 40 0 patiente fini
  patiente:
  IntOp $1 $1 + 1
  IntCmp $1 120 abandonne
  Sleep 250
  Goto encore
  abandonne:
  Quit
  fini:
FunctionEnd
; A running program cannot be replaced, but it can be renamed: the assistant that uses it goes on until it stops
Function ecarte
  Delete "$INSTDIR\Souffle.ancien.exe"
  Delete "$INSTDIR\WebView2Loader.ancien.dll"
  ClearErrors
  Delete "$INSTDIR\Souffle.exe"
  IfErrors 0 +2
  Rename "$INSTDIR\Souffle.exe" "$INSTDIR\Souffle.ancien.exe"
  ClearErrors
  Delete "$INSTDIR\WebView2Loader.dll"
  IfErrors 0 +2
  Rename "$INSTDIR\WebView2Loader.dll" "$INSTDIR\WebView2Loader.ancien.dll"
  ClearErrors
FunctionEnd
Section "Souffle"
  SectionIn RO
  StrCmp $Maj 1 0 +3
  Call attendMaj
  Goto +2
  Call attendFermeture
  SetOutPath "$INSTDIR"
  Call ecarte
  StrCpy $2 1
  ${If} ${SurArm}
    File "${ARM}/Souffle.exe"
    File "${ARM}/WebView2Loader.dll"
    ; If this build does not start here, the x64 one takes its place
    ClearErrors
    ExecWait '"$INSTDIR\Souffle.exe" --controle' $2
    IfErrors 0 +2
    StrCpy $2 1
  ${EndIf}
  ${If} $2 != 0
    File "${SOURCE}/Souffle.exe"
    File "${SOURCE}/WebView2Loader.dll"
  ${EndIf}
  File "${SOURCE}/LICENCE.txt"
  File "${SOURCE}/LICENCES-TIERS.txt"
  WriteUninstaller "$INSTDIR\Desinstaller.exe"
  CreateShortcut "$SMPROGRAMS\Souffle.lnk" "$INSTDIR\Souffle.exe"
  ; Lets Windows offer Souffle in its default apps
  ExecWait '"$INSTDIR\Souffle.exe" --enregistre'
  WriteRegStr HKCU "Software\Souffle" "Dossier" "$INSTDIR"
  WriteRegStr HKCU "${DESINSTALLE}" "DisplayName" "Souffle"
  WriteRegStr HKCU "${DESINSTALLE}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${DESINSTALLE}" "DisplayIcon" "$INSTDIR\Souffle.exe"
  WriteRegStr HKCU "${DESINSTALLE}" "UninstallString" '"$INSTDIR\Desinstaller.exe"'
  WriteRegStr HKCU "${DESINSTALLE}" "InstallLocation" "$INSTDIR"
  WriteRegDWORD HKCU "${DESINSTALLE}" "EstimatedSize" 3100
  WriteRegDWORD HKCU "${DESINSTALLE}" "NoModify" 1
  WriteRegDWORD HKCU "${DESINSTALLE}" "NoRepair" 1
SectionEnd
Section "$(S_BUREAU)"
  StrCmp $Maj 1 fin
  CreateShortcut "$DESKTOP\Souffle.lnk" "$INSTDIR\Souffle.exe"
  fin:
SectionEnd
Function .onInstSuccess
  StrCmp $Maj 1 0 +2
  Exec '"$INSTDIR\Souffle.exe"'
FunctionEnd
Section "un.Souffle"
  SectionIn RO
  Call un.attendFermeture
  ExecWait '"$INSTDIR\Souffle.exe" --oublie'
  Delete "$INSTDIR\Souffle.exe"
  Delete "$INSTDIR\Souffle.ancien.exe"
  Delete "$INSTDIR\WebView2Loader.ancien.dll"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\LICENCE.txt"
  Delete "$INSTDIR\LICENCES-TIERS.txt"
  Delete "$INSTDIR\Desinstaller.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Souffle.lnk"
  Delete "$DESKTOP\Souffle.lnk"
  DeleteRegKey HKCU "${DESINSTALLE}"
  DeleteRegKey HKCU "Software\Souffle"
SectionEnd
Section /o "un.$(S_DONNEES)"
  RMDir /r "$APPDATA\Souffle"
  RMDir /r "$LOCALAPPDATA\Souffle"
SectionEnd
