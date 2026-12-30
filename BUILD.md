# Pine Music Player (native desktop)

Port of the Scratch/TurboWarp "Pine Music Player" 1.1.2 project.
Written in Rust with egui (native GUI, OpenGL/Windows API) and rodio (audio).
No Electron, no Chromium, no WebView.

## Build (Windows exe)
    rustup target add x86_64-pc-windows-gnu
    cargo build --release --target x86_64-pc-windows-gnu

## Build installer
    makensis -DVERSION=1.1.2 -DEXE=../target/x86_64-pc-windows-gnu/release/pine-player.exe installer/pine-player.nsi

## Controls
- Add Songs / drag & drop: MP3, WAV, OGG, FLAC
- Double-click a song to play
- Space: play / pause · Left/Right: previous/next · Up/Down: volume · Delete: remove
- Loop checkbox, Stop, Clear list, Help window
