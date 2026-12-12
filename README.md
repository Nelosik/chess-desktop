# Chess

Lightweight Chess.com client with built-in Chessigma analysis and openings for Windows, Linux, and Android.

## Download

Get the latest builds from [Releases](https://github.com/Nelosik/chess-desktop/releases/latest):

- **Windows:** `Chess.exe`
- **Linux:** `Chess-x86_64.AppImage` or `chess-linux-x86_64`
- **Android:** `Chess.apk`

## Features

- Dark custom navigation bar for Home, Analysis, and Openings
- Instant switching between Chess.com and Chessigma
- Double-click or double-tap any tab to jump back to its main page
- Ad, tracker, and upsell blocking across Chess.com and Chessigma
- Automatic username detection and game list refresh after finished games
- Four board palettes: Default, Walnut, Slate, and Sage
- Hide ELO and Mute toggles
- Automatic Start Menu and desktop launcher shortcuts

## Building

### Windows

```powershell
cargo build --release
```

### Linux

Install GTK3, WebKitGTK 4.1, and Rust, then run:

```bash
./linux/build.sh
```

### Android

```powershell
powershell -ExecutionPolicy Bypass -File android\build.ps1
```

## License

Free for personal, non-commercial use. See [LICENSE](LICENSE).
