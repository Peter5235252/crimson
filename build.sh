#!/bin/sh
# Build Crimson (pure-Blood app + host over SDL2/FreeType/Vulkan/Metal/D3D12).
set -eu
cd "$(dirname "$0")"
: "${BLOOD_HOME:=$HOME/.blood}"
export PATH="$BLOOD_HOME/bin:$PATH"
mkdir -p bin
blood build "${1:-crimson.main}" -o bin/crimson
# Install the freshly built binary on PATH and expose `crimson-config` as an alias symlink.
# The argv[0] dispatch lives inside Crimson itself; keep the project tree free of symlinks
# because the Blood package loader rejects them.
install_dir="${CRIMSON_INSTALL_DIR:-$HOME/.local/bin}"
mkdir -p "$install_dir"
cp -f bin/crimson "$install_dir/crimson"
ln -sfn crimson "$install_dir/crimson-config"
printf 'installed %s/crimson and %s/crimson-config -> crimson\n' "$install_dir" "$install_dir"

# Install the pixel-art logo as the default local desktop icon (all hicolor sizes plus
# scalable SVG) and refresh the launcher entry so installed copies use the new artwork.
data_home="${XDG_DATA_HOME:-$HOME/.local/share}"
icon_root="$data_home/icons/hicolor"
mkdir -p "$icon_root/scalable/apps" "$data_home/applications"
cp -f assets/crimson-logo.svg "$icon_root/scalable/apps/crimson.svg"
cp -f assets/crimson-logo.svg "$icon_root/scalable/apps/crimson-logo.svg"
if command -v rsvg-convert >/dev/null 2>&1; then
  for size in 16 24 32 48 64 128 256 512; do
    mkdir -p "$icon_root/${size}x${size}/apps"
    rsvg-convert -w "$size" -h "$size" assets/crimson-logo.svg -o "$icon_root/${size}x${size}/apps/crimson.png"
    cp -f "$icon_root/${size}x${size}/apps/crimson.png" "$icon_root/${size}x${size}/apps/crimson-logo.png"
  done
fi
cp -f packaging/crimson.desktop "$data_home/applications/crimson.desktop"
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -f -t "$icon_root" >/dev/null 2>&1 || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$data_home/applications" >/dev/null 2>&1 || true
fi
if [ -n "${DBUS_SESSION_BUS_ADDRESS:-}" ] && command -v kbuildsycoca6 >/dev/null 2>&1; then
  kbuildsycoca6 --noincremental >/dev/null 2>&1 || true
fi
printf 'installed local icon: %s/crimson-logo and desktop entry\n' "$icon_root"
