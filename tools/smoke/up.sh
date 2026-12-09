#!/bin/sh
# Sobe a bancada de smoke: Xvfb sem gerenciador de janelas, daemon isolado (portas 29797/28080) e a GUI de dev.
# Uso: tools/smoke/up.sh   (depois: python3 tools/smoke/ui.py shot /tmp/x.png ; tools/smoke/down.sh)
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
dir=${SMOKE_DIR:-/tmp/rustploy-smoke}
display=${SMOKE_DISPLAY:-:99}
mkdir -p "$dir/home/.local/share/rustploy/.glacier-storage"

sed "s#@DIR@#$dir#g;s#@SOCK@#${SMOKE_ENGINE_SOCK:-/run/user/$(id -u)/podman/podman.sock}#" \
    "$root/tools/smoke/daemon.toml" >"$dir/daemon.toml"

# O login lembrado é falso e aponta para o daemon de teste: nunca para um servidor real.
cat >"$dir/home/.local/share/rustploy/.glacier-storage/app.json" <<JSON
{"saved_servers":[{"url":"http://127.0.0.1:29797","token":"smoke-token"}]}
JSON

setsid nohup Xvfb "$display" -screen 0 1400x900x24 >"$dir/xvfb.log" 2>&1 &
sleep 1
setsid nohup env RUSTPLOY_CONTAINER_ENGINE=podman RUSTPLOY_CONFIG="$dir/daemon.toml" \
    RUSTPLOY_DB_PATH="$dir/db" "${RUSTPLOYD:-/usr/bin/rustployd}" >"$dir/daemon.log" 2>&1 &
sleep 4
sh "$root/tools/smoke/seed.sh"

cd "$root/rustploy-gui"
setsid nohup env -u WAYLAND_DISPLAY HOME="$dir/home" DISPLAY="$display" \
    "${RUSTPLOY_GUI:-target/debug/rustploy-gui}" >"$dir/gui.log" 2>&1 &
echo "bancada no ar: $dir (log: gui.log, daemon.log); a janela leva ~10 s para aparecer"
