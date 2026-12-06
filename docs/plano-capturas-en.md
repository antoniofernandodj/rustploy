# Capturas em inglês para o site en (levantamento)

> **Status (2026-11-16):** só levantamento, nada refeito. As 14 capturas da tela do serviço
> (`interface/servico` e `interface/servico-configuracao`) já têm versão em inglês (`*-en.png`) desde a
> v0.1.72. Faltam as **46** imagens abaixo, que as páginas en ainda usam na versão antiga (GUI em
> português, ou misturada). Apague este arquivo quando a lista zerar.

## Por que

Na v0.1.72 o texto do site en passou a citar os rótulos da GUI **em inglês** (tirados de
`rustploy-gui/locales/en.json` e do `webui/locales/en.js`). As imagens abaixo ainda mostram a GUI em
português, então texto e imagem não batem. Os `alt` dessas imagens foram deixados com os rótulos em
português de propósito, para descrever o que a imagem antiga mostra: **ao trocar a imagem, troque o
`alt` para os rótulos em inglês**.

## Convenção

- Arquivo novo ao lado do antigo, com sufixo `-en`: `src/assets/ui/<nome>-en.png`. A página pt continua
  com a imagem dela.
- Na página en, troque só o `import` (`…/<nome>.png` → `…/<nome>-en.png`) e o `alt`/`caption`.
- Janela de 1600×860, igual às da tela do serviço.
- Dados de exemplo no daemon de teste: não há host, token nem segredo real, então não é preciso borrar
  (tire do `alt` o "was blurred" quando for o caso).
- Conferir no fim: `npm run build` + `node scripts/check-links.mjs` em `rustploy-docs/`.
- Aproveite a mesma sessão para refazer as **pt** dessas telas (GUI em português): muitas são antigas e
  têm abas em inglês misturadas.

## Receita (usada em 2026-11-16)

Detalhes e armadilhas na memória do agente (`rustploy-gui-visual-smoke-xvfb`, item 12) e na entrada
v0.1.72 de `docs/release.md`. Resumo:

1. **Daemon de teste** isolado: `RUSTPLOY_CONFIG=<dir>/config.toml ./target/debug/rustployd` a partir de
   `rustploy-daemon/` (portas altas, `db_path` e `age_key_path` num diretório temporário, Podman
   rootless em `/run/user/1000/podman/podman.sock`, sem `api.domain`). Ver a memória
   `rustployd-sem-cli-sobe-o-daemon`. Nunca derrube o `/usr/bin/rustployd`.
2. **Dados** por `POST /api/rpc` (`ProjectCreate`, `ServiceCreate`, `DeployStart`,
   `ManagedDatabaseCreate`…). O projeto de exemplo foi "Chiquitos" (`api` Application sem origem, `db`
   Compose com `product: postgres`) e "infra" (`pg-central`, Compose com `shared: {}` e dois databases).
3. **GUI**: `Xvfb :99 -screen 0 1600x900x24` numa chamada só dele; editar **só localmente**
   `views/app.gv` (`single_instance = false`, `size = "1600 860"`) e reverter com
   `git checkout views/app.gv` no fim; rodar com `HOME=<tmp>` (semeando
   `.local/share/rustploy/.glacier-storage/app.json` com `saved_servers` = URL + token **cru** da API),
   `TMPDIR=<tmp>`, `env -u WAYLAND_DISPLAY DISPLAY=:99`. Na tela de login, clicar "English" antes de
   conectar.
4. **Interação**: cliques e rolagem com `python-xlib` (`xtest.fake_input`; rolagem = botões 4/5);
   janelas-filhas abrem em 0,0 sem window manager: mover com `window.configure(x=…, y=…)`. Teclado não
   funciona sob Xvfb (ver memória `teclado-headless-xephyr-kwin` se uma tela exigir digitação).
5. **Captura**: `DISPLAY=:99 import -window root -crop 1600x860+0+0 arquivo.png`.
6. **Web UI**: Chrome (claude-in-chrome) contra o daemon de teste, idioma em Configurações → Idioma.
   Assets em cache imutável: `fetch(url, {cache: 'reload'})` antes de recarregar.
7. **Limpeza**: `ServiceStop` (campo `service_id`) dos serviços de teste **antes** de matar o daemon;
   senão os containers ficam no Podman (`podman stop` pelo sufixo do id do serviço).

## As 46 imagens

Coluna "Estado": o que o daemon de teste precisa ter para a tela ficar como a original.

### `interface/novo-servico` (13) — fácil, sem dados

| Imagem | Mostra | Estado / observação |
|---|---|---|
| `novo-servico-tipos.png` | janela Novo serviço com os 7 tipos | só abrir **+ New service** num projeto |
| `novo-servico-application.png` | formulário New Application | |
| `novo-servico-banco.png` | lista de bancos (MongoDB, PostgreSQL, MariaDB, MySQL, Redis) | |
| `novo-servico-postgres.png` | formulário New PostgreSQL | |
| `novo-servico-broker.png` | lista de brokers (Kafka, RabbitMQ, NATS) | |
| `novo-servico-rabbitmq.png` | formulário New RabbitMQ | |
| `novo-servico-kafka.png` | formulário New Apache Kafka | |
| `novo-servico-nats.png` | formulário New NATS | |
| `novo-servico-storage.png` | lista de storages (RustFS, MinIO) | |
| `novo-servico-rustfs.png` | formulário New RustFS | |
| `novo-servico-compose.png` | formulário New Compose Stack | |
| `novo-servico-template.png` | lista de templates com busca | |
| `novo-servico-importar.png` | passo Import exported service | |

