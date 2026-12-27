#!/usr/bin/env python3
"""Atualização de um servidor com dados, numa máquina de verdade (systemd, Podman e ufw).

SÓ para uma máquina descartável (o runner do GitHub): instala o rustploy, mexe no ufw e no /etc.
Uso: sudo python3 tools/e2e/upgrade.py VERSAO_ANTIGA NOVO.deb   (ex.: v0.1.158 dist/rustployd_0.1.121-1_amd64.deb)

1. instala a versão publicada anterior, com Podman, e cria domínio com HTTPS, volume com dados, stack Compose, secret e job;
2. instala o .deb novo por cima: os mesmos dados, no mesmo domínio, e o /mcp ainda FORA da 443;
3. ativa o ufw depois de tudo instalado: um deploy e um restart devolvem DNS e saída aos containers, sem comando manual;
4. liga `[api] mcp_on_https`: só o /mcp responde na 443, com o token;
5. volta para a versão antiga: os dados continuam lá.
"""
import json, os, sys, time, urllib.request

from server import API, APP, CONFIG, check, deploy, https, mcp, restart, rpc, seed_cert, sh, until, finish

OLD, NEW_DEB = sys.argv[1], os.path.abspath(sys.argv[2])
RAW = f"https://raw.githubusercontent.com/antoniofernandodj/rustploy/{OLD}/install.sh"


def web():
    """O container da aplicação no ar."""
    return sh("podman ps -q --filter ancestor=docker.io/library/nginx:alpine | head -1")


def forwarded_proto():
    """O protocolo que o site recebe do proxy quando o visitante entra por HTTPS."""
    conf = "server { listen 80; root /usr/share/nginx/html; location = /proto { return 200 $http_x_forwarded_proto; } }"
    sh(f"podman exec {web()} sh -c 'echo \"$1\" > /etc/nginx/conf.d/default.conf && nginx -s reload' _ '{conf}'")
    until("o nginx com a configuração nova", lambda: https(APP, 443, "/proto", auth=False)[0] == 200, 30)
    return https(APP, 443, "/proto", auth=False)[1]


def container_dns():
    return "Address" in sh(f"podman exec {web()} timeout 8 nslookup -type=a github.com 2>&1 | tail -n +3", check=False)


def container_internet():
    return sh(f"podman exec {web()} wget -q -T 8 -O /dev/null https://api.github.com/zen && echo ok", check=False).endswith("ok")


def rules():
    return int(sh("ufw status numbered | grep -c 'rustploy:' || true"))


def all_running():
    """Um restart do daemon religa os serviços em segundo plano (a stack passa por um `compose up`)."""
    services = rpc({"ServiceList": {"project_id": project}})["Services"]
    return all(s["status"] == "Running" for s in services) and sh("podman ps -q --filter ancestor=docker.io/library/busybox:1.36")


def data_is_intact(moment):
    until(f"os serviços no ar ({moment})", all_running, 90)
    check(f"{moment}: o domínio serve o arquivo do volume", https(APP, 443, "/dado.txt", auth=False), (200, "gravado antes"))
    stack = sh("podman ps -q --filter ancestor=docker.io/library/busybox:1.36 | head -1")
    check(f"{moment}: o volume da stack Compose", sh(f"podman exec {stack} cat /d/dado", check=False), "compose antes")
    names = sorted(s["spec"]["name"] for s in rpc({"ServiceList": {"project_id": project}})["Services"])
    check(f"{moment}: os serviços", names, ["pilha", "web"])
    check(f"{moment}: o secret", rpc({"SecretList": {"project_id": project, "service_id": None}}), {"SecretNames": ["SENHA"]})
    check(f"{moment}: o job", "limpeza" in json.dumps(rpc({"JobList": {"project_id": project}})), True)


# ── 1. A versão anterior, com dados ─────────────────────────────────────────────────────────────────
sh("systemctl disable --now docker docker.socket containerd; iptables -P FORWARD ACCEPT; iptables -F; iptables -t nat -F", check=False)
sh("ufw --force disable", check=False)
urllib.request.urlretrieve(RAW, "/tmp/install-old.sh")
print(sh(f"sh /tmp/install-old.sh --version {OLD} --engine podman --remote --yes")[-600:], flush=True)
old_version = sh("dpkg-query -W -f '${Version}' rustployd")
# Da v0.1.159 em diante a instalação nova já vem com o /mcp na 443; o caso testado aqui é o de quem atualizou.
sh(f"sed -i /^mcp_on_https/d {CONFIG}")
sh(f"sed -i '/^\\[honeypot\\]/,/^enabled/d' {CONFIG}")
sh(f"""sed -i '/^\\[api\\]/a domain = "{API}"' {CONFIG}""")
for domain in (API, APP):
    seed_cert(domain)
restart()

project = rpc({"ProjectCreate": {"name": "loja", "description": None}})["Project"]["id"]
rpc({"SecretSet": {"project_id": project, "name": "SENHA", "value": "s3gredo"}})
base = {"project_id": project, "domain": None, "env_vars": [], "volumes": [], "replicas": 1,
        "healthcheck": {"kind": "None", "interval_secs": 5, "timeout_secs": 3, "retries": 5, "start_period_secs": 1},
        "resources": {"cpu_shares": 0, "mem_limit_bytes": 0}}
service = rpc({"ServiceCreate": {**base, "name": "web", "port": 80, "source": {"Registry": {"image": "docker.io/library/nginx:alpine"}},
               "volumes": [{"host_path": "lojadados", "container_path": "/usr/share/nginx/html", "read_only": False}],
               "domains": [{"domain": APP, "port": 80, "tls": True}]}})["Service"]["id"]
