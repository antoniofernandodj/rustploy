#!/bin/sh
# Reinicia só a GUI de dev (as views são lidas do disco na partida): útil depois de editar um .gv ou .luau.
root=$(cd "$(dirname "$0")/../.." && pwd)
dir=${SMOKE_DIR:-/tmp/rustploy-smoke}
for pid in $(ls /proc | grep -E '^[0-9]+$'); do
    a=$(tr "\0" "\n" <"/proc/$pid/cmdline" 2>/dev/null | head -1); [ "$a" = "target/debug/rustploy-gui" ] && kill "$pid"
done
sleep 1
cd "$root/rustploy-gui" || exit 1
setsid nohup env -u WAYLAND_DISPLAY HOME="$dir/home" DISPLAY="${SMOKE_DISPLAY:-:99}" \
    "${RUSTPLOY_GUI:-target/debug/rustploy-gui}" >"$dir/gui.log" 2>&1 &