### `interface/projetos` (5)

| Imagem | Mostra | Estado / observação |
|---|---|---|
| `projects.png` | tela Projects com um card | 1 projeto com serviços |
| `novo-projeto.png` | janela New project | |
| `variaveis.png` | aba Variables do projeto (desenho novo, editável na linha) | pt e `-en` refeitas em 2026-11-16 com capturas do dono |
| ~~`variaveis-editando.png`~~ | formulário de adicionar antigo | saiu das páginas em 2026-11-16 (Shot comentado); a web UI ganhou `webui-variaveis*.png` em pt e en |
| `confirmar-remover-servico.png` | diálogo Stop and remove service | clicar ✕ num card, **não** confirmar |

### `interface/schedules` (6)

| Imagem | Mostra | Estado / observação |
|---|---|---|
| `schedules-novo-job.png` | Schedules vazio + 1º passo do New job | nenhum job |
| `novo-job-compose.png` | New job, fonte Compose com YAML de exemplo (busybox) | **exige teclado** para o YAML, ou colar via clipboard |
| `novo-job-git.png` | New job, fonte Git (conta, repositório, branch) | precisa de uma conta Git conectada (fake não lista repositórios) |
| `novo-job-recorrencia.png` | fim do New job com a recorrência e os botões | |
| `jobs-menu-acoes.png` | painel ⋯ das ações de um job | 1 job criado por RPC |
| `jobs-remover-confirmacao.png` | diálogo Remove job? | job chamado `bucket`; **não** confirmar |

### `interface/deploy-engine` (3) — exige deploy em andamento

| Imagem | Mostra | Estado / observação |
|---|---|---|
| `deploy-engine-executando.png` | aba Running com um deploy em andamento | build lento (Dockerfile com `sleep`) |
| `deploy-engine-fila.png` | aba Queue com 2 deploys esperando | **Pause queue** e enfileirar 2 deploys |
| `deploy-engine-historico.png` | aba History 24h com LIVE e FAILED | um deploy ok e um que falhe |

### `interface/configuracoes` (5)

| Imagem | Mostra | Estado / observação |
|---|---|---|
| `settings-web-server.png` | aba Web Server (URL pública, token, comando do agente) | no teste o host é 127.0.0.1, sem borrar |
| `settings-git.png` | aba Git sem contas | |
| `settings-git-oauth.png` | parte de baixo da aba Git (Redirect URI) | rolar |
| `settings-manutencao.png` | aba Maintenance com limpeza diária às 03:00 | configurar e salvar a limpeza |
| `settings-manutencao-fim.png` | fim da aba Maintenance com o aviso dos volumes | marcar volumes; não clicar **Run now** |

### `interface/docker-e-registry` (3)

| Imagem | Mostra | Estado / observação |
|---|---|---|
| `docker-registry.png` | sub-aba Registry | `[registry] enabled = true` no config de teste |
| `novo-token-registry.png` | janela New token | |
| `token-registry-criado.png` | janela Token created com o `docker login` | token de teste, sem borrar |

### `interface/logs` (2)

| Imagem | Mostra | Estado / observação |
|---|---|---|
| `logs-runtime.png` | janela Logs de um serviço | container com saída contínua |
| `logs-build.png` | janela Build logs com Step 1…7 do `docker build` | Application com build de verdade (zip ou Git público) |

### `interface/web-ui` (4) — web UI no Chrome

| Imagem | Mostra | Estado / observação |
|---|---|---|
| `webui-login.png` | tela de login da web UI | idioma English |
| `webui-deployments.png` | tela Deployments da web UI | |
| `webui-janelas.png` | duas janelas flutuantes (New project e New job) | |
| `deployments.png` | tela Deployments do **app desktop** (também em `visao-geral`) | GUI, não web UI |

### Outras páginas (5)

| Imagem | Página | Mostra | Estado / observação |
|---|---|---|---|
| `login.png` | `interface/entrar` | login do app com servidores salvos | semear 2–3 `saved_servers` falsos |
| `ingress.png` | `interface/ingress` | rotas de domínio e portas TCP | domínios de exemplo (`app.example.com`) e uma porta de host |
| `monitoring.png` | `interface/monitoring` | CPU, memória, disco e tabela de containers | serviços rodando |
| `servico-exportar-janela.png` | `guias/copiar-servico` | janela Export service | **Export service** num serviço com variáveis |
| `bandeja-menu.png` | `interface/visao-geral` | menu do ícone da bandeja | **não dá no Xvfb** (precisa de bandeja de verdade): capturar no desktop ou manter |

## Pendências conhecidas que aparecem nessas telas

- Mensagens que o daemon emite em português (erros, o log do deploy "Iniciando deploy…") continuam em
  português também na GUI em inglês; isso não é falta de tradução do cliente.