stack = "services:\n  guarda:\n    image: docker.io/library/busybox:1.36\n    command: sleep 100000\n    volumes: ['dados:/d']\nvolumes:\n  dados: {}\n"
stack_id = rpc({"ServiceCreate": {**base, "name": "pilha", "port": 80, "source": {"Compose": {"content": stack}}}})["Service"]["id"]
rpc({"JobCreate": {"project_id": project, "name": "limpeza", "main_service": "main", "recurrence": None,
                   "compose": "services:\n  main:\n    image: docker.io/library/busybox:1.36\n    command: 'true'\n"}})
deploy(service)
deploy(stack_id)
sh(f"podman exec {web()} sh -c 'printf \"gravado antes\" > /usr/share/nginx/html/dado.txt'")
sh("podman exec $(podman ps -q --filter ancestor=docker.io/library/busybox:1.36 | head -1) sh -c 'printf \"compose antes\" > /d/dado'")
data_is_intact(f"antes ({old_version})")
check("antes: a 443 não tem o /mcp", mcp()[0], 404)

print("antes: X-Forwarded-Proto de um site em HTTPS:", forwarded_proto(), flush=True)

# ── 2. Atualiza por cima ────────────────────────────────────────────────────────────────────────────
print(sh(f"DEBIAN_FRONTEND=noninteractive dpkg -i --force-confold {NEW_DEB}")[-400:], flush=True)
until("a API nova", lambda: rpc("ProjectList"))
new_version = sh("dpkg-query -W -f '${Version}' rustployd")
until("o domínio", lambda: https(APP, 443, "/dado.txt", auth=False)[0] == 200)
data_is_intact(f"atualizado ({new_version})")
check("atualizado: a 443 CONTINUA sem o /mcp", mcp()[0], 404)
check("atualizado: a armadilha para robôs CONTINUA desligada", https(APP, 443, "/.env", auth=False)[0], 404)
check("atualizado: o site em HTTPS recebe X-Forwarded-Proto: https", forwarded_proto(), "https")
check("atualizado: sem endereço nas telas", rpc("GetDaemonSettings")["DaemonSettings"]["mcp_https_url"], None)
check("atualizado: container com DNS (ufw inativo)", container_dns(), True)

# ── 3. O ufw ativado depois de instalar ─────────────────────────────────────────────────────────────
for port in (22, 80, 443, 9797):
    sh(f"ufw allow {port}/tcp")
sh("ufw default deny incoming; ufw default deny routed; ufw default allow outgoing; ufw --force enable")
check("ufw ativado: nenhuma regra ainda", rules(), 0)
check("ufw ativado: o container fica sem DNS (o defeito)", container_dns(), False)
deploy(service)
check("depois de um deploy: DNS de volta", container_dns(), True)
check("depois de um deploy: internet de volta", container_internet(), True)
sh("/usr/libexec/rustploy-podman-ufw remove")
check("regras removidas: sem DNS de novo", container_dns(), False)
restart()
until("as regras no boot do daemon", lambda: rules() > 0, 60)
until("o container no ar", web)
check("depois de reiniciar o daemon: DNS de volta", container_dns(), True)
sh("mkdir -p /etc/rustploy && touch /etc/rustploy/environment && echo RUSTPLOY_PODMAN_UFW=0 >> /etc/rustploy/environment")
sh("systemctl stop rustployd-fw.service; systemctl restart rustployd-fw.socket", check=False)
sh("RUSTPLOY_PODMAN_UFW=1 /usr/libexec/rustploy-podman-ufw remove")
restart()
time.sleep(8)
check("quem desligou (RUSTPLOY_PODMAN_UFW=0) continua desligado", rules(), 0)
sh("sed -i /RUSTPLOY_PODMAN_UFW/d /etc/rustploy/environment; systemctl stop rustployd-fw.service; systemctl restart rustployd-fw.socket", check=False)
restart()
until("as regras de volta", lambda: rules() > 0, 60)

# ── 4. O /mcp na 443, ligado ────────────────────────────────────────────────────────────────────────
sh(f"sed -i '/^\\[api\\]/a mcp_on_https = true' {CONFIG}")
restart()
check("ligado: /mcp responde na 443 com o token", mcp(), (200, True))
check("ligado: sem token é 401", mcp(auth=False)[0], 401)
for path in ("/", "/api/version", "/api/rpc", "/.well-known/oauth-protected-resource", "/mcp/x"):
    check(f"ligado: {path} segue 404 na 443", https(API, 443, path)[0], 404)
check("ligado: o endereço aparece nas telas", rpc("GetDaemonSettings")["DaemonSettings"]["mcp_https_url"], f"https://{API}/mcp")
until("o domínio", lambda: https(APP, 443, "/dado.txt", auth=False)[0] == 200)
data_is_intact("com o /mcp ligado")

# ── 5. Volta de versão ──────────────────────────────────────────────────────────────────────────────
sh(f"mkdir -p /tmp/old && cd /tmp/old && curl -fsSLO https://github.com/antoniofernandodj/rustploy/releases/download/{OLD}/rustployd_{old_version}_amd64.deb")
sh(f"DEBIAN_FRONTEND=noninteractive dpkg -i --force-confold --force-downgrade /tmp/old/rustployd_{old_version}_amd64.deb")
until("a API antiga", lambda: rpc("ProjectList"))
until("o domínio", lambda: https(APP, 443, "/dado.txt", auth=False)[0] == 200)
data_is_intact(f"de volta à {old_version}")

finish()
