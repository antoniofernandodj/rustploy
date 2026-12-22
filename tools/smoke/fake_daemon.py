#!/usr/bin/env python3
"""Um rustployd de mentira para abrir o app onde o daemon não roda (o runner Windows do CI).

  fake_daemon.py record PORTA ORIGEM ARQUIVO   repassa ao daemon de teste em ORIGEM e grava as respostas
  fake_daemon.py replay PORTA ARQUIVO          responde com o que foi gravado

Uma resposta por método, caminho e corpo; sem corpo igual, vale a última do mesmo caminho e comando."""
import http.client, json, sys, threading, time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

mode, port = sys.argv[1], int(sys.argv[2])
path = sys.argv[-1]
lock = threading.Lock()
saved = json.load(open(path, encoding="utf-8")) if mode == "replay" else {}


def command(body):
    try:
        value = json.loads(body)
    except ValueError:
        return ""
    return value if isinstance(value, str) else next(iter(value), "")


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *_):
        pass

    def stream(self, chunks):
        self.send_response(200)
        self.send_header("Content-Type", "text/event-stream")
        self.send_header("Connection", "close")
        self.end_headers()
        for chunk in chunks:
            self.wfile.write(chunk)
            self.wfile.flush()

    def answer(self):
        body = self.rfile.read(int(self.headers.get("Content-Length") or 0)).decode()
        route = f"{self.command} {self.path.split('?')[0]}"
        keys = [f"{route} {body}", f"{route} {command(body)}"]
        if mode == "record":
            status, kind, text = self.forward(body, keys)
            if status is None:
                return
        else:
            found = next((saved[key] for key in keys if key in saved), None)
            if found is None:
                print("sem resposta gravada:", keys[1], flush=True)
                found = [404, "application/json", "{}"]
            status, kind, text = found
            if kind.startswith("text/event-stream"):
                self.stream([text.encode()])
                while True:
                    time.sleep(5)
                    self.wfile.write(b": vivo\n\n")
                    self.wfile.flush()
        data = text.encode()
        self.send_response(status)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def forward(self, body, keys):
        host, origin_port = sys.argv[3].split(":")
        origin = http.client.HTTPConnection(host, int(origin_port), timeout=60)
        headers = {k: v for k, v in self.headers.items() if k.lower() in ("authorization", "content-type")}
        origin.request(self.command, self.path, body or None, headers)
        response = origin.getresponse()
        kind = response.getheader("Content-Type", "application/json")
        if kind.startswith("text/event-stream"):
            seen = b""

            def chunks():
                nonlocal seen
                while chunk := response.read1(65536):
                    if len(seen) < 400_000:
                        seen += chunk
                        # Só eventos inteiros.
                        self.store(keys, 200, kind, seen[: seen.rfind(b"\n\n") + 2].decode())
                    yield chunk

            self.stream(chunks())
            return None, None, None
        text = response.read().decode()
        self.store(keys, response.status, kind, text)
        return response.status, kind, text

    def store(self, keys, *answer):
        with lock:
            for key in keys:
                saved[key] = list(answer)
            json.dump(saved, open(path, "w", encoding="utf-8"), ensure_ascii=False, indent=1)

    do_GET = do_POST = do_PUT = do_DELETE = answer


ThreadingHTTPServer(("127.0.0.1", port), Handler).serve_forever()
