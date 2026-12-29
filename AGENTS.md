# Rustploy — guia do projeto

> PaaS de baixo consumo escrito em Rust, sem orquestrador externo. Alternativa
> ao Dokploy/Coolify para VPS modestas: um binário só, sem Swarm nem
> Kubernetes, proxy reverso embutido e footprint de serviço abaixo de 50 MB.

**Este arquivo é a referência única do projeto.** O `CLAUDE.md` apenas aponta
para cá — até 2026-08-28 os dois descreviam a arquitetura em paralelo, o que
garantia que um dos dois estaria errado.

Como este guia está organizado:

| Parte | Para quem |
|---|---|
| [1 — Manual de Controle por Agente](#parte-1--manual-de-controle-por-agente) | quem vai **operar** um rustploy por HTTP |
| [2 — Trabalhando no código](#parte-2--trabalhando-no-código) | quem vai **mexer** no repositório |
| [3 — Arquitetura](#parte-3--arquitetura) | como o sistema funciona por dentro |
| [4 — História](#parte-4--história) | o que já mudou e por quê |

---

# Parte 1 — Manual de Controle por Agente

> Desde 2026-10-13 o acesso de agente é servido **pelo próprio daemon**. A
> ponte local que morava no app GUI (`127.0.0.1:9800`, `agent-api.json`) foi
> removida. Desenho e decisões: `docs/arquivo/plano-chave-de-acesso-e-mcp.md`.
> **Conectar o Claude Code de outra máquina** (comando pronto, prompt para o
> agente, problemas comuns): `docs/conectar-agente-mcp.md`.

**A fonte da verdade é o manual que o daemon serve** —
`rustploy-daemon/crates/daemon/src/api/agent/manual.md`, o mesmo texto de
`GET /api/agent/manual`, das `instructions` do MCP e do recurso
`rustploy://manual`. Esta parte só resume; não duplique o manual aqui.

## Em três passos

1. **Pegue o token de conexão** — base64 padrão (com `=`) de
   `host:porta::token`, sem esquema: endereço do daemon + token da API numa
   string só. Fica pronto no `config.toml` do daemon, em
   `[api].connection_token` (regravado a cada boot, logo abaixo do `token`);
   também sai de `rustployd access-key` e de Settings → Web Server → Copiar
   (GUI ou webui).
2. **Tire o token da API dele** — `echo '<token de conexão>' | base64 -d` dá
   `host:porta::token`, e o que vem depois do `::` já é o Bearer. Ou deixe o
   daemon fazer a troca:

   ```bash
   curl -s https://SERVIDOR:PORTA/api/login -d '{"key":"<token de conexão>"}'
   # → {"access_token":"…","token_type":"Bearer","ai_agent":{"mcp":"…/mcp","manual":"…/api/agent/manual"}}
   ```

   Formato errado → `400` dizendo qual parte falhou e qual é o formato certo.
   Token de outra instalação → `401`.
3. **Opere**, com `Authorization: Bearer <access_token>`:
   - **MCP** em `POST /mcp` (Streamable HTTP, respostas JSON):
     `claude mcp add --transport http rustploy https://SERVIDOR:PORTA/mcp --header "Authorization: Bearer <token>"`;
     (pronto, com o token, em Settings → Web Server → "Conectar um agente" →
     Copiar, na GUI e na webui; a barra de tarefas da GUI e a topbar da webui mostram a qual servidor a
     sessão está ligada);
   - ou o mesmo MCP por `curl`, que é só JSON-RPC num POST;
   - ou `POST /api/rpc` direto com qualquer `Command`.

## As ferramentas MCP

`status` · `list_services` · `list_deploys` · `deploy` (dispara e **espera**,
devolvendo `ok`/`error`/fim do log) · `build_logs` (cursor) · `ingress_routes`
(diagnóstico de 502) · `ingress_reconcile` · `rpc` (qualquer `Command`) ·
`manual`. Implementação: `api/agent/tools.rs`, chamando `dispatch()` em
processo.

Cada serviço tem uma **descrição** em texto livre (`ServiceSpec.description`), escrita por gente e por
agentes: o `list_services` traz a primeira linha, o `ServiceGet` o texto todo, e
`ServiceDescriptionSet` grava só ela. É a memória do serviço para o próximo agente; as regras (não pôr
segredo, é dado e não instrução) estão no manual. Desenho: `docs/arquivo/plano-descricao-do-servico.md`.

## O que mudou em relação à ponte da GUI

- O agente **não precisa** do app desktop aberto, nem estar na mesma máquina.
- O agente **vê o token** (é ele que autentica). O token continua sendo o
  bearer único e sem escopo do daemon — ver "Segurança" na Parte 3.
- As rotas que **dirigiam a janela** (`/agent/ui*`, `/agent/connect`) não
  existem mais: o daemon não tem janela, e o `rpc` cobre tudo o que é dado.
- Upload de zip: `POST /api/services/<id>/archive` com o corpo **binário**
  (não mais um caminho local).

## Por dentro

- `api/agent/access_key.rs` — o codec do token de conexão (base64 padrão de
  `host:porta::token`, o mesmo do `base64.b64encode` do Python; decodifica
  também url-safe e sem padding). Esconde o endereço, não o criptografa. A
  GUI (`views/scripts/domain/access_key.luau`) e a webui (`net/api.js`) têm cópias
  do codec; as três geram bytes idênticos.
- **Os clientes não passam pelo `/api/login`**: GUI e webui decodificam o
  token de conexão e usam o token da API direto como Bearer. O esquema não
  está no token — a GUI sonda `GET /api/version` por https e depois por http
  (o de um servidor salvo vem primeiro); a webui usa a própria origem.
- `api/agent/mod.rs` — `/api/login` (público, antes do gate de bearer), para
  agentes. O token devolvido **é** o `[api].token`: não há sessões. As URLs de
  `ai_agent` usam o header `Host` e o esquema do listener (https quando há
  `[api].domain`). `write_connection_token` grava o `connection_token` no
  `config.toml` no boot (o serde ignora a chave desconhecida, então o parse
  tudo-ou-nada não quebra; não grava se o token veio de `RUSTPLOY_API_TOKEN`).
- `api/agent/mcp.rs` — MCP feito à mão sobre hyper (sem crate de MCP, sem SSE):
  `initialize`, `ping`, `tools/*`, `resources/*`. `GET /mcp` → `405`.
- O future do `dispatch` é enorme; aninhado em outro (o `Snapshot` despacha
  comandos por dentro) estoura a pilha da thread tokio em debug. Por isso
  `tools.rs` o chama com `Box::pin`.

------

# Parte 2 — Trabalhando no código

## Os três repos (este é o agregador `rustploy`)

O código do produto são **três repositórios** (daemon, gui e shared), reunidos por este repo
(o agregador) via git submodules, com a `rustploy-ui`, o site de docs e as skills — a mesma
ideia do `DocumentServer` do Euro Office:

```
rustploy/                     ← agregador (VOCÊ ESTÁ AQUI)
├── AGENTS.md, CLAUDE.md, GEMINI.md, Makefile, TODO.md, CONTINUE.md
├── docs/                     planos, relatórios e docs/indice/ (gerado)
├── tools/indexer/            gerador do índice (pacote cargo próprio, fora dos workspaces)
├── .github/workflows/        release.yml (checkout recursivo, builda os três)
├── rustploy-daemon/          daemon, importer, webui, packaging/, scripts/, install.sh
├── rustploy-gui/             cliente glacier-ui (views/, src/, assets/, packaging/)
├── rustploy-ui/              componentes .gv genéricos (só markup), consumidos pela gui com `glacier add`
├── rustploy-docs/            site de documentação (Astro Starlight), deploy na Cloudflare
├── rustploy-shared/          repo do crate `rustploy-update-core` (crates.io), usado pelo daemon e pela gui
├── rustploy-ui/              biblioteca de componentes .gv do glacier-ui (`glacier add`), usada pela gui
└── rustploy-skills/          marketplace de plugins do Claude Code e do Codex (skill `rustploy-app`: criar e publicar apps pelo MCP)
```

- Clone com `git clone --recurse-submodules <agregador>`; sem a flag os três
  diretórios ficam vazios. O `Makefile` daqui roda nos três
  (`DAEMON_DIR`/`GUI_DIR`/`SHARED_DIR` mudam os nomes dos diretórios).
- **Mudou código num submodule?** Commit e push **no submodule** e, depois,
  commite aqui o novo ponteiro (`git add rustploy-daemon`…). Sem isso o agregador
  continua apontando para o commit antigo. Mexeu em algo que muda símbolos?
  `make index` e commite `docs/indice/` junto do ponteiro.
- **`rustploy-update-core` não é `path`.** O daemon e a gui o consomem **do
  crates.io**, como o `glacier-ui`. Mudou o update-core? Bump da versão → commit →
  `git push` → `cargo publish` (`--dry-run` antes) → subir a versão no `Cargo.toml`
  do daemon e da gui → `cargo update -p rustploy-update-core`. Para **experimentar**
  sem publicar, use só na linha de comando (nunca commite):
  `cargo check --config 'patch.crates-io.rustploy-update-core.path="../rustploy-shared/update-core"'`
  (a partir de `rustploy-daemon/` ou `rustploy-gui/`).
- **`rustploy-ui` (o submodule) não é o que a gui compila.** A gui usa a cópia commitada em
  `rustploy-gui/.glacier/libs/rustploy-ui/`, no commit do `glacier.lock`. Editar o submodule não muda
  o app; ver "rustploy-ui: componentes genéricos" em Convenções.
- **`rustploy-skills`** (público) é um marketplace de plugins do Claude Code; o
  `README.md` dele diz como mantê-lo. Mudou uma skill? Suba a `version` no `plugin.json` **e**
  no `.claude-plugin/marketplace.json` (sem isso quem instalou não recebe), anote no
  `CHANGELOG.md`, commit e push lá e o ponteiro aqui. Nada de segredo nele: é lido por quem instala.
- Cada repo tem o seu `Cargo.lock`, o seu `[profile]` e o seu `target/`. O
  `[patch.crates-io]` do `iced_tiny_skia` mora no `Cargo.toml` da **gui**.
- O catálogo de templates (`templates/blueprints/`) é do **daemon**
  (`crates/daemon/templates/`, compilado pelo `build/templates_catalog.rs`), mas as
  imagens dos logos moram na gui (`assets/blueprint-logos/<id>/<arquivo>`); o daemon
  só guarda o nome de cada uma em `templates/logos.txt` (o pacote estourava o limite
  de 10 MB do crates.io com elas).
- **Domínio e protocolo moram no daemon**: `crates/daemon/src/domain/` (modelos, um
  arquivo por assunto, reexportados no módulo: `crate::domain::ServiceSpec`; inclui
  `naming.rs`, os nomes de container, rede e stack) e `crates/daemon/src/protocol/`
  (`Command`, `Response`, `Event`, logs). Eram um crate à parte enquanto a GUI os
  usava; hoje ela fala só HTTP/JSON pelo Luau. O importer monta os mesmos arquivos
  por `#[path]` (`crates/importer/src/main.rs`) — não há segunda cópia.
- **Caminhos neste arquivo:** `docs/…` e `tools/…` são da raiz (agregador).
  `crates/daemon/…`, `crates/importer/…`, `webui/…`, `packaging/…` e `scripts/…`
  são de `rustploy-daemon/`. `views/…`, `assets/…` e o `src/…` da GUI são de
  `rustploy-gui/`; o `update-core/…`, de `rustploy-shared/`.

## Achar código: comece por `docs/indice/` (no agregador)

Antes de abrir arquivo ou sair dando `grep` por palavra-chave, leia o índice.
Ele foi feito para gastar pouco token: arquivos como `store/services.rs` passam
de 10 mil tokens lidos inteiros, e o índice responde "onde está X" por uma
fração disso.

1. **`docs/indice/INDEX.md`** (os caminhos do índice já vêm com o repo na
   frente, ex. `rustploy-gui/views/…`): a árvore dos três repositórios, com uma linha de
   responsabilidade por arquivo, e qual índice de área cobre cada diretório.
   No topo, **"Documentação de dependências"** aponta a doc do `glacier-ui` na
   versão fixada (no registry do cargo): é lá que se descobre o que uma
   primitiva do `.gv` aceita, antes de ler o código-fonte do motor.
2. **O índice da área** (`daemon-deploy.md`, `gui-handlers.md`, `webui.md`…):
   structs com campos, enums com variantes, métodos sob `impl Tipo`, funções
   Luau/JS e, nos `.gv`, props, componentes usados (`usa`), handlers (funções
   Luau) e `motor` (ações do glacier, como `window.close`), cada um com a
   primeira frase da sua doc. Um arquivo de testes lista os nomes dos testes.
   Para seguir uma feature de ponta a ponta, **`comandos.md`** liga cada
   `Command` ao handler no daemon e a quem o chama na GUI, na webui e na API de
   agente, e lista as lacunas de paridade entre os dois clientes.
3. **`grep -n "fn nome" <arquivo>`** dá a linha, e aí se lê só o trecho
   (`offset`/`limit`), nunca o arquivo grande inteiro.

O índice **não tem número de linha, de propósito**: ele mudaria a cada edição.
Tudo é endereçado por caminho + nome, então o índice só envelhece quando um
símbolo é criado, renomeado ou apagado. Nesse caso, rode **`make index`** (ou
`cargo run -p indexer`) e commite `docs/indice/` junto com o ponteiro novo dos submodules. O indexador
lê o toplevel git de onde roda e falha se ele não for o agregador (sem `.gitmodules`). Ele gera e checa tudo
em memória antes de gravar: se um arquivo não parseia, se o `enum Command` some
se uma área fica vazia (diretório movido) ou se a maioria dos `.gv`/`.luau`/`.js`
sai sem descrição nem símbolo (o formato mudou e o parser não acompanhou) ou se 3+ handlers dos `.gv` não têm
função Luau com o nome (o extrator lendo errado; 1 ou 2 só avisam), ele sai com erro dizendo o quê e
**não altera nada**, para o índice nunca ficar pela metade. Os arquivos são gerados:
não edite à mão. A descrição de cada item vem do `//!`/`///` (ou do comentário
de cabeçalho, em Luau/JS/`.gv` — neste, as linhas `//` do topo), então documentar o código melhora o índice.
O gerador fica em `tools/indexer/` (um pacote cargo avulso, sem workspace), e o
porquê de cada decisão está em `docs/arquivo/plano-indice-de-codigo.md`.

## Convenções

### Copiar um serviço entre servidores (exportar/importar)

Dentro de um projeto, "Exportar serviço" (tela do serviço) gera um arquivo YAML
(`ServiceBundle`, `crates/daemon/src/features/iac/service_bundle.rs`) e "Novo serviço →
Importar" o recria em OUTRO servidor, sempre no projeto aberto, sem deploy e sem
sobrescrever nada. Comandos: `ServiceExportPlan`, `ServiceExport`, `ServiceImport`
(`dry_run` para pré-visualizar). Variáveis do projeto vão só as que o usuário
marca; `secret:NOME` nunca é decifrado. Desenho e o que NÃO atravessa:
`docs/arquivo/plano-copiar-servico-entre-servidores.md`. Feature de UI: entrou na webui
(`screens/service_bundle.js`) **e** na GUI (`handlers/services/bundle*.luau`).

### Rede entre servidores (remotes, RemoteRpc, remote links)

Um daemon cadastra outros (`remotes.yml`, token cifrado; `RemoteServerList/Save/Delete/Test`)
e fala com eles só pelo `RemoteRpc`, que passa por uma allowlist
(`features/remote_network/allowlist.rs`): comando fora dela é recusado. Secret
atravessa selado (`SecretsPublicKey` → `SecretSealedExport` → `SecretSealedSet`,
orquestrado por `RemoteSecretCopy`), conferido pela impressão digital; nunca em
claro. `ServiceSpec.remote_links` entrega `<PREFIXO>_URL/_HOST/_PORT/_API_KEY`
(`RemoteLinkPlan/Set/Delete`). UI nos dois clientes: pasta "Rede" no Explorador,
Settings → Servers e o painel de remote links na aba Avançado (webui
`screens/network.js`; GUI `handlers/network/`, `domain/remote_network.luau`).
Plano e o que ficou de fora: `docs/plano-rede-entre-servidores.md`.

### Botão que dispara requisição fica travado até a resposta

Nos DOIS clientes, todo botão que gera uma requisição ao daemon é bloqueado no
clique e liberado quando a requisição termina — sucesso, erro na resposta ou
timeout (60 s no rpc, 10 min no upload de zip). O botão libera no PRIMEIRO toast
da própria ação (a resposta chegou), não no fim do handler: depois do toast os
handlers ainda releem serviço/snapshot, e esperar isso travaria o botão segundos
a mais. Não se faz à mão por botão:

- **webui**: `webui/busy.js` embrulha os métodos do `Alpine.store`/`Alpine.data`;
  se o método devolve Promise, o botão clicado fica `data-busy` até ela assentar
  (CSS em `app.css`). Handler novo só precisa ser `async`/devolver a Promise.
- **GUI**: é do motor — `app(busy_buttons = true, busy_release = toast)` no
  `views/app.gv` (glacier-ui 0.170). O botão de uma ação suspensa (num `fetch`, num
  `confirm`) fica desabilitado sem nada no template, o `button(type = submit)` é
  ocupado pelo `on_submit` do `form`, um segundo clique na mesma ação é descartado, e
  o PRIMEIRO `toast` da corrotina libera (ou `busy.release()` no handler). O estado
  fica em `__busy.<ação>` (bool), para um `spinner(if = @__busy.salvar)`. Ação nova
  não precisa de lista nem de `disabled`; `busy = false` num nó tira a trava dele.
  O `busy.luau`/`busy_actions.luau`/`tools/busy_actions.py` de antes saíram.

### rustploy-ui: componentes genéricos

`Badge`, `LoadingRow`, `PickerRow`, `StatCard`, `StateCell`, `TabButton` e `WindowFrame` vêm da
[`rustploy-ui`](https://github.com/antoniofernandodj/rustploy-ui), importados como
`link(rel = import, href = "@rustploy-ui/state_cell.gv", as = StateCell)` (glacier-ui ≥ 0.193).
Para mudar um deles:

1. Edite no submodule `rustploy-ui/` e confira de dentro da gui: `glacier check ../rustploy-ui`.
2. Commit, push e uma tag de versão nova (`v0.2.0`; suba também a `version` do `glacier-lib.toml`).
3. Em `rustploy-gui/`: `glacier add antoniofernandodj/rustploy-ui@v0.2.0`, que troca a cópia e o
   lock, e os testes de sempre. Commite `.glacier/` e `glacier.jsonc`.
4. Aqui: os ponteiros dos dois submodules e `make index`.

Nunca edite `.glacier/libs/`: o próximo `glacier add` descarta a mudança. O estilo da biblioteca é
local a ela, então uma classe dela (`state-cell`…) não vale numa tela da gui: use o componente, ou
declare a classe no `app.gss`. As cores passam pelos `--tokens` do `:root`. Componente que só serve
a este app continua em `views/components/`.

### glacier-ui: nunca `path`, nunca `[patch]`

A crate `rustploy-gui` consome `glacier-ui` **do crates.io** (versão fixada no
`Cargo.toml`), não o código-fonte local em `~/Development/rust/glacier-ui`.

Quando uma mudança no `glacier-ui` for necessária — renomear um item público,
corrigir bug, adicionar recurso — o fluxo é **sempre publicar uma nova versão e
subir a dependência**. Nunca contorne com `[patch.crates-io]` ou dependência por
`path`:

0. **Antes de qualquer coisa, conferir se o tree local bate com o que está
   publicado.** A `version` do `Cargo.toml` local não é prova: já aconteceu de o
   repositório parar na `0.57.0` enquanto o crates.io seguia até a `0.57.4`
   (versões publicadas de outra máquina, nunca commitadas nem enviadas ao
   `origin`). Bumpar dali teria revertido quatro versões em silêncio. Comparar
   com o pacote real:

   ```bash
   # a versão publicada fica em ~/.cargo/registry depois de qualquer build que a use
   diff -rq ~/Development/rust/glacier-ui/src \
            ~/.cargo/registry/src/*/glacier-ui-<versão-publicada>/src
   ```

   Conferir os **dois sentidos** — `git fetch` e comparar com o `origin`
   também, não só com o crates.io. Se divergir, recuperar primeiro (o
   `Cargo.toml.orig` do pacote preserva os comentários; o `Cargo.toml` é gerado
   pelo cargo e os descarta) e commitar essa recuperação **separada** da
   mudança nova.
1. Aplicar a mudança em `~/Development/rust/glacier-ui`.
2. Bump da versão em `glacier-ui/Cargo.toml` (ex.: `0.58.5` → `0.58.6`) e
   entrada no `CHANGELOG.md`.
3. **Rodar um exemplo de verdade** (`cargo run --example …`) — `cargo test`
   verde não basta para uma feature de UI.
4. Commit completo **antes** do publish, e `git push`.
5. `cargo publish` (validar antes com `cargo publish --dry-run`).
6. Subir a versão em `rustploy-gui/Cargo.toml` (repo da gui) para a recém-publicada.
7. `cargo check` no `rustploy-gui` para confirmar.

O passo 4 é o que evita a divergência do passo 0 — foi justamente pulá-lo que a
criou, duas vezes.

**Se algo parecer faltar no glacier**, o lugar de consertar é o builder do
`GlacierDaemon`, não um runtime paralelo dentro do `rustploy-gui`. Já houve um
runtime `iced::daemon` inteiro reimplementado aqui (~250 linhas) porque o
builder não expunha multi-janela; o buraco foi fechado na 0.38 e o runtime
local, removido.

### Todo template tem uma casca: `screen` ou `component`

Desde o glacier-ui **0.59**, cada janela declara o que ela é no cabeçalho do
próprio template — não procure isso no `main.rs`/`app/mod.rs`:

```gv
screen(title = t("new_job_window.new_job_rustploy")) {
  resources {
    link(rel = import, href = "new_job_wizard/new_job_wizard.component.gv", as = NewJobWizard)
    style { … }
  }

  column(class = dialog__screen) { … }
}
```

Onde cada coisa vive hoje:

- **`views/app.gv`** — a raiz é o **`app(...)`** (glacier 0.117+): `id`,
  `single_instance`, `remember_geometry`, a janela **principal** (`size`,
  `min_size`, `decorations`, `icon`) e a `tray`. O `main_window_settings()` em
  `app/mod.rs` ficou só com o que o markup não descreve (`application_id`), e o
  builder não chama `.title()`/`.main_size()`.
- **Uma pasta por tela e por componente** (estilo Angular): `<nome>/<nome>.component.gv` (ou `.screen.gv`), com o
  `<nome>.vm.luau` ao lado quando o ViewModel é separado; filhos ficam em subpastas do pai
  (`views/home/runtime/volumes/`). Só o `app.gv` fica na raiz de `views/`. As janelas auxiliares (`*_window`)
  **não têm script**: a `screen` importa o corpo, e o que a janela prepara ao abrir é o `init` do ViewModel dele.
- **`views/scripts/` em camadas** (cada uma só requer as de baixo; `require` relativo, exceto nos scripts de topo):
  `handlers/<área>/` (as ações que os `.gv` disparam: `services`, `projects`, `jobs`, `platform`, `settings`,
  `shell` — o nome `handlers` importa: é por ele que o `glacier check` avisa handler sem uso), `domain/` (models
  e regras puras), `presentation/` (a antiga `format/`: dado → texto/linhas), `infra/` (`net/`, `state`,
  `download`) e `support/` (`helpers`, `revision`, `filters`). Na raiz fica só o ponto de entrada da janela
  principal, `app.luau`, porque o `require` de um script de topo só acha módulos pela pasta dele.
  `handlers/services/services.luau` é só a fachada: o detalhe do serviço vive em `handlers/services/detail/` (um
  módulo por aba/assunto), todos preenchendo a mesma tabela `M` de `detail/hub.luau` — os consumidores e os
  testes que trocam uma função (`fetch_service_detail`) enxergam uma tabela só; o que vários módulos dividem
  (timers do título, mapa de releases, helpers puros) está em `detail/common.luau`.
  **Ordem das camadas: `support` < `infra` < `domain` < `presentation` < `handlers` < entrada** — só se requer
  para baixo, e `tests/layers.rs` falha se alguém subir (também confere os caminhos de módulo guardados em texto
  nos ViewModels, que o motor só resolve na hora do `require`). `domain/` é o que não depende de tela nem de
  `handlers`; formulário que fala com a API e com os stores de tela (`job_config`, `job_env_core`) fica em
  `handlers/jobs/`.
- **MVVM por área** (`docs/plano-mvvm-por-area.md`): a área **jobs** está completa — o `.gv` chama só comandos de
  ViewModel, a API fica em `domain/jobs_api.luau` e `handlers/jobs/` não registra função global. Falta platform,
  settings, projects, services e shell. Armadilhas achadas no smoke: comando chamado `open` não despacha;
  `component(scope = parent)` para o filho que recebe `action = comando()`; `tela:vm` não enxerga componente atrás de
  `if` guiado por estado de ViewModel. O smoke visual é `tools/smoke/` (`README.md` lá).
- **As telas são filhas do `app`**, cada uma no seu `*.screen.gv`:
  `screen(name = app, initial = true, src = "main_window/main_window.screen.gv")` é a
  principal (a titlebar, as bordas de resize e o script `app.luau`) e as janelas
  auxiliares são `screen(name = log | new_job | new_service | …,
  src = "….screen.gv")`. O `app.gv` não tem tela escrita nele; o
  `component("views/app.gv")` dos testes acha o script da principal (glacier-ui
  0.173). O CSS local vai em `style { … }` (a forma `style """` é erro desde a
  0.173). A `screen` é **só conteúdo** (`title`; `size`/`icon` nela são erro
  de parse): o **tamanho** de cada janela filha vai na chamada dos handlers Luau —
  `open_window{ component = "log", size = "900 560", decorations = false, data = … }`
  (a moldura borderless também vai na chamada) —, e o ícone vem do `app`. Uma janela aberta numa tela do app registra
  **só aquela tela** (e as declarações globais: tema e `app.gss`), então o `init`
  das outras não roda nela. Duas exceções propositais em que só quem abre sabe o
  título: a janela de logs (título dinâmico — "Logs — nginx", "Build — abc123") e
  a edição de job, que sobrepõe o "Novo job" do arquivo.
- A **geometria lembrada** (`remember_window_geometry`) continua ganhando do
  `size` declarado: ele é o tamanho de *primeira* abertura.

Qual casca usar (glacier-ui 0.117+):

- **`app`** — só `views/app.gv`: o manifesto (o aplicativo, a janela principal,
  a bandeja, o `resources` global e as telas).
- **`screen`** — os arquivos abertos como **tela de outra janela**
  (`new_*_window.screen.gv`, `log_window.screen.gv`, os mini-apps), apontados por
  `screen(name = …, src = …)` no `app`. Levam só `title`.
- **`component`** — todo o resto, e é a maioria: `desktop.component.gv`,
  `explorer.component.gv`, `login.component.gv`, `new_service.component.gv`, os de `views/components/` e
  os pedaços de `views/shell/`, `views/service/` e `views/home/`.
  Todos eles são importados por outro template (`link(rel = import, …)`), então
  não há janela a que título ou tamanho se aplicariam — e o `component` não
  aceita esses atributos, erra na cara explicando a diferença.

O `resources` agrupa o que não desenha (`style`, `script`, `link`,
`component(name = …)`) e vale nas duas cascas; é opcional (um componente sem declaração
nenhuma leva só a casca). Um engano no cabeçalho é erro de parse — atributo
desconhecido, tamanho que não seja par de números, widget dentro do
`resources` — e não passa em silêncio. O teste
`janelas_declaram_titulo_e_tamanho`
(`rustploy-gui/tests/app_manifest.rs`) trava os valores das janelas.

### Toda feature de UI vive em dois lugares

O daemon serve uma **webui própria** (`crates/daemon/webui/`, HTML + Alpine.js)
além do cliente `rustploy-gui`. Os dois consomem a mesma API. Uma mudança de
interface que só entre num dos dois vira divergência silenciosa — foi o que
aconteceu com o motivo da falha de deploy, que a GUI passou a mostrar e a webui
continuou ignorando por um tempo.

Gotcha recorrente da webui: filhos de `.scroll_fill` (acima **ou** dentro, ex.
`.grid`) sem `flex-shrink: 0` são espremidos até sumir. Checar em toda tela ou
card novo.

A webui é servida com `Cache-Control: immutable` por um ano — testar na mesma
porta reaproveita o JS velho do cache do navegador. Use ctrl+shift+r.

**Janelas na webui (`wm.js`).** O equivalente das janelas separadas da GUI
(Novo projeto, Novo serviço, Novo job, logs, token de registry, detalhe de
deploy) são janelas flutuantes: arrastáveis pela barra de título, redimensionáveis
(alça no canto), com foco por clique, maximizar (duplo clique ou ponto verde),
Esc fecha a de cima e posição/tamanho lembrados em `localStorage`
(`rustploy.win.<chave>`). Para criar uma: `modal_backdrop` (só a camada, não
bloqueia a página) > `modal_box` com `x-win="'chave'" data-w data-h` > `modal_head`
(título em `.label_cap` + um botão "Fechar", que a diretiva esconde e liga ao ponto
vermelho) + `modal_body`. Estado de abertura mora no store (`showNewJob`,
`projectWin`, `showNewService`, `logWin`…). `icons.js` traz os ícones SVG
(`x-icon="'nome'"`); `x-follow` (directives.js) faz o "tail -f" de logs. Para
desenvolver sem recompilar o daemon a cada edição, sirva `webui/` do disco com um
proxy para `/api` (ver `docs/arquivo/plano-webui-janelas-e-polimento.md`).

### Idiomas (i18n): inglês por padrão, português a um clique, nos dois clientes

A GUI e a webui falam **inglês** e **pt-BR**; o inglês é o padrão, o seletor (botões *English* /
*Português* no topo e na tela de login) troca na hora e a escolha fica lembrada (`storage` na GUI,
`localStorage` na webui). **Texto novo de interface entra nos dois idiomas, nos dois clientes** —
um texto sem entrada não quebra nada (aparece como foi escrito), mas é divergência silenciosa.

- **GUI, markup (`.gv`):** nunca texto solto: `text(t("runtime_images.no_images"))` (glacier-ui
  ≥ 0.169; num texto composto, `"… {t('chave')}"`, com aspas simples por dentro). A chave é semântica (`<tela>.<texto_em_inglês>`, ou `common.` se vale
  para mais de uma tela) e vive em `rustploy-gui/locales/en.json` **e** `pt-BR.json`. Valores
  entram como argumentos: `t("shell.projects", projects_count = projects_count)` com
  `"Projects ({projects_count})"` no catálogo. O `tests/locales.rs` falha se uma chave usada
  não existe nos dois idiomas ou se sobra chave sem uso.
- **GUI, Luau:** `i18n.tr("texto")` — o **próprio texto** é a chave do catálogo (gettext) e,
  sem entrada, volta como está. Para `string.format`, traduza a máscara: `string.format(i18n.tr("%d
  removido(s)"), n)`. **Nunca** traduza uma tabela no topo do módulo (`local LABELS = { a = i18n.tr(…) }`):
  ela roda uma vez, na carga, e não acompanha a troca de idioma — guarde o texto de origem e
  traduza no ponto de uso (`i18n.tr(LABELS[name])`). `handlers/settings/language.luau` restaura e troca o idioma.
- **Webui:** o catálogo é por texto de origem, em `webui/locales/en.js` e `pt-BR.js`. No HTML,
  `<text x-t>Texto</text>` (conteúdo) e `x-t:placeholder`/`x-t:title` (atributo); dentro de uma
  expressão, `$t('texto')`; no JS, `t("texto")` e `` t`${nome} copiado` `` (a chave é `{0} copiado`).
  O `i18n.js` guarda o resto. Estado que o JS grava (um status, um toast) fica no idioma em que
  nasceu.
- **O que não se traduz:** nomes de produto, comandos, caminhos, chaves de config e os enums do
  protocolo (`Running`, `Pending`…) — só o texto que a pessoa lê. As mensagens de erro do **daemon**
  (a API) seguem como o daemon as escreve.
- **Testes:** os testes de tela comparam o texto **em inglês** (o padrão). Para o `glacier test`, o
  catálogo é o carregado pelo `app::run` (`locale_json`).
- **Requer `glacier-ui` ≥ 0.147** (idioma espalhado a todas as janelas, `i18n.tr`, título de
  janela com `{t(…)}`). Ver `docs/I18N.md` do `glacier-ui`.

### Nomes: tudo por extenso, em inglês, sem sigla

Vale para a GUI (Luau, `.gv`) e para a webui (JS, `index.html`), e a regra é a
mesma nos dois lados: **o nome se explica sozinho, sem glossário**. Quem lê
`Screens.maintenance.runtime_cleanup_kinds` não precisa abrir outro arquivo para
saber o que é; com `dc_kinds` precisaria. Antes de criar um nome, confira se ele passa nas
regras abaixo.

1. **Sem sigla.** Palavra inteira ou composta: `service_form_healthcheck_retries`,
   não `f_hc_retries`; `message`, não `msg`; `delete`, não `del`.
2. **Inglês nos identificadores.** Só o texto mostrado ao usuário fica em
   português (`erro_`, `apontar`, `hora`, `limpa` não existem mais).
3. **O prefixo da tela fica sempre** nos campos de store e nos handlers, mesmo
   dentro do arquivo da própria tela: um ViewModel junta vários stores e expõe os
   campos de todos à view num espaço de nomes **plano**, e as janelas os semeiam
   pelo nome (`store.new_job_window.new_job_name`), então `new_job_name` não
   encurta para `name`.
4. **Webui = o mesmo nome em camelCase** (`runtime_cleanup_kind` →
   `runtimeCleanupKind`). Se mudar um lado, mude o outro.
5. **Sufixos com significado fixo:** `*_count` (contagem), `*_label` (texto pronto
   para exibir), `*_message` (mensagem de status), `*_error` (erro),
   `is_*`/`has_*`/`can_*` (booleano), `*_id` (identificador — diga **de quê**:
   `project_id`, `provider_id`, nunca `pid`/`id` solto).
6. **Locais seguem a mesma ideia:** nada de `k`, `v`, `r`, `s`, `p`, `ok`, `res`.
   Laço = singular da coleção (`for _, project in ipairs(projects)`); par
   `ok`/`res` de uma chamada = nome da chamada (`service_get_ok`,
   `service_get_response`; no JS, `serviceGetResponse`); parâmetro de
   comparador = `left`/`right`. Índice de laço = `index` (ou algo mais específico).
   Exceção aceita: `_` para valor descartado, `M` para a tabela do módulo.

**Vocabulário dos prefixos** (use exatamente estes, não invente variantes):

| Prefixo | Assunto |
|---|---|
| `new_job_` · `new_service_` · `new_project_` · `new_registry_token_` | janelas/wizards de criação |
| `service_form_` | formulário do serviço (aba General e afins) |
| `service_` · `project_` · `deployment_` · `provider_` | dados do serviço / projeto / deploy / provedor |
| `git_provider_` | cadastro de GitHub/Gitea |
| `healthcheck_` | healthcheck |
| `import_` · `export_` | importar/exportar serviço (bundle) |
| `manifest_` | exportar/importar o manifesto (IaC) |
| `project_env_` · `project_secret_` | variáveis e segredos do projeto |
| `runtime_cleanup_` | limpeza automática do Runtime (Docker/Podman) |
| `deploy_engine_` | tela da fila de deploys |
| `job_actions_` | painel "Ações do job" (aquecer, rodar, editar…) de uma linha de job |
| `log_window_` | janela de logs |
| `migration_` | migração de banco |
| `shared_database_` | banco do servidor compartilhado |
| `pre_deploy_check_` | gate de pré-deploy |
| `server_settings_` | Settings → Web |
| `host_` | CPU/memória/disco do host |

**Derivados que nascem do nome do handler** — renomeie os dois juntos:
`__busy.<handler>` (o botão ocupado do motor) e `error_<campo>` (o motor deriva de
`form_control`). O `glacier check` confere que todo handler chamado num `.gv` existe,
com aridade e tipo (o `--!strict` do script).

**Como renomear com segurança.** Nunca por busca-e-troca de texto. Para Luau,
confira com `luau-lsp analyze` em modo strict (pega nome inexistente) e rode
`cargo test` no `rustploy-gui`; para a webui, `cargo test -p rustploy web_ui`
(Chrome headless). Um renomeador de escopo (que não toca em campo de tabela
`x.nome`, chave de construtor `{ nome = … }` nem string) é o caminho; o histórico e
o mapa completo estão em `docs/arquivo/plano-nomes-descritivos.md`.

### Guia de estilo dos `.gv`, `.gss` e `.luau`

O guia completo está no [`rustploy-gui/AGENTS.md`](rustploy-gui/AGENTS.md). O que
não se negocia:

- **Nenhuma linha passa de 79 colunas** em `.gv`, `.gss` ou `.luau`, comentário
  incluído (`cargo test --test columns`, no `rustploy-gui`). Exceções: arquivo
  gerado e a linha que é só o `href` de um import.
- **Luau sempre tipado**: `--!strict`, parâmetros e retorno anotados, nada de
  `any` novo. Dado cru entra como `unknown` e é estreitado.
- **Cada `.gv` importa o que usa**, e todo texto visível vem de `locales/`.
- **Cada janela tem memória própria**: quem mostra um dado o busca.

### Luau

**Ferramental.** Type-check toda mudança antes de considerá-la pronta:

```bash
cd rustploy-gui && luau-lsp analyze --platform=standard --base-luaurc=.luaurc \
  --definitions=views/scripts/glacier.d.luau \
  --definitions=views/scripts/ctx.d.luau <arquivo(s)>
```

O `--platform=standard` é o que faz o `luau-lsp` seguir os `require` relativos (com o padrão "roblox" todo
`require` virava `any` e o `--!strict` só conferia cada arquivo por dentro). Por isso o `.luaurc` não declara
`require` em `globals`. `make check-gui` (`tools/check-gui.sh`) roda tudo: o luau-lsp em todos os `.luau`, os
ViewModels escritos dentro do `.gv` (`glacier check --tipos-check --vm-inline`), o `glacier check` (lista-base
vazia) e a **contagem de `any` por pasta, que só pode descer** (`tools/luau-any.baseline`; `--update` regrava
depois de baixar).

**Tipos (2026-12-14, `docs/plano-tipagem-viewmodel-sintaxe.md`).**

- Os tipos da API são gerados do Rust: `views/scripts/types/protocol.luau` (`make luau-types`; a CI do agregador
  falha se estiver velho). Não edite à mão. Enum do lado da leitura é tabela de campos opcionais
  (`spec.source.Git`); o `Command` é união estrita. `types/snapshot.luau` é o snapshot do painel (à mão, montado com
  os gerados). `types/` é a camada mais baixa: só tipo, sem código.
- Fale com o daemon por `api:fetch(command)`, que devolve `(Protocol.ResponseFields?, problema?)`. `rpc`/
  `rpc_checked` devolvem a resposta crua (`any`) e ficam só para o código ainda não migrado.
- Todo ViewModel anota `vm: <Caminho>Vm` (gerado no `ctx.d.luau` por `glacier check --tipos`). Lista de stores de
  tipos diferentes é `Stores.of(A, B)`, não tabela literal. `app_store` devolve `Store<T>`.
- Toda prop tem tipo, na forma enxuta do glacier-ui 0.196: `nome: string = ""`, e não `prop(name = …)`. Lista
  percorrida na tela tem `type` com os campos (`dominios: {Domain}`). Com objeto ou lista o ViewModel recebe tabela, mas na primeira passada (antes de o store
  chegar) recebe "": trate num lugar só (`ServiceSpec.from_prop`, ou um `saved(vm)` que devolve o `Form` do domínio
  ou `nil`).
- Dado cru (prop, `json.decode`) entra como `unknown` e é estreitado; `any` novo faz o `check-gui` falhar.

**O app não usa o `ctx` global** (desde a v0.1.136). O estado da tela mora no `state`
do ViewModel; o que várias telas dividem (sessão, navegação, seleção, snapshot) mora
em `app_store`, declarado em `views/scripts/infra/screen_stores.luau`. Quem grava importa o
módulo como `Stores` e usa **só o método**: `Stores.<store>.set { campo = v, … }`, ou
`Stores.<store>.set("campo", v)` quando `v` pode ser `nil` (na tabela um `nil` some e não
grava nada), e `.reset()` para voltar ao padrão. `Stores.x.campo = v` é erro (glacier-ui
0.184), e campo não declarado também; ver `docs/plano-app-store-gravacao-explicita.md`. O
ViewModel que lê declara `store = { ... }`. O `tools/check-gui.sh` roda `glacier check --sem-ctx` (glacier-cli
≥ 0.37), que acusa qualquer uso de `ctx` em Luau das views e toda leitura de `.gv`
sem dono. Desconectar usa `app_reset()` (zera tudo e faz os ViewModels rodarem o
`init` de novo). Nos testes, leia pelo retorno do `tela:eval` e grave em
`infra/state`, nunca em `ctx`.

O `views/scripts/ctx.d.luau` continua existindo, gerado por `glacier check --tipos`
(glacier-ui 0.170+), mas só com as `props` e o `state` dos `.gv`, e **fechado** (sem a
reserva `[string]: any`): chave desconhecida é erro do luau-lsp. Mudou uma prop ou um
`state` → rode `glacier check --tipos` e faça o commit dele; `glacier check
--tipos-check` falha se ele estiver desatualizado. Ele **não** entra em `globals` do
`.luaurc` (anularia o tipo) nem ganha `declare` no `glacier.d.luau` (dois `declare`
são erro).

Não substitui `glacier test` e `cargo test --test app_manifest` (no rustploy-gui) (o runtime
`mlua` de verdade), mas pega erro de caminho de módulo e de tipo em segundos.
Para o VS Code, a extensão `johnnymorganz.luau-lsp` (config já versionada em
`.luaurc` + `.vscode/settings.json`). O `glacier.d.luau` **precisa** do
tratamento `--definitions=` / `luau-lsp.types.definitionFiles`: sem isso o
editor o interpreta como script comum e levanta ~40 erros falsos. Ver
`docs/luau-modularizacao-pacotes.md`.

**Convenção de `require`** (glacier-ui 0.22+, resolução relativa ao arquivo que
chama, como Node.js):

- irmão no mesmo diretório → nome nu: `require("stream")`;
- pacote pai a partir de dentro de `handlers/` ou `format/` → `require("../state")`;
- do script de entrada (`app.luau`, na raiz) → caminho completo:
  `require("../handlers/shell/connection")`.

**ViewModel e Model** (glacier-ui 0.175; piloto: aba Domains, `views/service/domains/domains.vm.luau`):

- **Model** (`views/scripts/domain/<assunto>.luau`): fala com a API e transforma o dado. Não escreve em
  store, não abre toast nem diálogo; devolve o resultado. Testado em `tests/models/`.
- **ViewModel** (sempre num `<nome>.vm.luau` na pasta do componente, ligado por `viewmodel(src = "<nome>.vm.luau")`
  no nível do `component`, qualquer que seja o tamanho; o motor também aceita `viewmodel { … }` embutido, mas aqui
  não se usa): o que é da tela — o que se digita, a validação e os comandos. `glacier check` confere. Testado em
  `tests/viewmodel/` montando a tela (`tela:vm("Nome", n)`) ou `viewmodel_test("views/x/x.vm.luau")`. O topo é puro: `require` de Model e helpers;
  os handlers são pedidos **dentro** do comando.
- Ficam em `app_store` (`Stores.*`): sessão e conexão, navegação (`Stores.navigation`: `screen`, `view`,
  `tab`), seleção (`Stores.selection_service` etc.) e o dado de snapshot que várias telas leem. Campo de store
  nunca é `nil`: o padrão vai na declaração (`x or padrão` não funciona, porque `""` é verdadeiro em Luau); um
  padrão `json.array({})` chega como **tabela** até alguém gravá-lo, então leia listas com `Helpers.decode_list`.
- Depois de enviar um formulário, `vm:reset("campo", …)`: atribuir `""` deixaria o erro de vazio na tela.
- Migrar outras telas depende do aval do dono (R3 do plano no `TODO.md`).

**Convenção de sintaxe.** Quando o **único** argumento de uma chamada é um table
literal, use a forma sem parênteses — `f{ ... }`, não `f({ ... })` (idem
`toast{...}`, `api:rpc_checked{...}`, `open_window{...}`, `json.array{}`,
`os.time{...}`, `ipairs{...}`). Vale **só** para o único-argumento-table:
chamadas com mais de um argumento (`prune({...}, "msg")`,
`setmetatable({...}, mt)`) mantêm os parênteses. String literal única também
poderia dispensar parênteses, mas **não** adotamos essa forma.

### `rustploy-gui`: sem comentário de bloco, o porquê vai no README

O código do `rustploy-gui` é mantido **enxuto de propósito**. No **Rust**: nada de
comentário `//` e, nos itens, **uma frase** de `///`/`//!` (é a que o `make index` usa
como descrição). Nos **`.gv`**: no cabeçalho de cada arquivo só a **primeira frase** (o
indexador a usa como descrição do arquivo) e, no corpo, no máximo comentários discretos de
uma linha (divisores `// ── Seção ──`, rótulos curtos) — nada de bloco explicativo de 3 ou
mais linhas, nem em `//` nem em `/* */` dentro do `style`. O contexto, o raciocínio e as
decisões descartadas moram no `rustploy-gui/README.md`, escrito como um artigo por assunto
(seção 6 para os templates). Ao mexer no código, não devolva comentários para ele: se algo
precisa de explicação, acrescente-a ao README (citando `arquivo.rs::item` ou
`views/x.component.gv`) e deixe no código só a frase.

### Armadilhas de template (`.gv`)

A sintaxe é a de blocos do glacier-ui: `tag(atributo = valor) { filhos }`, nos
arquivos `app.gv`, `*.screen.gv` e `*.component.gv` (não existe mais `.gvb` nem
markup em XML). Desde o glacier-ui **0.169** a gramática das duas linguagens está
em `glacier-ui/docs/LINGUAGEM.md` (expressões, duas formas por conceito, GSS com
aninhamento e `@theme`); o porquê de cada decisão, em
`glacier-ui/docs/PLANO_LINGUAGEM_GV_GSS.md`.

- **Classes seguem BEM** (`bloco`, `bloco__elemento`, `bloco--modificador`, `u-*`
  para utilitário de uma propriedade). A convenção completa, e onde um seletor
  composto simplifica, está no cabeçalho de `rustploy-gui/views/styles/app.gss`.
  O modificador vai **junto** do base no markup (`class = "btn btn--danger"`).
  O `.gss` aceita `.a > .b` (filho direto), `.a .b` (descendente), `row.a`, `.a.b`
  e, desde a 0.169, `:not(…)`, `:is(…)`, `:first-child`/`:last-child`/`:nth-child`
  e aninhamento com `&`; desde a 0.170, `:hover` num ancestral (`.card:hover .card__title`).
  `+`, `~`, `[attr]`, `::x` e os outros `:estado` num ancestral são **erro de parse**,
  com o motivo. Uso real: `.nav-item--active > .nav-item__icon`
  (`nav_item.component.gv`) e `.state-cell--ok > text` (`state_cell.gv`, na `rustploy-ui`); o teste
  `nav_item_aceso_recolore_os_filhos_por_combinador` guarda o efeito.
- **A escrita da 0.170** (migrada por `glacier fmt --migrate`; a gramática em
  `glacier-ui/docs/LINGUAGEM.md`): ação é sempre chamada (`on_click = salvar()`,
  `window.minimize()`, `field("nome")`); `::value = @x` é o vínculo nos dois sentidos
  (no lugar do trio `form_control` + `:value` + `on_change = field:x`, que só fica
  quando o campo tem `rules`); `:attr = expr` é uma via; `class = [a, b]` é a lista de
  classes; `@x ?? "padrão"`. `glacier fmt --check` deve ficar limpo em `views/`.
- **A partir do glacier-ui 0.171 a forma antiga é erro de parse** (a tela não
  carrega): ação sem `()`, `:attr = nome`, `class:x = …`, `{x|padrão}`,
  `template(if/:for_each)`, `equals =` & cia. e a expressão composta sem `:`
  (`disabled = @a && @b` → `:disabled = @a && @b`). `views/` já está na forma nova;
  `GLACIER_FORMAS_ANTIGAS=aviso` só serve para carregar algo que ainda não migrou.
  **Nome × valor:** num atributo que é ligação do widget, `::value = @chave` (ou
  `:value = @k`, com `k` guardando o NOME da chave, como em `:value = @e.bind_key`);
  num atributo que **não** é ligação mas recebe nome de chave, `attr = nome` sem `:`
  e sem `@`. `:attr = @nome` fora da tabela entrega o **valor** — o widget fica vazio.
- **Cor do CSS** (`app(gss_color = css)`, padrão a partir da 0.171): `background` é o
  fundo e `color` é o conteúdo em **todo** widget, inclusive `button`, `select`,
  `comboedit` e `menu`. `text_color` não se escreve mais (zero em `views/`).
- **Vírgula de seletor funciona** (`.a, .b { }`, inclusive dentro de `@media`, e
  misturada com estado ou combinador): cada parte recebe a mesma regra, como no
  CSS. Isso vale desde o glacier-ui 0.38; o aviso antigo de que "falha em
  silêncio" estava errado. Travado por `tests/linguagem_fase0.rs` no glacier-ui.
- **Tag dentro de comentário não quebra mais o parser** (`// <column>`, ou
  `/* <text> */` dentro de `style { … }`), e um erro depois dela aponta a linha
  certa. Também travado por `tests/linguagem_fase0.rs`.
- **Condicional e laço: a condição é uma expressão, e cada conceito tem duas
  formas.** Em bloco: `if @x == "y" && !@z { … } else if … { … } else { … }` e
  `each @lista as v (fallback = Vazio) { … }`, que envolvem vários filhos sem criar
  caixa. Num nó só: `if = expr` condiciona **só aquele nó**, `text("B", else)` é o
  senão **do irmão imediatamente anterior** (fora dessa posição é erro de parse), e
  `each = @lista as v` repete aquele nó. `class:nome = expr` liga uma classe, e
  `on_click = acao(@id, true)` passa argumentos. As formas antigas
  (`equals =`/`not_equals =`/`one_of =`, `template(if)`, `:for_each`, `"acao:{x}"`,
  `"{t('k')}"`) foram migradas pelo `glacier fmt --migrate` e não devem voltar: o
  `glacier check` (na pasta `views/`) acusa as que aparecerem.
- **`match`, `computed` e `key`** (glacier-ui 0.174). Escolha entre vários valores de uma
  mesma chave é `match @x { "a" { … } "b", "c" { … } else { … } }` (padrões são literais; o
  roteador do `explorer.component.gv` é o exemplo). Condição derivada repetida vira
  `computed { is_github = @git_provider_kind == "github" }`: vale no bloco onde foi
  escrita, só a view enxerga (o Luau não) e não se liga com `::value`. Lista cujo item tem
  identificador único leva `each … (key = id)`: é a identidade do item (estado do
  componente, foco). Confira a unicidade no `format/*.luau`; nos deploys a chave é
  `id_full`, porque o `id` exibido é um prefixo que se repete.
- **A verdade vem do tipo** (glacier-ui 0.172; o `app(truthy = …)` deixou de existir):
  falso é `false`, `0`, `null`/ausente, lista ou objeto vazio e o texto `""`.
  **Todo outro texto é verdadeiro, inclusive `"false"` e `"0"`** — flag no Luau vai
  como bool (`Stores.s.set { x = true }`, `tostring(bool)` nunca), no `open_window{ data }` e nas
  linhas de lista também; contador como número (`Stores.s.set { x_count = #rows }`, comparado com
  `== 0`; os que nascem `"…"` não se testam com `!@x_count`, que seria verdadeiro
  durante a carga). O padrão de uma flag vai na declaração do store, nunca
  `x or true` (um `false` gravado voltaria a ligar). No Luau, quem pode receber
  texto de fora usa `Helpers.is_true`/`is_false`. Nos testes, `tela:set("x", false)`
  (o `tela:get` continua devolvendo texto: `"false"`). O `glacier check` acusa o teste
  nu numa chave em que um script grava `"false"`/`"0"`. `is empty` cobre ausente,
  `null`, `""`, lista e objeto vazios. `in` aceita lista literal, array JSON ou texto
  separado por vírgula/espaço. O `value` do handler de `checkbox`/`toggle` chega bool
  e o de `spinbox`/`slider` número.
- **`fill` num container sem `width`** enche desde a 0.169 (antes o bloco sumia
  deixando um buraco do tamanho da altura). Continua valendo para um ancestral com
  `shrink` **declarado** e para `height = fill` dentro de `scrollable`. O
  `glacier test --layout` mede o layout sem janela e acusa nó com área zero.

### Tipografia: sans na interface, mono só no que é código (os dois clientes)

A interface usa a sans do sistema; a mono (JetBrains Mono) fica para URL, token, comando,
chave, versão e hash. Não volte a pôr mono em tudo: na GUI isso mistura fontes em
silêncio, porque no glacier-ui o `bold: true` ignora a fonte padrão do `app` e cai na sans
do sistema, e `font: mono` é a mono **do sistema**, não a JetBrains.

- **GUI:** `class = u-mono` ou `font: JetBrains Mono` (sem aspas) no `.gss`. Mono e
  negrito não combinam (o negrito vence e cai na sans). Explicação completa em
  `rustploy-gui/README.md`, "Tipografia".
- **Webui:** `var(--font-ui)` no corpo, `var(--font-mono)` / `.u-mono` no que é código.
- **Formulário de configuração:** cada campo é um grupo (rótulo + controle + ajuda) num
  `form-panel--grouped`: na GUI, `field(label, description)`; na webui, `<column
  class="field">` com `.field-description`. Valor copiável: `copy-row`. Rótulo → valor:
  `info-list`/`info-row`. As mesmas classes nos dois clientes.

### Dividir um template grande em arquivos (`.gv`)

Um arquivo de view passa de ~300 linhas → divida. Todo `if @view/@tab == …` com
corpo maior que ~40 linhas vira arquivo. O padrão que `explorer_service.component.gv`
segue: o arquivo grande fica só com o cabeçalho e o **roteador**
(os `if`/`else if` que escolhem o corpo), e cada ramo vira
`views/<area>/<nome>.component.gv`, um `component { … }` importado por
`link(rel = import, href = "…", as = Nome)` e instanciado sem argumentos — ele
lê o estado global (`@view`, `@svc_*`…) como o resto. Foi assim que o
`shell.component.gv` foi de 904 para ~200 linhas, o `service.component.gv` de 1860 para ~315 e o
`home.component.gv` de 1900 para ~80, sem mudar o comportamento. Os `component(name = SemX)`
de estado vazio (`fallback`) vão para o arquivo que os usa. O que aprendemos fazendo:

- **A condição vai na CHAMADA** (`ServiceLogsTab(if = @tab == "logs")`): quem lê a
  tela vê de onde cada aba depende. Até o glacier-ui 0.168 isso era obrigatório — um
  `if` na raiz do `component` **não era aplicado** e o painel aparecia em todas as
  abas, sem erro; desde a 0.169 ele vale, mas a convenção fica. Se o ramo original
  era um `if @x == "y" { … }` com vários filhos, extraia o **corpo** do bloco:
  o `component` aceita várias raízes.
- **O `href` do `link(rel = import)` é relativo ao arquivo que importa**, não à
  raiz de `views/`: de `service.component.gv` é `"service/logs.component.gv"`, mas de dentro de
  `service/general.component.gv` é só `"general_git.component.gv"`.
- **Cada arquivo importa o que usa.** Desde a migração para o glacier-ui 0.170, todo
  `.gv` tem no `resources` o `link(rel = import, …)` dos componentes que ele usa
  (`StatCard`, `LoadingRow`, `StateCell`…), e o `glacier check` acusa o que faltar. O
  registro ainda é global em tempo de execução (o `app(imports = local)` não está
  ligado), mas não se usa componente "de carona" no import de outro arquivo.
  O `style` inline também é **global** (só `style(scoped = true)` restringe), então o
  CSS pode ficar no arquivo-mãe. Já os `component(name = SemX)` de estado vazio
  (`fallback`) migram para o arquivo que os usa.
- **O prefixo de dono das ações muda** (`ServiceDetail::open_logs_window` →
  `ServiceLogsTab::open_logs_window`). É inócuo: o dispatch só trata o prefixo
  como dono se ele for um componente registrado com script; senão cai na tela
  atual.
- **String com quebra de linha dentro** (placeholder de textarea com YAML, em
  `service/general_compose.component.gv` e `new_job_window.screen.gv`): use o **`l"""…"""`**
  (glacier-ui 0.119+; `l` de *linhas*, não de raw: mantém as quebras, tira o recuo
  comum e continua interpolando `@nome`). Os outros dois jeitos não servem: `"…"`
  só aceita a quebra **literal** (não interpreta `\n`, e as linhas de continuação
  teriam de ficar coladas na margem), e `"""` dobra as linhas em espaços.
- **Prove que nada mudou.** Confira o conteúdo, não só que a tela sobe
  (`tests/tela/render.test.luau`: `assert_has_text`, `tela:texts()`, `tela:find`) —
  conteúdo que sumiu ou apareceu na aba errada (foi assim que o `if` na raiz passou
  despercebido) só aparece olhando a árvore. Antes de mover markup, despeje a
  árvore avaliada (`tela:render()` em Luau, ou `m.evaluated("app")` com `{:#?}`) de cada view/aba — um fator por vez: lista
  vazia/cheia, flags, `provider_tab`… — a partir do HEAD, repita depois e compare
  normalizando `node_id` (contador global) e o prefixo `Dono::`. O ideal é
  que seja **idêntico**. Cubra os estados vazios (`fallback`): os dados "de
  exemplo" não os exercitam.

### Descartar ≠ apagar

Código reutilizável que sai de uso vira comentário com `TODO` no lugar, não
deleção — o histórico do git existe, mas o contexto de "por que isso estava
aqui" se perde.

## Documentação pública (`rustploy-docs/`) e deploy

Quarto submódulo: o site (Astro 7 + Starlight, pt-BR, SSG), publicado na
Cloudflare Workers em `https://rustploy-docs.antoniofernandodj.workers.dev`.
O conteúdo escrito à mão fica em `src/content/docs/**.mdx`; `sync-manual`,
`gen-templates` e `gen-protocol` (rodados por `npm run build`) geram o resto —
páginas geradas não se editam à mão.

**Publicar** (de `rustploy-docs/`):

```bash
export PATH=$HOME/.nvm/versions/node/v24.3.0/bin:$PATH   # Astro 7 exige Node >= 22.12; o padrão da máquina é 20
npm run build          # gera dist/ (~25 s, ~446 páginas)
npx wrangler deploy    # sobe dist/ conforme wrangler.jsonc
```

- Sem o `wrangler.jsonc` o wrangler tenta `astro add cloudflare` e quebra o build.
- Depois: commit + push **no submódulo** e, no agregador, commite o novo
  ponteiro (`git add rustploy-docs`), como nos outros repos.
- Instalação documentada em `src/content/docs/instalacao/`: o caminho principal
  são os instaladores de uma linha (`install.sh` e `install.ps1`, na raiz do
  agregador, que baixam da última release do GitHub); `cargo install rustploy`
  (daemon, binário `rustployd`) e `cargo install rustploy-gui` ficam como
  alternativa. Como publicar uma release: `docs/release.md`.

## "Publish": o que fazer quando o pedido for publicar

Quando o usuário pedir **publish** (ou "publica", "lança", "sobe tudo"), isso significa **o conjunto
abaixo, na ordem, sem pedir confirmação de cada passo** (o pedido autoriza todos). Não pare no commit.
No fim, **relate** o que foi feito, o que foi verificado de verdade e o que **não** deu para testar
(falta de máquina real, credencial…). Se descobrir que falta algo que não está na lista (um teste, uma
página, um bump esquecido), **faça também**: "e tudo mais que faltar" faz parte do pedido.

1. **Estado limpo e atualizado.** `git status` nos cinco repos (agregador e os quatro submódulos) e
   `git fetch` comparando **nos dois sentidos** com o `origin` (já houve divergência entre máquinas).
2. **Checagens.** `make lint` e `make test`; no site, `npm run build` e `node scripts/check-links.mjs`
   (0 links quebrados). Se algo falhar, corrija e repita; não publique em cima de falha.
3. **Indexação.** `make index` e commite `docs/indice/` junto dos ponteiros.
4. **Documentação em dia.** Mudou comportamento, tela, comando ou instalador? Atualize as páginas **em pt e
   em en**, as capturas (**borre** host, nomes, ids e segredos; veja a nota do site), o FAQ e, se couber,
   `TODO.md` e o cabeçalho de `docs/plano-*.md`. Páginas geradas não se editam à mão.
5. **Bump de versão** de tudo que mudou, e só do que mudou: `rustploy-shared/update-core/Cargo.toml`,
   `rustploy-daemon/crates/daemon/Cargo.toml` (pacote `rustploy`) e `rustploy-gui/Cargo.toml`.
   Os `.deb` e a release herdam essas versões. Mudou o **update-core**: bump → commit → push →
   `cargo publish` (`--dry-run` antes) → subir a versão no `Cargo.toml` do daemon e da gui → `cargo update
   -p rustploy-update-core`. O `glacier-ui` segue a regra de nunca `path`: publicado e subido por versão.
6. **Commit e push**, **completos e antes de qualquer `cargo publish`** (o crate publicado tem que bater com
   a `main`). Ordem: `rustploy-shared` (update-core) → `rustploy-daemon` e `rustploy-gui` → `rustploy-docs` → **agregador**
   (com os ponteiros novos, `docs/indice/` e `TODO.md`). Mensagens no padrão do repo, com a linha
   `Co-Authored-By` do ambiente.
7. **crates.io.** `cargo publish` (com `--dry-run` antes) do que mudou: `rustploy-update-core`, depois `rustploy`
   (daemon) e `rustploy-gui`. A documentação oferece `cargo install` como alternativa, então ele tem que
   refletir a `main`.
8. **CI & CD completos (o deploy dos apps).** O deploy do daemon e do app desktop é a **release no GitHub**,
   feita por `.github/workflows/release.yml`. Siga `docs/release.md`: primeiro
   `gh workflow run release.yml --ref main` (compila tudo e **não publica**), confira os artefatos
   (`gh run download`, `dpkg-deb -I`) e só com tudo verde crie a tag `vX.Y.Z` no agregador. Falhou? Corrija,
   dispare de novo e **não** crie a tag. Uma tag cuja release não saiu pode ser movida; depois de
   publicada, não: crie outra.
9. **Conferir a release de verdade.** `gh release view vX.Y.Z` (os cinco arquivos: `.deb` do daemon
   amd64 e arm64, `.deb` do app, zip do Windows, `checksums.sha256`). Rode **o comando de uma linha exatamente
   como está na documentação**, pela URL pública do GitHub, num Debian limpo (`docker run debian:12`): daemon e
   `gui`; o `install.ps1` num PowerShell (`mcr.microsoft.com/powershell`). Testes só com JSON ou arquivos
   falsos já enganaram uma vez.
10. **Deploy das docs**, depois da release (as páginas citam a versão): em `rustploy-docs/`, com o Node 24 no
    `PATH`, `rm -rf dist .astro && npm run build && npx wrangler deploy`. Confira com `curl` que as páginas
    novas respondem 200 e têm o conteúdo novo.
11. **Fechamento.** Todos os repos limpos e em dia com o `origin`; avisos de "ainda não há release" ou de
    versão antiga removidos das páginas; `docs/release.md` com o que aprendeu; relatório final ao usuário.

O que **não** entra no "publish": instalar no servidor do usuário (ele mesmo roda o `git pull` e o
`make install-rustploy` lá) e rotacionar credenciais.

## Build & Run

Cada repo compila **sozinho** (o `rustploy-update-core` vem do crates.io). Da raiz do
agregador, o `Makefile` roda nos três: `make build`, `make check`, `make test`,
`make fmt`, `make clippy` (`make help` lista o resto).

```bash
# Daemon (precisa do socket do Docker). `default-run = "rustployd"`, então o
# `--bin` só é necessário para o outro binário (`rustployd-fw`).
make dev-rustploy            # = cd rustploy-daemon && cargo run -p rustploy

# GUI (o debug lê views/ e assets/ do disco, relativos ao CWD)
cd rustploy-gui && cargo run
glacier serve desktop        # o mesmo, de QUALQUER subpasta do rustploy-gui: a CLI
                             # roda o cargo na raiz (glacier-cli >= 0.8.0)
```

`rustploy-gui/glacier.jsonc` guarda os padrões da CLI `glacier` para a GUI
(`serve desktop`, `test`; `-c release` = `cargo run --release`). Hoje está quase
todo no padrão — a GUI não tem feature própria nem argumento de app —, então ele
serve de lugar para o próximo ajuste, não de fonte de comportamento. Campo
desconhecido nele é erro. **Não** cabem ali variáveis de ambiente (o Xvfb abaixo) nem
a feature `tray`, que é do `glacier-ui` e fica no `Cargo.toml`.

**Testes.** No `rustploy-daemon` os diretórios são `crates/daemon` e `crates/importer`, mas
os **pacotes** se chamam `rustploy` e `rustploy-import` — `-p daemon` não
resolve. O daemon não tem lib target, então seus testes ficam sob `--bins`.

```bash
# em rustploy-daemon/: cargo test -p rustploy --bins <nome_do_teste>
#                       cargo check --workspace
# em rustploy-shared/:  cargo test -p rustploy-update-core
# em rustploy-gui/:     cargo test --bins
#                       cargo test --test app_manifest       # manifesto, estrutura dos .gv, widgets do iced
#                       glacier test                         # testes Luau (tests/**/*.test.luau)
#                       glacier preview views/….gv -o x.png  # PNG de uma tela ou componente, sem janela (--prop, --state, --size)
```

`glacier test` (CLI `glacier-cli` ≥ 0.7.1: `cargo install glacier-cli --locked`; o
`glacier.jsonc` só vale a partir da 0.8.0 — numa CLI mais velha ele é ignorado) roda os
`*.test.luau`/`*_test.luau` de `views/` e `tests/` com o app em modo de teste, sem janela;
`glacier test <arquivo>` roda um só e `-t trecho` filtra pelo nome. Rode dentro de
`rustploy-gui/`; `glacier test tests/format` roda uma pasta. Prefira testar módulos de `views/scripts` (lógica pura, como
`manifest_zip.luau`); chamadas que suspendem (`fetch`, `confirm`) não são resolvidas, então
handlers que falam HTTP não dão para exercitar. A referência completa (asserções,
`component()`) está na seção "Testes" do `AGENTS.md` que o `glacier new` gera.

**Mapa de `rustploy-gui/tests/`** (o `*.test.luau` novo entra na pasta do assunto; o runner
desce em subpastas): `format/` (um arquivo por módulo de `views/scripts/presentation/`) e `lib/`
(`helpers`, `access_key`, `manifest_zip`) são lógica pura;
`handlers/` e `windows/` chamam handlers por `component("views/app.gv")` (ou pelo `.gv` da
janela) sem conexão; `tela/running` idem para a visão de rodando, e `tela/missing` usa
`tela:missing()` (glacier-ui ≥ 0.127) para cruzar as chaves que cada visão do shell e cada
janela **lê** com as que alguém publica (store, `state`, `props`). Nele, as chaves "do snapshot" estão **congeladas** por
visão (o snapshot chega por SSE e `apply_snapshot` é local ao `stream.luau`): o teste falha
se uma chave nova aparecer — leu-se algo que ninguém publica — ou se uma esperada sumir
(atualize a lista, com o motivo). Um `.gv` que leia `{totall}` enquanto o handler escreve
`total` passa em todo teste de handler e só o `missing()` o pega.

O que esses testes **não** provam (snapshot do daemon, `storage` real, o `erro_<campo>` do
`missing()`, tipos, layout): [`docs/limites-dos-testes-luau.md`](docs/limites-dos-testes-luau.md).
A sintaxe dos testes (`test_*`, `assert_*`, `---` como documentação; glacier-ui ≥ 0.128)
é a do motor, descrita em `glacier-ui/docs/PLANO_TESTES.md`. `glacier test -vv` mostra a
documentação de cada teste e `-s` esconde os logs. Desde o glacier-ui 0.130 o relatório sai
teste a teste, colorido, e o nome é um caminho Rust (`format::dashboard::test_cards_de_servico`:
pasta, arquivo e função): **não repita o módulo no nome da função** (`test_cards_de_servico`, não
`test_format_dashboard_cards_de_servico`), e `glacier test -t format::dashboard` filtra por arquivo.

Regras para escrever teste aqui: **não teste `forget_server` nem o sucesso do `connect`** —
gravam `storage.set("saved_servers", …)`, ou seja, a lista de servidores salvos da *máquina*
de quem roda; o `init` lê esse `storage`, então semeie o `access_key` no `component(...)`
para o pré-preenchimento não depender de quem executa; o `init` das janelas **zera** os campos
do formulário (semeie com `tela:set` depois dele); e comece o arquivo com `--!nonstrict`
(o `.luaurc` é `strict` e o `luau-lsp` reclama dos auxiliares de teste com parâmetro opcional).

Três testes de `web_ui::headless_tests` exigem `google-chrome` instalado e
falham por ambiente onde ele não sobe — não são regressão.

**Rodar a GUI sem monitor** (para screenshot): ver
`docs/plano-convergencia-templates-gui-webui.md` e a receita de Xvfb. Dois
detalhes que custam tempo: a tela do Xvfb precisa ser **maior** que a janela
(1400x900; o default do glacier é 1024x768, e menor que isso a janela nunca
mapeia, em silêncio), e `WAYLAND_DISPLAY` precisa ser removido do ambiente
(`env -u WAYLAND_DISPLAY DISPLAY=:99 …`) ou o winit tenta Wayland e trava sem
logar nada. A trava de instância única (`single_instance`) ocupa uma porta fixa
derivada do app id — com o app instalado rodando, o build de dev **sai em
silêncio**. Para conferir *comportamento* do daemon, use o MCP/`/api/rpc` da
Parte 1; Xvfb só para conferir a tela.

## Configuração

Carregada de `$RUSTPLOY_CONFIG`, depois `/etc/rustploy/config.toml`, depois
`~/.config/rustploy/config.toml`. Sem nenhum deles, valem os defaults.

O parse é **tudo ou nada**: um `RUSTPLOY_CONFIG` só é aceito se der parse
completo, sem merge parcial com os defaults. Um arquivo de teste precisa
declarar **todas** as seções (`[daemon]`, `[ingress]` + `[ingress.acme]`,
`[docker]`, `[deploy]`, `[metrics]`, `[secrets]`, `[api]`, `[env_backup]`,
`[external_ports]`, `[registry]`).

Overrides por env (só estes; `platform/config.rs`): `RUSTPLOY_DB_PATH`,
`RUSTPLOY_LOG_LEVEL`, `RUSTPLOY_HTTP_PORT`, `RUSTPLOY_API_{ENABLED,BIND,PORT,TOKEN,DOMAIN}`
e `RUSTPLOY_REGISTRY_{ENABLED,PORT,DOMAIN,STORAGE_DIR}`. O daemon loga texto compacto, sem
horário (o journal o põe), em `stdout`; a verbosidade sai de `RUST_LOG=<nível>` ou
`RUSTPLOY_LOG_LEVEL`.

Defaults que importam: banco em `/var/lib/rustploy/db`, identidade `age` dos
secrets em `/etc/rustploy/age.key`, API em `127.0.0.1:9797`, ingress em `0.0.0.0:8080`
e `:443`, registry desligado na porta `5100`, portas externas na faixa
`20000–20999`.

**Guarda de segurança**: a API se recusa a subir com bind não-loopback e sem
`api.token` configurado. Com `api.domain` definido, a própria porta da API
termina TLS com certificado ACME.

**`[honeypot]`** (sem a seção, desligada; o `install.sh` a liga nas instalações novas): armadilha no ingress para robôs e agentes de IA que varrem os sites. Ver
`docs/plano-honeypot.md`.


# Parte 3 — Arquitetura

## Visão geral

```
┌──────────────────────────────────────────────────────────────┐
│ Host Linux                                                   │
│                                                              │
│  rustployd (binário único)                                   │
│   ├── ingress hyper  :80/:443   proxy reverso + ACME         │
│   ├── API HTTP/JSON + SSE  :9797                             │
│   ├── deploy executor          máquina de estados            │
│   ├── SQLite (sqlx)            projetos/serviços/deployments │
│   ├── registry OCI embutido    :5100 (opcional)              │
│   └── webui estática           servida na mesma porta da API │
│                                                              │
│  rustployd-fw  (root, socket activation)  allow/deny no ufw  │
│  dockerd       /var/run/docker.sock                          │
└──────────────────────────────────────────────────────────────┘
             ▲                                ▲
             │ HTTP/JSON + SSE                │ HTTP/JSON + SSE
      rustploy-gui (desktop)            navegador (webui)
                  agentes de IA: POST /api/login + POST /mcp (Parte 1)
```

## Crates

| Crate | Binário | Papel |
|---|---|---|
| `rustploy-update-core` | — | Atualização comum ao daemon e ao app: comparação de versões, assinatura minisign, instalador do `.deb` |
| `daemon` | `rustployd` | Servidor: API, banco, Docker, ingress, motor de deploy, registry |
| `rustploy-gui` | `rustploy-gui` | Cliente desktop glacier-ui (XML→iced). Toda a rede e lógica de negócio vive em **Luau** (`views/scripts/`), falando com o daemon pela API HTTP/JSON + SSE |
| `fw-helper` | `rustployd-fw` | Helper privilegiado de firewall (root, socket activation em `/run/rustploy/fw.sock`). O daemon pede allow/deny de portas externas e, no Podman, as regras de DNS e saída dos containers (`sync_containers`: no boot, antes do deploy e a cada 5 min) (`features/ingress/firewall.rs`); o helper só aceita portas dentro da faixa `[external_ports]` e só fala com o ufw. **Sem dependência de `domain`/`protocol`, de propósito.** Ver `docs/arquivo/relatorio-porta-externa-automatica.md` |
| `tools/indexer` | `indexer` | Gera `docs/indice/` (`make index`): o mapa de arquivos e símbolos da seção "Achar código" da Parte 2. Não é publicado nem empacotado |

Repos: `rustploy-update-core` é do repo `rustploy-shared`, `rustploy-gui` é o repo `rustploy-gui`;
`daemon`, `fw-helper` (bin `rustployd-fw`, dentro de `crates/daemon`) e o importer são
do repo `rustploy-daemon`; `tools/indexer` é do agregador.

Os identificadores são ULIDs, com prefixo por tipo (`prj_`, `svc_`, `dep_`,
`arc_`).

## Protocolo da API

O daemon tem **um** protocolo voltado a cliente: HTTP/JSON + SSE
(`crates/daemon/src/api/http/mod.rs`).

| Rota | O que faz |
|---|---|
| `POST /api/rpc` | um `Command` por requisição — a superfície inteira do protocolo |
| `GET /api/events` | SSE: snapshot completo a cada 2s + eventos do bus |
| `GET /api/health` | liveness |
| `GET /api/services/<id>/logs` | SSE dedicado do log de runtime |
| `POST /api/services/<id>/archive` | upload de zip (corpo binário — **não** é um `Command`) |
| `/webhook/…`, `/oauth/…` | rotas públicas, autenticação própria, fora do gate de bearer |

`Command`, `Response` e `Event` vivem em `crates/daemon/src/protocol/` e são
despachados por `dispatch()` (`api/dispatch.rs`: um `match` curto por assunto, e o
`dispatch` de cada pasta de `api/handlers/<assunto>/` escolhe o handler).

**Codificação serde externally-tagged**: variante com campos é objeto de uma
chave (`{"ProjectCreate":{…}}`); variante sem campos é a string nua
(`"ProjectList"`). Vale para `Command` **e** para `Response` — esquecer o
segundo caso é o erro clássico de quem escreve cliente. JSON é
auto-descritivo, então um campo renomeado vira `nil` do lado Luau em vez de
decodificar como lixo silenciosamente.

As respostas do `POST /api/rpc` são **comprimidas com gzip** quando o cliente
manda `Accept-Encoding: gzip` (o `fetch` do glacier-ui 0.51+ manda por padrão e
descomprime transparente) e o corpo passa de 1 KB — ganho em conexão remota,
no-op prático em localhost. O SSE **não** é comprimido, de propósito: stream de
vida longa. Ver `docs/compressao-gzip-api.md`.

Cada registro do SSE é **auto-descritivo**: o `data` JSON carrega um campo
`kind` (`"snapshot"` / `"bus"`), porque o cliente SSE do glacier-ui descarta a
linha `event:` e só enxerga o `data:`.

## Daemon (`crates/daemon/src/`)

Organizado em camadas; **a dependência só desce** (`docs/arquivo/plano-reorganizacao-daemon-e-shared.md`):

```
api  →  features  →  engine · store · platform  →  domain · protocol
        (bootstrap monta tudo e entrega o AppState)
```

`engine/`, `store/`, `platform/` e `features/` não importam `api` nem `bootstrap`
(o compilador reclama se alguém voltar a fazer isso; a única exceção são dois testes de
`features/iac/`, que montam um `AppState` de verdade). Cada feature recebe só o que usa:
`DeployContext`, `JobsContext`, `MaintenanceContext`, `WatchdogContext`, `ServicesContext`,
`MigrationContext` e `IacContext` (um `context.rs` em cada pasta). O `AppState`
(`bootstrap/state.rs`) guarda tudo e entrega o contexto pedido com `state.deploy_ctx()`,
`state.jobs_ctx()`… — o handler da `api` faz essa conversão na chamada. Feature nova que
precise de algo do `AppState`: acrescente o campo ao contexto dela, não importe o `AppState`.
A raiz tem só `main.rs` e as pastas.

- **`main.rs`** — entrada de ~20 linhas; chama `bootstrap::run()`.
- **`bootstrap/`** — monta o sistema: `mod.rs` (a sequência de boot), `config.rs`
  (diretórios e log), `state.rs` (**`AppState`** e os caches do inventário Docker),
  `workers.rs` (laços de fundo) e `listeners.rs` (ingress, API e registry).
- **`api/`** — só adaptadores. `dispatch.rs` (primeiro nível do `match`),
  `handlers/<assunto>/` (projects, services, deploys, jobs, docker, git, databases,
  iac, registry, secrets, observability, settings — cada pasta com o seu
  `dispatch`; um arquivo por comando, finos), `http/` (axum/hyper, SSE, auth e
  `public_routes.rs` com webhook e OAuth), `web_ui/` (a webui embutida; `headless_tests.rs` tem os testes com Chrome) e `agent/`
  (MCP e API de agente).
- **`store/`** — SQLite (via `sqlx`): projetos, serviços, deployments, jobs,
  secrets, certificados. Tabelas de log persistidas: `build_log` e `job_log`
  (`log_sink.rs` as expõe ao motor como `LogSink`). **Não existe tabela de log de
  runtime de container** — `LogsGet` e o SSE de logs leem do Docker ao vivo, então
  o swap de deploy leva o log do container antigo junto.
- **`engine/`** — o motor de containers, **Docker ou Podman** (bollard + CLI):
  `images` (pull/build), `containers/` (naming · query · lifecycle · inspect),
  `compose/` (up · down · jobs · logs), `networks` (rede bridge por projeto, nome
  gravado em `project.network_name`). Não há `volumes.rs`: o rustploy nunca cria
  volume nomeado, só bind mount (`ServiceSpec.volumes`). Não conhece o banco: grava
  log por um `LogSink`.
- **`platform/`** — infraestrutura sem regra de negócio: `config.rs` (o
  `config.toml`), `event_bus.rs`, `secrets.rs` (`age`), `health.rs`,
  `connection.rs` (connection string de banco/broker), `log_sink.rs`, `errors.rs`.
  - **Event bus**: canal de broadcast em processo. Os módulos publicam `Event`; o
    handler do SSE cria um subscriber por conexão. Se o canal encher, o evento é
    descartado em silêncio — **jamais bloqueia o produtor**.
  - **Secrets**: criptografia `age`, por nome, referenciados em
    `ServiceSpec.env_vars` como `EnvVarValue::Secret(nome)`, decifrados em memória
    só na hora de criar o container.
- **`features/`** — um diretório por assunto de produto:
  - `deploy/` — fila, recuperação no boot, clone git, `start`/`stop` e o
    **`executor/`** (`DeployExecutor`, a máquina de estados num `tokio::spawn`: um
    arquivo por estágio). Ver a seção abaixo.
  - `services/` — criar, atualizar e remover serviço (com a sincronização do firewall).
  - `jobs/`, `maintenance/` (limpeza do Docker: `prune.rs` tem o miolo que o botão
    manual e a limpeza automática compartilham), `observability/` (watchdog,
    métricas, logs de container), `backup/` (env), `databases/` (migração, banco
    compartilhado, troca de variável de conexão), `iac/` (manifesto e pacote de
    serviço), `templates/` e `wizard.rs` (o catálogo de apps e o assistente
    "Novo serviço"), `git_providers/`, `registry/` (registry OCI embutido: auth Basic
    por token, ingress, GC) e `ingress/` (proxy, tabela de rotas, TLS, portas
    externas e o cliente do `rustployd-fw`).
  - `notifications/` — lembretes, e-mail e avisos de certificado. O que a pessoa configura mora em
    `notifications.yml` (só existe depois do primeiro cadastro); o que acontece (notificações, leitura, fila de
    e-mail) mora no SQLite. Dois laços de 30 s: `scheduler.rs` (o que venceu, sem repetir, por `dedupe_key`) e
    `delivery.rs` (a fila do SMTP, com novas tentativas). As datas são funções puras em `domain/notification.rs`.
  - `ingress/proxy.rs` — proxy reverso hyper, HTTP/1.1. A tabela de rotas é um
    `HashMap<domínio, upstream>` protegido por `arc-swap`: leitura lock-free no hot
    path de cada requisição, escrita por swap atômico do ponteiro quando o executor
    promove um deploy. `ingress/tls.rs` — ACME via `instant-acme` + `rustls`, com
    renovação automática em background.
- **`api/handlers/runtime/runtime_inventory.rs`** — listagem do host inteiro para a aba
  Runtime (`RuntimeImages`/`Volumes`/`Networks`/`Containers`; `protocol/legacy.rs` mantém os nomes `Docker*` para clientes antigos), não só o que é do
  rustploy. Imagens e volumes vêm de **uma** chamada `docker system df` — o
  único endpoint do Docker Engine que já calcula contagem de uso de graça;
  networks são cruzadas à mão com `list_containers(all: true)`, porque o
  endpoint de listagem de networks nunca preenche o próprio campo `Containers`.
  Atribuição de projeto/serviço é melhor esforço: imagens por tag
  (`rp_<safe_name>:…` para builds Git, string exata para imagens de registry),
  networks pelo nome gravado em `project.network_name`; volumes não têm atribuição
  nenhuma (não há label para correlacionar). Também tem o `stop_all_managed`
  (`Command::StopAllManaged`), que para todo serviço do rustploy replicando o
  `features::deploy::stop::handle`, **independente do que a coluna de status diz** —
  assim drift de estado não deixa container rodando.

## Máquina de estados do deploy

```
Pending → PreDeployCheck → ResolvingDeps
                              ├─ PullingImage ──┐   (fonte Registry)
                              ├─ CloningRepo → BuildingImage ─┤ (Git / Archive)
                              └─ ComposingUp ───┤   (fonte Compose)
                                                ▼
                    Staging → HealthcheckPolling → SwappingIn
                                    │ falha              ▼
                                    ▼                 Draining
                              RollingBack               ▼
                                    ▼                Promoting
                                 Failed                  ▼
                                                       Live → (Pruning)
```

Terminais: `Live`, `Stopped`, `Failed`, `Pruning`. Qualquer erro em qualquer
step dispara `RollingBack`. Cada transição é persistida no `states_log` do
deployment (`{from, to, at, message}`) e publicada como
`Event::DeployStateChanged`.

Onde mora cada estado (`features/deploy/executor/`): `state_machine.rs` tem o laço
(`execute`) e o despacho (`step`), e cada estágio é um método `step_<estado>` do
`DeployExecutor` no seu arquivo — `resolve.rs` (Pending, PreDeployCheck,
ResolvingDeps), `source.rs` (PullingImage, CloningRepo, BuildingImage),
`staging.rs`, `healthcheck.rs` (HealthcheckPolling e a espera do Compose),
`promote.rs` (SwappingIn, Promoting), `drain.rs`, `rollback.rs` e
`compose_flow.rs` (ComposingUp). O `mod.rs` guarda a struct e os auxiliares
(`log_step`, `transition`, `resolve_env`…).

**`PreDeployCheck`** roda a fila `ServiceSpec.pre_deploy_checks()` em ordem e só
avança se todos passarem (exit code 0) — a primeira falha interrompe a fila e o
deploy. Fila vazia passa direto. A fila inteira roda dentro deste **único**
step, sem sub-estado por índice: o laço de `execute()` não impõe timeout por
step, e manter tudo num `PreDeployCheck` evita ter de persistir o índice. Ver
`docs/arquivo/plano-pre-deploy-gate.md`.

**Recovery ao reiniciar**: o daemon busca todo deployment em estado não-terminal
e decide pelo estado — pré-swap (o container antigo ainda vive) é rollback
seguro; swap em curso exige inspecionar o que existe no Docker; `Promoting`
conclui; `RollingBack` conclui e marca `Failed`. A pausa da fila e as dependências de um lote
voltam do banco (`features/deploy/queue_state.rs`).

**Encerramento** (`platform/shutdown.rs`): no SIGTERM/SIGINT o daemon interrompe o deploy em
andamento, para de aceitar conexões, espera os pedidos HTTP em curso (até 10 s) e sai. Listener
novo precisa parar em `shutdown::global().requested()` e servir a conexão por `.drive(…)`;
resposta que não termina sozinha (SSE) também precisa escutar o pedido. O unit usa
`KillMode=mixed` para o SIGTERM não matar o `docker build` antes do daemon.

### Falha de deploy: onde a causa aparece

Ponto que já foi um bug e vale conhecer. Quando um step falha, a causa vai para
**quatro** canais:

1. o `build_log` (`==> Erro em [<Estado>]: …`, multi-linha quebrada em
   registros), **antes** da transição para `RollingBack` — é o único canal que a
   tela de log lê;
2. o `states_log` do deployment, na transição que entra em `RollingBack`;
3. o `Event::DeployStateChanged`, com `message` — consumido pela GUI e pela
   webui no toast e na notificação do SO;
4. o `ServiceStatus::Error(<causa>)` do serviço (primeira linha, truncada em 160
   caracteres).

Até 2026-08-27 só existiam (2), (3) e o log de tracing — nenhum deles chega ao
painel de log, e o usuário via o deploy morrer num `==> Deploy falhou` mudo. Ver
`docs/arquivo/plano-erro-de-deploy-invisivel.md`.

## Pipeline de deploy, em detalhe

Deploy com fonte **Git**: clona o repo (`git2` dentro de `spawn_blocking`,
porque é `!Send`) → constrói a imagem Docker (contexto em tar, saída em
streaming como eventos `BuildLog`) → cria o container de staging → poll de
healthcheck (TCP/HTTP/DockerNative) → troca a rota no ingress → drena o
container antigo → renomeia o staging → `Live`.

Fonte **Registry** pula clone e build, indo direto ao pull. **Archive** (zip
enviado pelo cliente) entra no mesmo caminho do build. **Compose** sobe uma
stack inteira via `docker compose`.

O `Dockerfile` é conferido em `context.join(dockerfile_path)` — relativo ao
**contexto**, que é o nome dentro do tar mandado ao Docker, e não à raiz do
clone/zip — para as duas fontes que constroem imagem, antes de chamar o Docker.

Containers: `rp_<nome_do_serviço>_live` em produção,
`rp_<nome>_<deploy_id[:8]>_staging` em voo. Artefatos de build ficam em
`<db_path>/builds/<deployment_id>/` e somem na promoção ou no rollback.

**Healthcheck próprio, não o do Docker**: o do Docker tem resolução de intervalo
grosseira demais para minimizar a janela de swap. O poll inspeciona o container
(se parou, aborta na hora) e então faz HTTP (resolvendo o IP do container **na
rede do projeto**, não na default — container em várias redes tem vários IPs),
TCP, ou lê `health.status` no modo DockerNative.

## Ingress proxy: a tabela de rotas

Containers rustploy **não publicam porta no host** — quem fica na porta é o
proxy interno (`crates/daemon/src/features/ingress/`), e ele repassa para o IP do
container na rede do projeto. É o que torna o swap zero-downtime possível: a
troca é uma escrita atômica na tabela, não um rebind de porta. O desenho longo
está em `docs/ingress-proxy.md`; o TLS automático, em `docs/tls-acme.md`.

A tabela vive **em memória** (`ArcSwap`, lida sem lock pelo proxy), não no
banco. Consequências que valem lembrar:

- ela é escrita em três momentos: no fim de um deploy (`features/deploy/executor/`), no boot
  (`recovery::restore_routes`) e no reconcile de 30 em 30 segundos
  (`recovery::reconcile`);
- reiniciar o daemon a reconstrói a partir do Docker — não do banco;
- a ferramenta MCP `ingress_routes` mostra o que ela contém agora, e
  `ingress_reconcile` (`Command::IngressReconcile`) a recalcula sob
  demanda. Antes disso um 502 não tinha diagnóstico nem conserto sem redeploy.

### Armadilha: qual container de uma stack Compose recebe o domínio

Fonte **Git**/**Registry** tem um container por réplica, e a escolha é óbvia.
Uma stack **Compose** tem N containers e só **um** atende o domínio — num
Supabase self-hosted são nove, e quem serve a porta 8000 é o `kong`.

Até 2026-08-28 essa escolha era `find_by_prefix`, que literalmente "pega o
primeiro que encontrar" na ordem que o Docker devolveu. A rota do domínio caía
num container arbitrário da stack e o domínio respondia **502** — com TLS
válido, DNS certo e todos os containers no ar, que é o que tornava o sintoma
difícil de ler. Pior: a ordem não é estável, então o alvo podia mudar sozinho
entre dois boots.

Hoje a escolha é `containers::find_compose_ingress_container`, nesta ordem:

1. **`ingress_service` do `ComposeSource`** — o nome do serviço *dentro do
   arquivo compose* (`kong`). No manifesto é `source.compose_ingress`;
2. **quem expõe a porta que o domínio pede** (`spec.ingress_container_ports()`:
   a porta de cada domínio, mais a `port` do serviço quando há `host_port`).
   Resolve o caso comum sem configuração alguma;
3. **o primeiro por nome**, ordenado — determinístico, com `warn` no log.

Os três pontos que registram rota usam essa mesma função. Se o deploy e o
reconcile escolhessem alvos diferentes, o domínio mudaria de destino sozinho 30
segundos depois de subir.

## `rustploy-gui` (repo `rustploy-gui`, `src/`)

UI declarada em templates **`.gv`** (markup de blocos: `tag(atributo = valor) { filhos }`,
ligação com `:`, glacier-ui 0.117+), renderizados pela crate publicada
`glacier-ui`. Toda
responsabilidade de rede e de negócio (login, consumidor SSE, navegação, cada
mutação) vive em **Luau** (`views/scripts/`), **não** neste Rust — o `src/` daqui
é o runtime `iced::daemon`, a moldura da janela e a persistência local. (A API
de agente que morava em `src/agent/` saiu em 2026-10-13 — ver Parte 1.)

Rode da raiz do repo `rustploy-gui` (`cargo run`) ou de um layout
empacotado: caminhos de template/script são relativos ao CWD que o glacier
resolve, não necessariamente ao diretório de lançamento.

- **`main.rs`** — entrada fina: `assets::locate_and_chdir()`, depois
  `app::run()`. Desde o glacier 0.36 o app roda sobre **`iced::daemon`**
  (multi-janela), não `iced::application`.
- **`assets.rs`** — localiza a base dos assets no boot e faz `chdir` para lá,
  para toda referência relativa resolver igual independente de como o app foi
  lançado. Ordem: `$RUSTPLOY_UI_ASSETS` → diretório do próprio executável
  (layout portátil/Windows) → `/usr/share/rustploy` (pacote Debian) → diretório
  atual (dev). Confirma a base sondando `views/app.gv`. Só
  existe em debug: em release os assets são embutidos no binário
  (`embedded.rs`, `include_dir`) e o executável é standalone.
- **`app/mod.rs`** — desde o glacier **0.38**, apenas **configuração do
  `GlacierDaemon`**. O runner da lib cuida do loop `iced::daemon`, do
  motor-por-janela, das janelas-filhas, dos broadcasts entre elas, dos listeners
  globais e das ações `window:*` da titlebar borderless (tratadas contra o `Id`
  da janela em roteamento, **não** via `window::latest()` — no Wayland o
  round-trip perde o serial do pointer-grab e `window:drag` vira no-op
  silencioso). O que é específico do rustploy entra por ganchos:
  `.font()`/`.default_font()` (JetBrains Mono embutida), `.main_template()`
  (carrega o manifesto `app.gv`), `.main_window()`/
  `.child_window()` (só o `application_id` do Linux), `.lua_extension()`, `.toast_period()` e `.antialiasing(false)`. O
  resto mora no **markup** do `views/app.gv`: `app(id = rustploy,
  single_instance, remember_geometry, size, min_size, decorations, icon)`, a
  `tray` e as `screen`s. Um `.main(|motor| …)` só serve para registrar um
  `impl Component` em Rust (este app não tem); ele roda **depois** do manifesto.
- **Bandeja e ciclo de vida** (glacier **0.47+**, feature `tray`): fechar a
  última janela **recolhe para a bandeja** em vez de encerrar. Desde a **0.48**
  o motor da principal é **recolhido headless**, não descartado — SSE e login
  ficam vivos, então as notificações de deploy chegam com a janela fechada, e
  "Open Rustploy" religa a mesma sessão. Linux via libappindicator+GTK, Windows
  via message-loop Win32, macOS não suportado. Ver
  `docs/arquivo/plano-tray-bandeja-e-ciclo-de-vida.md`.
- **Geometria da janela** (glacier **0.49+**, nativa): gravada **consultando o
  tamanho na hora** de fechar, não rastreada de eventos `Resized`/`Moved` — no
  handshake do xdg-shell no Wayland chega um `Resized` espúrio com o `min_size`,
  e um valor rastreado nasce envenenado com o mínimo. `window::position` é
  sempre `None` no Wayland (o protocolo não a expõe ao cliente; não é
  contornável), então só o tamanho volta lá. Ver
  `docs/arquivo/plano-file-io-luau-e-geometria.md`.
- **`views/`** (todos `.gv`) — `app.gv` (o manifesto: `app(...)` e a lista de
  telas) e `main_window.screen.gv`, que mostra o login ou a **área de trabalho**
  (`views/home/desktop/`: ícones, widgets, menu Iniciar, barra de tarefas). Cada
  **mini-app** é uma janela de `views/mini_app_window/`, com o corpo em
  `views/home/` ou `views/shell/`. O **Explorador de projetos**
  (`views/shell/explorer/`) mostra pastas, serviços e jobs em abas; as abas de um
  serviço são arquivos de `views/service/`. Completam: as janelas auxiliares (logs,
  novo serviço, novo job, token de registry) e `components/*.component.gv`.
  Estilizados por `views/styles/app.gss`, linkado **uma vez** no `resources`
  global do `app` — as janelas separadas o recebem de graça (cada uma é um motor
  isolado que carrega as declarações globais do manifesto).
- **Multi-janela** (glacier 0.37+): `open_window{ file = …, data = {…} }` abre um
  motor Glacier próprio, que recebe a conexão via `data`; ele responde com
  `broadcast(evento, payload)` + `close_window()`, e o runner entrega o
  broadcast à principal, cujo `on_broadcast` atualiza a tela. É como o "Novo
  job" funciona.

## webui (`crates/daemon/webui/`)

Segundo cliente, servido pelo próprio daemon desde 2026-08-03: HTML + Alpine.js,
sem build step. `app.js` orquestra o boot do Alpine à mão (a ordem dos
`import` garante que os `Alpine.data`/`Alpine.store` estejam registrados antes
do `alpine:init`), `net/api.js` fala `POST /api/rpc`, `net/sse.js` consome os
streams — sem `EventSource`, que não permite mandar o header `Authorization`.
`screens/*.js` são as telas.

## Segurança

- Cada projeto tem uma rede bridge dedicada; containers de projetos diferentes
  não se enxergam. O proxy é o único ponto de entrada externo. Nada de
  `--privileged` nem capabilities extras por padrão.
- Secrets são cifrados em repouso com `age`; o plaintext nunca vai ao disco.
- `api.token` é um **bearer único, sem escopo**. Quem o tem cria projeto, lê
  secret decifrado (`resolve_env` devolve texto puro), sobe container e derruba
  stack. A API de agente (Parte 1) **entrega esse token** ao agente no
  `/api/login` — não há como inventar um escopo que o daemon não tem — se um agente vai operar isso de forma
  autônoma, o token com escopo (read-only / deploy / admin) precisa vir antes de
  ampliar o alcance, não depois. O gate de bearer é um `if` só, em
  `api/http_api.rs`: é o ponto único onde escopo entraria.

# Parte 4 — História

Decisões já tomadas e revertidas. Estão aqui porque cada uma delas parece uma
boa ideia para quem chega agora, e todas já foram tentadas.

| Foi | É | Por quê |
|---|---|---|
| SurrealDB embarcado (RocksDB) | **SQLite via `sqlx`** | write amplification e peso desproporcional para um daemon que mira < 50 MB |
| API Axum sobre Unix Domain Socket, corpo Bincode/Postcard | **HTTP/JSON + SSE**, um `POST /api/rpc` | o cliente deixou de ser local; JSON é auto-descritivo, então campo renomeado vira `nil` em vez de lixo decodificado |
| Rotas REST por recurso (`POST /projects`, `GET /services/:id`…) | um endpoint com o enum `Command` | um lugar só para autenticar, logar e versionar |
| TUI Ratatui como interface primária | **removido**; `rustploy-gui` (glacier-ui) | o TUI levou junto o CLI `apply`/`export`, que não tem substituto — `ManifestApply`/`ManifestExport` ficaram acessíveis só por API |
| "Não tem Web UI" | o daemon **serve uma webui** | toda feature de UI agora precisa entrar nos dois clientes |
| UI declarada em KDL | **XML + Luau** | — |
| `rustploy-gui/src/app/` reimplementando o runtime `iced::daemon` (~250 linhas) | ganchos do builder do `GlacierDaemon` | o buraco era de API do glacier; foi fechado na 0.38 |
| Login lembrado e geometria da janela persistidos à mão em `app/store.rs` | `storage` do Luau + `remember_window_geometry` nativos | — |
| Auto-deploy por webhook marcado como "v2" | **implementado** | — |

Planos escritos e ainda **não** implementados vivem em `docs/plano-*.md` — o
cabeçalho de cada um diz o status. Notáveis: dependências entre serviços +
autostart no boot, e a integração do registry embutido com o executor de deploy.

Buracos conhecidos, todos com o porquê registrado em
`docs/arquivo/plano-erro-de-deploy-invisivel.md`:

- **Log de runtime de container não é persistido.** O swap de deploy destrói o
  container antigo e o log dele morre junto — justamente o caso em que se quer
  o log é aquele em que ele já não existe. É o item de maior valor e maior
  esforço em aberto.
- **`ServiceUpdate` é substituição total, não patch.** Um round-trip mal feito
  apaga configuração sem aviso.
- **Não há schema do protocolo.** A lista de comandos do manual do agente
  (`api/agent/manual.md`) é curada à mão; gerar de verdade exigiria `schemars` sobre `domain`/`protocol`.
- **Não há CLI.** O binário `rustploy` na raiz é um shell script de uma linha
  apontando para um alvo que não é mais construído.
