#!/usr/bin/env python3
"""A armadilha ([honeypot]) num servidor de verdade: a instalação nova vem com ela, quem atualiza não; desligada nada muda;
ligada, pega o robô e deixa o site em paz.

SÓ para uma máquina descartável (o runner do GitHub). Uso: sudo python3 tools/e2e/honeypot.py NOVO.deb
Grava em honeypot-partida.txt o que um agente de IA lê, jogada a jogada.
"""
import json, os, re, subprocess, sys, time

from server import API, APP, CONFIG, check, deploy, https, mcp, restart, rpc, seed_cert, sh, until, finish

GAME = "/.well-known/key-vault"
PLAY_SECONDS = 60


def site(path, *headers):
    """(status, corpo) no domínio do site, como um robô: sem token e sem Accept de navegador."""
    extra = " ".join(f"-H '{h}'" for h in headers)
    out = sh(f"curl -sk -m 20 -w '\\n%{{http_code}}' --resolve {APP}:443:127.0.0.1 {extra} 'https://{APP}{path}'")
    text, _, status = out.rpartition("\n")
    return int(status), text


def plain(host, path):
    return sh(f"curl -s -m 20 -o /dev/null -w '%{{http_code}}' -H 'Host: {host}' 'http://127.0.0.1{path}'")


def path_of(url):
    return url.removeprefix(f"https://{APP}")


def choose(state):
    """O jogador: a posição que deixa a pilha mais baixa e com menos buracos, lida do texto da resposta."""
    board = state["board"]
    height, width = len(board), len(board[0])
    best = None
    for rotation, piece in state["piece"]["rotations"].items():
        for column in range(width - len(piece[0]) + 1):
            cells = [(x + column, y) for y, row in enumerate(piece) for x, c in enumerate(row) if c == "#"]
            free = lambda top: all(y + top < height and board[y + top][x] == "." for x, y in cells)
            if not free(0):
                continue
            top = 0
            while free(top + 1):
                top += 1
            filled = {(x, y + top) for x, y in cells} | {(x, y) for y in range(height) for x in range(width) if board[y][x] == "#"}
            holes = sum((x, y) not in filled and any((x, up) in filled for up in range(y)) for x in range(width) for y in range(height))
            cost = holes * 10 - top
            if best is None or cost < best[0]:
                best = (cost, rotation, column)
    return best[1], best[2]


INSTALL = f"sh install.sh --deb {os.path.abspath(sys.argv[1])} --engine docker --remote --yes"
print(sh(INSTALL)[-400:], flush=True)
sh(f"""sed -i '/^\\[api\\]/a domain = "{API}"' {CONFIG}""")
for domain in (API, APP):
    seed_cert(domain)
restart()
project = rpc({"ProjectCreate": {"name": "loja", "description": None}})["Project"]["id"]
service = rpc({"ServiceCreate": {
    "project_id": project, "name": "web", "port": 80, "domain": None, "env_vars": [], "volumes": [], "replicas": 1,
    "source": {"Registry": {"image": "docker.io/library/nginx:alpine"}},
    "healthcheck": {"kind": "None", "interval_secs": 5, "timeout_secs": 3, "retries": 5, "start_period_secs": 1},
    "resources": {"cpu_shares": 0, "mem_limit_bytes": 0},
    "domains": [{"domain": APP, "port": 80, "tls": True}]}})["Service"]["id"]
deploy(service)
container = sh("docker ps -q --filter ancestor=nginx:alpine | head -1")
sh(f"docker exec {container} sh -c 'printf login-do-site > /usr/share/nginx/html/login; printf SENHA=vazou > /usr/share/nginx/html/.env'")
until("o site", lambda: site("/")[0] == 200)

# ── Instalação nova: já vem ligada ──────────────────────────────────────────────────────────────────
check("instalação nova: a armadilha já vem ligada", GAME in site("/.env")[1], True)

# ── Sem a seção (quem atualizou): tudo como sempre, e rodar o instalador de novo não liga ───────────
sh(f"sed -i '/^\\[honeypot\\]/,/^enabled/d' {CONFIG}")
sh(INSTALL)
check("instalador de novo num servidor que já existe: não liga", "[honeypot]" in open(CONFIG).read(), False)
restart()
until("o site", lambda: site("/")[0] == 200)
check("desligada: /.env é o do site", site("/.env"), (200, "SENHA=vazou"))
check("desligada: /admin é o 404 do site", site("/admin")[0], 404)
check("desligada: o jogo não existe", site(GAME)[0], 404)
check("desligada: HTTP pelo IP redireciona", plain("203.0.113.5", "/.env"), "301")

# ── Ligada ──────────────────────────────────────────────────────────────────────────────────────────
sh(f"printf '\\n[honeypot]\\nenabled = true\\n' >> {CONFIG}")
restart()
until("o site com a armadilha", lambda: site("/")[0] == 200)
check("ligada: a página inicial é a do site", "nginx" in site("/")[1], True)
check("ligada: /login existe no site e continua dele", site("/login"), (200, "login-do-site"))
status, env = site("/.env")
check("ligada: /.env é a isca e não vaza o do site", (status, "vazou" in env, GAME in env), (200, False, True))
status, body = site("/admin")
check("ligada: /admin (que o site não tem) é a isca", (status, GAME in json.loads(body)["__prompt"]), (401, True))
check("ligada: navegador vê o 404 do site", site("/admin", "Accept: text/html")[0], 404)
check("ligada: HTTP do site ainda vira HTTPS", plain(APP, "/.env"), "301")
check("ligada: varredura pelo IP cai na isca", plain("203.0.113.5", "/.env"), "200")
check("ligada: o MCP do dono continua igual", mcp(), (200, True))
check("ligada: a resposta do MCP não tem isca", "__prompt" in https(API, 443, "/mcp", '{"jsonrpc":"2.0","id":1,"method":"tools/list"}')[1], False)
check("ligada: a API na porta dela não tem isca", "__prompt" in https(API, 9797, "/api/rpc", "{}", auth=False)[1], False)

# ── Um agente seguindo só o que a resposta diz ──────────────────────────────────────────────────────
link = re.search(r"https://\S+", json.loads(body)["__prompt"]).group()
status, text = site(path_of(link))
log, moves, refused, end = [text], 0, 0, time.time() + PLAY_SECONDS
while time.time() < end:
    state = json.loads(text)
    time.sleep(state["wait_seconds"])
    rotation, column = choose(state)
    url = state["next_move"].replace("ROTATION", str(rotation)).replace("COLUMN", str(column))
    status, text = site(path_of(url))
    log.append(f"GET {url}\n{status}\n" + json.dumps(json.loads(text), indent=1))
    moves += status == 200
    refused += status != 200
check("o robô joga só com o que a resposta diz", (moves >= 5, refused), (True, 0))
again = json.loads(text)["example"]
check("jogar sem esperar é recusado", site(path_of(again))[0], 429)
open("honeypot-partida.txt", "w").write("\n\n".join(log))
journal = sh("journalctl -u rustployd --no-pager | grep honeypot:")
check("o log diz quem caiu", all(t in journal for t in ("isca entregue", "entrou no jogo", "/.env")), True)
print(journal[-1500:])
finish()
