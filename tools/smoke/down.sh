#!/bin/sh
# Derruba só o que a bancada subiu: acha pelo argv[0] exato e pelo ambiente, nunca pelo nome do binário instalado.
dir=${SMOKE_DIR:-/tmp/rustploy-smoke}
for pid in $(ls /proc | grep -E '^[0-9]+$'); do
    argv0=$(tr '\0' '\n' <"/proc/$pid/cmdline" 2>/dev/null | head -1)
    case "$argv0" in
        Xvfb) [ "$(tr '\0' ' ' <"/proc/$pid/cmdline")" = "Xvfb ${SMOKE_DISPLAY:-:99} -screen 0 1400x900x24 " ] && kill "$pid" ;;
        target/debug/rustploy-gui) kill "$pid" ;;
    esac
    if grep -qa "RUSTPLOY_DB_PATH=$dir/db" "/proc/$pid/environ" 2>/dev/null; then kill "$pid"; fi
done
