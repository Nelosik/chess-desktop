# Chess Desktop

Lightweight Windows desktop client for Chess.com with built-in Chessigma analysis, written in Rust.

## Features

- Native Win32 custom titlebar (~530 KB binary, no extra browser frame for the top bar)
- Instant switching between Chess.com (`Home`) and cleaned Chessigma (`Analysis` & `Openings` sharing one WebView)
- Double-click `Home`, `Analysis`, or `Openings` to jump straight back to its main page
- Network-level ad and tracker blocking via WebView2 COM filters
- Permanent removal of Chess.com ads and Upgrade / Diamond upsell banners
- Cleaned Chessigma view showing recent games and board analysis only
- Automatic Chess.com username detection and background Chessigma refresh after finished games
- Custom chessboard palettes (`Default`, `Walnut`, `Slate`, `Sage`)
- `Hide ELO` toggle and native engine-level `Mute` toggle
- Hard renderer suspension (`TrySuspend`) on the hidden analysis tab to reduce RAM usage
- Automatic Windows Start Menu shortcut creation on first launch

## Building

Requires Windows 10/11 (with WebView2 Runtime) and the Rust MSVC toolchain.

```powershell
cargo build --release
```

The compiled executable is placed at `target/release/chess.exe`. Running it automatically creates a `Chess` shortcut in the Windows Start Menu so you can launch it from Windows Search.

## License

Source-available for free personal, non-commercial use. See [LICENSE](LICENSE) for full terms.
