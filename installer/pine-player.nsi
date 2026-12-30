; NSIS installer for Pine Music Player (native Windows app, no runtime).
; Build: makensis /DVERSION=1.1.2 /DEXE=..\target\x86_64-pc-windows-gnu\release\pine-player.exe installer\pine-player.nsi

!ifndef VERSION
  !define VERSION "1.1.2"
!endif
!ifndef EXE
  !define EXE "..\target\x86_64-pc-windows-gnu\release\pine-player.exe"
!endif

Name "Pine Music Player"
OutFile "PineMusicPlayer-Setup-${VERSION}.exe"
InstallDir "$PROGRAMFILES64\Pine Music Player"
InstallDirRegKey HKLM "Software\PineMusicPlayer" "InstallDir"
RequestExecutionLevel admin
SetCompressor /SOLID lzma
Unicode true

Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

Section "Install"
  SetOutPath "$INSTDIR"
  File "/oname=PinePlayer.exe" "${EXE}"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateDirectory "$SMPROGRAMS\Pine Music Player"
  CreateShortcut "$SMPROGRAMS\Pine Music Player\Pine Music Player.lnk" "$INSTDIR\PinePlayer.exe"
  CreateShortcut "$SMPROGRAMS\Pine Music Player\Uninstall.lnk" "$INSTDIR\Uninstall.exe"
  CreateShortcut "$DESKTOP\Pine Music Player.lnk" "$INSTDIR\PinePlayer.exe"

  WriteRegStr HKLM "Software\PineMusicPlayer" "InstallDir" "$INSTDIR"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\PineMusicPlayer" "DisplayName" "Pine Music Player"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\PineMusicPlayer" "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\PineMusicPlayer" "Publisher" "Pine"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\PineMusicPlayer" "UninstallString" "$\"$INSTDIR\Uninstall.exe$\""
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\PineMusicPlayer" "NoModify" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\PineMusicPlayer" "NoRepair" 1
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\PinePlayer.exe"
  Delete "$INSTDIR\Uninstall.exe"
  Delete "$SMPROGRAMS\Pine Music Player\Pine Music Player.lnk"
  Delete "$SMPROGRAMS\Pine Music Player\Uninstall.lnk"
  RMDir "$SMPROGRAMS\Pine Music Player"
  Delete "$DESKTOP\Pine Music Player.lnk"
  RMDir "$INSTDIR"
  DeleteRegKey HKLM "Software\PineMusicPlayer"
  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\PineMusicPlayer"
SectionEnd
