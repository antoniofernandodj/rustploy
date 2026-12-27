"""O que os testes E2E têm em comum: comandos, RPC, HTTPS local, certificado e deploy. Ver upgrade.py e honeypot.py."""
import json, subprocess, time

CONFIG, CERTS = "/etc/rustploy/config.toml", "/var/lib/rustploy/db/certs"
API, APP = "rp.exemplo.test", "app.exemplo.test"
failures = []


def sh(cmd, check=True):
    done = subprocess.run(cmd, shell=True, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if check and done.returncode:
        raise SystemExit(f"FALHOU ({done.returncode}): {cmd}\n{done.stdout[-3000:]}")
    return done.stdout.strip()


def check(name, got, want):
    ok = got == want
    print(f"{'PASS' if ok else 'FAIL'}  {name}" + ("" if ok else f"\n      obtido:   {got!r}\n      esperado: {want!r}"), flush=True)
    if not ok:
        failures.append(name)


def until(what, probe, seconds=120):
    end = time.time() + seconds
    while True:
        try:
            value = probe()
        except (OSError, KeyError, ValueError) as error:
            value, last = None, error
        else:
            last = value
        if value:
            return value
        if time.time() > end:
            print(sh("journalctl -u rustployd -u rustployd-fw -n 60 --no-pager", check=False))
            raise SystemExit(f"FALHOU: esperando {what}; último: {last!r}")
        time.sleep(2)


def token():
    return next(l.split('"')[1] for l in open(CONFIG) if l.startswith("token"))


def https(host, port, path, body=None, auth=True):
    """(status, corpo) por HTTPS, com o domínio resolvido para esta máquina."""
    header = f"-H 'Authorization: Bearer {token()}'" if auth else ""
    data = f"-H 'Content-Type: application/json' --data-binary @-" if body is not None else ""
    cmd = f"curl -sk -m 20 -w '\\n%{{http_code}}' --resolve {host}:{port}:127.0.0.1 {header} {data} https://{host}:{port}{path}"
    out = subprocess.run(cmd, shell=True, text=True, input=body, capture_output=True).stdout
    text, _, status = out.rpartition("\n")
    return int(status or 0), text


def rpc(command):
    status, text = https(API, 9797, "/api/rpc", json.dumps(command))
    if status != 200:
        raise OSError(f"{status}: {text[:500]}")
    value = json.loads(text)
    if isinstance(value, dict) and "Err" in value:
        raise SystemExit(f"FALHOU: {json.dumps(command)[:200]} -> {text[:500]}")
    return value


def mcp(auth=True):
    status, text = https(API, 443, "/mcp", '{"jsonrpc":"2.0","id":1,"method":"tools/list"}', auth)
    return status, "list_services" in text


def restart():
    sh("systemctl restart rustployd")
    until("a API", lambda: rpc("ProjectList"))


def seed_cert(domain):
    folder = f"{CERTS}/{domain}"
    sh(f"mkdir -p {folder} && openssl req -x509 -newkey rsa:2048 -nodes -days 365 -subj /CN={domain} "
       f"-addext subjectAltName=DNS:{domain} -keyout {folder}/key.pem -out {folder}/cert.pem && chown -R rustploy: {CERTS}")


def deploy(service_id):
    before = {d["id"] for d in rpc({"DeployHistory": {"service_id": service_id, "limit": 20}})["Deployments"]}
    rpc({"DeployStart": {"service_id": service_id}})

    def finished():
        for d in rpc({"DeployHistory": {"service_id": service_id, "limit": 20}})["Deployments"]:
            if d["id"] not in before and d["state"] in ("Live", "Failed", "Stopped"):
                return d
        return None

    done = until(f"o deploy de {service_id}", finished, 240)
    if done["state"] != "Live":
        raise SystemExit(f"FALHOU: deploy {json.dumps(done)[:1500]}\n" + sh("journalctl -u rustployd -n 60 --no-pager", check=False))


def finish():
    print("\ntodos os cenários passaram" if not failures else f"\n{len(failures)} FALHARAM: {failures}")
    raise SystemExit(bool(failures))
