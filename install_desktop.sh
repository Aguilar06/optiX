#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN_DIR="$HOME/.local/bin"
APP_DIR="$HOME/.local/share/applications"
ICON_ROOT="$HOME/.local/share/icons/hicolor"
PIXMAPS_DIR="$HOME/.local/share/pixmaps"

echo "[OptiX] Preparando binario release en Rust..."
cd "$ROOT_DIR"
export PATH="$HOME/.cargo/bin:$PATH"
if [[ "${1:-}" != "--no-build" ]] || [[ ! -x "$ROOT_DIR/target/release/optix" ]]; then
  cargo build --release
fi

mkdir -p "$BIN_DIR" "$APP_DIR" "$PIXMAPS_DIR"
cp "$ROOT_DIR/target/release/optix" "$BIN_DIR/optix"
chmod +x "$BIN_DIR/optix"

# Remove legacy gdisks shortcut/binary if present to avoid duplicates in KDE menu
rm -f "$APP_DIR/gdisks.desktop" "$BIN_DIR/gdisks" "$PIXMAPS_DIR/gdisks.png"

# Install multi-size PNG icons so KDE Plasma Wayland menu, dock & taskbar always render crisply
for sz in 48 64 128 256 512; do
  mkdir -p "$ICON_ROOT/${sz}x${sz}/apps"
  rm -f "$ICON_ROOT/${sz}x${sz}/apps/gdisks.png"
  python3 -c "
from PIL import Image
img = Image.open('$ROOT_DIR/assets/optix_icon.png').convert('RGBA')
img.resize(($sz, $sz), Image.Resampling.LANCZOS).save('$ICON_ROOT/${sz}x${sz}/apps/optix.png', 'PNG')
"
done
cp "$ROOT_DIR/assets/optix_icon.png" "$PIXMAPS_DIR/optix.png"

cat > "$APP_DIR/optix.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=OptiX
GenericName=Game Launcher
Comment=Lanzador unificado de juegos Y2K estilo Xbox Original morado con discos ópticos giratorios
Exec=$BIN_DIR/optix
Icon=$ICON_ROOT/512x512/apps/optix.png
Terminal=false
Categories=Game;Utility;
StartupWMClass=optix
EOF

if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -f -t "$ICON_ROOT" >/dev/null 2>&1 || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
fi
if command -v kbuildsycoca6 >/dev/null 2>&1; then
  kbuildsycoca6 --noincremental >/dev/null 2>&1 || true
fi

echo "[OptiX] Instalado correctamente:"
echo "  Binario: $BIN_DIR/optix"
echo "  Íconos:  $ICON_ROOT/{48..512}/apps/optix.png"
echo "  Desktop: $APP_DIR/optix.desktop"
