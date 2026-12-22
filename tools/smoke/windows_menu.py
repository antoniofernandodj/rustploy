#!/usr/bin/env python3
"""Clica no menu Iniciar do app num Windows de verdade, contra o `fake_daemon.py`.

  windows_menu.py CAMINHO\\rustploy-gui.exe PASTA

Mede se o menu apareceu pela mudança dos pontos da tela onde ele fica: na janela normal, maximizada,
restaurada e depois de fechar e reabrir (o mesmo caminho do ícone da bandeja)."""
import ctypes, json, os, subprocess, sys, time
from ctypes import wintypes
from pathlib import Path
from PIL import ImageGrab

exe, out = sys.argv[1], Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
here = Path(__file__).parent
user32 = ctypes.windll.user32
user32.SetProcessDPIAware()
PORT = 29898
# Maximizar já quebrou o menu uma vez, e ele seguia quebrado depois de restaurar e de reabrir.
STEPS = ["menu", "max", "menu", "max", "menu", "max", "reopen", "menu", "menu"]

data = Path(os.environ["APPDATA"]) / "rustploy" / ".glacier-storage"
data.mkdir(parents=True, exist_ok=True)
server = {"url": f"http://127.0.0.1:{PORT}", "token": "smoke-token"}
(data / "app.json").write_text(json.dumps({"language": "pt-BR", "saved_servers": [server]}))
daemon = subprocess.Popen([sys.executable, str(here / "fake_daemon.py"), "replay", str(PORT), str(here / "fake_daemon.json")])


def window():
    found = []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def visit(handle, _):
        title = ctypes.create_unicode_buffer(100)
        user32.GetWindowTextW(handle, title, 100)
        if title.value == "Rustploy" and user32.IsWindowVisible(handle):
            found.append(handle)
        return True

    user32.EnumWindows(visit, 0)
    return found[0] if found else None


def client():
    rect, point = wintypes.RECT(), wintypes.POINT(0, 0)
    user32.GetClientRect(window(), ctypes.byref(rect))
    user32.ClientToScreen(window(), ctypes.byref(point))
    return point.x, point.y, rect.right, rect.bottom


def click(x, y):
    """Negativo conta a partir da direita ou de baixo."""
    left, top, width, height = client()
    user32.SetCursorPos(left + (x if x >= 0 else width + x), top + (y if y >= 0 else height + y))
    time.sleep(0.4)
    user32.mouse_event(2, 0, 0, 0, 0)
    time.sleep(0.09)
    user32.mouse_event(4, 0, 0, 0, 0)
    time.sleep(1.5)


def shot(name):
    image = ImageGrab.grab()
    image.save(out / f"{name}.png")
    return image


failures = []


def menu(name):
    left, top, width, height = client()
    box = (left + 20, top + 60, left + 300, top + height - 70)
    before = ImageGrab.grab(box)
    click(37, -30)
    after = shot(name).crop(box)
    changed = sum(a != b for a, b in zip(before.convert("L").tobytes(), after.convert("L").tobytes()))
    opened = changed > before.width * before.height * 0.2
    print(f"{name}: janela {width}x{height}, {changed} pontos mudaram, menu {'abriu' if opened else 'NÃO ABRIU'}", flush=True)
    if not opened:
        failures.append(name)
    click(-300, 200)


app = subprocess.Popen([exe])
time.sleep(12)
print("tela", user32.GetSystemMetrics(0), user32.GetSystemMetrics(1), "janela", client(), flush=True)
user32.MoveWindow(window(), 0, 0, 1000, 720, True)
user32.SetForegroundWindow(window())
time.sleep(2)
shot("login")
_, _, width, height = client()
image = ImageGrab.grab()
blue = [(x, y) for y in range(100, height, 4) for x in range(100, width, 4) if image.getpixel((x, y))[:3] == (31, 111, 235)]
print("botão de conectar", blue[len(blue) // 2] if blue else None, flush=True)
if blue:
    click(*blue[len(blue) // 2])
time.sleep(8)


def maximize():
    click(-72, 21)
    time.sleep(2)


def reopen():
    """Fecha para a bandeja e abre outra vez: o segundo processo só chama a janela do primeiro."""
    click(-24, 21)
    time.sleep(3)
    print("janela depois de fechar:", window(), flush=True)
    subprocess.Popen([exe])
    time.sleep(6)


for number, step in enumerate(STEPS, 1):
    if step == "menu":
        menu(f"{number}-menu")
    elif step == "max":
        maximize()
    elif step == "reopen":
        reopen()
app.kill()
daemon.kill()
sys.exit(f"o menu não abriu em: {', '.join(failures)}" if failures else 0)
