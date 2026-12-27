# Plano: MCP na porta 443 e firewall do Podman sem comando manual

> **Estado:** etapas 1 a 3 na v0.1.159 (daemon 0.1.121, app 0.2.15), 2026-12-27. Falta a etapa 4 (aposentar o proxy no
> servidor). Ver "O que entrou" no fim.

## O que aconteceu

Ao ligar o MCP de uma VPS nova (motor Podman, v0.1.115) ao Claude do celular, duas coisas que deviam
funcionar sozinhas exigiram trabalho manual:

1. **Foi preciso subir um proxy.** Os conectores do claude.ai só se conectam pela porta **443**. A API (e o
   `/mcp`) atende na **9797**; na 443, o domínio da API respondia 404. A saída foi publicar um container Caddy
   só para repassar `/mcp` da 443 para a 9797.
2. **Foi preciso rodar um comando como root.** O container não resolvia nomes
   (`lookup …: i/o timeout`) até rodar `sudo /usr/libexec/rustploy-podman-ufw apply`. Isso afetaria **qualquer**
   serviço daquele servidor, não só o proxy.

## Como deve ficar

- Com `[api] domain` configurado e a API exposta, `https://<domínio da API>/mcp` funciona. Sem container, sem
  DNS novo. (Numa instalação nova já vem ligado; num servidor que já existia, liga-se com `mcp_on_https = true`.)
- Nenhum servidor com Podman e `ufw` precisa de comando manual, **inclusive se o `ufw` for ativado depois** de
  instalar o rustploy.

---

## Parte 1: `/mcp` na 443

### Causa

O ingress (`features/ingress/proxy.rs`) procura o `Host` nas rotas próprias e nas dos serviços. O domínio da API
não está em nenhuma das duas, então a resposta é 404. O certificado já existe (o `SniResolver` é o mesmo); falta
só a rota.

Registrar uma rota para `127.0.0.1:9797`, como o registry faz em `publish_registry_route`, **não serve**: com
`[api] domain` a 9797 fala TLS, e o `forward()` fala HTTP puro com o destino.

### Desenho

O ingress entrega a requisição à API **dentro do próprio processo**, sem abrir outra conexão nem outra porta.

1. **`api/http/mod.rs`**: separar a montagem do `Auth` (hoje dentro de `run()`) para que a 9797 e o ingress usem
   a mesma instância. A autenticação continua num lugar só.
2. **`features/ingress/`**: um gancho para o domínio da API: o domínio e uma função
   `(Request<Incoming>, SocketAddr) -> Response`. O ingress **não importa `api`** (a dependência só desce):
   quem liga os dois é `bootstrap/listeners.rs`.
3. **`proxy.rs`**: hoje o `accept()` descarta o endereço do cliente (`let (stream, _)`). Passar a levá-lo até o
   `handle`, para que os avisos de 401 e de login recusado mostrem o IP real.
4. **Ordem de decisão**: rota própria → rota de serviço → **API** → 404.

A API fica **por último** de propósito:

- quem hoje tem um serviço no mesmo domínio da API continua com ele no ar depois de atualizar;
- apagar esse serviço faz o `/mcp` nativo assumir na hora, sem reiniciar.

### O que a 443 expõe

**Só `/mcp`** (caminho exato). O resto do domínio continua 404, inclusive `/`, `/api/*` e `/.well-known/*`.

- A webui e a API completa continuam só na 9797. Quem restringe a 9797 no firewall não pode ver o painel
  aparecer na 443 depois de uma atualização.
- O `/.well-known/oauth-*` deve responder **404**. Na 9797 ele responde 401; o arranjo que funcionou com o
  claude.ai respondia 404.

**Quando publica**, com todas as condições:

- `[api] enabled`, `domain` preenchido e `token` configurado;
- `bind_address` fora do loopback (`is_public_bind()`). API só local continua só local;
- `[api] mcp_on_https = true`. Campo novo: **sem a chave, desligado**. O `install.sh` grava `true` nas instalações novas.

**Por que desligado em quem atualiza** (decidido em 2026-12-27, antes de publicar; o desenho original era ligado): o `/mcp`
dá controle do servidor a quem tem o token. Quem protege a 9797 limitando IPs no firewall ganharia uma porta aberta só por
atualizar, sem perceber.

### Telas (GUI e webui)

Em Settings → Web Server, junto de "Conectar um agente", acrescentar **"Claude no celular e na web"**:

- a URL `https://<domínio>/mcp`, com botão de copiar;
- o **token da API** (não o token de conexão), com botão de copiar;
- o que escolher no formulário: *Chave de API* → *Authorization: Bearer*;
- sem as condições acima, o motivo em uma frase ("configure um domínio para a API") no lugar da URL.

Os comandos `claude mcp add` e `gemini mcp add` continuam na 9797.

### Proteção extra: API configurada na 443

