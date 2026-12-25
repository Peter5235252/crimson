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
