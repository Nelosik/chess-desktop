#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

cargo build --release
cp target/release/chess chess-linux-x86_64
chmod +x chess-linux-x86_64

rm -rf Chess.AppDir
mkdir -p Chess.AppDir/usr/bin Chess.AppDir/usr/share/icons/hicolor/256x256/apps
cp target/release/chess Chess.AppDir/usr/bin/chess
chmod +x Chess.AppDir/usr/bin/chess
cp assets/pawn.png Chess.AppDir/chess.png
cp assets/pawn.png Chess.AppDir/usr/share/icons/hicolor/256x256/apps/chess.png

cat > Chess.AppDir/chess.desktop <<'EOF'
[Desktop Entry]
Type=Application
Name=Chess
Comment=Chess.com Desktop Client
Exec=chess
Icon=chess
Categories=Game;BoardGame;
Terminal=false
StartupWMClass=chess
EOF

cat > Chess.AppDir/AppRun <<'EOF'
#!/usr/bin/env bash
HERE="$(dirname "$(readlink -f "${0}")")"
exec "${HERE}/usr/bin/chess" "$@"
EOF
chmod +x Chess.AppDir/AppRun

if [ ! -x /tmp/appimagetool.AppImage ]; then
    curl -fsSL -o /tmp/appimagetool.AppImage "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage"
    chmod +x /tmp/appimagetool.AppImage
fi

ARCH=x86_64 /tmp/appimagetool.AppImage --appimage-extract-and-run Chess.AppDir Chess-x86_64.AppImage
chmod +x Chess-x86_64.AppImage
rm -rf Chess.AppDir
echo "Built: $(pwd)/Chess-x86_64.AppImage"