No mesmo servidor, a API estava com `port = 443`. O ingress ocupou a porta primeiro e a API ficou desligada, só com
`Address already in use` no log. No boot, comparar `[api] port` com as portas do ingress e registrar um erro que diga
o que fazer: *"a porta 443 é do ingress; use `port = 9797` em `[api]`"*.

---

## Parte 2: firewall do Podman sem comando manual

### Causa

O `rustploy-podman-ufw` está correto. O problema é **quando** ele roda: só no `postinst` e no
`install.sh --engine podman`. Se o `ufw` estiver inativo nesse momento, ele sai com "nada a fazer" e ninguém o chama
de novo. Ativar o `ufw` depois, o que é comum numa VPS nova, deixa os containers sem DNS e sem internet.

**Não confirmado:** que foi essa a ordem no servidor em questão. É a hipótese mais provável, não um fato verificado. A
correção abaixo não depende dela, porque deixa de importar o momento em que o `ufw` foi ativado.

### Desenho

O daemon não tem root, mas já existe o `rustployd-fw`, o auxiliar com root que abre e fecha portas. Ele ganha
**um verbo novo**:

```
→ {"op":"sync_containers"}
← {"ok":true,"backend":"ufw"}      regras conferidas ou aplicadas
← {"ok":true,"backend":"none"}     sem ufw ativo, motor Docker ou desligado pelo dono
```

O verbo **não recebe parâmetro**: nem faixa de IP nem caminho. O auxiliar roda o script fixo
`/usr/libexec/rustploy-podman-ufw apply`, que descobre as faixas sozinho. Assim, um daemon comprometido não consegue
criar regra à escolha dele.

**Quando o daemon pede** (só com motor Podman):

| Momento | Por quê |
|---|---|
| No boot, antes de religar os serviços | corrige servidores que já estão assim, só com a atualização |
| Antes de cada deploy, depois de `ensure_network` | cobre a rede recém-criada |
| A cada 5 minutos | cobre o `ufw` ativado com serviços já rodando |

O script é idempotente: com as regras certas, não mexe em nada. Falha de firewall **nunca** derruba o deploy, como já
é regra em `features/ingress/firewall.rs`; vira aviso no log do deploy.

### Cuidados

1. **Quem desligou continua desligado.** `RUSTPLOY_PODMAN_UFW=0` hoje só vale no ambiente de quem chama o script. O
   `rustployd-fw.service` precisa ler `EnvironmentFile=-/etc/rustploy/environment`; sem isso, as regras voltariam
   sozinhas a cada 5 minutos. Documentar que o valor deve ficar nesse arquivo.
2. **Isolamento do systemd.** O `rustployd-fw` roda com `ProtectSystem=strict`, e o script chama `podman network ls`
   e `inspect`, que podem precisar escrever em `/var/lib/containers`. Se falharem, o script **cai em silêncio** na faixa
   padrão e ignora redes personalizadas. Testar dentro da unit real e liberar só o necessário em `ReadWritePaths`.
3. **Pedidos simultâneos.** O auxiliar atende uma conexão por vez, mas o `postinst` pode rodar o script ao mesmo tempo.
   Usar `flock` no script, para não refazer as regras de rota em paralelo.
4. **Protocolo.** `port` é obrigatório no `Request` atual; passa a ser opcional, e `allow`/`deny` sem porta dão erro.
5. **Log.** Registrar só quando algo mudar ou falhar, para não gerar uma linha a cada 5 minutos.

---

## Etapas

Cada parte pode sair numa versão própria. **A Parte 2 vem primeiro**: afeta todo serviço em Podman e é menor.

### Etapa 1: firewall
- [x] Verbo `sync_containers` no `rustployd-fw` e `port` opcional
- [x] `EnvironmentFile` e `ReadWritePaths` na unit; `flock` no script
- [x] Chamadas no boot, antes do deploy e a cada 5 minutos
- [x] Aviso no log do deploy quando falhar

### Etapa 2: `/mcp` na 443
- [x] `Auth` compartilhado e gancho da API no ingress
- [x] IP real do cliente até a API
- [x] Campo `[api] mcp_on_https`
- [x] Erro claro para `[api] port` igual a uma porta do ingress

### Etapa 3: telas e documentação
- [x] "Claude no celular e na web" na GUI e na webui
- [x] `docs/conectar-agente-mcp.md`, `docs/ingress-proxy.md` e manual do agente
- [x] `seguranca-do-servidor.mdx` (pt e en): o comando manual vira solução de problema, não passo de instalação
- [x] Notas da release (`docs/release.md`, v0.1.159)

### Etapa 4: aposentar o proxy
1. Atualizar o servidor, pôr `mcp_on_https = true` em `[api]` e reiniciar o daemon. O container continua atendendo, porque a
   rota de serviço vem antes da API.
