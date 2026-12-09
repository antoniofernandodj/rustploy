#!/usr/bin/env python3
"""Clique e captura no Xvfb da bancada (sem teclado: ver README). Uso: ui.py shot ARQ | click X Y | scroll X Y TICKS."""
import os, subprocess, sys, time
from Xlib import X, display
from Xlib.ext import xtest

d = display.Display(os.environ.get("SMOKE_DISPLAY", ":99"))


def click(x, y):
    root = d.screen().root
    root.warp_pointer(x, y)
    d.sync()
    time.sleep(0.2)
    xtest.fake_input(d, X.ButtonPress, 1)
    d.sync()
    xtest.fake_input(d, X.ButtonRelease, 1)
    d.sync()
    time.sleep(0.8)


def scroll(x, y, ticks):
    """Roda a roda do mouse em (x, y): ticks > 0 desce, < 0 sobe."""
    d.screen().root.warp_pointer(x, y)
    d.sync()
    button = 5 if ticks > 0 else 4
    for _ in range(abs(ticks)):
        xtest.fake_input(d, X.ButtonPress, button)
        xtest.fake_input(d, X.ButtonRelease, button)
        d.sync()
        time.sleep(0.1)
    time.sleep(0.5)


def shot(path):
    subprocess.run(["import", "-display", os.environ.get("SMOKE_DISPLAY", ":99"), "-window", "root", path], check=True)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "shot":
        shot(sys.argv[2])
    elif cmd == "scroll":
        scroll(int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]))
    elif cmd == "click":
        click(int(sys.argv[2]), int(sys.argv[3]))
