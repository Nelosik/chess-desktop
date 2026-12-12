# Chess

Lightweight client for Chess.com with built-in Chessigma analysis and openings — available for Windows (Rust) and Android.

## Download

Grab the latest prebuilt binaries from [Releases](https://github.com/Nelosik/chess-desktop/releases/latest):

- **Windows:** `Chess.exe` (~530 KB, standalone, creates a Start Menu shortcut automatically)
- **Android:** `Chess.apk` (~33 KB, Android 7.0+ / API 24+)

## Features

- Custom dark UI (`Home`, `Analysis`, `Openings`, `Board`, `Hide ELO`, and `Mute` on Windows)
- Instant switching between Chess.com and cleaned Chessigma (`Analysis` and `Openings` share one WebView)
- Double-click / double-tap `Home`, `Analysis`, or `Openings` to jump straight back to its main page
- Network-level ad and tracker blocking
- Permanent removal of Chess.com ads, mobile "Use App" banners, and Upgrade / Diamond upsells
- Cleaned Chessigma view showing recent games, board analysis, and openings only
- Automatic Chess.com username detection and background Chessigma refresh after finished games
- Custom chessboard palettes (`Default`, `Walnut`, `Slate`, `Sage`)
- `Hide ELO` toggle without visual clutter

## Building

### Windows

Requires Windows 10/11 (WebView2 Runtime) and the Rust MSVC toolchain:

```powershell
cargo build --release
```

Output: `target/release/chess.exe`.

### Android

Requires JDK 17+ and Android SDK (`platforms;android-34`, `build-tools;36.0.0`):

```powershell
powershell -ExecutionPolicy Bypass -File android\build.ps1
```

Output: `android/Chess.apk`.

## License

Source-available for free personal, non-commercial use. See [LICENSE](LICENSE) for full terms.