2. Apagar o projeto do proxy. O `/mcp` nativo assume no mesmo endereço.
3. Conferir o conector no celular. URL e token não mudam.

Se o passo 3 falhar, recriar o serviço do proxy devolve o estado anterior.

## Testes

**Firewall** (estender `tests/e2e-podman-ufw`, que já usa `ufw` real):
- `ufw` inativo na instalação e ativado depois → DNS e saída voltam sem comando manual. **É o caso deste plano.**
- `RUSTPLOY_PODMAN_UFW=0` → nenhuma regra criada.
- Regras já certas → segunda chamada não altera nada.
- Rede fora de `10.89.0.0/16` → detectada também de dentro da unit do systemd.
- Motor Docker → nada acontece.

**443:**
- `/mcp` sem token → 401; com token → `tools/list` responde.
- `/`, `/api/rpc`, `/api/version`, `/.well-known/oauth-protected-resource` e `/mcp/x` → 404.
- Bind em loopback, sem token, sem domínio ou `mcp_on_https = false` → `/mcp` responde 404.
- Serviço no domínio da API → ele atende; apagado → a API assume sem reiniciar.
- Chave de visitante → mesmos limites da 9797.
- 401 pela 443 → log com o IP do cliente, não `127.0.0.1`.

## Pronto quando

Numa VPS limpa, com Podman e o `ufw` ativado **depois** da instalação, dá para configurar o domínio da API, copiar URL e
token da tela e usar o rustploy no Claude do celular **sem abrir o terminal de novo** e sem criar nenhum serviço.

## Fora deste plano

- **Webui na 443.** Seria uma decisão de exposição à parte.
- **Login por OAuth no conector.** O token por chave de API já atende.
- **firewalld.** O auxiliar continua só com `ufw`.
- **`X-Forwarded-Proto` errado.** (Corrigido depois, no daemon 0.1.123.) Achado no caminho: `serve_https_connection` chama `handle(req, routes, false)`, então
  todo app publicado em HTTPS recebe `X-Forwarded-Proto: http` (visto no log do container do proxy). Pode causar
  redirecionamento em laço e cookie sem `Secure`. Merece correção própria, porque muda o que todos os apps recebem.

## O que entrou

Diferenças em relação ao desenho acima:

- **Redes lidas do arquivo.** Em vez de abrir `/var/lib/containers` para escrita na unit, o script lê as faixas direto de
  `/etc/containers/networks/rp_net_*.json`, que já é legível dentro do isolamento. O `podman network` ficou como reserva.
- **Quem decide o motor é o daemon.** O auxiliar não confere se o motor é Podman; o daemon só pede quando é.
- **Também antes de rodar um job** e antes de religar os serviços no boot.
- **Falha repetida é avisada uma vez**, não a cada 5 minutos.

Onde: `bin/rustployd-fw.rs`, `features/ingress/{firewall,api_route,proxy}.rs`, `api/http/mod.rs` (`build_auth`, `mcp_route`),
`bootstrap/listeners.rs`, `platform/config.rs`. Testes: `api/http/mcp_route_tests.rs` (TLS e API reais) e
`tests/e2e-podman-ufw`.

## Atualizar um servidor em produção

Seguro, sem ação manual e sem exposição nova:

- **443:** sem `mcp_on_https` no `config.toml` nada muda, e o domínio da API continua respondendo 404 na 443.
- **Firewall:** só com Podman e `ufw` ativo. As regras são as mesmas que o pacote já aplicava ao atualizar; a novidade é o daemon
  conferi-las sozinho. Quem gere o `ufw` à mão põe `RUSTPLOY_PODMAN_UFW=0` (ou `RUSTPLOY_PODMAN_SUBNET=…`) em
  `/etc/rustploy/environment` **antes** de atualizar.
- **Voltar de versão:** nada gravado muda; a versão anterior ignora a chave nova do `config.toml`.

O workflow `E2E` (`.github/workflows/e2e.yml`, `tools/e2e/upgrade.py`) prova isso numa máquina com systemd, Podman e `ufw`: instala a
release anterior com domínio, volume, stack Compose, secret e job, atualiza, ativa o `ufw` depois, liga a opção e volta de versão.

### Verificado (2026-12-24)

- Daemon: 889 testes passaram e 10 ignorados; clippy sem avisos. GUI: 785 testes Luau, `check-gui`, traduções e manifesto.
- `tests/e2e-podman-ufw` com `ufw` real, com os casos novos (`ufw` ativado depois, rede fora da faixa, desligado).
- `rustployd-fw` dentro da unit real do systemd (contêiner Ubuntu 26.04, `ProtectSystem=strict`): `ufw` ativado depois,
  rede nova, repetição, porta fora da faixa e `RUSTPLOY_PODMAN_UFW=0` lido de `/etc/rustploy/environment`.
- **Não verificado:** o conector do claude.ai contra o `/mcp` nativo. Fica para a etapa 4.
