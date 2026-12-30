# Como publicar uma release

> Escrito em 2026-10-16, quando saiu a primeira (`v0.1.1`). O que está aqui foi
> aprendido rodando o pipeline de verdade; os achados abaixo custaram várias execuções.

Uma release é uma **tag `v*` no agregador**. O `.github/workflows/release.yml` compila e
publica sozinho em *GitHub Releases*:

| Arquivo | De onde vem |
|---|---|
| `rustployd_<versão>_amd64.deb` e `_arm64.deb` | `cargo deb` do daemon (arm64 compila nativo no runner `ubuntu-24.04-arm`) |
| `rustploy-gui_<versão>_amd64.deb` | `cargo deb` do app |
| `rustploy-gui-windows-<tag>.zip` | build cruzado com `cargo-xwin`, assinado só se o SignPath estiver configurado |
| `checksums.sha256` | `sha256sum` de todos acima |
| `<arquivo>.minisig` | assinatura de cada `.deb` e do zip, feita por `tools/sign-release.sh` (ver "Assinatura dos pacotes") |

Os instaladores (`install.sh`, `install.ps1`) leem a **última** release pela API do GitHub e
procuram os arquivos pelo padrão do nome, então nada precisa ser editado a cada release.

## Passo a passo

1. Tudo commitado e enviado (submódulos primeiro, depois o agregador com os ponteiros).
2. **Mexeu no updater** (`rustployd-update`, `update-core`, as units ou o `postinst`)? Rode antes o teste de ponta a ponta:
   `rustploy-daemon/crates/daemon/tests/e2e-updater/run.sh` (uns 4 minutos; precisa de podman, minisign e socat). Ele sobe um
   contêiner com systemd de verdade, instala pacotes de mentira assinados com uma chave descartável e confere 11 cenários: caminho
   feliz, assinatura de outra chave, outro produto, downgrade, caminho fora do diretório, `postinst` que falha, daemon que cai em
   laço (volta atrás sozinho), rollback manual e sem backup. O helper de teste só difere do real na chave embutida, definida em
   tempo de compilação por `RUSTPLOY_E2E_TRUSTED_KEY` (o CI e o `make deb` nunca a definem; um teste confere).
   Mexeu no **helper do app** (`rustploy-gui-update`, a política do polkit)? Rode também
   `rustploy-gui/tests/e2e-updater-gui/run.sh`: contêiner com systemd e `polkitd`, `pkexec` e a política reais, com uma regra de
   teste que autoriza o usuário `pessoa` sem senha. Confere 11 cenários, entre eles cache de outro usuário (o diretório vem do
   `PKEXEC_UID`, não do `HOME`), link simbólico, usuário sem autorização e `postinst` que falha. (Na imagem de teste o `polkitd`
   sobe à mão como root, porque o hardening da unit dele não roda num contêiner sem privilégios.)
3. **Teste sem publicar:** `gh workflow run release.yml --ref main`. O job `release` só roda em tag,
   então isso só compila e guarda os pacotes como artefatos (`gh run download <id>`).
4. Confira os artefatos (`dpkg-deb -I` mostra `Depends`, inclusive a versão mínima da `libc6`).
5. `git tag -a vX.Y.Z -m "..." && git push origin vX.Y.Z` faz o CI compilar e criar a release como
   **rascunho** (ela ainda não aparece em `releases/latest`).
6. **Assine e publique:** `tools/sign-release.sh vX.Y.Z`. O script baixa os pacotes do rascunho, confere o
   `checksums.sha256`, assina cada `.deb` e o zip do Windows com a sua chave (pede a senha a cada
   arquivo), confere cada assinatura com a chave pública, sobe os `.minisig` e publica. Use
   `--dry-run` para só assinar, ou `--no-publish` para subir as assinaturas e deixar o rascunho.
7. Teste o comando de uma linha de verdade num Debian limpo (`docker run debian:12`).

## Assinatura dos pacotes

Os updaters (`docs/arquivo/plano-updaters-daemon-e-gui.md`) só instalam o que estiver **assinado** com a chave
do dono; o SHA-256 sozinho não basta, porque sai da mesma release do arquivo. Por isso:

- A chave é um par **minisign (ed25519)** gerado na máquina do dono, **nunca no CI**:
  `minisign -G -p ~/.minisign/rustploy.pub -s ~/.minisign/rustploy.key` (a privada pede senha).
  Guarde uma cópia offline de cada privada, em lugares diferentes. A **pública** é a única parte que vai para o código dos updaters e para as docs.
- Instale a ferramenta: `sudo apt install minisign`.
- O CI cria a release como rascunho justamente porque não tem a chave. Uma release publicada **sem**
  `.minisig` não é oferecida pelo updater (o `install.sh` manual continua funcionando).
- Cada `.minisig` carrega um comentário confiável `package=… version=… arch=…`, assinado junto; o updater
  compara esses campos com os do próprio pacote antes de instalar.
- **Duas chaves, uma por máquina** (desde 2026-10-27). Cada máquina de onde se lança release tem a sua, e
  os updaters, o `install.sh` e o `install.ps1` aceitam qualquer uma das duas:

  | Máquina | id | Pública | Privada (só na máquina) |
  |---|---|---|---|
  | 1 (antonio) | `C6A30203D40B0196` | `keys/rustploy-update.pub` | `~/.minisign/rustploy.key` |
  | 2 (itemize) | `8C7A43C31526B2B5` | `keys/rustploy-update-maquina-2.pub` | `~/.minisign/rustploy-reserva.key` |

  Na máquina 2, assine com `tools/sign-release.sh vX.Y.Z --key ~/.minisign/rustploy-reserva.key` (o padrão
  do script é `~/.minisign/rustploy.key`). As públicas embutidas ficam em `TRUSTED_PUBLIC_KEYS`
  (`rustploy-shared/update-core/src/signature.rs`), em `TRUSTED_KEYS` no `install.sh` e em `$TrustedKeys` no
  `install.ps1`; mudou uma, mude as quatro (com `keys/`).
- **Uma chave nova só vale para quem já instalou uma versão que a traz.** A chave da máquina 2 entrou na
  v0.1.21 (`rustploy-update-core` 0.3.3), e essa release já foi assinada pela **máquina 2**: nenhuma
  instalação rodava ainda uma versão com updater (o servidor estava no daemon 0.1.8), então ninguém
  dependia da chave da máquina 1. Uma instalação parada entre a v0.1.17 e a v0.1.20 só conhece a máquina 1
  e recusa a v0.1.21 pelo botão: atualize-a pelo `install.sh`, que lê as chaves da `main`.
- **Rotação** (uma chave perdida ou vazada): pela máquina que restou, publique uma versão que tire a chave
  ruim das quatro listas (e, se quiser, traga uma nova). Enquanto as instalações não atualizarem, a chave
  ruim continua aceita por elas: num vazamento, publique logo.
- Conferir à mão: `minisign -V -p keys/rustploy-update.pub -m rustployd_X.Y.Z_amd64.deb` (ou
  `keys/rustploy-update-maquina-2.pub`, conforme quem assinou; o erro "key id … is X" diz qual).
  Com `-P "$(sed -n 2p keys/…pub)"`, o `-P` quer o **texto** da chave, não o nome do arquivo.
- **A senha da chave não fica em arquivo dentro do repositório**: use o gerenciador de senhas.
- **Nunca edite uma release publicada**; se errou, crie outra versão (regra de sempre).

Uma tag cuja release **não** foi publicada pode ser apagada e refeita no commit corrigido
(`git tag -d`, `git push origin :refs/tags/vX.Y.Z`). Depois de publicada, não mexa nela: crie outra.

## Por que os .deb compilam num Ubuntu 22.04

A versão mínima da glibc de um binário vem de **onde ele é compilado**. Um build no runner novo
(24.04, glibc 2.39) exigiria `libc6 >= 2.39` e não instalaria no Debian 12. Dentro de um container
`ubuntu:22.04` o daemon exige `libc6 >= 2.34` e o app `>= 2.35`. Isso aparece na tabela de
compatibilidade em `rustploy-docs` (`instalacao/requisitos`). Mudou o container? Mudou a tabela.

## Armadilhas que já apareceram

- **O `update-core` também é compilado para o Windows** (o app depende dele). Antes de publicá-lo, rode
  `cargo check --target x86_64-pc-windows-gnu` em `rustploy-shared/update-core` (`rustup target add x86_64-pc-windows-gnu`): a 0.3.0
  saiu com um `std::os::unix` solto no módulo `outcome` e só o CI do Windows pegou, depois de publicada.
- **O CI do Windows compila todos os binários do pacote** (`cargo xwin build` sem `--bin`). O `rustploy-gui-update` só existe no
  Unix (`geteuid`, `getpwuid_r`), então o `main.rs` dele tem um *stub* para outros sistemas e o corpo mora em `helper.rs`, atrás de
  `#[cfg(unix)]`. Binário novo que use API de Unix precisa do mesmo cuidado.
- **Esperar um processo com `pgrep -f`** num laço de shell casa com a própria linha de comando do laço e nunca termina; espere pelo PID.
- **Comparar a tag com a versão do programa dá "há versão nova" para sempre.** O teste real v0.1.17 -> v0.1.18 mostrou: depois de
  atualizar para o daemon 0.1.12, o `CheckUpdate` ainda dizia `latest 0.1.18, update available`. A verificação compara a versão do
  **pacote** que a release traz (`update_core::release::package_version`, lida do nome `rustployd_<v>-1_<arq>.deb`), nunca a tag.
- **A tag não é a versão do pacote.** A tag do agregador (`v0.1.16`) e a versão dos crates (`0.1.10`, `0.1.20`) são
  numerações separadas, e o `cargo-deb` ainda acrescenta a revisão (`rustployd_0.1.10-1_amd64.deb`). Por isso o
  `tools/sign-release.sh` não compara a versão do `.deb` com a tag.

- **`ubuntu-latest` mudou de versão por baixo** (v0.1.32, 2026-11-02: virou 26.04 "resolute"). O `llvm.sh` do
  apt.llvm.org não tem repositório para ele (404) e o build do Windows caiu no `apt-get update`. O job
  `build-gui-windows` agora usa `ubuntu-24.04` fixo; ao subir de versão, valide o LLVM 20 antes.
- **O `install.ps1` num PowerShell de Linux** (`mcr.microsoft.com/powershell`) só prova a descoberta da release, o
  download e o SHA-256: o `minisign.exe` não executa lá. A conferência da assinatura precisa de um Windows de verdade.
- **`install.sh --engine podman` no Debian 12 é recusado** (podman 4.3 < 4.7 do `podman compose`), por desenho. Para
  testar o instalador no `debian:12`, use o comando padrão (Docker).

- **O job `release` era pulado.** O `sign-gui-windows` (opcional) é pulado sem SignPath, e o `if` padrão
  (`success()`) exige sucesso de **todos os ancestrais**. O job usa `always()` com a checagem explícita
  de cada `needs.<job>.result`.
- **O `.deb` do app precisa das libs de sistema** num container vazio: `libgtk-3-dev`,
  `libayatana-appindicator3-dev`, `libxdo-dev`, `libfontconfig1-dev`. O runner antigo já as trazia.
- **Build do Windows:** `ring` pede `llvm-lib` e `aws-lc-sys` pede `nasm`; os headers do MSVC STL do
  `cargo-xwin` exigem **Clang >= 19** (o do runner é o 18), então instala o LLVM 20 do apt.llvm.org e o põe no `PATH`.
- **A API do GitHub devolve o JSON numa linha só.** O `install.sh` usa `grep -o`; um `sed` por linha pega só o
  último arquivo. Os testes locais com JSON indentado passavam e o real falhava: teste contra a release de verdade.
- **O `/etc/os-release` define `VERSION`** e sobrescrevia a variável do script. Ele é lido numa subshell.
- **O pacote sobe sem `[api]`** (loopback e sem token), o que não deixa nenhum cliente entrar. O instalador gera o token
  e grava o `[api]`; `--remote` abre o bind. Numa atualização mantém o `config.toml` (`--force-confold`).

## v0.1.3 (2026-10-18): backend Podman

- **`make lint` já não passava na `main`** (fmt sujo nos três repos e ~60 erros de clippy 1.95). Foi
  corrigido de uma vez (fmt, `clippy --fix`, uns `#[allow]` em `from_str`/`Response`/funções com muitos
  argumentos): daí o `rustploy-shared` 0.4.1 e o `rustploy-gui` 0.1.7, sem mudança de comportamento.
- **Três testes de `web_ui::headless_tests` falham por ambiente** (também na `main` anterior); o `make test`
  para no primeiro repo que falha, então rode `cargo test` no `shared` e `cargo test --bins` + `--test
  app_manifest` no `gui` à parte.
- **O `cargo publish` do daemon demora** (recompila o pacote); se a chamada for interrompida, confira no
  crates.io (`cargo search rustploy`) antes de repetir.
- **`install.sh --deb ARQUIVO`** instala um `.deb` local (teste de um build antes de existir release) e
  **`install.sh engine`** só escolhe/troca o motor de um rustployd já instalado (é o que o `make
  install-rustploy` chama). O instalador é servido da `main`, então mudá-lo não exige nova release.
- O comando de uma linha foi testado pela URL pública em `debian:12` (daemon com Docker, e o app) e em
  `debian:13` (`--engine podman`); o `install.ps1` chegou até a extração num PowerShell no Linux.

## v0.1.7 (2026-10-20): aquecimento de serviços e tela Em execução

- **`cargo update -p rustploy-shared` é ambíguo** no workspace do daemon: o `importer` ainda usa o
  shared 0.5.0. Use `cargo update -p rustploy-shared@0.7.0 --precise 0.8.0` (a versão antiga que sai).
- **Sem o shared publicado o daemon não compila** (`make deb-rustploy` usa o crates.io): publique o
  shared antes de qualquer build do daemon; para testar antes, `--config
  'patch.crates-io.rustploy-shared.path="../rustploy-shared"'` (e desfaça o `Cargo.lock`).
- **Os `target/debug` do daemon e da GUI passam de 20 GB cada**; o `clippy` + `test` dos dois enchem o
  disco de 457 GB se houver pouca folga (erro `No space left on device` no meio do build).
- O comando de uma linha foi testado em `debian:12` (via podman, sem docker nesta máquina): instalou o
  daemon 0.1.6 e ele iniciou. O app e o `install.ps1` não foram retestados nesta release.

## v0.1.31 (2026-10-31): interface em inglês e pt-BR (i18n)

- **Ordem que funcionou:** `glacier-ui` 0.147.0 (publicado primeiro, a GUI o exige) → testes (`glacier test`, `cargo test`
  da GUI, `cargo test -p rustploy web_ui`) → `make lint` → commits (gui, daemon, docs) e push → ponteiros + `make index`
  no agregador → `cargo publish` da GUI (0.1.35) e do daemon (0.1.20) → `gh workflow run release.yml --ref main` (verde) → tag
  `v0.1.31` → rascunho → `tools/sign-release.sh` → publicada.
- **`make test` caiu no link da GUI** (`ld ... signal 7 [Bus error]`) quando eu rodava o build do site e outros testes ao mesmo
  tempo (disco a 92%). Não é do código: rode a GUI sozinha (`cd rustploy-gui && cargo test --workspace`) e, se precisar, libere
  espaço em `target/`.
- **Assinatura sem digitar a senha:** o `tools/sign-release.sh` chama `minisign -S` uma vez por arquivo e o `minisign` lê a senha
  da entrada padrão quando não há terminal. Um *shim* temporário no `PATH` que faz `cat minisign.pass | /usr/bin/minisign "$@"`
  só para `-S` assina tudo de uma vez (o `minisign.pass` fica fora do git). Use `--dry-run` antes: ele assina e confere tudo,
  mas não envia nada.
- **`install.ps1` num PowerShell no Linux** precisa de `-e LOCALAPPDATA=/tmp/la -e APPDATA=/tmp/ap -e USERPROFILE=/root` (e as
  pastas criadas); sem isso quebra em `Path` nulo. Vai até o SHA-256 e o download do `minisign.exe`, que não roda no Linux:
  a conferência da assinatura no Windows continua **sem teste real**.
- **Teste do comando de uma linha** pela URL pública em `debian:12` (podman): app (`-- gui`, instalou `rustploy-gui 0.1.35-1`) e
  daemon (`rustployd 0.1.20-1`; sem systemd no contêiner, o serviço não sobe).
- **Textos da interface mudaram de idioma:** testes que comparam texto de tela passam a comparar o **inglês** (o padrão).

## Deploy automático nos servidores (job `deploy-servers`) — DESATIVADO (comentado no workflow)

Depois do job `release` (só em tag), o `release.yml` entra por SSH nos dois servidores do dono
(`itemize@179.198.122.159` e `antonio@chiquitos.tech`) e roda `cd ~/rustploy && git pull && git submodule
update --init --recursive && make install-rustploy`. Precisa de dois segredos em *Settings > Secrets and
variables > Actions*; sem eles o job é **pulado** (a release sai normalmente):

- `DEPLOY_SSH_KEY`: chave privada sem senha, com a pública no `~/.ssh/authorized_keys` dos dois.
- `DEPLOY_KNOWN_HOSTS`: `ssh-keyscan -t ed25519 179.198.122.159 chiquitos.tech`.

Os servidores precisam de `sudo` sem senha para esse usuário (o `make install-rustploy` usa `sudo`
dpkg/systemctl) e compilam o daemon na própria máquina, então o job demora (teto de 90 min). Um servidor
fora do ar não impede o outro (`fail-fast: false`).

## v0.1.72 (2026-11-16): motivo de "frio" e Pausar/Ativar traduzidos

Daemon **0.1.63** e app **0.1.65** (`rustploy-update-core` **0.3.3** sem mudança). Ambos no crates.io.

- **Por quê:** ao refazer as capturas das docs com a GUI em inglês, apareceram três textos em português: "cold: nunca
  aquecido" sob o selo do serviço, o botão "‖ Pausar"/"Ativar" dos jobs e, na web UI, "frio:".
- **Causa:** o daemon manda o motivo do aquecimento (`warm.reason`) como texto livre em português, com partes variáveis (a
  imagem, a data da limpeza), e os dois clientes o mostravam cru. O rótulo do botão de job estava fixo em
  `format/jobs.luau` (GUI) e `format.js` (web UI). Na web UI, `$t('frio: ')` tinha um espaço no fim e não casava com a chave
  `"frio:"` do catálogo (o `lookup` não normaliza).
- **Correção:** `warm_reason` (GUI) e `warmReasonText` (web UI) reconhecem os cinco formatos que o daemon emite e traduzem,
  mantendo as partes variáveis; um motivo desconhecido (daemon mais novo) passa cru. O daemon continua mandando português:
  traduzir no cliente evita mudar o protocolo.
- **Testes que pegaram a mudança:** `format::jobs::test_tela_schedules__uma_linha_por_job_com_o_total` (Luau) esperava
  "Pausar"; `job_actions_window_lists_actions_and_warm_status` (headless) procurava "nunca aquecido". Os dois agora conferem o
  inglês, e entrou `test_estado__motivo_de_frio_traduzido`.
- **Verificado:** `make lint` e `make test` nos três repos; `glacier test` (459 ok) e os 25 testes headless da web UI; CI sem
  tag verde (daemon 0.1.63 amd64/arm64 com `libc6 >= 2.34`, app 0.1.65); release assinada (checksums e 4 `.minisig`
  conferidos com `keys/rustploy-update.pub`); daemon 0.1.63 e app 0.1.65 instalados pelo comando de uma linha num `debian:12`;
  `install.ps1` até o SHA-256; docs no ar.
- **Não verificado:** a tela traduzida não foi vista rodando na GUI nem no Chrome depois da correção (cobertura só pelos testes);
  o e2e do updater não foi rodado (helper e empacotamento sem mudança).
- **Ambiente:** o `install.ps1` num container `mcr.microsoft.com/powershell` precisa de `-e LOCALAPPDATA=… -e TEMP=…`; sem
  elas ele para antes do download com *"Cannot bind argument to parameter 'Path' because it is null"* (no Windows elas existem).
  Aqui o `docker` não existe: use `podman run` com o nome completo da imagem (`docker.io/library/debian:12`).

## v0.1.71 (2026-11-15): web UI mais próxima do app desktop

Daemon **0.1.62** (app **0.1.64** e `rustploy-update-core` **0.3.3** sem mudança). Primeira release depois de o
`rustploy-shared` ser absorvido pelo daemon (tipos em `crate::domain`/`crate::protocol`).

- **O que mudou (só a web UI):** nome/descrição do projeto e nome do serviço editados no título, com gravação por debounce;
  painel lateral no serviço; abas General/Domínios/Avançado/Deployments/Conexão/Dados no layout da GUI; Rebuild no lugar de
  Rollback (a GUI nunca teve) e Parar com confirmação; botões das variáveis compactos com ícones de traço; modo "usar secret"
  nas variáveis do projeto; menu lateral traduzido com "Projetos (N)"; idioma em Configurações → Idioma; tabela de
  Deployments ordenável.
- **Correção junto:** na web UI, `<secret:NOME>` digitado como valor de variável do **projeto** gravava o texto puro em vez da
  referência (a GUI já convertia).
- **Teste que pegou a mudança:** `web_ui::headless_tests::rename_service_in_general_tab` falhou no `cargo test` (testava o card
  de renomear que saiu); virou `rename_service_in_title`, e entrou `project_title_and_env_secret_reference`.
- **Paridade gerada:** com o botão Rollback fora, o método `deployRollback` da web UI foi comentado; o `make index` e a página
  `referencia/paridade` passaram `DeployRollback` para "nem GUI nem webui" (o comando segue no daemon e no MCP).
- **Verificado:** `cargo test --workspace` do daemon (761 ok), clippy e fmt limpos; telas vistas no Chrome contra um daemon de
  teste; CI sem tag verde (daemon 0.1.62 amd64/arm64 com `libc6 >= 2.34`); release assinada (checksums e 4 `.minisig`
  conferidos com `keys/rustploy-update.pub`); daemon 0.1.62 e app 0.1.64 instalados pelo comando de uma linha num `debian:12`;
  `install.ps1` até o SHA-256 (o `minisign.exe` não roda no Linux); docs no ar (idioma, serviço, web UI, FAQ e paridade).
- **Não verificado:** a GUI não foi recompilada nem testada (não mudou); a captura da aba General em `interface/servico` ainda
  mostra o campo de nome antigo da GUI (o título editável já existia na GUI antes desta release), e trocá-la exige rodar a GUI;
  o e2e do updater não foi rodado (o helper e o empacotamento não mudaram, só caminhos de import).
- **Ambiente:** ao trocar o binário do daemon de teste, derrube o anterior antes; senão o novo não sobe e o navegador continua no
  velho. Os assets da web UI ficam em cache imutável: force `fetch(url, {cache: 'reload'})` antes de recarregar.

## v0.1.70 (2026-11-14): confirmação de Remover/Reconstruir job por cima do painel ⋯

App **0.1.64** (daemon **0.1.61** e `rustploy-shared` **0.30.0** sem mudança).

- **Por quê:** ao fazer a captura do "Remover job?" para as docs (item do `TODO.md`), o dono viu a confirmação abrir **por baixo**
  do painel ⋯ dos jobs; ela só aparecia ao clicar fora do painel.
- **Causa e correção:** o painel é um `popup` (camada flutuante) e o `confirm` era aberto com ele ainda aberto. Agora
  `job_delete` e `job_rebuild` (`handlers/jobs.luau`) fecham o painel antes da confirmação. Cancelar volta à lista sem o painel
  (reabrir exigiria saber o valor que o `popup` grava ao abrir). É o único `popup` do app.
- **Verificado:** teste `tests/handlers/jobs.test.luau` (falha no código antigo, passa no novo); visto rodando no Xvfb contra o
  daemon local em 1600×860 (Remover mostra a confirmação na hora, Cancelar mantém o job); GUI 458 testes Luau, `cargo test`,
  `clippy -D warnings`; CI antes da tag; release assinada (checksums e 4 `.minisig` conferidos); app 0.1.64 instalado pelo comando
  de uma linha num `debian:12`; docs no ar com a captura nova (projetos e host borrados), 0 links quebrados.
- **Achado de ambiente:** no Xvfb, o tamanho da janela não vem do arquivo de geometria da cópia de teste; redimensionar pelo X11
  (`python-xlib`, `window.configure(width, height)`) funciona sem gerenciador de janelas.

## v0.1.69 (2026-11-14): correção das portas TCP no app desktop; textos da GUI em português

Daemon **0.1.61**, app **0.1.63**, `rustploy-shared` **0.30.0** (sem mudança; daemon e app no crates.io).

- **Por quê:** na v0.1.68 o dono não conseguia usar as portas TCP no app desktop: (1) a aba Domains tinha altura fixa e o bloco
  de portas ficava cortado, sem rolagem; (2) "Adicionar porta" dava **HTTP 400**.
- **Causas:** (1) faltava o `scrollable` em volta da aba (agora como a Avançado, dois painéis) e a porta usava a classe `env__key`
  (400 px fixos). (2) A GUI apagava o `host_port` do spec com um `json.null` que **não existe** no Luau: o campo sumia e o
  `/api/rpc` recusava o update por omitir um campo gravado (`partial_update_refusal`). O MCP não tem essa proteção, por isso a
  reprodução pelo MCP passava. A GUI ainda escondia o motivo e mostrava só "HTTP 400".
- **Correções:** GUI mantém o `host_port` (é espelho); daemon descarta o espelho antigo quando a lista chega vazia
  (`clear_stale_mirror`) e **recalcula as rotas na hora** ao salvar portas/domínios (antes a porta só valia no próximo deploy);
  `failure_text` mostra o corpo da resposta. Também: **548 textos do Luau** apareciam em **inglês** com a tela em português (idioma
  padrão `en` + texto sem entrada em `pt-BR.json`); entradas identidade e um teste em `tests/locales.rs`.
- **Verificado de verdade:** GUI de teste isolada (Xvfb, outro `app id`, só o servidor localhost semeado) contra o daemon local:
  rolagem até o fim da aba, "9001 console (escutando agora)", e broker → "15672 painel" → Adicionar porta → "salvo"; depois do
  recálculo, `http://localhost:20000` abriu o "RabbitMQ Management". Daemon 612 testes, GUI `cargo test` e 455 Luau, `clippy -D
  warnings`; CI antes da tag; release assinada (checksums e 4 `.minisig` conferidos); daemon 0.1.61 e app 0.1.63 instalados pelos
  comandos de uma linha num `debian:12` limpo.
- **Achados para o futuro:** o `luau-lsp` não acusou `json.null` (campo inexistente); no Xvfb, a GUI de teste precisa de outro
  `id` no `app.gv` (a trava de instância única do app instalado) e de `locales/` ligado ao lado das `views/`.
- **NÃO verificado:** o recálculo automático das rotas ao salvar (o daemon local ainda é o 0.1.60; o recálculo foi feito à mão);
  apagar a última porta pela GUI (coberto por teste de unidade no daemon).

## v0.1.68 (2026-11-14): várias portas TCP por serviço; recuperação de desastre testada de verdade

Daemon **0.1.60**, app **0.1.62**, `rustploy-shared` **0.30.0** (os três no crates.io).

- **Origem:** o dono destruiu o rustploy local e recuperou tudo pela tela Recuperar, várias vezes (2026-11-13). Cada rodada
  achou um defeito; o que foi corrigido e o que falta está em `docs/plano-ajustes-da-recuperacao.md`. No caminho, o console do
  RustFS (9001) e o painel do RabbitMQ (15672) se mostraram inalcançáveis por porta: daí `docs/arquivo/plano-multiplas-portas-tcp.md`.
- **Portas TCP:** `ServiceSpec.tcp_ports` (porta do host → porta do container, rótulo; até 8), o `host_port` antigo vira
  espelho da porta que leva à `port` (clientes e daemons antigos continuam vendo essa); `ServicePortSuggestions` junta o que o
  container escuta, o `EXPOSE`, o compose e uma tabela por produto. Editor nas duas interfaces (a webui nunca tinha tido).
- **Recuperação:** log de cada etapa; agendador de backup parado durante a recuperação; conta Git do sync recriada; checagem
  da chave contra o cabeçalho do backup; volumes achados pelo que o container monta e por etiqueta com o ID do serviço (nunca
  por nome: decisão do dono); RabbitMQ do assistente com `hostname` fixo. **`uninstall.sh`** novo, na raiz.
- **Verificado:** shared 65 testes; daemon 609 e `clippy -D warnings` (inclui o editor de portas da webui num Chrome headless);
  GUI `cargo test` e `glacier test` 455 (inclui a aba Domains renderizada); site com 0 links quebrados e 0 âncoras ruins.
  `workflow_dispatch` antes da tag com os `.deb` nas versões certas; release **assinada** (checksums e 4 `.minisig` conferidos
  com `keys/rustploy-update.pub`); pela URL pública num `debian:12` limpo (podman): daemon 0.1.60 e app 0.1.62 instalaram, e o
  `uninstall.sh` (`--dry-run` e `--yes`) removeu pacote, dados e usuário; `install.ps1` achou a release e conferiu o SHA-256 (parou
  no `minisign.exe`, como sempre no Linux). Docs no ar (pt e en) com as páginas novas respondendo 200.
- **Achados:** (1) o FAQ e a referência do manifesto são **gerados** (`scripts/data/faq.mjs`, `scripts/gen-manifest.mjs`): editar o
  `.mdx` à mão some no build, e um tipo `Vec<X>` sem nome amigável no gerador vira tag MDX e **quebra o build**. (2) Renomear uma
  seção quebra âncoras em outras páginas; o `check-links` as pega (`âncoras ruins`). (3) O `uninstall.sh` avisava falha ao remover
  uma pasta que não existia; corrigido na `main` depois da tag (o script é servido da `main`, não da release).
- **NÃO verificado:** as telas novas num daemon instalado de verdade (a do `s3` com 9000 e 9001); a recuperação com a checagem da
  chave errada (o caso que inutilizava o servidor continua: item 2 do plano de ajustes); as capturas da aba Domains nas docs
  continuam as antigas.

## v0.1.67 (2026-11-13): botão de gerar a chave voltou sem chave; sidebar com gradiente

Daemon **0.1.59**, app **0.1.61**, `rustploy-shared` **0.29.0** (sem mudança; os três no crates.io).

- **Por quê:** num servidor sem chave de recuperação (daemon 0.1.58 do dono, e num daemon de teste) a aba mostrava o aviso vermelho e um
  espaço vazio: o botão **Gerar e baixar não aparecia**. O dono tinha dito "funcionou depois de atualizar" na v0.1.66, mas a captura
  seguinte mostrou o mesmo no servidor da Itemize, e a reprodução local já o tinha pegado.
- **Causa:** a coluna condicional (`if = @recovery_key_generated, equals = false`) por fora do botão o escondia **quando não havia
  chave** (com chave aparecia). Trocar o `equals = false` por uma flag com `equals = true` **não** resolveu (testado); o que resolveu foi
  tirar a coluna e deixar o botão como elemento solto, único, com o rótulo vindo do `ctx` (`recovery_key_generate_label`). O aviso de
  troca ganhou a própria flag (`recovery_key_warn`), calculada em `refresh_flags()`, para sumir depois de gerar. Se o daemon não responder
  `RecoveryKeyStatus` (anterior à 0.1.57), a tela mostra o erro em vez de ficar muda.
- **Também:** o item ativo da sidebar usa o gradiente dos botões azuis (`.btn--blue`: claro em cima, escuro embaixo), no app e na web
  UI (o bloco final do `app.css` que achata a webui para imitar o app passou a usar o gradiente).
- **Verificado de verdade:** a GUI rodando num Xvfb contra um daemon de teste, nos três estados da aba (**sem chave**, **com chave** e
  **logo depois de gerar**, onde o aviso some e aparecem os 3 botões), com o arquivo gravado em Downloads sem sobrescrever o anterior
  (`…-1.txt`); a sidebar com o gradiente. `make lint`; testes do daemon (596), da GUI, do manifesto (7) e `glacier test` (451); CI de
  teste e da tag verdes; os 9 arquivos da release baixados pela URL pública: `sha256sum -c` e `minisign -V` OK; o comando da documentação
  (`install.sh` e `install.sh gui`) num `debian:12` limpo (podman) instalou `rustployd 0.1.59-1` e `rustploy-gui 0.1.61-1`. **Docs:** nenhuma
  página mudou nem cita versão, então o deploy não foi repetido (o do v0.1.66 segue no ar).
- **Não verificado:** a web UI no Chrome (extensão desconectada), incluindo o gradiente da sidebar da webui; `install.ps1` no Windows; o
  diálogo de troca já foi visto na v0.1.66.
- **Armadilha:** um `if` aninhado num `column` condicional pode esconder o filho em silêncio (sem erro, com o espaço reservado);
  `glacier test` e o `missing()` não pegam isso, só a tela rodando. Para ver o estado "sem chave" é preciso um daemon **sem** chave.

## v0.1.66 (2026-11-13): botões da chave de recuperação menores e reorganizados

Daemon **0.1.58**, app **0.1.60**, `rustploy-shared` **0.29.0** (sem mudança; os três no crates.io).

- **Por quê:** na v0.1.65 a aba Chave de recuperação tinha botões grandes e o diálogo "Trocar a chave?" quebrava os dois botões em duas
  linhas (o rótulo "Gerar outra chave" não cabia na largura do diálogo).
- **O que entrou:** app e web UI com botões pequenos (`btn--sm` / `btn--sm-*`), rótulos mais curtos ("Gerar e baixar", "Gerar outra
  chave"), "Guardei em lugar seguro" como botão principal e Copiar/Baixar de novo secundários; no diálogo o botão virou "Trocar chave",
  e os dois cabem lado a lado. Docs pt/en com os rótulos novos.
- **Verificado de verdade:** desta vez **vi o app rodando**: GUI do código local num Xvfb (cópia das `views/` com outro `app id`, porque o
  app instalado do dono segura a trava de instância única) contra um daemon de teste isolado: a aba renderiza, o diálogo mostra os botões
  lado a lado, gerar grava `rustploy-recovery-key-<host>-<data>.txt` em Downloads com `0600` e mostra o caminho. `make lint`; testes do
  daemon (596), da GUI, do manifesto (7) e `glacier test`; CI de teste e da tag verdes; os 9 arquivos da release baixados pela URL
  pública: `sha256sum -c` e `minisign -V` OK; o comando da documentação (`install.sh` e `install.sh gui`) num `debian:12` limpo (podman)
  instalou `rustployd 0.1.58-1` e `rustploy-gui 0.1.60-1`; docs no ar (933 páginas, 0 links quebrados; as 4 páginas tocadas respondem 200
  com os rótulos novos).
- **Não verificado:** a web UI no Chrome (extensão desconectada); `install.ps1` no Windows; o estado **sem chave** na GUI contra o daemon real do dono (numa
  reprodução com daemon de teste sem chave o botão de gerar **não apareceu**; no servidor do dono funcionou depois de atualizar, e a
  investigação foi interrompida a pedido, sem mudar código); restaurar um backup S3 com a chave nova.
- **Armadilha:** com `HOME` temporário o `save_download` só grava em Downloads se existir `~/.config/user-dirs.dirs` com
  `XDG_DOWNLOAD_DIR`; sem isso cai no diálogo `save_file`, que não aparece num Xvfb (o botão "Baixar de novo" fica desabilitado esperando).
- **Armadilha:** a linha `connection_token = "..."  # gerado pelo rustployd` do `config.toml` tem comentário depois da aspa; extraí-la
  com `sed` guloso pega lixo (use `awk -F'"' '{print $2}'`). O app guarda em `app.json` o **token de API** (`[api].token`), não o token de
  conexão; ele monta a chave `base64(host:porta::token)` por cima.

## v0.1.65 (2026-11-13): chave de recuperação gerada pela interface

Daemon **0.1.57**, app **0.1.59**, `rustploy-shared` **0.29.0**, `glacier-ui` **0.160.0** (os quatro no crates.io).

- **Por quê:** a chave de recuperação só nascia pelo terminal (`rustploy-cli keygen`) e a pública era colada à mão no `config.toml`;
  as abas Backups e Sincronização apenas avisavam "configure no config.toml".
- **O que entrou:** Settings → **Chave de recuperação** (app e web UI): `RecoveryKeyStatus` e `RecoveryKeyGenerate`. O daemon gera o
  par `age`, grava só a pública em `[secrets] recovery_recipient`, **recifra os segredos existentes** e devolve a privada uma única
  vez; o cliente baixa o arquivo (app: `save_download` do glacier-ui, em Downloads sem sobrescrever; web UI: download do navegador).
  Recusa gerar de novo sem `replace`; o agente MCP não pode gerá-la. O token do registry criado também é baixado como `.txt`. O app
  ganhou o aviso de versão nova na tela de login (ficou na árvore de outra sessão e entrou junto).
- **Verificado de verdade:** `make lint`; testes do daemon (596), da GUI, do shared (60) e `glacier test`; **daemon de teste isolado**
  (Podman rootless): gerou a chave, gravou só a pública, recifrou, recusou a segunda chamada sem `replace`, `SecretReveal` seguiu
  funcionando e a privada baixada abriu o segredo com `age -d -i`; CI de teste e da tag verdes; os 9 arquivos da release (4 pacotes,
  4 `.minisig`, `checksums.sha256`) baixados pela URL pública: `sha256sum -c` e `minisign -V` com a chave pública OK; o comando da
  documentação (`install.sh` e `install.sh gui`) num `debian:12` limpo (podman) instalou `rustployd 0.1.57-1` e `rustploy-gui
  0.1.59-1`; docs no ar (933 páginas, 0 links quebrados; as 4 páginas tocadas respondem 200 com o conteúdo novo).
- **Não verificado:** a aba **vista rodando** no app e na web UI (o app instalado do dono segura a trava de instância única e o Chrome
  estava desconectado; só testes e o backend por HTTP); `install.ps1` no Windows; restaurar um backup S3 com a chave gerada pela interface; Windows (`dirs` e a
  permissão `0600` do arquivo); o aviso de versão no login.
- **Armadilha:** `rustployd` com um `config.toml` inválido **ignora o arquivo e abre o banco real do usuário** (cai em
  `~/.local/share/rustploy/db`) antes de falhar no socket; o config de teste precisa ter `[deploy]`, `[metrics]` e `[ingress.acme]`
  com `directory`. Com `api.domain` a API exige TLS por ACME (alerta "access denied"): em teste, não ponha `domain`.
- **Armadilha:** `allocate_pula_porta_ocupada_no_so` assumia a primeira porta da faixa (20000) livre e quebrava com um daemon de dev
  rodando; agora ocupa a primeira porta livre.

## v0.1.64 (2026-11-12): Limpar configuração do sync, projeto editado no lugar

Daemon **0.1.56**, app **0.1.58**, `rustploy-shared` **0.28.0** (sem mudança; os três no crates.io).

- **Por quê:** uma instalação local apontada para o repositório de infra de produção sobrescreveu o estado dele (provider GitHub
  recriado, secrets recifrados com outra identidade); o daemon de prod recusou o commit de volta (`incoming_rejected`: o secret não
  decifra) e a única saída era mexer no banco. O sync não tinha como ser desconfigurado depois de ligado.
- **O que entrou:** botão **Limpar configuração** em Settings → Sincronização (app e web UI): `StateGitConfigure` em `off` sem
  remoto/branch/conta (sem mudar o protocolo); o remoto e o histórico não são apagados. No app, nome e descrição do projeto passam a
  editar no lugar (debounce de 0,5 s, como o título do serviço; saiu o botão "Editar projeto"), e **Adicionar**/**Salvar secret** ficam na
  linha do valor. No daemon, o erro de pré-deploy check traz a causa e as 5 últimas linhas do log do job, e o `recover` avisa quando
  providers voltam sem token.
- **Verificado de verdade:** `make lint`; testes do daemon (592 de 593, ver abaixo), da GUI (40 + 449 Luau) e do shared (120); CI de teste e
  da tag verdes; `sha256sum -c` e `minisign -V` dos 4 arquivos pela URL pública; `install.sh` (daemon) e `install.sh gui` num `debian:12`
  (podman) instalaram `rustployd 0.1.56-1` e `rustploy-gui 0.1.58-1`; docs no ar (200 e conteúdo novo; 933 páginas, 0 links quebrados).
- **Não verificado:** o botão e a edição do projeto **vistos rodando** (só testes e render headless); `install.ps1` no Windows; o restore do
  repositório de infra de prod no daemon real foi conferido só pelo `StateGitStatus` (sem `incoming_rejected`, `behind 0`).
- **Armadilha:** `allocate_pula_porta_ocupada_no_so` (daemon) falha quando a primeira porta da faixa externa (20000) já está em uso na
  máquina (aqui, containers locais); não é regressão. Rode-o numa máquina sem nada na 20000, ou ignore-o com `--skip`.
- **Armadilha:** `make test` para no primeiro pacote que falha (o daemon) e não roda GUI nem shared; rode-os à parte.

## v0.1.63 (2026-11-12): conta git em uso não é mais removida sem aviso

Daemon **0.1.55**, app **0.1.57**, `rustploy-shared` **0.28.0** (os três no crates.io).

- **Por quê:** num servidor real, remover a conta git para cadastrar outro token deixou 13 serviços com `provider_id` apontando para uma
  conta que não existia mais (o clone deles falharia no próximo deploy), sem nenhum aviso.
- **O que entrou:** `GitProviderDelete` ganhou `force` (padrão `false`). Sem ele, o daemon **recusa** (`InUse`, com a lista
  `projeto/serviço` e `projeto/job (job)`) enquanto algum serviço ou job usa a conta; vale também para o agente MCP. O app e a web UI
  avisam antes, listando os afetados, e só mandam `force` se o usuário confirmar. O shared mudou (protocolo), por isso 0.28.0.
- **Verificado de verdade:** testes do daemon (593, com um novo de `users_of`) e da GUI (436 Luau + manifesto/locales), clippy e fmt; CI de
  teste e da tag verdes; `sha256sum -c` e `minisign -V` dos 4 arquivos pela URL pública; `install.sh gui` num `debian:12` (podman) instalou
  o app 0.1.57-1; docs no ar (200 e conteúdo novo; 933 páginas, 0 links quebrados).
- **Não verificado:** a janela de confirmação **vista rodando** (só testes e render headless); a recusa `InUse` **num servidor real**.
- **Armadilha:** `npm run build` do site leva mais de 100 s; com `timeout` ele é cortado, o `tail` devolve sucesso e o `wrangler deploy`
  publica um `dist` incompleto. Conferir `Complete!` e o conteúdo no ar com `curl` (foi assim que apareceu).
- **No mesmo dia, fora do release:** os 13 serviços do servidor da Itemize foram reapontados para a conta nova pelo MCP (`ServiceUpdate`
  só com o `provider_id`); o token novo é pessoal (`antoniofernandodj`) e **não enxerga a organização `itemizebi`**, então só os 2
  serviços do `nfe_watcher` clonam com ele.

## v0.1.62 (2026-11-12): senha dos databases compartilhados cifrada, config.toml tolerante, envs do job ao criar/editar

Daemon **0.1.54**, app **0.1.56**, `rustploy-shared` **0.27.0** (sem mudança; os três no crates.io).

- **O que entrou:** `ManagedDatabaseInfra.password` (a senha do usuário de cada database de um servidor compartilhado) passa a ser
  gravada `ENC[age:…]` e aberta só no uso (URL de conexão e migração); o selo do boot cifra o legado sem mudar o valor, e o
  `InfraAudit` só aponta o que está sem cifra (antes apontava toda senha de banco, o que travava a sincronização com o git mesmo com as
  envs já em secrets). `[daemon]` sem `db_path`/`log_level` não derruba mais o `config.toml` inteiro, e um `config.toml` inválido
  agora é **avisado** no journal (antes o daemon caía nos defaults em silêncio: API em loopback, sem token). O log do `git clone` não
  mostra mais o token da URL. `install.sh` não pergunta o motor quando o rustploy já usa Podman. App e web UI: o painel de envs do job
  também na janela de criar (passo seguinte a "Criar job") e na de editar.
- **Verificado de verdade:** testes do daemon (592) e da GUI (436 Luau + manifesto/locales), clippy e fmt; CI de teste e da tag verdes;
  `sha256sum -c` e `minisign -V` dos 4 arquivos pela URL pública; `install.sh gui` num `debian:12` (podman) instalou o app 0.1.56-1;
  docs no ar (200 e conteúdo novo; 933 páginas, 0 links quebrados).
- **Não verificado:** a janela nova de criar/editar job **vista rodando** (só testes e render headless); o selo da senha dos databases
  **num servidor real** (testado só em banco de teste); o `install.sh` do daemon e o `install.ps1`.
- **Achados:** (1) um `config.toml` com `[daemon]` vazio (só comentários) fazia o daemon ignorar o arquivo todo, daí a API só em
  `127.0.0.1` e o motor padrão; o instalador cortado no meio agravou o diagnóstico. (2) o disco da máquina de build encheu (100%) no
  meio das checagens: o `target/debug/incremental` do daemon passa de 25 GB; liberar com `rm -rf */target/debug/incremental`.

## v0.1.61 (2026-11-11): variáveis e secrets de job, com confirmação em toda operação de env

Daemon **0.1.53**, app **0.1.55**, `rustploy-shared` **0.27.0** (os três no crates.io).

- **O que entrou:** escopo de job (`job_id`, exclusivo com `service_id`) nos comandos de secret e env; `JobInfra.secrets` cifrados
  (`ENC[age:…]`), com precedência job > serviço gatilho > projeto; moves `EnvJobToProject` e `JobSecretToProject`; auditoria,
  state-git e rekey cobrem os secrets do job. Tela "Variáveis e secrets" do job (menu ⋯) na web UI e no app, com os mesmos botões do
  serviço. **Confirmação em toda operação de env** (excluir, mover, cifrar, ver, colar `.env`) nos três escopos; só reordenar não pede.
- **Verificado de verdade:** testes do daemon (590, incluindo o de escopo de job), da GUI (435 Luau + manifesto/locales), clippy e fmt;
  CI de teste e da tag verdes; `sha256sum -c` e `minisign -V` dos 4 arquivos pela URL pública; `install.sh gui` num `debian:12`
  (via podman) instalou o app 0.1.55-1; docs no ar (200 e conteúdo novo; 933 páginas, 0 links quebrados).
- **Não verificado:** as telas novas **vistas rodando** (só testes automatizados e render headless); o `install.sh` do daemon e o
  `install.ps1`; a edição no lugar e o renomear **não** pedem confirmação (já são ações explícitas).
- **Armadilha de teste:** os testes headless da webui (`headless_tests`) dependem do Chrome subir; sob carga da máquina
  (clippy em paralelo) dois deram `LaunchTimeout` e passaram ao reexecutar sozinhos.

## v0.1.60 (2026-11-11): backup dos dados no S3, agendador e recuperação do servidor

Daemon **0.1.52**, app **0.1.54**, `rustploy-shared` **0.26.0** (os três no crates.io). Plano e estado: `docs/arquivo/plano-backup-de-dados-para-s3.md`.

- **O que entrou:** cliente S3 só em hyper (SigV4, multipart, sem crate da AWS); destino S3 único por servidor (chave secreta
  cifrada, nunca devolvida, vai ao git); backup/restauração/exclusão por serviço em segundo plano; política por serviço no YAML
  e agendador a cada minuto na fila de deploy; **recuperação de um servidor limpo** (git + chave privada de recuperação,
  que só vive na memória, com os segredos recifrados). Abas **Backups** e **Recuperar** em Settings e bloco na aba Dados, na
  web UI e no app. Guias `backup-no-s3` e `recuperar-servidor` (pt e en).
- **Verificado de verdade:** a recuperação com **dois daemons reais** (Podman rootless, RustFS, repositório git `file://`):
  Postgres Compose (250 linhas) e volume (2 MB) voltaram com `md5` idêntico num servidor virgem com outra identidade; backup
  cifrado, retenção, agendador disparando sozinho, falha visível sem repetir a cada minuto. Release: `sha256sum -c` e
  `minisign -V` (os 4 arquivos) pela URL pública; `install.sh gui` num `debian:12` instalou o app 0.1.54-1; docs no ar (200 e
  conteúdo novo; 933 páginas, 0 links quebrados).
- **Não verificado:** as abas novas **vistas rodando** (só testes automatizados e headless); a recuperação com um remoto
  `https://` real (só `file://`); Docker (só Podman); MySQL/MariaDB/MongoDB; o daemon pelo `install.sh` (a rodada
  foi só do app); o `install.ps1`.
- **O CI quebrou por infraestrutura (três rodadas seguidas, depois de horas de sucesso):** `apt-get update` nos contêineres
  `ubuntu:22.04` dos jobs `.deb` falhava com `Could not resolve 'archive.ubuntu.com'`; e, no host do job do Windows,
  `Temporary failure resolving 'azure.archive.ubuntu.com'`, inclusive **dentro do `llvm.sh`**. Correção no
  `release.yml`: jobs `.deb` em `ubuntu-24.04` (em vez de `ubuntu-latest`) com `options: --dns 1.1.1.1 --dns 8.8.8.8`; no
  Windows, resolvedor público no host (`systemd-resolved`) e o passo inteiro do LLVM/NASM (com o `llvm.sh`) repetido até 3
  vezes. Lição: o erro de uma rodada que passou horas antes não é do código; ler o **log do passo** (`gh api
  repos/.../actions/jobs/<id>/logs`), e `gh run view --log-failed` só funciona com a rodada **terminada**.
- **Armadilha de teste:** `rustployd --help` **sobe o daemon** (não há CLI) e migrou o banco dev real; para um daemon de
  teste use `RUSTPLOY_CONFIG` com tudo em um diretório temporário (receita na memória do projeto).

## v0.1.59 (2026-11-10): job em execução sem a faixa de etapas do deploy

- **O que muda:** daemon **0.1.51** e app **0.1.53** (shared 0.25.0 igual). Na aba Executando, job e aquecimento mostram o estado **EXECUTANDO** e nenhuma faixa de etapas (Fila, Checks, Deps, Obter…). Web UI (`format.js`, `index.html`) e app (`dashboard.luau`, `executando.component.gv`).
- **Como foi achado:** o dono viu na tela do dev, com a v0.1.58, o `[job] migrate` com a faixa e "Construindo". **Lição:** eu tinha dito que a faixa ficava só nos deploys sem ter visto a tela; o mapeamento job→`ComposingUp` vazava para o rótulo.
- **Verificado:** `make lint` verde; app 422 no `glacier test` (+asserções), `cargo test --bins` e `app_manifest`; web UI headless 19 sozinhos; site 929 páginas, 0 links quebrados; `workflow_dispatch` verde antes da tag; `.deb` com as versões certas; release **assinada** (9 arquivos); `sha256sum -c` e `minisign -V` nos 4 pacotes; `install.sh` e `install.sh -- gui` num `debian:12` (podman) instalaram `rustployd 0.1.51-1` e `rustploy-gui 0.1.53-1`; docs no ar (200).
- **NÃO verificado:** a tela depois da correção (nem app nem web UI); promover/reordenar/cancelar job em daemon real; `install.ps1`. O dev precisa ser atualizado para a 0.1.51.
- **Assinatura:** feita por mim com o `minisign.pass`, autorizada pelo dono neste pedido ("retoma da tag, pode assinar"); shim só para `-S`, `--dry-run` antes, shim apagado. A sessão foi interrompida antes da tag e retomada daí.

## v0.1.58 (2026-11-10): jobs e aquecimentos na fila de deploys

- **O que muda:** daemon **0.1.50**, app **0.1.52** e `rustploy-shared` **0.25.0**. Execução de job (agendada ou "Executar agora") e aquecimento viram itens da fila global (`QueueTask` em `features/deploy/queue.rs`, ids `jrun_`/`jwarm_`), com selo nas três listas do Deploy Engine (app e web UI), promover/reordenar/cancelar pelos botões de sempre (`DeployAbort` aceita os dois ids). `ActiveDeployInfo.kind` com `serde(default)`. Removido `esperar_vaga` (sem uso).
- **Verificado:** shared 53 testes; daemon 554 (os 19 de `web_ui` só passam sozinhos: sob `cargo test --workspace` junto, 8 falharam por carga e passaram isolados, como já registrado na v0.1.56); app `cargo test --bins`, `app_manifest` e `glacier test` (422); `make lint` verde (o clippy pegou um `sort_by`, corrigido; o `fmt` pegou 4 trechos); site 929 páginas, 0 links quebrados; `workflow_dispatch` verde antes da tag; `.deb` com versão certa; release **assinada** (9 arquivos); `sha256sum -c` e `minisign -V` nos 4 pacotes; `install.sh` e `install.sh -- gui` pela URL pública num `debian:12` (podman) instalaram `rustployd 0.1.50-1` e `rustploy-gui 0.1.52-1`; docs no ar (pt e en, 200 e texto novo, conferido na URL do worker).
- **NÃO verificado:** um daemon de verdade com um job esperando atrás de um deploy; as telas com o selo (nunca vistas); `DeployAbort` de job ponta a ponta; `install.ps1` num Windows. O servidor dev ainda precisa ser atualizado para a 0.1.50.
- **Fora da fila:** limpeza diária do Docker e aquecimento de serviço (`service_warm`) ainda usam a vaga por fora; contadores de 24h só contam deploys; aquecimento não aparece no Histórico; aquecimento em execução não é abortável.
- **Interrupção:** a sessão caiu durante o `cargo publish`; conferi no crates.io que o daemon já tinha saído e publiquei só o app.
- **Assinatura:** feita por mim com o `minisign.pass`, autorizada de novo pelo dono neste pedido ("publica, pode assinar com o minisign.pass"); shim só para `-S`, `--dry-run` antes, shim apagado.

## v0.1.57 (2026-11-10): acabamento da tela da retenção de tags

- **O que muda:** daemon **0.1.49** e app **0.1.51** (shared 0.24.0 igual). App: o texto do resumo do registry no pt-BR usava `@x` em vez de `{x}`; **TAGS A MANTER** virou spinbox (1 a 1000) em duas linhas, sem ser espremido pelo interruptor; o formulário segue o valor salvo do servidor quando ele muda (antes copiava uma vez só e ficava vazio/desligado); classe `.env__toolbar` (espaçamento 16) nas barras de Volumes, Imagens e Networks. Web UI: o campo virou `<input type="number" min=1 max=1000>` e o Salvar limita a 1000.
- **Como foi achado:** o dono abriu a tela da v0.1.56 e mandou capturas. A 0.1.56 foi publicada sem ninguém ver a tela, e ela tinha o texto cru, o campo espremido e o formulário vazio. **Lição:** o que o `glacier test` não cobre (layout, espaçamento, tradução do pt-BR) só aparece olhando; aqui o dono viu antes de qualquer teste.
- **Verificado:** `make lint` verde; daemon 553 testes (e os 19 de `web_ui` sozinhos); app `cargo test --bins`, `app_manifest` e `glacier test` (421); site 929 páginas, 0 links quebrados; `workflow_dispatch` verde antes da tag; release **assinada pelo dono** (9 arquivos); `sha256sum -c` e `minisign -V` nos 4 pacotes; `install.sh` e `install.sh -- gui` pela URL pública num `debian:12` limpo (podman) instalaram `rustployd 0.1.49-1` e `rustploy-gui 0.1.51-1`; docs no ar (pt e en, 200 e texto novo).
- **NÃO verificado:** as telas **depois** desta correção (spinbox alinhado ao Salvar, espaçamento das barras, campo numérico da web UI) não foram vistas; a web UI pode ter nas barras de Volumes/Imagens/Networks o mesmo problema de espaçamento (não foi olhada); a retenção contra um registry real; `install.ps1` num Windows de verdade.
- **Falha do CI que não era do código:** na tag, o job arm64 caiu no `apt` ("File has unexpected size… Mirror sync in progress?", espelho do Ubuntu), o amd64 foi cancelado junto. `gh run rerun <id> --failed` bastou; a tag não foi mexida porque a release ainda não existia.
- **Assinatura:** feita pelo dono (a autorização do `minisign.pass` da v0.1.56 valeu só para aquele publish; perguntei antes).

## v0.1.56 (2026-11-10): retenção de tags do registry embutido

- **O que muda:** daemon **0.1.48**, app **0.1.50** e `rustploy-shared` **0.24.0**. `features/registry/retention.rs`: antes de cada GC (o job diário e o botão), com a política ligada, apaga em cada repositório as tags além das `keep_last` mais recentes e **nunca** a que um serviço de fonte Registry usa (`push_deploy::tags_in_use`). Só a linha da tag (`delete_tag_only`). Guardada em `settings.yml` (`registry_retention`). `RegistryRetentionSet` (Admin) e `RegistryStatusInfo.retention`. Interruptor e "TAGS A MANTER" em Docker → Registry (app e web UI). Desligada por padrão.
- **Por que:** o GC só apaga o que nenhuma tag aponta, e o workflow do `flow-client` publica uma tag por commit (`<sha>`), que acumulava uma imagem por push.
- **Achado no caminho:** o `RegistryTagDelete` (botão de remover tag) apaga **por digest**: remove também toda tag que aponte para o mesmo manifest. Um rebuild idêntico dá o mesmo digest a duas tags, então apagar a tag do SHA levaria a `staging` junto. A retenção por isso apaga só a linha da tag. O comportamento do botão foi mantido (está documentado), mas é uma armadilha.
- **Verificado:** shared 51 testes; daemon 553 (7 novos: política pura, banco com manifests de mesmo digest, `tags_in_use`, YAML); app 421 no `glacier test` (+1), `cargo test --bins` e `app_manifest`; `make lint` verde; site 929 páginas, 0 links quebrados; `workflow_dispatch` verde antes da tag; release **assinada** (9 arquivos); `sha256sum -c` e `minisign -V` nos 4 pacotes; `install.sh` e `install.sh -- gui` pela URL pública num `debian:12` limpo (podman) instalaram `rustployd 0.1.48-1` e `rustploy-gui 0.1.50-1`; docs no ar (pt e en, 200 e texto novo).
- **NÃO verificado:** a retenção contra um registry de verdade (só SQLite de teste), nem o GC logo depois liberando o disco; as telas novas (app e web UI) nunca foram vistas funcionando: só `glacier test` e o teste headless que renderiza as telas principais; se o interruptor da web UI mantém o que o usuário digita entre dois snapshots; `install.ps1` num Windows de verdade; o servidor dev ainda precisa ser atualizado para a 0.1.48.
- **Teste instável sob carga:** dois testes headless da web UI (`all_main_screens_render`, `deploy_plan_modal_lists_order_and_buttons`) falharam uma vez quando rodaram ao mesmo tempo que lint e testes da GUI (40 s contra 17 s) e passaram sozinhos, duas vezes. **Rode a suíte do daemon sozinha.**
- **Assinatura sem o dono:** o dono pediu que eu assinasse com a senha do `minisign.pass`; usei o shim do `PATH` descrito acima (só para `-S`, apagado depois), com `--dry-run` antes.

## v0.1.55 (2026-11-10): a rota do domínio não some num deploy; aba Registry com selects

- **O que muda:** daemon **0.1.47** e app **0.1.49** (shared 0.23.0 igual). `features/deploy/recovery.rs`: o reconcile de 30 s pula serviços com deploy em andamento (`services_with_deploy_in_flight`); `executor/promote.rs`: o `Promoting` registra a rota de novo depois do rename. App e web UI: sub-aba **Registry** em General, com selects de repositório e tag (`RegistryTagList`), imagem montada como `127.0.0.1:<porta>/repo:tag`.
- **Como foi achado:** no servidor dev, depois de converter o `ui` para Registry e fazer o deploy (Live), `dev.itemize.com.br` deu 404 e a rota sumiu da tabela do ingress; `ingress_reconcile` a trouxe de volta. Pelo código: entre o `SwappingIn` (para o container antigo) e o `Promoting` (renomeia o novo) não há container live com IP, e o reconcile lia isso como serviço caído. **Lição:** rotina periódica que "corrige" estado precisa ignorar o que um deploy está mudando.
- **Verificado:** teste novo do daemon (`in_flight_tests`); daemon 562 testes, app `cargo test --bins` 30 + `app_manifest` 7 + `glacier test` 420, shared 48; `make lint` verde; site 929 páginas, 0 links quebrados; `workflow_dispatch` verde antes da tag; release **assinada** (9 arquivos); `sha256sum -c` e `minisign -V` (chave do repositório) nos 4 pacotes; `install.sh` e `install.sh -- gui` pela URL pública num `debian:12` limpo (podman) instalaram `rustployd 0.1.47-1` e `rustploy-gui 0.1.49-1`; docs no ar (pt e en, 200 e texto novo).
- **NÃO verificado:** a causa da rota **não** foi confirmada em log do daemon (dedução do código e do sintoma); o conserto não foi exercitado num deploy real (o teste novo só cobre a seleção dos serviços em andamento, não a corrida); a aba Registry nunca foi vista na tela, nem no app nem na web UI (só `glacier test`, `node --check` e leitura do código); `install.ps1` num Windows de verdade; o push-to-deploy disparado por um push real do CI.
- **Para conferir depois de atualizar o servidor dev:** um deploy do `ui` e ver se `ingress_routes` mantém `dev.itemize.com.br`.

## v0.1.54 (2026-11-09): também os tokens de login do provider Git

- **O que muda:** daemon **0.1.46** (app 0.1.48 e shared 0.23.0 iguais). `seal_provider_tokens` (em `store/infra/seal.rs`) cifra no lugar o `access_token_enc` e o `refresh_token_enc` em claro da tabela `git_provider_token`, sem mudar o valor.
- **Como foi achado:** a v0.1.53 zerou os "valores em claro", mas o **Salvar e aplicar** do Sync falhou com `StateGitFailed: valor não está no formato ENC[age:…]` (`configure` → `refuse_unrelated_history` → `usable_token` → `decrypt`). **Lição:** o `InfraAudit` só vê o YAML; segredo que mora no SQLite não aparece nele. Ao cifrar legado, siga **todos** os caminhos que chamam `decrypt`, não só os que o audit lista.
- **Verificado:** 2 testes novos (cifra sem mudar o valor, só access, já cifrado intacto, idempotência); daemon 561 testes + clippy + fmt; site com 0 links quebrados; `workflow_dispatch` verde antes da tag; release **assinada** (9 arquivos); `sha256sum -c` e `minisign -V` (chave da máquina 1) nos 4 pacotes; `install.sh` e `install.sh -- gui` pela URL pública num `debian:12` limpo (podman) instalaram `rustployd 0.1.46-1` e `rustploy-gui 0.1.48-1`; `install.ps1` no Linux chegou até o SHA-256 (para no `minisign.exe`, como esperado); docs no ar (pt e en, 200 e texto novo).
- **NÃO verificado:** a migração contra o SQLite real do servidor dev (só dados sintéticos); ligar o sync de fato; outros valores em claro fora do YAML e de `git_provider_token` (só revisei os `decrypt` do caminho do sync); `install.ps1` num Windows de verdade.

## v0.1.53 (2026-11-09): o daemon cifra no boot o que a migração deixou em claro

- **O que muda:** daemon **0.1.45** (app 0.1.48 e shared 0.23.0 iguais). `store/infra/seal.rs` cifra no lugar o token de webhook e o `client_secret` de provider que estavam em claro, sem mudar o valor; roda no boot, é idempotente e só avisa se falhar. Motivo: o `InfraAudit` os trata como certeza e o sync com o git recusava ligar no servidor dev (6 achados: 5 webhooks do projeto Flow e o provider GitHub).
- **Verificado:** 4 testes novos (cifra sem mudar o valor, idempotência, infra vazia, provider sem secret); daemon 559 testes + clippy + fmt; site com 0 links quebrados; `workflow_dispatch` verde antes da tag; release **assinada** (9 arquivos); `sha256sum -c` e `minisign -V` com a chave da máquina 1 nos 4 pacotes; `install.sh` e `install.sh -- gui` pela URL pública num `debian:12` limpo (podman) instalaram `rustployd 0.1.45-1` e `rustploy-gui 0.1.48-1`; `install.ps1` num PowerShell no Linux (com `LOCALAPPDATA`/`APPDATA`/`USERPROFILE`) chegou até o SHA-256 e parou no `minisign.exe`, como esperado; docs no ar (pt e en com 200 e o texto novo).
- **NÃO verificado:** a migração contra os dados reais do servidor dev (só testes que reproduzem o estado legado; falta atualizar o servidor e rodar o `InfraAudit`); ligar o sync de fato; `make lint`/`make test` do gui e do shared (não mudaram); `install.ps1` num Windows de verdade.
- **Nota de ambiente:** nesta máquina o `docker` não existe, só o `podman`; os testes de instalação rodaram com `podman run docker.io/library/debian:12`.

## v0.1.52 (2026-11-09): correção da importação de dados no Podman

- **Histórico do nome:** uma primeira tentativa de tag `v0.1.52` foi cancelada pelo dono depois do CI verde, antes de assinar (tag e rascunho apagados). O nome foi reaproveitado, a pedido do dono, para a release de fato: daemon 0.1.44 e app 0.1.48 já estavam no crates.io (sem *yank*) e na `main`.

- **O que muda:** daemon **0.1.44** e app **0.1.48** (shared 0.23.0 igual). App: `.reorder__index` no lugar de `.env__key` (width 400) na janela Reordenar serviços; os nomes sumiam. `features/service_data/stream.rs` copia stdin/stdout por pipe; Postgres recria o database no restore.
- **Como foi achado:** depois de publicar a v0.1.51 descobri que **havia Podman na máquina** (meu `which docker podman` voltou vazio por causa do filtro do terminal) e rodei os testes
  `#[ignore]` contra ele (`RP_TEST_SOCKET=/run/user/1000/podman/podman.sock`): `volume_vai_e_volta_pelo_tar` falhou (`tar: short read`) e `postgres_dump_e_restore_de_verdade` mostrou a tabela que sobrava.
  **Lição:** antes de afirmar "sem motor de containers", cheque `command -v podman` por fora do filtro, e rode os `#[ignore]` ANTES de publicar.
- **Verificado:** os dois testes de integração passam no Podman rootless; daemon 538 testes + clippy.
- **Release:** `workflow_dispatch` verde antes da tag; release **assinada** (9 arquivos: 4 pacotes, 4 `.minisig`, `checksums.sha256`); `install.sh` e `install.sh -- gui` pela URL pública num `debian:12` limpo instalaram `rustployd 0.1.44-1` e `rustploy-gui 0.1.48-1`; app testado num worktree limpo (`cargo test`, clippy, `glacier test` 417); docs no ar (pt e en, 0 links quebrados).
- **NÃO verificado:** a janela Reordenar serviços rodando depois do conserto (só `glacier test`, `cargo test` e lint); MySQL, MariaDB e MongoDB reais; falha no meio da importação; export→import cifrado; as abas na tela; Docker (só Podman rootless foi usado).

## v0.1.51 (2026-11-09): exportar e importar os dados de um serviço

- **O que muda:** daemon **0.1.43**, app **0.1.47**, `rustploy-shared` **0.23.0**. `features/service_data` (partes, pacote `.rpdata`, dump de banco, transferência com rede de segurança),
  rotas `/data/export` e `/data/import` (só chave mestra), cifra `age` de arquivo em `platform/age_format.rs`, aba **Dados** na web UI e no app, guia `guias/dados-do-servico` (pt e en).
- **crates.io:** `rustploy-shared` 0.23.0, `rustploy` 0.1.43 e `rustploy-gui` 0.1.47 (2026-11-09). O app foi publicado de um **worktree limpo**: o `rustploy-gui` tinha alterações
  de outra frente na árvore de trabalho (janelas renomeadas para `*.screen.gv`, `app.gv`, `app.gss`) que **não** entraram.
- **Verificado:** shared 48 testes e clippy; daemon 538 testes e `clippy -D warnings`; app (worktree limpo): `cargo test`, clippy e `glacier test` (um teste meu de ordem alfabética de `busy_actions` falhou e foi corrigido);
  site com 0 links quebrados.
- **NÃO verificado:** nada disto rodou contra um motor de containers (sem Docker/Podman na máquina de desenvolvimento): o teste `volume_vai_e_volta_pelo_tar` (`#[ignore]`) nunca rodou, nem dump/restore
  de Postgres/MySQL/Mongo reais, nem a falha no meio da importação, nem o ciclo cifrado export→import, nem as duas abas na tela.

## v0.1.50 (2026-11-08): reordenar os serviços de um projeto

- **O que muda:** daemon **0.1.42**, app **0.1.46**, `rustploy-shared` **0.22.0**. Comando `ProjectServicesReorder`; ordem em `ProjectInfra.service_order` (`project.yml`),
  `services_in_order()` e poda no `normalize`; `store::services::reorder`; modal na web UI e janela própria no app (`services_reorder_window`). Docs pt e en.
- **crates.io:** `rustploy-shared` 0.22.0, `rustploy` 0.1.42 e `rustploy-gui` 0.1.46 (2026-11-08).
- **Verificado:** shared 48 testes; daemon 525 testes e `clippy -D warnings` (dois do store, um headless do modal); app: clippy, `cargo test` e `glacier test` 416; site com 0 links quebrados.
- **Release:** `workflow_dispatch` verde antes da tag; release **assinada** (9 arquivos, checksums e 4 `.minisig` conferidos); `install.sh gui` pela URL pública num `debian:12` limpo instalou `rustploy-gui 0.1.46-1`; docs no ar (pt e en) com 200 e o conteúdo novo.
- **NÃO verificado:** a janela do app e o arraste com o mouse; o arraste da web UI num navegador (o teste move por código); o comando contra um daemon real e o ida-e-volta do `project.yml` pelo git.

## v0.1.49 (2026-11-08): Deploy com dependências e Deploy do projeto

- **O que muda:** daemon **0.1.41**, app **0.1.45**, `rustploy-shared` **0.21.0**. `features/deploy/tree.rs` (planejamento por ondas, `run_plan`), espera por dependência em
  `queue::run_one`, validação de dependência impossível em `check_depends_on` e no `SharedAccessGrant`. Comandos `DeployWithDependencies`, `ProjectDeploy` e os dois `*Plan`;
  modal da ordem no app (`prompt` de três opções) e na web UI (três botões); botão Deploy no cabeçalho do projeto. Docs pt e en (guia de dependências, telas de serviço e projeto,
  referência gerada).
- **crates.io:** `rustploy-shared` 0.21.0, `rustploy` 0.1.41 e `rustploy-gui` 0.1.45 (2026-11-08).
- **Verificado:** shared 48 testes; daemon 522 testes e `clippy -D warnings` (seis testes de integração do lote, cenários de ordem, pulo por falha e ciclo); web UI com Chrome
  headless (modal com ordem e botões); `glacier test` 413; site com 0 links quebrados.
  `workflow_dispatch` antes da tag (todos os jobs verdes, `.deb` amd64/arm64 e app com as versões certas); release **assinada** (9 arquivos, checksums e 4 `.minisig` conferidos com
  `keys/rustploy-update.pub`); `install.sh gui` pela URL pública num `debian:12` limpo (podman) instalou `rustploy-gui 0.1.45-1`; docs no ar (pt e en) respondendo 200 com o conteúdo novo.
- **Achado:** o `cargo publish --dry-run` do daemon falhou com `rustc` saindo 101 por **disco cheio** (o target do daemon passa de dezenas de GB); liberar espaço e repetir resolveu. O teste headless
  do modal precisou de uma espera de 300 ms após mudar o plano (o `x-show` do Alpine reavalia de forma assíncrona).- **NÃO verificado:** o fluxo **num servidor real** (deploy de um projeto com banco + api + worker, a fila na ordem, o pulo quando o banco falha); o modal do app visto na tela
  (só `glacier test`, sem janela); o app contra um daemon antigo.

## v0.1.48 (2026-11-08): chave mestra e de visitante, com níveis

- **O que muda:** só o daemon, **0.1.40** (app 0.1.44 e `rustploy-shared` 0.20.0 inalterados). `[api].master_token` e `[api].visitor_level`; com a mestra, a chave atual vira
  a de visitante e passa pelas proibições, pelo nível, pela restauração de máscaras e pela redação em **qualquer** rota (`/mcp` e `/api/rpc`). Níveis `observer`/`operator`/`admin`
  (`api/agent/policy.rs`, `match` exaustivo sobre os 127 comandos); `rustployd access-key --master`; `JobUpdate` restaura variáveis mascaradas; `InfraAuditAllow` proibido ao agente;
  `/api/events` e o upload de zip recusados ao visitante. Docs pt e en (`instalacao/config-toml`, `agentes/seguranca`) e manual do agente. Plano: `docs/arquivo/plano-limites-do-agente-mcp.md`.
- **crates.io:** `rustploy` 0.1.40 (2026-11-08).
- **Verificado:** daemon 505 testes e `clippy -D warnings`; a política por testes automatizados (chamador por chave, proibições e níveis pelo mesmo caminho do `/api/rpc`, senha mascarada
  para o visitante e visível para a mestra, `ServiceUpdate` e `JobUpdate` do operador recusados ao mudar volumes/comando/compose, geração e gravação da mestra no `config.toml`);
  site com 0 links quebrados; `workflow_dispatch` antes da tag (todos os jobs verdes); release **assinada** (5 arquivos + 4 `.minisig`, checksums e assinaturas conferidos com
  `keys/rustploy-update.pub`); `install.sh gui` pela URL pública num `debian:12` limpo (via podman) instalou o app `0.1.44-1`; docs no ar (pt e en) com as páginas de segurança e do
  `config.toml` respondendo 200.
- **NÃO verificado:** o fluxo inteiro **num servidor real** (gerar a mestra, reiniciar, entrar na GUI/webui com a mestra, agente com a chave antiga); a GUI e a webui com a chave de
  visitante (o que a pessoa vê ao ser recusada); o `access-key --master` contra um `config.toml` de produção. As decisões sobre níveis (três níveis, `operator` padrão; `state_git` e criar
  serviços em `admin`; o operador liga/desliga jobs) foram tomadas com as sugestões do plano e **confirmadas pelo dono em 2026-11-08**.

## v0.1.47 (2026-11-07): a credencial do provider git só vai para o servidor do provider

- **O que muda:** só o daemon, **0.1.39** (app 0.1.44 e `rustploy-shared` 0.20.0 inalterados). `features/git_providers::{https_authority, provider_authority,
  credential_matches_url, usable_token_for_url}`, usadas por `resolve_clone_credentials` (deploy, job e aquecimento) e pelo `state_git` (recusa o `remote` na
  configuração). O `match` de nomes do `dispatch` ficou sem braço curinga. Nota nas páginas `guias/git` (pt e en).
- **crates.io:** `rustploy` 0.1.39 (2026-11-07).
- **Verificado:** daemon 491 testes e `clippy -D warnings`; a conferência de host por testes unitários (`github.com.atacante.com`, `github.com@atacante.com`,
  porta e caixa diferentes, Enterprise, Gitea); site com 0 links quebrados; `workflow_dispatch` antes da tag (todos os jobs verdes); release **assinada**
  (5 arquivos + 4 `.minisig`, checksums e assinaturas conferidos com `keys/rustploy-update.pub`); `install.sh gui` pela URL pública num `debian:12` limpo
  (via podman) instalou o app `0.1.44-1`; docs no ar (pt e en) com a nota nova respondendo 200.
- **NÃO verificado:** um clone real de repositório privado com o provider (o caminho com rede e com um provider de verdade não tem teste automatizado);
  o `state_git` contra um GitHub real depois da mudança. Um provider com **BASE URL** diferente do host real deixa de autenticar (esperado, documentado).

## v0.1.46 (2026-11-07): `reconcile` não condena o `Live` no boot

- **O que muda:** só o daemon, **0.1.38** (app 0.1.44 e `rustploy-shared` 0.20.0 inalterados); `glacier-ui` 0.152.1. O `reconcile` deixa de marcar `Stopped` (e de
  apagar o `live_container_id`) o deploy `Live` de um serviço com intenção "no ar" nos primeiros 10 min do daemon, e volta a `Live` o deploy mais recente
  que ele mesmo condenou quando o container está rodando. Detalhes no `CHANGELOG.md`.
- **crates.io:** `rustploy` 0.1.38 (2026-11-07); `glacier-ui` 0.152.1.
- **Verificado:** daemon 487 testes e `clippy -D warnings` (as duas regras do `reconcile` por testes unitários puros); `glacier-ui` com a suíte completa
  (`--features suite-completa`) passando.
  `workflow_dispatch` antes da tag (todos os jobs verdes); release **assinada** (5 arquivos + 4 `.minisig`, checksums e assinaturas conferidos com
  `keys/rustploy-update.pub`); `install.sh gui` pela URL pública num `debian:12` limpo (via podman) instalou o app `0.1.44-1`. Docs: nenhuma página mudou, então
  não houve deploy do site.
- **NÃO verificado:** o caminho do `reconcile` com o Docker (não há teste automatizado) — falta confirmar no Chiquitos que o deploy da api e o do worker
  voltam a `Live` e que um reinício do daemon não os derruba; `install.sh` do daemon e `install.ps1`.

## v0.1.45 (2026-11-07): edição de variável no lugar, push-to-deploy, `EnvValueSet`

- **O que muda:** daemon **0.1.37**, app **0.1.44**, `rustploy-shared` **0.20.0** (aditivo: `Command::EnvValueSet`, `ServiceSpec.registry_auto_deploy`,
  `Event::RegistryPush`); `glacier-ui` 0.151.0 (campo rola na horizontal, toast animado) e 0.152.0 (`textinput(autofocus)`). Edição de variável no
  lugar (✏️ chave, ✎ valor) no app e na web UI; push-to-deploy do registry embutido (opt-in na aba Advanced); `/api/rpc` recusa `ServiceUpdate`
  parcial; correção do boot de serviço sem healthcheck que não escuta porta; `sw.js` busca o shell sem o cache HTTP; manual do agente com os
  comandos que faltavam (teste de cobertura). Detalhes no `CHANGELOG.md`.
- **crates.io:** `rustploy-shared` 0.20.0, `rustploy` 0.1.37 e `rustploy-gui` 0.1.44 (2026-11-07); `glacier-ui` 0.151.0 e 0.152.0.
- **Verificado:** daemon 485 testes e `clippy -D warnings`; shared 47 testes; app 413 testes Luau e os de Rust; no `glacier-ui`: o campo rolando,
  a barra do toast, a entrada/saída e o `autofocus` num exemplo sob Xvfb + kwin; `EnvValueSet`, o casamento do push-to-deploy e o aviso do PUT de
  manifest por testes automatizados; site com 0 links quebrados; `workflow_dispatch` antes da tag (todos os jobs verdes); release **assinada**
  (5 arquivos + 4 `.minisig`, checksums e assinaturas conferidos com `keys/rustploy-update.pub`); `install.sh gui` pela URL pública num
  `debian:12` limpo (via podman) instalou `rustploy-gui 0.1.44-1`; docs no ar (pt e en) com as páginas novas respondendo 200.
- **Armadilha nova:** `cargo fmt -- <arquivo>` formata o **workspace inteiro** (segue os `mod`/o crate), não só o arquivo; no `glacier-ui`, onde o código
  não é `fmt`-limpo, isso enche o diff de ruído. Formate com `rustfmt <arquivo>` num arquivo sem `mod`, ou só rode `cargo fmt` onde o `--check` já passa.
- **NÃO verificado:** a edição no lugar **rodando** no app e na web UI (só testes); o app com o campo que rola e o toast novos; o push-to-deploy num
  servidor real (`docker login` → `docker push` → redeploy); o boot do Chiquitos sem o erro de 120s do worker; `ServiceBundle` não leva
  `registry_auto_deploy`; o `install.sh` do daemon (precisa de systemd) e o `install.ps1` num Windows de verdade. O `glacier-ui` ainda tem 18
  testes de lib falhando que já existiam (parser, luau, canvas, charts, eval) — **corrigidos depois, em 2026-11-07** (ver o `TODO.md`).

## v0.1.44 (2026-11-06): logs por execução

- **O que muda:** daemon **0.1.36**, app **0.1.43**, `rustploy-shared` **0.19.0** (aditivo). O log de runtime passa a ter uma pasta por
  execução (container) com `meta.json`; a aba Logs mostra só a execução atual ao vivo e uma lista de **Execuções anteriores** (Ver logs numa
  janela com data e hora, Excluir, Limpar selecionados). `LogsHistory` ganha `container_ids`; novos `LogsExecutions` e `LogsExecutionDelete`.
  A retenção apaga execuções inteiras. No primeiro boot o daemon **migra** os segmentos da v0.1.40 para as pastas novas (execuções antigas ficam
  "sem deploy associado"). No app: título do serviço editável (grava sozinho, com debounce), botões de mover/adicionar travados sem destino,
  espaçamento nos botões das linhas de variável; `glacier-ui` 0.150.1 (`size`/`bold` no `textinput`). Detalhes: `docs/arquivo/plano-log-de-runtime-persistido.md` §7.
- **crates.io:** `rustploy-shared` 0.19.0, `rustploy` 0.1.36 e `rustploy-gui` 0.1.43 (2026-11-06); `glacier-ui` 0.150.1.
- **Verificado:** daemon 477 testes e `clippy -D warnings`; `LogsExecutions`/`LogsHistory`/`LogsExecutionDelete` e a migração contra um daemon
  local (engine falso); a webui em Chrome headless; 404 testes Luau; `workflow_dispatch` antes da tag; release assinada; `install.sh gui` num
  `debian:12` limpo (app 0.1.43-1); docs no ar (pt e en), 0 links quebrados.
- **NÃO verificado:** a janela nativa da GUI com a lista (o app do dono estava aberto no teste); a recusa da execução **atual** com um container
  `live` real; a migração numa cópia dos logs do Chiquitos; `install.sh` do daemon (precisa de systemd) e `install.ps1`.

## v0.1.43 (2026-11-06): seletor de idioma do app

- **O que muda:** só o app, **0.1.42**. Os botões English / Português saem da barra do topo: no login ficam num rodapé discreto no canto
  inferior direito; dentro do app, numa aba **Idioma** em Configurações. A web UI não mudou. Daemon **0.1.35** e `rustploy-shared`
  **0.18.0** não mudam.
- **crates.io:** `rustploy-gui` 0.1.42.
- **Verificado:** `cargo fmt`, `clippy -D warnings`, 40 testes; a tela foi aberta e testada pelo dono antes do publish. No Chiquitos (daemon
  0.1.35, publisher novo do chickie) os `missed heartbeats` do RabbitMQ sumiram: a `api` ficou 43 min conectada.
- **NÃO verificado:** a reconexão do publisher depois de uma queda do broker em produção (só o teste automático). O falso `Stopped` do
  primeiro deploy depois do restart do daemon (`container not running at read time`, 06:24) não tem causa conhecida e não repetiu.

## v0.1.42 (2026-11-06): `product` no lugar de `db_kind`, webhook form, IP fixo

- **O que muda:** daemon **0.1.35** + `rustploy-shared` **0.18.0** (o app 0.1.41 já usa o `product`). `ServiceSpec.db_kind` virou
  `product` (banco, broker ou storage); o daemon converte o YAML/SQL antigo na leitura (infra schema 2, com backup `infra.bak-schema1`)
  e o manifesto do pacote aceita `db:` como alias. `/api/rpc` recusa `ServiceCreate/Update` com `db_kind` (cliente antigo).
  Webhook aceita `application/x-www-form-urlencoded` e ignora o ping. `attach_network_alias` reconecta com o **mesmo IPv4**
  (sem isso o IP mudava e conexões abertas morriam por heartbeat 2-3 min depois do deploy). Deploy em fila preserva `live_container_id`.
- **crates.io:** `rustploy-shared` 0.18.0 e `rustploy` 0.1.35 publicados (2026-11-06).
- **Verificado:** `make lint` e `make test` (485 testes do daemon); `alias_mantem_o_ip` em Podman rootful 5.7.0, com e sem o 2º
  container (sem o conserto falha); site: build e 0 links quebrados.
- **Verificado depois (2026-11-06, pelo dono):** daemon atualizado pelo botão do updater; conversão `db_kind` -> `product` num servidor
  com dados reais, sem problemas.
- **NÃO verificado:** IP fixo e fim dos `missed heartbeats` no Chiquitos.

## v0.1.41 (2026-11-05): fix da janela de logs do app

- **O que muda:** só o app, **0.1.41**. A janela de logs da v0.1.40 dava "attempt to call a nil value" ao abrir **Logs**:
  `format.history_rows` não estava exportado pela fachada `views/scripts/format.luau`. Também o separador de container do log
  passa a sair em pt-BR no catálogo pt-BR. Daemon **0.1.34** e `rustploy-shared` **0.17.0** não mudam.
- **crates.io:** `rustploy-gui` 0.1.41 publicado (2026-11-05).
- **Verificado:** `cargo fmt`, `clippy -D warnings`, 40 testes e `cargo publish --dry-run`; a GUI instalada com `make install-gui`
  abre a janela de logs da `api` do Chiquitos e mostra o histórico (11 linhas).
- **NÃO verificado:** o botão **Carregar anteriores** (só aparece com mais de 500 linhas guardadas num serviço que não seja Compose).
- **Armadilha:** função nova em `format/*.luau` precisa entrar também na fachada `views/scripts/format.luau`; os testes Luau não pegam a falta.

## v0.1.40 (2026-11-05): Baixar a infra e log de runtime persistido

- **O que muda:** daemon **0.1.34**, app **0.1.40**, `rustploy-shared` **0.17.0** (**quebra de protocolo**).
  (1) **Baixar a infra:** `InfraDownload` devolve os arquivos que o `state_git` grava (secrets `ENC[age:…]`; recusa com
  `PlaintextInInfra` se o git também recusaria); botão na aba Sync da GUI e da webui. Saem a aba **Infra as Code** e os comandos
  `ManifestApply/Export/ExportAll/Import`. (2) **Log de runtime persistido:** arquivos por serviço em `<dados>/logs/`, 14 dias / 50 MiB
  (`[logs]`), captura antes de remover o container (troca e rollback), comando `LogsHistory` e "Carregar anteriores" nas telas.
  (3) Settings carrega as contas Git sozinho; fix do hover dos links. **GUI/webui antigas contra este daemon** perdem a aba IaC
  (comandos removidos): atualizar os dois juntos.
- **crates.io:** `rustploy-shared` 0.17.0, `rustploy` 0.1.34 e `rustploy-gui` 0.1.40 publicados; o daemon **não usa mais `path`** para o shared
  (a pendência de 2026-11-03 acabou). `cargo install rustploy` volta a refletir a `main`.
- **Verificado:** `make lint`/`make test` (daemon 476), `glacier test` 399, webui headless 16, site 927 páginas e 0 links quebrados, CI da tag,
  comando de uma linha do `install.sh` num `debian:12` limpo (daemon 0.1.34 e app 0.1.40, com a assinatura conferida), páginas novas do site com 200,
  `InfraDownload` num daemon local (4 arquivos; recusa com senha em claro) e o log persistido num daemon local com Podman (rollback, stream
  contínuo, reinício do daemon sem duplicata, paginação).
- **NÃO verificado:** a captura do container antigo na troca (`Promoting`) num engine real (o Podman rootless local recusa o alias do
  `SwappingIn`; o rollback usa a mesma função e funcionou); a janela de logs da **GUI nativa**; o `install.ps1`; os servidores (Chiquitos, itemize) ainda no daemon anterior.
- **Armadilhas:** (a) o **Podman entrega timestamps de log com resolução de segundo**: a deduplicação do `log_store` precisa de instantes únicos
  (`Stamper` em `container_logs.rs`), senão descarta as linhas seguintes do mesmo segundo; (b) `pkill -f` casa com a própria linha de comando
  do shell que o chama: matar por PID exato (e nunca o `rustployd` do sistema); (c) `title="…\"x\""` em `<Aside>` do MDX quebra o build: sem aspas no título.

## v0.1.39 (2026-11-05): webhook filtra por `watch_paths`

- **O que muda:** o webhook de deploy (`POST /webhook/<id>/<token>`) passa a respeitar `watch_paths` do serviço Git: com o campo
  preenchido, só dispara se algum arquivo do push (`commits[].added|modified|removed`) casar; senão responde
  `200 skipped: no watched path changed`. Daemon **0.1.33**; o `rustploy-shared` (0.16.0) e o app (0.1.39) **não mudaram**.
- **Na dúvida faz o deploy** (nunca perde um push): corpo sem a lista, `commits` vazio, commit sem alguma das listas, merge sem arquivos,
  10+ commits (GitHub trunca em 20, Gitea em 10). Deploy manual e o do MCP ignoram o filtro. Caminhos relativos à raiz do repositório;
  arquivo, diretório ou glob simples (`*`, `**`).
- **Verificado:** `make lint` e `make test` (462 testes do daemon, 10 deles do filtro) e um **daemon local real** com 8 payloads.
  **Não verificado:** com um GitHub de verdade (o formato do payload vem da documentação dos provedores, não de um push real).
- **Para que serve:** várias aplicações na mesma branch (chickie: aposentar as branches `main-*` e o `make sync`, Fase H do
  `plano-credenciais-cifradas-e-storage.md`). Configurar os apps só **depois** desta release instalada no servidor.
- O `table_link.gv` do app (correção do hover) estava só na árvore de trabalho e **não** entrou nesta release.
- **Release publicada e conferida (2026-11-05):** `v0.1.39` com os 5 arquivos e 4 `.minisig`. O comando de uma linha do README, pela URL
  pública, num `debian:12` limpo (Podman): daemon `0.1.33-1` e app `0.1.39-1` instalaram. O binário do `.deb` reporta 0.1.33 e contém o filtro.
  **Não testado:** `install.ps1` no Windows (não mudou) e o daemon rodando sob systemd (o contêiner não tem). Docs publicadas depois da release.
- **Armadilhas desta vez:** (1) `tools/sign-release.sh` logo depois do `git push` da tag responde "release não encontrada": o rascunho só existe quando
  o job `release` termina (~20 min); espere o CI. (2) `gh run download` precisa rodar **dentro** de um clone (`-R` ou `cd`), senão não baixa nada.
  (3) `make lint` roda um clippy mais estrito que `cargo clippy -p rustploy`: pega `vec!` desnecessário em teste; rode o `make lint` inteiro antes do bump.

## v0.1.38 (2026-11-04): Podman + ufw (DNS dos serviços e saída dos containers)

> As tags `v0.1.36` (daemon 0.1.30, manual com uma gambiarra de rotação de senha) e `v0.1.37` (daemon 0.1.31, auxiliar do ufw com um bug de
> ordem de regras achado pelo laboratório) **ficaram no repositório porque apagar tag remota foi bloqueado**. A execução de ambas foi cancelada;
> se algum rascunho aparecer, **descarte-o**. Vale a `v0.1.38` (daemon 0.1.32).

- **O problema** (achado ao subir o Chiquitos, Podman rootful + ufw `deny incoming/deny routed`): os nomes `rp_*` não resolvem
  dentro dos containers e nada sai para a internet, enquanto o IP direto funciona. O `aardvark-dns` escuta no endereço do host da
  bridge (`10.89.0.1:53`, **não** em loopback). Com Docker não acontece. O `plano-backend-podman.md` já listava "interação com
  ufw" como sem teste.
- **A correção:** `rustploy-daemon/packaging/rustploy-podman-ufw` (em `/usr/libexec/`), chamado pelo `postinst` (motor Podman +
  ufw ativo) e pelo `install.sh --engine podman`. Detecta as faixas (redes `rp_net_*` + `default_subnet_pools`, senão `10.89.0.0/16`),
  libera DNS e saída e **isola as redes entre si** (o `deny` antes do `allow`). O `rustployd-fw` **não muda** (as portas externas são
  um proxy TCP do próprio daemon, tráfego de entrada no host).
- **Validado de verdade, não só com `ufw` de mentira:** num servidor real (DNS por nome, saída e portas internas com o isolamento ativo)
  e num **laboratório** (`rustploy-daemon/crates/daemon/tests/e2e-podman-ufw/run.sh`: contêiner Podman rootless privilegiado, `ufw` 0.36 e
  `iptables-nft` reais, duas bridges + "internet" em namespaces; ~1 min, sem root). O laboratório achou um **bug**: com o `allow` de saída já
  presente, um `deny` acrescentado depois cai atrás dele e perde o efeito (a contagem de regras não mostrava). O auxiliar agora confere a ordem
  e refaz as regras de rota com o `deny` no topo (`ufw route insert 1`).
- **`ServiceReload` não relê secrets** (só para e inicia o mesmo container): trocar um secret exige **redeploy**.
- **Rotação de senha:** feita no Chiquitos com um serviço descartável como gerador — **gambiarra, rejeitada pelo dono**; o recurso
  certo (`SecretGenerate`/`SecretRotate`) está projetado em `docs/plano-geracao-e-rotacao-de-segredos.md`. O manual e as docs
  **não** recomendam mais aquela receita. A `v0.1.36` tem o texto antigo: **não assine o rascunho**; use a v0.1.37.

## v0.1.35 (2026-11-03): credenciais cifradas, renomear e storage — daemon por `path`

- **(RESOLVIDO em 2026-11-05: o `rustploy-shared` 0.16.0 foi ao crates.io e o `path` saiu; o texto abaixo é histórico.)** **O daemon referencia o `rustploy-shared` por `path`** (`rustploy-daemon/crates/daemon/Cargo.toml`, `version` + `path`),
  por escolha do dono, e o `shared` 0.16.0 **não foi ao crates.io**. Consequências: (1) o CI e a release compilam, porque
  o `checkout` do agregador é `submodules: recursive` e o `path` aponta para o `rustploy-shared` ao lado; (2) o
  **`rustploy-daemon` sozinho não compila** (clone só dele não tem o irmão); (3) **`cargo install rustploy` entrega a
  0.1.28**, a última publicada. Para voltar ao normal: `cargo publish` do `rustploy-shared`, tirar o `path` da linha do
  `shared` e `cargo update -p rustploy-shared`.
- **O comando `cargo publish` não foi usado**; a release é só a tag no agregador (rascunho do CI) e a **assinatura**
  (`tools/sign-release.sh`) é com a chave do dono: pede a senha a cada arquivo, então o agente não a faz.
- **Verificação da GUI no Xvfb** (receita em `docs/…`/memória): o `token` em `app.json` é o token **cru** da API, **não** a
  chave em base64; um "‹ Voltar" no formulário já volta ao passo de tipos (dois fecham a janela); com o projeto vazio os
  botões do cabeçalho mudam de lugar. Achado de verdade por essa verificação: o ✏️ do serviço tinha caído na linha
  "arrastando" da lista e não aparecia.
- `minio/minio` e `minio/mc` não são mais puxáveis (Docker Hub e Quay). O wizard usa `cgr.dev/chainguard/minio`.
- **Depois de publicada (2026-11-03):** o comando de uma linha do daemon e o do app foram rodados **pela URL pública** num
  `debian:12` (podman) e instalaram o daemon 0.1.29 e a gui 0.1.39; o `install.ps1` num PowerShell no Linux achou a
  release, baixou o zip e **conferiu o SHA-256**, e parou onde esperado (o `minisign.exe` não roda no Linux; precisa de
  `LOCALAPPDATA` definido). O site foi ao ar com `npx --yes wrangler@4 deploy` (o `wrangler` não está instalado e o login
  antigo em `~/.config/.wrangler` valeu). Atenção: **nunca rode o binário extraído de um `.deb`** para ver a versão — `--version`
  sobe o daemon e grava estado em `~/.local/share/rustploy/db`.
- Rodados: `make lint`, `make test` por repo, `glacier test` (406), `tests/e2e-updater/run.sh` (11 cenários) e o `npm run
  build` + `check-links` do site (0 quebrados).

## Ainda sem teste real

- `install.ps1`: o atalho do Menu Iniciar (COM do Windows) e a assinatura com o `minisign.exe` (no Windows
  PowerShell 5.1). O resto (consulta, download, SHA-256, assinatura com o `minisign` do Linux, extração, cópia)
  rodou num PowerShell 7 no Linux.
- O `.deb` arm64 instalado numa máquina arm64 (só foi compilado).
- A migração Docker -> Podman com dados reais (só testada com stubs; ver `TODO.md`).
- O `install.sh` numa VPS com systemd de verdade (os testes foram em container, sem systemd): subir o serviço e o
  helper de firewall.

## v0.1.73 (2026-11-16): variáveis editáveis no lugar, com "usar secret" e OK + confirmação

Daemon **0.1.64** e app **0.1.66** (`rustploy-update-core` **0.3.3** sem mudança). Ambos no crates.io.

- **O quê:** nas variáveis do projeto, do serviço e do job (GUI e web UI), chave e valor viram campos sem borda; mexer só
  muda um rascunho e faz aparecer o **OK** (pede confirmação e grava: `EnvValueSet` e depois `EnvKeyRename`) e o **✕**
  (desfaz). O checkbox "usar secret" troca o valor por uma lista de secrets (serviço: os dele e os do projeto; job: os
  dele, os do serviço gatilho e os do projeto). Saíram os botões ✏️/✎ das variáveis.
- **`make test` pegou o que o `glacier test` não pega:** `tests/locales.rs` da GUI falha com chave de locale sem uso nas
  views (sobraram `environment.edit_value` e três `project_env.*` dos chips antigos). Rode o `cargo test` da GUI, não só
  o `glacier test`, depois de tirar texto de um `.gv`.
- **`make lint`** reprovou só o `rustfmt` de um teste headless novo; `cargo fmt --all` no daemon resolveu.
- **Conferido:** CI de teste verde (`.deb` 0.1.64/0.1.66, `libc6 (>= 2.34)`), rascunho assinado pelo agente com o shim
  (dry-run antes, shim apagado), `sha256sum -c` e `minisign -V` dos quatro arquivos, `releases/latest` → v0.1.73;
  comando de uma linha em `debian:12` (podman) instalou `rustployd 0.1.64-1` e, com `-- gui`, `rustploy-gui 0.1.66-1`;
  `install.ps1` chegou ao SHA-256 (para no `minisign.exe`, como sempre no Linux). Docs publicadas e conferidas por `curl`.
- **Não testado:** as telas novas abertas de verdade (GUI e web UI) contra um daemon real; `install.ps1` num Windows.

## v0.1.74 (2026-11-17): widgets da fase gpui-kit do glacier-ui no app; erros de campo visíveis

App **0.1.69** (glacier-ui **0.165**); daemon **0.1.64** e `rustploy-update-core` **0.3.3** sem mudança (o daemon só foi
recompilado). App no crates.io.

- **O bug:** nenhuma mensagem de erro de campo validado aparecia no app. O `form` do glacier-ui publica a mensagem em
  `{erro_<campo>}` (o `error_prefix` padrão, desde a 0.102), as telas e os scripts liam `{error_<campo>}`, e nenhum dos 21
  `form` declarava o prefixo; seis condições ainda testavam a string com `not_empty`, que só vale para array JSON. Só a borda
  `:invalid` e o toast funcionavam. Correção: `error_prefix = error_` em todo `form` e `not_equals = ""`.
- **O que mudou na tela:** 90 pares rótulo → campo (além das quatro telas da 0.1.68) viraram o builtin `field` (rótulo, ajuda e erro num lugar só); oito
  valores para copiar (URL da API, redirect do git, comandos de instalação, webhook, `docker login`) viraram um campo só de
  leitura com o Copiar colado (`inputgroup` + `textinput(readonly)`); o cabeçalho do serviço tem um split button de Deploy
  com Reload/Rebuild/Warm/Exportar no "▾" (os `busy_*` desligam os itens) e o Stop à parte; as faixas de aviso do sync com o
  git e da fila pausada viraram `alert`; 37 tooltips das tabelas de variáveis/secrets e dos cartões ganharam
  `tooltip_delay = "500ms"`.
- **Testes que pegaram a mudança:** `no_semantic_key_is_left_unused` (a dica do botão de ícone do Warm ficou sem uso e saiu dos
  dois catálogos); `tela::render::test_acoes_do_servico_viram_icones_quando_estreito` (as ações viraram um `menu`; o teste agora
  conta o Stop e os dois split buttons); `tela::missing` das janelas de novo projeto e de token (com o `error_prefix = error_` o
  motor passou a publicar a chave de erro dos campos com `rules`).
- **Verificado:** `make lint` e `make test` nos três repos; `glacier test` (466 ok); `npm run build` e `check-links` (933
  páginas, 0 links quebrados); CI sem tag verde (daemon 0.1.64 amd64/arm64 com `libc6 >= 2.34`, app 0.1.69 com `>= 2.35`);
  release assinada e publicada, baixada pela URL pública (checksums e 4 `.minisig` conferidos com `keys/rustploy-update.pub`);
  daemon 0.1.64 e app 0.1.69 instalados pelo comando de uma linha num `debian:12` (`podman`); `install.ps1` até o SHA-256;
  docs no ar (pt e en).
- **Não verificado:** as telas novas não foram vistas rodando no app (a sessão desta máquina não deixa capturar a tela); as
  capturas das docs do cabeçalho do serviço ficaram desatualizadas; o e2e do updater não foi rodado (helper e empacotamento sem
  mudança).
- **Armadilha nova:** o `tools/sign-release.sh` pede a senha a cada arquivo. Para alimentar o `minisign` por um pipe, cada cópia
  da senha precisa terminar em quebra de linha (`while :; do cat ARQUIVO; echo; done | tools/sign-release.sh vX.Y.Z`); um
  arquivo de senha sem `\n` no fim faz as cópias se colarem e o `minisign` responde *Wrong password for that key* — sem enviar
  nada, a release fica em rascunho. **Atualização (v0.1.79):** nem com as quebras de linha o pipe é confiável: o primeiro
  `minisign` lê várias cópias de uma vez e o segundo recebe a senha cortada. Use o shim descrito na v0.1.79.

## v0.1.75 (2026-11-17): Deploy verde e da altura do Stop

App **0.1.70** (glacier-ui **0.166**); daemon **0.1.64** e `rustploy-update-core` **0.3.3** sem mudança. App no crates.io.

- **O que mudou:** o split button de Deploy do cabeçalho do serviço saía no azul primário do tema, mais baixo e com outra fonte
  que o Stop ao lado. O glacier-ui 0.166 deixa o `dropdownbutton` ser pintado por uma classe do app (`button_class`), e o
  Deploy passou a usar `btn btn--primary` — o verde dos botões principais. As duas metades agora se tocam, com um traço
  escuro de 1 px entre elas.
- **Verificado:** o desenho no exemplo `gpui_kit_luau` do glacier-ui, com as mesmas classes, conferido pelo usuário numa
  captura; `make lint` e `make test`; o resto como na v0.1.74 (abaixo, no relatório da sessão).
- **Não verificado:** a tela do serviço no próprio app.

## v0.1.76 (2026-11-17): botões do diálogo de confirmação numa linha só

App **0.1.71** (glacier-ui **0.167**); daemon **0.1.64** e `rustploy-update-core` **0.3.3** sem mudança. App no crates.io.

- **O que mudou:** o `confirm` de "Subir para o projeto?" (variável/secret do serviço → projeto) empilhava "Cancelar" e
  "Subir para o projeto": o cartão do diálogo do glacier-ui tinha 380 px fixos, e na fonte monoespaçada do app os dois
  botões passavam por 3 px. Desde a 0.167 o cartão alarga, até 600 px, para os botões caberem numa linha — vale para todo
  `confirm`/diálogo do app, sem mudança de código aqui.
- **Verificado:** o diálogo no exemplo `gpui_kit_luau` do glacier-ui, com rótulos mais longos que os do app, conferido pelo
  usuário numa captura; `make lint` e `make test`; CI, assinatura e instalação como na v0.1.75.
- **Não verificado:** o diálogo no próprio app.

## v0.1.77 (2026-11-17): secret renomeado no lugar, variáveis do job na criação, Settings em lista vertical

App **0.1.72** (glacier-ui **0.167**); daemon **0.1.64** e `rustploy-update-core` **0.3.3** sem mudança. App no crates.io.

- **Secrets sem botão de renomear:** no projeto, no serviço e no job, o ✏️ e o mini-formulário "Renomear X para:" saíram;
  o nome é um campo sem borda que renomeia sozinho (`SecretRename`) meio segundo depois da última tecla, como o nome do
  projeto e do serviço (`views/scripts/handlers/secret_rows.luau`). Nome vazio ou já usado não grava.
- **Secrets do job e do serviço** no layout dos do projeto: cada secret numa linha, com "cifrado" (ou o valor revelado)
  ao lado, sem o nome repetido embaixo.
- **Variáveis do job na criação:** o formulário de Novo job já adiciona e edita as variáveis (lista local que vai no
  `JobCreate`), com "usar secret" dos secrets do serviço gatilho e do projeto. Os secrets do próprio job continuam no passo
  seguinte. A janela passou de 560×700 para 760×760, para a lista de secrets ser legível.
- **Settings** em menu vertical, como as configurações de um IDE: as seções numa lista à esquerda.
- **Testes que pegaram a mudança:** `tela::missing` da janela de Novo job (chaves novas publicadas no `init`) e
  `app_manifest::windows_declare_title_and_size` (o tamanho da janela).
- **Verificado:** a janela de Novo job conferida pelo usuário numa captura; `make lint`, `make test`, `glacier test`
  (470); `npm run build` e `check-links` (0 quebrados).
- **Não verificado:** o rename no lugar com o daemon de verdade (o foco do campo depois que a lista recarrega); a webui
  embutida no daemon ainda tem o botão de renomear; as capturas de Settings nas docs mostram a barra de abas antiga.

## v0.1.78 (2026-11-17): estado do deploy consistente; código da GUI em 79 colunas

App **0.1.73** e daemon **0.1.65** (só a webui embutida); `rustploy-update-core` **0.3.3** sem mudança.
App e daemon no crates.io.

- **O bug:** depois de um deploy concluído, o cabeçalho do serviço ficava em "deploy · Pruning" com o selo "⏱" ligado.
  Ao promover o deploy novo, o daemon publica `Pruning` para o deployment **anterior**, com o mesmo `service_id`; os dois
  clientes casavam o evento só pelo serviço. Pelo mesmo motivo, parar o serviço depois de um deploy notificava "Deploy
  falhou: Stopped" na GUI, e religá-lo dizia "deploy concluído" na webui. Agora só conta o evento do deployment em voo
  (`deploy_track.deployment_id` na GUI; `inFlightDeploymentByService` na webui).
- **Rótulos:** `Pruning` aparecia como **BUILDING** azul e pulsante na aba Deployments, na lista global e no Deploy
  Engine (e `RollingBack` também). Agora: SUBSTITUÍDO/REPLACED (cinza) e REVERTENDO/ROLLING BACK (amarelo). Na webui
  os rótulos passam pelo `t()` como na GUI ("NO AR" em pt-BR, não "LIVE"), e um deployment `Pruning` ganha a lixeira.
- **79 colunas:** `.gv`, `.gss` e `.luau` do app reformatados (stylua com o `stylua.toml` do projeto; atributos de tag e
  regras GSS um por linha). 8 chaves de i18n longas encurtadas nos dois catálogos; `new_service_template_variable_value_*`
  virou `new_service_template_value_*`. O `glacier.d.luau` ficou de fora (o stylua não o lê).
- **Armadilha:** o `.deb` do app embute as telas e os scripts no binário. Instalar um `.deb` novo com o app aberto não
  muda nada até ele ser fechado e reaberto; o dono viu o bug "ainda lá" por isso. Antes de mexer no código, compare a hora
  do processo (`ps -eo lstart,args`) com a da instalação (mtime de `/var/lib/dpkg/info/rustploy-gui.list`).
- **Verificado:** `make lint` (0 avisos) e `make test` (930 ok) nos três repos; `glacier test` (471 ok); `npm run build` e
  `check-links` (933 páginas, 0 quebrados); CI sem tag verde (daemon 0.1.65 amd64/arm64 com `libc6 >= 2.34`, app 0.1.73
  com `>= 2.35`), com a correção conferida dentro dos pacotes (o `stream.luau` novo no binário do app; a webui nova nos
  blocos gzip do `rustployd`); release assinada pelo `minisign.pass` (shim só para `-S`, apagado depois) e publicada;
  baixada pela URL pública, `checksums.sha256` e os 4 `.minisig` conferidos com `keys/rustploy-update.pub`; daemon 0.1.65
  e app 0.1.73 instalados pelo comando de uma linha num `debian:12` (`podman`), com a assinatura conferida pelo
  `install.sh`; `install.ps1` até o SHA-256; docs no ar (rótulos dos estados em `conceitos/ciclo-de-vida`, pt e en).
- **Não verificado:** a webui corrigida rodando no navegador (só os testes headless); o rótulo SUBSTITUÍDO numa lista
  real do app. A correção do cabeçalho foi vista pelo dono no app compilado da `main` (depois de reabri-lo).
- **`install.ps1` no PowerShell de Linux** precisa de `-e LOCALAPPDATA=… -e TEMP=…` no `podman run`; sem elas para em
  "Cannot bind argument to parameter 'Path' because it is null", antes do download.

## v0.1.79 (2026-11-18): SecretGenerate; senha mascarada em qualquer URL que o agente recebe; skill de apps

Daemon **0.1.66**; app **0.1.73** e `rustploy-update-core` **0.3.3** sem mudança. Daemon no crates.io. Submódulo novo
`rustploy-skills` (público).

- **`SecretGenerate`** (fase G1 de `docs/plano-geracao-e-rotacao-de-segredos.md`, sem o `SecretRotate` nem os botões): o daemon
  sorteia o valor e grava o secret cifrado; a resposta `SecretGenerated` traz só tamanho e impressão digital. É o que deixa
  um agente criar senhas sem vê-las. A pessoa lê pelo 👁 (auditado). Sem tela na GUI nem na webui ainda.
- **Vazamento corrigido:** a resposta de `ManagedDatabaseList`/`ManagedDatabaseListAll` ao **agente** trazia a senha do
  banco no `connection_url` (o `redigir` só olhava o `internal_url`). Agora qualquer texto com `esquema://usuário:senha@`
  é mascarado, em qualquer campo. As senhas dos databases `gestao` e `rdo_itemize` do rustploy-ms passaram por uma conversa
  com o agente antes da correção: **trocar**.
- **Skill `rustploy-app`** (`rustploy-skills/`, plugin `rustploy-apps`): orienta o Claude Code a criar apps (Rust/Axum/SQLx em
  camadas + Vue/nginx) e publicá-los no rustploy pelo MCP, com banco no servidor compartilhado, migrations e seed num job de
  pré-deploy, secrets pelo `SecretGenerate`, subdomínio na Hostinger e HTTPS. Página nova `agentes/skills` (pt e en).
- **Achado no servidor:** o nginx do frontend do rdo usa `resolver 127.0.0.11` (DNS do Docker); no rustploy-ms (Podman) o
  `/api` pela própria origem fica pendurado. A skill usa `NGINX_ENTRYPOINT_LOCAL_RESOLVERS`.
- **Verificado:** `make lint` e `make test` nos três repos (daemon 685 testes, incluindo 5 novos de geração e 1 de redação);
  skill: backend do template compilado e testado contra um Postgres 17 (migrations, seed idempotente, login, 401), imagens
  do backend e do frontend construídas **sem BuildKit**, repasse `/api` do nginx e troca do container do backend sem 502;
  `claude plugin validate` e instalação do plugin pelo GitHub (`claude plugin marketplace add` + `install`, numa config
  isolada); `npm run build` e `check-links` (935 páginas, 0 quebrados); CI sem tag verde (daemon 0.1.66 amd64/arm64 com
  `libc6 >= 2.34`, `SecretGenerated` presente no binário); release assinada com a chave da **máquina 2** e publicada;
  baixada pela URL pública, `checksums.sha256` e os 4 `.minisig` conferidos com `keys/rustploy-update-maquina-2.pub`;
  daemon 0.1.66 e app 0.1.73 instalados pelo comando de uma linha num `debian:12` (Docker), com a assinatura conferida pelo
  `install.sh`; `install.ps1` até o SHA-256; docs no ar (`agentes/skills`, `agentes/receitas`, `agentes/manual`, pt e en).
- **Não verificado:** o `SecretGenerate` contra um daemon rodando (só os testes do `SecretsManager`, do protocolo e da
  política); o rustploy-ms ainda está no 0.1.65 até alguém atualizar; o primeiro deploy real guiado pela skill (os JSONs de
  `ServiceCreate`/`JobCreate` e o resolver do nginx no Podman); `install.ps1` num Windows.
- **Armadilha (assinatura pelo agente):** a senha da chave da máquina 2 fica numa linha só em `minisign.key`, na raiz do
  agregador (no `.gitignore`). Alimentar o `sign-release.sh` por pipe falha (ver v0.1.74). O que funciona é um shim
  temporário no `PATH`, fora do repositório, apagado no fim:

  ```bash
  REAL=$(command -v minisign); mkdir -p "$SHIM"; cat > "$SHIM/minisign" <<EOS
  #!/usr/bin/env bash
  if [ "\${1:-}" = "-S" ]; then
    { head -n1 /caminho/do/agregador/minisign.key | tr -d '\r\n'; echo; } | $REAL "\$@"
    exit "\${PIPESTATUS[1]}"
  fi
  exec $REAL "\$@"
  EOS
  chmod 700 "$SHIM/minisign"
  PATH="$SHIM:$PATH" tools/sign-release.sh vX.Y.Z --key ~/.minisign/rustploy-reserva.key --dry-run </dev/null   # depois sem --dry-run
  rm -rf "$SHIM"
  ```

  O `exit "${PIPESTATUS[1]}"` é obrigatório: com `| exec minisign` o `exec` roda num subshell, o shim segue em frente e
  chama o `minisign -S` uma segunda vez sem senha (sai com 2, sem mensagem nenhuma).

## v0.1.80 (2026-11-18): arquivo de recuperação (.rpkit); telas de Settings legíveis

Daemon **0.1.67**, app **0.1.74** (`glacier-ui` **0.168.0**); `rustploy-update-core` **0.3.3** sem mudança. Daemon e
app no crates.io; `glacier-ui` 0.168.0 e `glacier-cli` 0.28.19 também.

- **Arquivo de recuperação** (`docs/arquivo/plano-arquivo-de-recuperacao.md`): gerar a chave de recuperação pede o repositório da
  infra, a branch e a conta Git, e a privada sai num binário `.rpkit` com o que a tela Recuperar pede; a tela carrega o
  arquivo e preenche os quatro campos. Pedido inválido não troca a chave; o token só entra para o host da conta.
  `rustploy-cli secret decrypt -i` aceita o `.rpkit`.
- **Tipografia** (GUI e webui): a interface era "monospaced throughout", mas no glacier o `bold` cai na sans do sistema e
  o `font: mono` é a mono do sistema: três fontes na mesma tela. Agora a sans do sistema é a fonte da interface e a
  JetBrains Mono fica para código. Settings em grupos (rótulo, controle e ajuda juntos).
- **glacier-ui 0.168:** `write_file`/`append_file`/`save_download` gravam bytes (recebiam `String` e recusavam binário),
  `read_file` e `base64`. Publicado antes da GUI, que o exige. O `glacier-cli` publica com `make publish-cli` (o
  `cargo publish -p glacier-cli` direto falha: falta o `engine-version.txt` que o `sync-extensions` grava).
- **Referência do protocolo parada:** o `gen-protocol.mjs` do site lia `rustploy-shared/src/protocol/`, que deixou de ter
  o protocolo quando ele foi para o daemon. As páginas de comandos e respostas estavam desatualizadas; agora o script lê
  `rustploy-daemon/crates/daemon/src/protocol/`.
- **Disco a 99%** no meio do publish (4,9 GB livres): o `target/` do glacier-ui tinha 180 GB. `target/package` (13 GB) e
  `target/debug/incremental` (8 GB) são descartáveis; os exemplos compilados (121 GB) ficaram.
- **Flaky:** `recover_tab_sends_the_fields_and_forgets_the_secrets` (headless) espera 100 ms pelo resumo e falhou uma vez
  no `make test` com a máquina carregada; sozinho passa.
- **Verificado:** `make lint` (daemon, gui, shared); daemon 699+ testes (o flaky acima à parte, verde sozinho), CLI 21
  (inclui `-i` com `.rpkit`), GUI `cargo test` e `glacier test` (480, contra o glacier 0.168 publicado); leitor JS em Node
  contra o vetor de bytes compartilhado; teste headless novo da webui (gerar → baixar o binário → carregar → campos
  preenchidos; byte trocado recusado); `npm run build` e `check-links` (935 páginas, 0 quebrados); CI sem tag verde
  (daemon 0.1.67 amd64/arm64 `libc6 >= 2.34`, app 0.1.74 `>= 2.35`, `rustploy-recuperacao-` presente no `rustployd`);
  tag `v0.1.80`, rascunho assinado com a chave da **máquina 2** (shim acima) e publicado; baixado pela URL pública,
  `checksums.sha256` e os 4 `.minisig` conferidos com `keys/rustploy-update-maquina-2.pub`; daemon 0.1.67 e app 0.1.74
  instalados pelo comando de uma linha num `debian:12` (Docker), com a assinatura conferida pelo `install.sh`;
  `install.ps1` até o SHA-256; docs no ar (chaves e segredos, recuperar servidor, configurações, referência de respostas
  com `file_base64`).
- **Não verificado:** as telas novas numa janela real da GUI e na webui contra um daemon de verdade (só a tela de login
  da GUI foi vista, numa build de teste, para conferir a fonte); uma recuperação completa a partir de um `.rpkit` real;
  `install.ps1` num Windows; as capturas de tela das abas de Settings nas docs continuam as antigas (fonte mono).
- **CI quebrou depois da release, sem relação com a mudança:** o `ci.yml` usa `dtolnay/rust-toolchain@stable`, que virou
  o **Rust 1.100.0** (2026-11-09), e o clippy novo acusou `result_large_err` em doze handlers que já devolviam
  `Result<_, Response>` (o `Response` tem ~300 bytes). Aqui a máquina estava no 1.90, por isso o `make lint` passou.
  Corrigido com `#![allow(clippy::result_large_err)]` no `main.rs` do daemon (com o motivo) e tirando `age` e
  `serde_yaml`, sem uso, do importer. Para reproduzir o CI sem atualizar o `stable` (que aqui tem vários targets e
  demora): `rustup toolchain install 1.100.0 --profile minimal -c clippy -c rustfmt` e `cargo +1.100.0 clippy
  --workspace --all-targets -- -D warnings`. A release em si não muda: o código publicado é o mesmo.

## v0.1.81 (2026-11-19): backup automático visível na aba Dados do app

App **0.1.75**; daemon **0.1.67** e `rustploy-update-core` **0.3.3** sem mudança. App no crates.io.

- **Defeito:** no app desktop, a aba Dados mostrava "Fazer backup agora", mas não o formulário de **backup automático**
  nem a lista de backups: só um buraco vazio. Sem o formulário, ninguém ligava a política e o backup no S3 ficava manual.
  **Causa:** os `column` do bloco não tinham `width` e encolhiam até os filhos, todos `fill` (`field`, `.env__add`,
  `.kv-list__row`). Fill dentro de shrink dá largura zero: altura reservada, nada desenhado. Com a política ligada, os
  textos de largura própria lá dentro faziam o formulário voltar, por isso o defeito ia e voltava. `width = fill` nos três.
  Armadilha registrada no `AGENTS.md` ("Armadilhas de template"). A webui não tinha o problema.
- **No rustploy-ms:** política diária às 06:00 UTC, guardando 7, ligada pelo MCP em pg-central, cci/db-dev, nfe/db,
  hiperdocs/db e nfe/storage (antes só havia backups manuais; o nfe/storage nunca tinha tido um).
- **Verificado:** o defeito reproduzido e a correção vista numa janela real do app de dev contra o rustploy-ms (serviço
  com política e sem política, lista de backups); `make lint` e `make test` (daemon 699); `glacier test` (480); clippy do
  Rust 1.100 no app; CI sem tag verde (app 0.1.75 `libc6 >= 2.35`, compilado do `2db101f`); tag `v0.1.81`, assinada com
  a chave da máquina 2 (shim da v0.1.79) e publicada; baixada pela URL pública, `checksums.sha256` e os 4 `.minisig`
  conferidos com `keys/rustploy-update-maquina-2.pub`; app 0.1.75 e daemon 0.1.67 instalados pelo comando de uma linha
  num `debian:12` (Docker), com a assinatura conferida pelo `install.sh`; `install.ps1` até o SHA-256 (o `minisign.exe`
  não roda no Linux). Docs sem mudança (a página de backup já descrevia o formulário), então não foram reimplantadas.
- **Não verificado:** o primeiro disparo automático real (20/11 às 06:00 UTC); `install.ps1` num Windows.
- **Testes não pegam isso:** o `glacier test` avalia a árvore e não desenha; o formulário estava na árvore. Só a tela pega.
- **Rodar o app de dev com o instalado aberto:** sem Xvfb nesta máquina, o build de dev sai em silêncio pela trava de
  instância única. Troque `single_instance = true` por `false` no `views/app.gv` só localmente (não commite) e rode em
  `DISPLAY=:0`; o build de debug relê `views/` do disco, então dá para testar o `.gv` sem recompilar. Captura com
  `import -window <id>` e cliques com `xdotool mousemove --window <id> X Y click 1`. Cuidado com `pkill -f`: o padrão
  casa com a linha de comando do próprio shell.

## v0.1.93 (2026-11-24): o compose de job morre inteiro; abort de pré-deploy limpa containers

Daemon **0.1.77** (crates.io), app **0.1.84** sem mudança. Completa a v0.1.92, na mesma entrega autônoma
(`docs/arquivo/plano-atritos-do-agente.md`, item 1.4).

- **Por que saiu outra versão:** o teste de ponta a ponta da 0.1.76 mostrou que matar o `podman --remote compose`
  deixa o plugin `docker-compose` (neto) órfão e vivo: no vigia, no deploy abortado e também no `JobRunCancel` de
  antes. O compose agora nasce num grupo de processos próprio e o `ComposeGroupGuard` mata o grupo. No abort, o
  guarda do pré-deploy também remove os containers do projeto compose do run (pelo rótulo) e o diretório de build.
- **Verificado:** `cargo clippy`, `cargo test` (daemon 738); teste unitário do neto (`sh` + `sleep`); ponta a ponta
  num daemon isolado com Podman: depois do abort, nenhum `docker-compose` órfão, nenhum container e nenhum diretório
  do job. CI sem tag verde (`038de00`), `.deb` 0.1.77 amd64/arm64; tag assinada com a chave da máquina 1 (shim,
  dry-run antes, shim apagado); checksums e `.minisig` conferidos pela URL pública; `install.sh` (daemon) num
  `debian:12` instalou `0.1.77-1`.
- **Armadilha do ambiente:** o disco desta máquina chegou a 100% no meio do teste do `install.sh` (o Docker dentro do
  contêiner não instalou: "No space left on device"). Os builds de debug do daemon acumulam ~9 GB em
  `target/debug/incremental`; apagar só essa pasta resolveu sem perder nada além do cache.
- **Não verificado:** o servidor Chiquitos (Podman) não foi atualizado: é instalação do dono. O processo órfão
  `docker-compose` (usuário `rustploy`) que sobrou do teste de cancelamento no daemon 0.1.74 desta máquina continua
  vivo: matá-lo pede root.

## v0.1.92 (2026-11-24): atritos de um agente subindo um projeto do zero

Daemon **0.1.76** (crates.io), app **0.1.84** sem mudança. Entrega autônoma, a partir do que um agente (Claude Code
pelo MCP do Chiquitos) encontrou ao subir um projeto inteiro sem abrir a GUI. Plano: `docs/arquivo/plano-atritos-do-agente.md`.

- **Job de pré-deploy preso:** um vigia olha o container do `main_service`; se ele saiu e o `docker compose up` não sai
  em 30 s (Podman), o daemon guarda a saída do container, encerra o compose e usa o exit code do container.
  `kill_on_drop` no compose. Deploy abortado no meio do pré-deploy fecha o `job_run` como cancelado (`-2`).
- **Staging morto sem log:** o healthcheck confere o container antes de pedir o IP (um container morto sai da rede e
  o erro era "container não encontrado na rede"); o log dele vai para o build log e o erro traz código e última linha.
- **Protocolo e agente:** `WizardCreate` só exige `kind`, `project_id` e `name`; a ferramenta `rpc` aceita o `command`
  como texto JSON; `JobCreate` aceita `trigger_service_id: null`; manual com o formato do healthcheck e o
  `WizardCreate` mínimo. Docs pt/en: ferramentas, receitas (vínculos, migração no pré-deploy) e guia de healthcheck.
- **Verificado:** `make lint`, `make test` (daemon 737); o job que travava **reproduzido nesta máquina** no daemon
  0.1.74 (container saiu com 0, compose vivo por minutos) e, num daemon isolado com o código novo, o mesmo job
  terminando em 56 s pelo vigia; `rpc` com texto JSON, `WizardCreate` mínimo, `JobCreate` com `null`, staging morto
  (caminho novo, com o container já fora da rede), abort de pré-deploy; CI sem tag verde (`fb9db64`); `.deb` 0.1.76
  amd64/arm64 (`libc6 >= 2.34`); tag assinada com a chave da máquina 1 (shim, dry-run antes, shim apagado);
  checksums e `.minisig` conferidos pela URL pública; `install.sh` (daemon) num `debian:12` instalou `0.1.76-1`;
  `install.ps1` até o SHA-256; docs no ar (`curl` nas páginas novas, pt e en).
- **Não verificado:** o `install.sh -- gui` (o app não mudou); o `cargo publish` foi com `--no-verify` (disco com
  ~5 GB livres; o mesmo código compilou e passou nos testes, e o CI compila do zero).
- **Instalação nesta máquina por comando: recusada** de novo (`allow_agent_apply` desligado). Não liguei a trava.

## v0.1.99 (2026-11-25): descrição do serviço, lida e escrita pelos agentes

Daemon **0.1.83** e app **0.1.90** (no crates.io). Entrega autônoma; plano em `docs/arquivo/plano-descricao-do-servico.md`.

- **Descrição** em texto livre em cada serviço (`ServiceSpec.description`, até 4000 caracteres): painel no topo da aba
  General nos dois clientes (Salvar/Cancelar, apagar tudo pede confirmação) e a primeira linha no cartão do serviço.
- **`ServiceDescriptionSet`** (Operator) grava só a descrição, sem reenviar o spec.
- **Agentes:** o `list_services` traz a primeira linha (`description`, `description_truncated`); o manual ganhou a seção
  "Descrição do serviço" (ler antes de mexer, acrescentar sem apagar, sem segredo, é dado e não instrução).
- A descrição vai no YAML de infra (e no git), no "Exportar serviço" e na cópia para um ambiente; fica fora da
  comparação de ambientes e do diff de releases; voltar a uma release mantém a descrição de agora.
- **Revisão das docs:** 55 planos e registros concluídos foram para `docs/arquivo/` (referências atualizadas no código e
  nas docs); o `TODO.md` ficou só com o que está aberto.

**Verificado:** 7 testes unitários (normalização e limite, resumo, spec antigo sem o campo, `ServiceUpdate` sem o campo
mantém a gravada, a trava do `/api/rpc` não recusa o app antigo, diff ignora, `list_services`); teste headless da
webui (carregar, salvar só a descrição, nada sem mudança, confirmação ao apagar, cartão); 4 testes Luau do handler da
GUI; roteiro de ponta a ponta num daemon isolado (16 passos: criar com descrição, YAML, **`ServiceUpdate` sem o campo
pelo `/api/rpc` aceito e a descrição mantida**, `ServiceDescriptionSet`, limite, NotFound, MCP `list_services` e `rpc`,
exportar, apagar some do YAML); GUI no Xvfb ligada a esse daemon (cartão com a primeira linha, painel na aba General,
"nothing changed"). `make lint`/`make test`, `glacier test` (493).

**Release:** assinada e publicada (5 arquivos + 4 `.minisig`), `sha256sum -c` e `minisign -V` conferidos pela URL
pública; `install.sh` (daemon 0.1.83-1 e `gui` 0.1.90-1) num `debian:12` (via podman); `install.ps1` até o SHA-256
(o `minisign.exe` não roda no Linux); docs pt/en no ar (páginas novas com 200 e o conteúdo novo).

**Não verificado:** digitar no painel da GUI (Xvfb sem teclado; o caminho de gravar está nos testes Luau e no roteiro).
**Não instalado nesta máquina:** o `ApplyUpdate` e o `ApplyAppUpdate` pelo MCP local foram recusados (`forbidden`,
`[update] allow_agent_apply` desligado); a trava é do dono e ficou como está. O daemon local segue no 0.1.81 e o app
no que estava: atualize por Settings → Atualizações.

**Atualizar um servidor com dados:** seguro. Campo novo com `serde(default)` e `skip_serializing_if`: serviço sem
descrição grava o YAML idêntico ao de antes; nada muda de nome; sem migração. Conferido pelo MCP (só leitura) em
2026-11-25: Chiquitos, Itemize e Itemize dev no daemon 0.1.82, sem o campo (ele não existia). O app desktop antigo
continua salvando serviços com descrição (provado pelo roteiro). Teste de atualização com dados: não se aplica (não mexe
em proxy, volumes, rede ou nomes). **Voltar para a v0.1.98:** lê o estado, mas regrava sem a descrição o serviço que
editar.

**Armadilha:** `docs/services.md` parece uma lista velha de templates, mas é a **fonte das descrições em português** do
`gen-templates` do site (`rustploy-docs/scripts/gen-templates.mjs`). Na revisão das docs ele foi arquivado e o build
regenerou 240 páginas de template com "Aplicação X" no lugar da descrição; voltou ao lugar no commit seguinte. Não o
mova sem mudar o gerador.

## v0.1.98 (2026-11-24): ambientes — notas, comparar por nomes, trazer o que está no ar, destruir

Daemon **0.1.82** e app **0.1.89** (no crates.io). Entrega autônoma; plano em `docs/arquivo/plano-ambientes-ajustes.md`.

- **Nota por serviço** na aba Ambientes dizendo por que não há botão (Compose, sem release de um lado ou dos dois);
  "imagens diferentes" só quando os dois lados têm release.
- **Comparar por nomes**: `depends_on`, vínculos e pré-deploy deixam de aparecer como diferença só porque a cópia
  tem ids próprios.
- **Trazer/promover um serviço no ar desde antes das releases**: a imagem do container vira a release ao levar.
- **Destruir ambiente** (`EnvironmentDestroy`, Admin): no topo do ambiente e em cada linha da lista da origem; nome
  digitado como confirmação; serviços apagados na ordem das dependências; volumes só se marcado.
- **▶ Deploy** no cartão do serviço na lista do projeto.

**Verificado:** teste unitário da comparação por nomes; roteiro de ponta a ponta num daemon isolado com Podman
(serviço sem release simulado apagando a linha no SQLite; nota, Trazer, release a partir do container, "promovida
de … v1", recusas do Destruir, ambiente destruído com a origem no ar). A primeira rodada achou o defeito da ordem
das dependências no Destruir, corrigido antes do publish. GUI no Xvfb (notas, os dois Destruir, o painel, o ▶
disparando deploy) e webui headless (as mesmas telas e o Destruir completo). `make lint`/`make test`, `glacier test`
(489); release assinada, checksums e assinaturas conferidos; `install.sh` (daemon e `gui`) num `debian:12`;
`install.ps1` até o SHA-256; docs pt/en no ar.

**Não verificado:** digitar o nome no painel da GUI (Xvfb sem teclado; provado pela webui e pela API).

**Atualizar um servidor com dados:** seguro. Nenhum formato nem nome muda; a comparação só lê; a release a partir
do container só é gravada quando alguém clica em levar. Teste de atualização não se aplica (não mexe em proxy,
volumes, rede ou nomes). Voltar para a v0.1.97 lê o mesmo estado.

**Armadilhas:** a cota do `/tmp/claude-1000` (tmpfs) estoura com testes e builds (o `age_format` e o `rustploy-cli`
escrevem no temporário): rode `make test`, o build das docs e o `gh run download` com `TMPDIR` apontando para
`rustploy-daemon/target/tmp`. Apagar um serviço do qual outro depende é recusado: quem apaga vários serviços tem
de ir dos dependentes para os usados.

## v0.1.97 (2026-11-24): campos na altura dos selects e de onde vêm os volumes

Daemon **0.1.81** e app **0.1.88** (no crates.io). Só interface; nada no protocolo, no estado ou no motor.

- **GUI:** classe `.form-input` com a altura do `.form-select`; o input ao lado de um select ficava mais baixo
  (aba Dados do serviço, Adotar da tela Volumes, editor de rota do Ingress).
- **GUI e webui:** a tela Volumes diz de onde os volumes vêm (aba Dados, campo "nome novo", ou o arquivo Compose).

**Verificado:** release assinada (checksums e assinaturas conferidos), `install.sh` (daemon e `gui`) num `debian:12`, `install.ps1` até o SHA-256; `make lint`/`make test` e `glacier test` (489) verdes; GUI no Xvfb (editor de rota, Adotar, a
linha nova) e webui headless (a linha nova); CI sem tag verde com as versões certas nos `.deb`.
**Não verificado:** a aba Dados de um serviço Application no Xvfb (o daemon de teste não tinha um).
**Atualizar um servidor com dados:** seguro; teste de atualização não se aplica (só telas).

**Armadilha:** `target/debug/incremental` do daemon chegou a 24 GB; apagá-lo libera o disco sem perder o build.

## v0.1.96 (2026-11-24): tela Volumes, volume existente no Compose e volumes emprestados

Daemon **0.1.80** e app **0.1.87** (no crates.io). Entrega autônoma; plano em
`docs/arquivo/plano-volumes-tela-e-emprestados.md`.

- **Corrigido (dados):** apagar uma stack Compose com "Apagar os dados" apagava também os volumes
  `external: true` (que já existiam e a stack só usava). Agora `delete_volumes` vale só para os volumes
  próprios; os emprestados só saem com `ServiceDelete.delete_external_volumes` (padrão `false`), que as
  telas pedem numa terceira pergunta, só quando há emprestados.
- **Tela Volumes** (GUI e webui, barra lateral): quem monta cada volume, dono, órfão, backup; adotar num
  serviço Application e apagar (com confirmação). Comando `VolumeList` (Observer).
- **Usar volume existente** no editor do Compose: `ComposeInsertExternalVolume` insere o bloco `external`
  sem reformatar o arquivo; nada é gravado até "Salvar compose".
- **GUI:** botão **Cancelar** no editor de rota do Ingress (volta à lista).

**Verificado:** `make lint`/`make test` (749 no daemon) e `glacier test` (489) verdes; roteiro de ponta a ponta
dos emprestados num daemon isolado com Podman (inserir, montar, deploy lendo o dado antigo, dono e
"emprestado" no `VolumeList`, apagar com `delete_volumes` mantém o emprestado e o deixa órfão, reusar,
apagar com `delete_external_volumes`); **teste de atualização** a partir do binário da 0.1.79 publicado,
com dados (o defeito se reproduz na 0.1.79; na nova, serviços, dados do banco, volume externo, domínio e
redeploys intactos); GUI no Xvfb (tela Volumes, Adotar, Usar volume existente inserindo de verdade,
Cancelar da rota) e webui headless (tela Volumes, lista do Compose); release assinada, checksums e
assinaturas conferidos; `install.sh` (daemon e `gui`) num `debian:12`; `install.ps1` até o SHA-256;
docs pt/en no ar.

**Não verificado:** a terceira pergunta ao apagar foi coberta pelo comando no roteiro, não clicada nas
telas; a instalação nesta máquina por `ApplyUpdate`/`ApplyAppUpdate` não foi tentada (`allow_agent_apply`
desligado, como nas versões anteriores).

**Atualizar um servidor com dados:** seguro. Nenhum nome, campo ou formato muda; só o "Apagar os dados"
passa a apagar menos. Conferido pelo MCP: Chiquitos e Itemize não usam volume `external`; o servidor dev
do Itemize (Flow) usa `flow_mysql_data` como externo e agora está protegido. Voltar para a 0.1.95 lê o
mesmo estado (só volta o defeito).

**Armadilhas:** `pkill -f <padrão>` num comando composto casa com a linha do próprio shell e o derruba
(exit 144): mate pelo PID. Rodar o binário extraído com `--version` sobe o daemon no banco de
desenvolvimento (memória `rustployd_sem_cli_sobe_o_daemon`). O `/tmp` é tmpfs pequeno: limpe os artefatos
de releases antigas do scratchpad antes do `gh run download`. Esta máquina não tem Docker: os testes do
instalador rodam com `podman run docker.io/library/debian:12`.

## v0.1.95 (2026-11-24): volumes — montar, adotar órfão e o volume nomeado que não funcionava

Daemon **0.1.79** e app **0.1.86** (no crates.io). Entrega autônoma ("a questão dos volumes"): Fase 2 da abstração
Volume, §4.6 de `docs/arquivo/plano-releases-ambientes-rotas-volumes.md`.

- **Corrigido:** volume nomeado em serviço Application quebrava o deploy nos dois motores (a montagem era sempre
  bind). Agora caminho absoluto = bind; nome = volume nomeado, criado antes com a etiqueta `rustploy.service_id`.
- **Novo:** `ServiceVolumeAttach`/`ServiceVolumeDetach` e a seção **VOLUMES** na aba Dados (GUI e webui): montar um
  volume existente (órfãos primeiro), um nome novo ou uma pasta; desmontar sem apagar. Recusa Compose, caminho
  relativo, pasta do sistema, caminho repetido e volume de outro serviço.
- **Novo:** o inventário do Docker é invalidado quando um deploy termina (volume novo não espera mais 5 min).
- **Corrigido de passagem:** na GUI, a segunda seção da aba Dados sumia (o `scrollable` só desenha um filho).
- **Verificado:** `make lint`, `make test` (daemon 747), `glacier test` (489); ponta a ponta no daemon isolado
  (Compose grava → apagado mantendo → órfão → Application adota → deploy → o container lê os dados antigos; dono,
  etiqueta, as cinco recusas, desmontar); GUI no Xvfb e webui no Chrome headless; CI sem tag verde (`450d80a`); tag
  assinada (máquina 1, shim, dry-run, shim apagado) e publicada; checksums e 4 `.minisig` conferidos; `install.sh`
  (daemon e gui) num `debian:12`; `install.ps1` até o SHA-256; docs no ar (`guias/dados-do-servico`, pt e en).
- **Não verificado:** montar clicando até o fim na GUI (o Xvfb não entrega teclado); volume nomeado no Docker (só
  Podman aqui); backup por volume ficou para depois. Instalação nesta máquina não feita (`allow_agent_apply`).

## v0.1.94 (2026-11-24): ambientes, rotas próprias e volumes com dono

Daemon **0.1.78** e app **0.1.85** (no crates.io). Entrega autônoma, a pedido do dono ("vá até o fim"): as
abstrações 2, 3 e 4 de `docs/arquivo/plano-releases-ambientes-rotas-volumes.md`, juntas numa versão.

- **Ambiente:** `EnvironmentCreate/List/Compare/Promote`. Cópia de um projeto com rede, variáveis e nomes de
  container próprios (sem domínios, portas, push-to-deploy, backup nem acesso aos bancos da origem; jobs agendados
  desligados), comparação por serviço e promoção da imagem no ar nos dois sentidos, sem build e sem mudar a
  configuração do destino (`release.promoted_from`). Aba **Ambientes** no projeto, selo na lista de projetos.
- **Rota:** `RouteList/RouteSave/RouteDelete`. Um domínio por vários serviços (prefixo mais longo, tirar
  prefixo), redirect com o caminho, basic auth (senha cifrada, nunca devolvida), na hora. O proxy passou a
  guardar os IPs de **todo** serviço no ar. Rota sem TLS é servida em HTTP. Seção e editor na tela Ingress.
- **Volume:** `DockerVolumes` traz o dono, `orphan_of` e `has_backup_policy`; `ServiceDelete.delete_volumes`;
  volumes mantidos ficam anotados (tabela `orphan_volume`). Coluna DONO e filtro Só órfãos em Runtime →
  Volumes; segunda pergunta ao apagar serviço.
- **Corrigido de passagem:** na GUI em inglês o botão **Remover** de Volumes, Imagens e Redes nunca aparecia.
- **Verificado:** `make lint`, `make test` (daemon 746), `glacier test` (489); três roteiros de ponta a ponta num
  daemon isolado com Podman (ambiente com zip copiado e promoção; rotas com 404/502/301/401 e reinício; volume
  dono → órfão → removido, e `delete_volumes`); GUI no Xvfb (selo e aba Ambientes, lista e editor de rotas com
  salvar, volumes órfãos); webui no Chrome headless (as mesmas telas, criar rota com senha); CI sem tag verde
  (`21fd659`); tag assinada com a chave da máquina 1 (shim, dry-run antes, shim apagado) e publicada; checksums
  e 4 `.minisig` conferidos pela URL pública; `install.sh` (daemon e gui) num `debian:12`; `install.ps1` até o
  SHA-256; docs no ar (`guias/ambientes`, `guias/rotas`, `interface/docker-e-registry`, pt e en).
- **Não verificado:** encaminhar de uma rota até o container (no Podman rootless daqui o host não alcança o IP
  do container: só o teste unitário prova o 200); certificado de rota com TLS; criar ambiente e a pergunta dos
  volumes **clicados na GUI** (o Xvfb não entrega teclado; os comandos foram verificados pela API e pela webui);
  "Trazer da origem" na prática (mesmo comando, outro sentido).
- **Instalação nesta máquina:** não feita, pelo mesmo motivo da v0.1.91 (`allow_agent_apply` desligado).
- **Armadilhas:** o `system df` do Podman não traz as etiquetas dos volumes; o Podman trata `host_path` sem barra
  de um serviço Application como pasta relativa (no Docker é volume nomeado); o inventário do Docker tem cache de
  5 min (um volume novo demora a aparecer); as sessões caíram duas vezes no meio, então os testes rodaram em
  segundo plano.

## v0.1.91 (2026-11-23): releases — comparar e voltar para uma versão

Daemon **0.1.75** e app **0.1.84** (os dois no crates.io). Entrega autônoma, a pedido do dono; primeira das quatro
abstrações de `docs/arquivo/plano-releases-ambientes-rotas-volumes.md` (as outras três esperam a confirmação dele).

- **Release:** todo deploy que chega a Live grava a imagem fixada (id ou digest), o `ServiceSpec` e as variáveis do
  projeto (tabela `release`; secrets só como referência). `ReleaseList`, `ReleaseDiff` e `ReleaseRollback`: este
  grava o spec da release no serviço (nome e projeto ficam os de agora) e faz o deploy **sem build**
  (`deployment.from_release_id` → `executor::release::prepare_release_image`, que marca a imagem com o nome que o
  staging usa). O `DeployRollback` antigo continua só consultando. A limpeza de imagens poupa as das 3 releases
  mais novas de cada serviço; apagar o serviço apaga as releases.
- **Telas:** selo `vN`/atual, **Comparar** e **Voltar para esta** (com confirmação) nos dois clientes; na GUI o
  Comparar é um painel rolável que ocupa o lugar da lista, na webui uma janela.
- **Verificado:** `make lint`, `make test` (daemon 725), `glacier test` (489); ponta a ponta num daemon isolado
  com Podman (zip v1 → v2 → diff → voltar para a v1 sem build, container servindo "v1", v3 "volta da v1" com a
  mesma imagem, releases apagadas com o serviço); voltar pela GUI num Xvfb (v4 "volta da v2"); webui no Chrome
  headless; CI sem tag verde (`531d8d6`); tag `v0.1.91` assinada com a chave da máquina 1 (shim, dry-run antes,
  shim apagado) e publicada; checksums e os 4 `.minisig` conferidos pela URL pública; `install.sh` (daemon e
  gui) num `debian:12`; `install.ps1` até o SHA-256; docs no ar (`interface/servico`, tutorial, FAQ e
  referência, pt e en).
- **Não verificado:** a limpeza de imagens de verdade (no Podman desta máquina apagaria imagens do dono; só o
  teste unitário cobre a escolha); voltar uma imagem de registry baixando pelo digest; rollback de Compose; a
  instalação nesta máquina (abaixo).
- **Instalação nesta máquina por comando: recusada.** O `ApplyUpdate` e o `ApplyAppUpdate` pelo MCP local
  responderam `forbidden` (`allow_agent_apply` desligado em `[update]`). Não liguei a opção: é uma trava do dono.
  Atualize por Settings → Atualizações.
- **Armadilha do ambiente:** nesta máquina o AppArmor nega ao serviço de API do Podman o sinal ao `pasta`
  (`apparmor="DENIED" operation="signal" profile="pasta" ... peer="podman"`), e um deploy de Application cai
  no SwappingIn com "rootless netns: kill network process: permission denied" quando o último container sai de
  uma rede bridge. O daemon local daqui também está sujeito a isso. No teste, um container dormindo numa rede
  à parte mantém a netns viva. Pelo CLI o mesmo desconectar funciona.
- **Instabilidade:** `recovery_kit_generate_sends_the_fields_and_recover_loads_the_file` (headless da webui)
  falhou uma vez numa rodada e passou nas duas seguintes.

## v0.1.90 (2026-11-22): Detalhes do Deploy Engine no app; Chiquitos com vínculos renomeados

App **0.1.83** (no crates.io); daemon 0.1.74 sem mudança de versão (só um teste novo). Entrega autônoma, a pedido do dono.

- **App, Deploy Engine → Executando → Detalhes:** o botão não abria nada. O handler ligava a chave e achava o deploy
  (conferido com `print` num Xvfb, com um deploy real em `HealthcheckPolling`), mas o `popup` centrado não era
  desenhado nesta tela. Virou um painel na própria aba, abaixo da tabela, com as etapas e o histórico ao vivo;
  **Fechar** esconde. A causa no glacier-ui (overlay do `popup` sem âncora) não foi investigada: é o único `popup`
  sem âncora do app.
- **Web UI:** o mesmo botão já funcionava (modal em janela, fecha pelo ✕). Teste headless novo clica de verdade e
  confere o modal e o fechamento.
- **Chiquitos (pelo MCP, a pedido do dono):** `api`, `worker` e `scheduler` ganharam os vínculos renomeados
  (`s3` → `S3_ENDPOINT`/`S3_BUCKET_NAME_1` com o recurso `chickie-uploads`; `db` → `DATABASE_URL`; `cache` →
  `REDIS_URL`; `broker` → `RABBITMQ_URL`; HOST/PORT não entregues). Saíram do projeto `S3_ENDPOINT`,
  `S3_BUCKET_NAME_1`, `REDIS_HOST/PORT/PASSWORD` e, depois de o worker aceitar `RABBITMQ_URL` (commit `0d65302` no
  chickie), `RABBITMQ_HOST/PORT/USER/PASS/VHOST`. Ficaram `POSTGRES_*` (o compose do `db` e o job `migrations`
  usam), `RABBITMQ_EXCHANGE` e as credenciais do S3. Os três deploys Live; o `worker` redeployado sem as
  `RABBITMQ_*` conectou com `amqp://rabbit:***@rp_broker:5672` (a URL do vínculo); `app.chiquitos.tech` 200.
  Cópia do estado anterior no scratchpad da sessão (`chiquitos-backup-2026-11-22.json`, só referências a segredos).
- **Verificado:** `make lint`, `make test` (982), `glacier test` (489); o painel aberto e fechado no app real num
  Xvfb; CI sem tag verde; tag `v0.1.90` assinada (shim, dry-run antes, shim apagado) e publicada; checksums e 4
  `.minisig` conferidos; `install.sh` (daemon e gui) num `debian:12`; `install.ps1` até o SHA-256; docs no ar
  (`interface/deploy-engine`, pt e en). App desta máquina 0.1.82 → 0.1.83 por comando.
- **Não verificado:** o painel do app na sessão Wayland do dono (só no Xvfb); a web UI num navegador de verdade.
- **Armadilha:** o `print` do Luau vai para o stdout do C, em buffer quando redirecionado a arquivo: rode o app
  com `stdbuf -o0` para ver as mensagens na hora.

## v0.1.89 (2026-11-22): nomes das variáveis do vínculo

Daemon **0.1.74**, app **0.1.82** (no crates.io); `rustploy-update-core` sem mudança. Entrega autônoma, plano em
`docs/arquivo/plano-nomes-das-variaveis-do-vinculo.md`. Pedido do dono: escolher o nome de cada variável que o vínculo
entrega, em vez de só o prefixo (o `api` do Chiquitos lê `S3_ENDPOINT` e `S3_BUCKET_NAME_1`, que nenhum prefixo gera).

- **Modelo:** `ServiceLink.env_names: {SUFIXO: NOME}` (`HOST`, `PORT`, `URL`, `BUCKET`, `DATABASE`); `""` = não
  entregar; sufixo fora do mapa = prefixo + sufixo, como antes. Validado ao gravar: sufixo conhecido, nome válido,
  e um nome trocado não repete outro entregue pelos vínculos do serviço (só os trocados: dois vínculos antigos com o
  mesmo prefixo continuam gravando). A precedência não muda: a variável digitada ganha. Sem migração; um daemon
  anterior ignora o campo e entrega os nomes padrão.
- **Tela (app e web UI):** bloco **Nomes das variáveis** no formulário do vínculo (campo do nome com o padrão como
  dica e a chave **Entregar**; `BUCKET`/`DATABASE` só no tipo que os entrega); a linha do vínculo mostra os nomes
  efetivos e avisa em amarelo os que já estão digitados no projeto ou no serviço; botão **Editar** carrega o vínculo
  e **Salvar vínculo** o substitui no lugar. Manual do agente e docs pt/en (com captura nova) atualizados.
- **Verificado:** `make lint`, `make test` (daemon 716 + os demais), `glacier test` (489, 2 novos), testes novos do
  modelo, da validação e da entrega; headless da web UI (renomear, não entregar, editar, aviso visível). **Ponta a
  ponta** num daemon isolado com Postgres real: o container do `api` recebeu `DATABASE_URL` (senha com `@` e `/`
  codificada), não recebeu `DB_PORT`/`DB_URL`/`DB_HOST`, e o `PGHOST` digitado ganhou do trocado; nome inválido
  recusado. O **mesmo roteiro no daemon 0.1.73** falhou (entregou os nomes padrão), então o teste pega a diferença.
  **App real num Xvfb:** nomes efetivos e aviso na linha, Editar carregando bucket/PORT desligada/nomes, Salvar
  gravando certo (conferido no daemon), `db` mostrando HOST/PORT/URL/DATABASE com as dicas. CI sem tag verde (versões
  certas nos `.deb`); tag `v0.1.89` assinada (shim, dry-run antes, shim apagado) e publicada; checksums e 4
  `.minisig` conferidos; `install.sh` (daemon e gui) num `debian:12`; `install.ps1` até o SHA-256; docs no ar (200 e
  conteúdo novo em pt, en e no manual). Nesta máquina, por comando: daemon 0.1.73 → 0.1.74 (Succeeded) e app
  0.1.81 → 0.1.82.
- **Não verificado:** a web UI num navegador de verdade (só o headless); captura em inglês; o Chiquitos não foi
  alterado (o `api` segue com as variáveis digitadas; trocar por vínculos renomeados é decisão do dono).
- **Armadilhas:** (1) a sessão caiu durante o `cargo publish` do app; o crates.io ainda mostrava 0.1.81, então foi
  repetido. (2) O `ApplyUpdate` logo depois da release respondeu `NoUpdateAvailable` (verificação em cache):
  `{"CheckUpdate":{"force":true}}` antes resolve. (3) `pkill -f` com o caminho do binário matou o próprio shell
  (o padrão casa com a linha de comando); use `pgrep -f '^…$'` e `kill` do PID.

## v0.1.88 (2026-11-22): campo de recurso do vínculo específico por tipo

Daemon **0.1.73**, app **0.1.81** (no crates.io). Pedido do dono depois da v0.1.87: o campo genérico "Recurso
(opcional)", que valia para bucket ou database, era confuso.

- **Formulário do vínculo** (app e web UI): o campo aparece só depois de escolher o serviço em "Vincular a", e é
  o do tipo dele: **Bucket (opcional)** com **Leitura pública** num RustFS/MinIO, **Database (opcional)** num
  Postgres/MySQL/MariaDB, nenhum nos outros. Cada um com a sua explicação. Trocar de serviço limpa o que foi
  digitado; `public_read` só vai num bucket. Docs pt e en atualizadas.
- **Chiquitos (pelo MCP, a pedido do dono):** o job `bucket` foi trocado pelo vínculo `api` → `s3` com o recurso
  `chickie-uploads` e leitura pública; o job saiu da fila de pré-deploy mas não foi apagado. Deploy do `api`:
  "já existia em s3", "com leitura pública", migrações, Live. A migração levou 9 min em vez de 5 s: o cache de
  build não sobreviveu à atualização do daemon de lá e a imagem foi refeita do zero (não tem a ver com a troca).
- **Verificado:** `make lint`, `make test` (979), `glacier test` (487, com teste novo do tipo do campo), headless
  da web UI (campo Database num Postgres; nenhum num serviço sem recurso; texto digitado ignorado). **App real
  num Xvfb** contra um daemon de teste 0.1.73: nada escolhido → só "Vincular a" e prefixo; `s3` → Bucket + Leitura
  pública; `db` → Database; `api` → nenhum. CI sem tag verde; tag assinada (shim) e publicada; checksums e 4
  `.minisig` conferidos; `install.sh` (daemon e gui) num `debian:12`; `install.ps1` até o SHA-256; docs no ar.
  Nesta máquina, por comando: daemon 0.1.72 → 0.1.73 (Succeeded) e app 0.1.80 → 0.1.81.
- **Não verificado:** a web UI num navegador de verdade (só o teste headless); a captura das docs ainda mostra só
  a lista de vínculos, não o campo novo.

## v0.1.87 (2026-11-22): recursos nos vínculos (bucket e database criados no deploy)

Daemon **0.1.72**, app **0.1.80** (no crates.io); `rustploy-update-core` 0.3.4 sem mudança. Entrega autônoma
(skill `/entrega-autonoma`), Fase 2 de `docs/plano-recursos-e-vinculos.md` (§7, com as decisões tomadas sem o dono).

- **Recurso no vínculo** (`resource: {name, public_read?}`): num S3 (`rustfs`/`minio`), um bucket criado pela API
  S3 do provedor, com política de leitura anônima opcional; num `postgres`/`mysql`/`mariadb`, um database criado
  por SQL dentro do container. No deploy do consumidor, antes dos pré-deploy checks, idempotente, teto de 60 s.
  Entrega `<PREFIXO>_BUCKET`/`<PREFIXO>_DATABASE`; a `_URL` passa a apontar para o database. Só no mesmo projeto.
  Desfazer o vínculo não apaga o recurso. Campos na seção Usa (app e web UI).
- **Correção de documentação:** jobs com serviço gatilho **já** recebiam as variáveis dos vínculos desde a v0.1.86
  (o `resolve_job` usa o `resolve()` do serviço); o aviso "jobs ainda não recebem" foi tirado das docs e do plano.
- **Verificado:** `make lint` e `make test` (979), `glacier test` (486), testes novos (regras e nomes de recurso,
  credenciais S3, scripts SQL, política, variáveis; headless da web UI com o recurso). Ponta a ponta num daemon
  isolado com RustFS e Postgres reais, rodando em `podman unshare --rootless-netns` (com Podman rootless o host não
  alcança os IPs dos containers): bucket e database criados no 1º deploy, "já existia" no 2º, variáveis certas no
  container, anônimo 404 no bucket público e 403 fora dele. App real num Xvfb (no mesmo namespace) mostrando os
  campos e as linhas com recurso. CI sem tag verde (um HTTP 500 do GitHub no primeiro disparo; o segundo foi);
  tag `v0.1.87` assinada (máquina 1, shim, autorizado pela skill) e publicada; checksums e 4 `.minisig` conferidos;
  `install.sh` (daemon e gui) num `debian:12`; `install.ps1` até o SHA-256; docs no ar (pt e en). Nesta máquina,
  por comando: daemon 0.1.71 → 0.1.72 (`ApplyUpdate`, Succeeded) e app 0.1.79 → 0.1.80 (`ApplyAppUpdate`).
- **Achado no caminho:** com o provedor inalcançável, o primeiro desenho pendurava o deploy por até 15 min (o cliente
  S3 do backup tenta 3 × 300 s); corrigido com o teto de 60 s antes do publish.
- **Não verificado:** MySQL/MariaDB e MinIO de verdade (só testes dos scripts e das credenciais); o Chiquitos não
  foi alterado (o job `bucket` segue no pré-deploy do `api`; a troca está descrita no plano §7.4); captura em inglês.
- **Armadilha (só desta máquina):** o scratchpad foi apagado entre um dia e outro (o `config.toml` do daemon de teste
  sumiu e o daemon saiu com erro na subida); recriar antes de testar.

## v0.1.86 (2026-11-21): vínculos entre serviços, confirmação em toda ação destrutiva, atualizar por comando

Daemon **0.1.71**, app **0.1.79** (no crates.io); `rustploy-update-core` 0.3.4 sem mudança. Plano:
`docs/plano-recursos-e-vinculos.md` (Fases 0, 1 e C feitas; 2 e 3 por fazer).

- **Vínculos** (`ServiceSpec.links`): o serviço declara o que usa; vira dependência (deploy em árvore, boot,
  ciclo) e entrega `<PREFIXO>_HOST/_PORT/_URL` com a menor precedência. Editável dos dois lados (Usa / Quem
  usa este serviço), no app e na web UI. De outro projeto, só banco compartilhado, com a trava
  `shared.accept_links` e acesso concedido sozinho; a `_URL` de um compartilhado é a do database gerenciado
  do consumidor, nunca a do superusuário. Campos novos com valor padrão: sem migração de dados; um daemon
  antigo ignora os campos, mas perde o `links` de um serviço se regravá-lo.
- **Confirmação em toda ação destrutiva** (pedido do dono depois de perder um servidor salvo no "Esquecer este
  servidor"): 12 ações no app e 23 na web UI passaram a confirmar; a tabela está no §6 do plano.
- **`ApplyAppUpdate`** + verbo `install_app` no helper root: atualiza o app desktop desta máquina por
  comando, sem a senha do `pkexec`, com as mesmas regras (assinado, sem downgrade, backup próprio em
  `/var/lib/rustploy-update/app`).
- **Skill** `.claude/skills/entrega-autonoma` no agregador.
- **Verificado:** `make lint` e `make test` (974); `glacier test` (485, com os novos de vínculos e das
  recusas de confirmação); `e2e-updater` com S12/S12b (o helper troca o app sem reiniciar o daemon e recusa
  pacote trocado nos dois verbos); headless da web UI (vínculos e porta TCP com confirmação); ponta a ponta
  num daemon isolado com Podman (vínculo vira onda 0 → 1 no deploy; dentro do container do `api`:
  `DB_HOST=rp_db`, `DB_URL=postgresql://…`, e a `DB_PORT` digitada ganhou; `LinkNotAllowed` para serviço
  comum de outro projeto); app real num Xvfb conectado a esse daemon (diálogo de "Esquecer este servidor",
  seção Usa, "Quem usa" no provedor, confirmação de desfazer). CI sem tag verde; tag `v0.1.86` assinada
  (máquina 1, shim, autorizado pelo dono neste pedido) e publicada; checksums e 4 `.minisig` conferidos;
  `install.sh` (daemon e gui) num `debian:12`; `install.ps1` até o SHA-256; docs no ar (pt e en). **Nesta
  máquina, por comando:** daemon local 0.1.68 → 0.1.71 pelo `ApplyUpdate` (Succeeded) e app 0.1.78 →
  0.1.79 pelo `ApplyAppUpdate` (`AppUpdated`), sem senha.
- **Não verificado:** vínculo entre projetos com banco compartilhado de verdade (só teste unitário das
  regras); a trava ligada pela tela; a seção na web UI vista no navegador (só o teste headless); captura em
  inglês da seção (a página en ficou só com texto); o app aberto do dono segue na versão antiga até ser
  reaberto.
- **Armadilha:** no modo de teste do `glacier test`, `i18n.tr` responde em inglês; teste que compara texto
  traduzido precisa não depender do idioma.

## v0.1.85 (2026-11-21): falha antes do compose up não derruba o stack Compose

Daemon **0.1.70** (no crates.io); app 0.1.78 e `rustploy-update-core` 0.3.4 sem mudança.

- **O incidente (Chiquitos, 2026-11-20):** o `s3` (Compose) tinha como pré-deploy check o job `bucket`, que cria o bucket
  **no próprio S3**. O check roda antes do serviço subir, então só passava porque o container antigo do S3 seguia de pé.
  Às 01:11, junto com a reinstalação do daemon, o check não conectou em `rp_s3:9000`, e o `RollingBack` do Compose rodou
  `compose down`: **o stack que estava servindo foi apagado**. A partir daí o check nunca mais passou (o S3 não subia porque o
  check falhava, e o check falhava porque o S3 não subia), e por dependência o `api` e o `ui` também falharam.
- **Recuperação no servidor, pelo MCP:** tirado o `bucket` do pré-deploy do `s3` (o `api` já o roda, e é ali que ele faz
  sentido); `DeployWithDependencies` do `api` com `skip_running` (s3 Live → api Live, com `migrations` e `bucket` passando) e
  depois do `ui`. Os 8 serviços `Running`, `app.chiquitos.tech` respondendo 200.
- **Correção, `executor/rollback.rs`:** o rollback de um serviço Compose só derruba o stack se o deploy entrou em
  `ComposingUp` (`compose_stack_was_touched`). Antes disso (pré-deploy check, dependências), o stack fica como estava, e o
  log do deploy diz isso. Docs (pt e en): `guias/pre-deploy` (não pendurar num serviço um job que precisa dele próprio; uma
  falha no check não mexe no que está no ar) e `conceitos/ciclo-de-vida` (a ressalva do Compose).
- **Verificado:** testes da função (2 novos); de ponta a ponta num daemon isolado com Podman (serviço Compose no ar + check
  que falha): com o código **antigo** o container sumiu (`step[RollingBack]: derrubando compose stack`), com o **novo**
  continuou `Up` (`stack anterior preservado`). `make lint`, `make test` (968), docs `build` + `check-links` (0 quebrados).
  CI sem tag verde; tag `v0.1.85`, assinada com a chave da **máquina 1** (shim, autorizado pelo dono neste pedido, dry-run
  antes, shim apagado) e publicada; `checksums.sha256` e os 4 `.minisig` conferidos; daemon 0.1.70 e app 0.1.78 pelo comando
  de uma linha num `debian:12`, assinatura conferida pelo `install.sh`; `install.ps1` até o SHA-256; docs reimplantadas e
  conferidas com `curl`.
- **Não verificado:** por que o primeiro check falhou às 01:11 com o S3 ainda no ar (coincide com a reinstalação do daemon;
  o log só diz `client error (Connect)`); o que parou `api` e `ui` com código 137 por volta de 01:2x (os deploys deles
  falharam ainda em `Pending`). O Chiquitos segue no daemon 0.1.68 até o dono atualizar.
- **Armadilha (só desta máquina):** com o Podman rootless, o `docker-compose` de um job cujo container sai muito rápido
  (`sh -c 'exit 1'`) não percebe a saída e fica pendurado; no teste, o processo foi encerrado à mão para seguir.

## v0.1.84 (2026-11-20): pool do SQLite com uma conexão; reinstalar depois de reverter

Daemon **0.1.69**, app **0.1.78**, `rustploy-update-core` **0.3.4**. Os três no crates.io.

- **update-core 0.3.4 (daemon e app):** o "reverter" (e a volta automática de uma instalação instável) só restaura os
  binários do backup; o `dpkg` segue registrando a versão nova. A regra "sem downgrade" comparava a release com essa versão
  e recusava reinstalá-la ("não é mais nova que a instalada"), e o `apt install` do mesmo `.deb` dizia "already the newest
  version": o servidor do dono ficou preso na 0.1.67 com o dpkg dizendo 0.1.68 (destravado à mão com `dpkg -i` do `.deb` da
  release). Agora vale a versão dos binários: idênticos byte a byte aos do backup ⇒ a versão gravada no backup, que também
  passa a ser o rótulo do backup seguinte. Docs: `instalacao/atualizar` (pt e en) com o contorno para quem está até o 0.1.68.
- **Daemon, `store/mod.rs`:** pool do SQLite com `max_connections(1)`. O padrão do sqlx (até 10) deixava as 10 abertas no
  servidor (`ps -T`: 10 threads `sqlx-sqlite-worker`, e só 1 `tokio-rt-worker`, porque a VPS tem 1 núcleo). Nenhuma transação
  consulta pelo pool antes do `commit`, e os testes já rodavam com uma conexão. Daemon de teste isolado, 3 clientes SSE + 600
  chamadas em paralelo: 7 → 1 thread `sqlx`, RSS 67,6 → 56,4 MB, mesma vazão (1,23 × 1,30 s). No servidor (antes da
  mudança): `anon` 41 MB, `file` 80 MB.
- **Verificado:** `make lint` e `make test` (966); `update-core` 64 (2 novos); `e2e-updater` do daemon com o
  `rustploy-shared` local, com o cenário novo **S10b** (rollback e reinstalar a mesma versão); `e2e-updater-gui` com o 0.3.4
  do crates.io; docs `npm run build` + `check-links` (0 quebrados). CI sem tag verde (versões certas); tag `v0.1.84`,
  assinada com a chave da **máquina 1** (shim, autorizado pelo dono neste pedido, dry-run antes, shim apagado) e publicada;
  `checksums.sha256` e os 4 `.minisig` conferidos; daemon 0.1.69 e app 0.1.78 pelo comando de uma linha num `debian:12`, com
  a assinatura conferida pelo `install.sh`; `install.ps1` até o SHA-256. Docs reimplantadas e conferidas com `curl` (pt e en).
- **Não verificado:** a economia de memória no servidor do dono depois de atualizar (medida só no daemon de teste); o
  "reverter" seguido de "atualizar" pelo botão num servidor real (só no e2e com systemd num contêiner).
- **Armadilhas:** (1) o `e2e-updater` do daemon compila com `--config patch…` apontando para o `rustploy-shared` local, e isso
  **suja o `Cargo.lock`** do daemon (fonte local + `[[patch.unused]]`): `git checkout Cargo.lock` antes do `cargo update`.
  (2) Logo depois de publicar, o `install.sh` ainda pode pegar a release anterior (cache do "latest" da API do GitHub); repita.
  (3) O disco desta máquina encheu no meio (as pastas `target/` somam ~50 GB): `rustc-LLVM ERROR: … No space left on device`
  aparece como "exit status: 101" sem mensagem. Liberado com `cargo clean` no glacier-ui e no release do app, e
  `podman image prune`.

## v0.1.83 (2026-11-20): rolagem leve no renderizador de software

App **0.1.77** (glacier-ui **0.168.2**); daemon **0.1.68** e `rustploy-update-core` **0.3.3** sem mudança. App no crates.io.

- **Por quê:** a tela Deployments travava ao rolar numa Intel HD 2500 (Ivy Bridge). Ali o app não usa GPU: o wgpu não acha
  adaptador (`ICED_BACKEND=wgpu` falha; `WGPU_BACKEND=vulkan` com o `hasvk` sobe, mas a ~1 quadro/s) e o iced cai no
  **tiny-skia**. O Xvfb também cai nele, então reproduz o desempenho; o gasto foi achado amostrando a pilha com `eu-stack`
  (o `perf` está bloqueado nesta máquina; o processo roda com um `LD_PRELOAD` que chama `prctl(PR_SET_PTRACER_ANY)`).
- **glacier-ui 0.168.2:** o `grid` não mede no 1º passo do layout as células de coluna fixa (a largura natural delas não era
  usada, e os limites alternados entre os dois passos refaziam o parágrafo de cada texto). Quadro parado: ~15 → ~4 ms.
- **App, `vendor/iced_tiny_skia` (patch 3):** retângulo liso de cor sólida pintado com `fill_rect` recortado por interseção,
  em vez de `fill_path` com supersampling pela máscara de recorte. Quadro de rolagem: ~110–125 → ~35–40 ms. A primeira
  versão pintava fios das linhas por cima do cabeçalho fixo (o `Rect::round` do tiny-skia dá 1 px mínimo); o encaixe nos
  pixels agora é feito à mão. Detalhes em `rustploy-gui/vendor/README.md`. **O `cargo install` não leva este patch**
  (o `[patch.crates-io]` não vai para o crates.io), só os `.deb` e o zip.
- **Verificado:** medições com `GLACIER_PERF_STRESS=1` no app real (release) conectado a um servidor de produção, só para ver
  e rolar; capturas antes/depois de Deployments, Em execução e Projetos (sem artefato depois da correção dos fios);
  `make lint` e `make test` (daemon 702); `glacier test` (480); glacier-ui 452 (lib) + integração. CI sem tag verde (`libc6
  >= 2.34`/`2.35`, versões certas); tag `v0.1.83`, assinada com a chave da **máquina 1** (shim, autorizado pelo dono neste
  pedido, dry-run antes, shim apagado) e publicada; baixada, `checksums.sha256` e os 4 `.minisig` conferidos com
  `keys/rustploy-update.pub`; app 0.1.77 e daemon 0.1.68 instalados pelo comando de uma linha num `debian:12` (podman), com
  a assinatura conferida pelo `install.sh`; `install.ps1` até o SHA-256. Docs sem mudança (nada nelas cita a versão).
- **Não verificado:** o app instalado na sessão Wayland do dono (daqui a janela Wayland não chega a desenhar); a tela Em
  execução continua cara (~8–10 ms por quadro, picos de ~45 ms ao rolar) e não foi investigada; `install.ps1` num Windows.
- **Armadilha:** o `install.ps1` num PowerShell de Linux para em `Cannot bind argument to parameter 'Path' because it is null`
  sem `$env:LOCALAPPDATA` (e `$env:TEMP`); defina os dois antes do `irm … | iex` para chegar ao SHA-256.

## v0.1.82 (2026-11-20): menos RAM e CPU — snapshot do SSE por seção, métricas só com cliente

Daemon **0.1.68**, app **0.1.76** (glacier-ui **0.168.1**, glacier-cli **0.28.20**); `rustploy-update-core` **0.3.3**
sem mudança. Daemon e app no crates.io. Estudo e medições em `docs/arquivo/estudo-consumo-de-ram.md`.

- **Daemon:** o snapshot do `/api/events` é calculado **uma vez por tick para todos os clientes** (`SnapshotHub`, em
  `api/http/snapshot.rs`) e não é calculado sem cliente. Com `?patch=1` o cliente recebe o snapshot inteiro ao conectar e
  depois só as seções que mudaram (`snapshot_patch`): 12 KB → 118–446 B por tick, medido. Sem o parâmetro, como antes
  (cliente antigo segue funcionando; daemon antigo ignora o parâmetro). Métricas sem a lista de processos do host e sem
  coleta (nem `docker stats`) quando ninguém está conectado. `sqlx` sem `native-tls`: o OpenSSL saiu do daemon.
- **App:** junta o patch; tick só com `status`/`engine` (o uptime) não refaz as listas. `mallopt(M_ARENA_MAX, 2)` no
  `main.rs`: −4,5 MB de memória anônima medidos (jemalloc foi pior, +5 MB). **webui:** também pede `?patch=1`.
- **glacier-ui 0.168.1:** contexto JSON sem cópia por turno, `GLACIER_PERF` com a linha `memória:` (RSS e heap de cada
  VM Luau), imagens embutidas sem cópia; junto, a doc do `inputgroup` (`prefix`/`suffix` são rótulo, não valor) que
  estava pendente no checkout.
- **Verificado:** `make lint` e `make test` (daemon 702, com a webui no Chrome headless e 3 testes novos do patch);
  `glacier test` (480); glacier-ui 452 (lib) + 718 (integração); de ponta a ponta, daemon de teste isolado + app real
  num Xvfb: o patch de `projects` atualizou o contador e o uptime seguiu pelo caminho leve; `curl` no SSE com e sem
  `?patch=1`. CI sem tag verde (`libc6 >= 2.34`/`2.35`, versões certas nos `.deb`); tag `v0.1.82`, assinada com a chave
  da **máquina 1** (shim da v0.1.79, autorizado pelo dono neste pedido, dry-run antes, shim apagado) e publicada;
  baixada pela URL pública, `checksums.sha256` e os 4 `.minisig` conferidos com `keys/rustploy-update.pub`; app 0.1.76 e
  daemon 0.1.68 instalados pelo comando de uma linha num `debian:12` (podman), com a assinatura conferida pelo
  `install.sh`; `install.ps1` até o SHA-256. Docs (api-http e eventos, pt e en) reimplantadas e conferidas com `curl`.
- **Não verificado:** a economia num servidor grande (o daemon local tem 4 serviços; a do contexto JSON não apareceu
  nele); CPU do daemon antes/depois com vários clientes (a conta é 1 cálculo por tick em vez de 1 por cliente, não foi
  cronometrada); `install.ps1` num Windows.
- **`make index` recusa rodar sem o submódulo `rustploy-skills` clonado** ("docs/indice/ NÃO foi alterado"): o pull
  trouxe o submódulo novo, mas não o clona. `git submodule update --init rustploy-skills` e rode de novo — antes disso o
  índice parece em dia e não está.
- **Publish em outra máquina de novo:** o crates.io tinha app 0.1.75 e glacier-ui 0.168.0 enquanto o checkout local
  estava atrás. `git fetch` nos cinco repos e no glacier-ui **antes** do bump; o glacier-ui saiu como 0.168.1, não 0.168.0.

## v0.1.100 (2026-11-25): o texto da descrição não vaza mais por cima das abas

Só o app muda: **0.1.91** (glacier-ui 0.168.3). O daemon segue no 0.1.83.

- Rolando a aba General, o texto do painel Descrição (e de qualquer `textarea` rolado para fora da área visível) era
  pintado por cima das abas e do cabeçalho. A camada do texto do `textarea` recortava só pela caixa do campo; o
  glacier-ui 0.168.3 recorta pela interseção com o viewport do scrollable.

**Verificado:** `make lint`; `make test` (daemon 755 ok; 2 falhas de ambiente nos testes headless, o Chrome não subiu:
`LaunchTimeout`, e o daemon não mudou); `cargo test --workspace` da GUI e do `rustploy-shared`; `glacier test` (493).
CI sem tag verde e `.deb` conferidos (`rustploy-gui 0.1.91-1`, `libc6 >= 2.35`); release assinada (shim, dry-run
antes, shim apagado) e publicada com 5 arquivos + 4 `.minisig`; `sha256sum -c` e `minisign -V` pela URL pública;
`releases/latest` = v0.1.100; `install.sh -- gui` num `debian:12` (podman) instalou `0.1.91-1`; `install.ps1` até o
SHA-256 (o `minisign.exe` não roda no Linux).

**Não verificado:** a GUI rodando com a correção (nem no Xvfb); a correção está no glacier-ui. O site de docs não
mudou (nenhuma página cita a versão), então não houve deploy. Nada instalado nesta máquina.

## v0.1.101 (2026-11-25): o app na linguagem nova do `.gv` (glacier-ui 0.169)

Só o app muda: **0.1.92** (glacier-ui **0.169.2**, glacier-cli **0.29.1**). O daemon segue no 0.1.83.

- **glacier-ui 0.169:** condição como expressão (`&&`, `||`, `!`, comparação, `in`, `is empty`, ternário), forma curta e de
  bloco para cada conceito, `class:x = expr`, ação com argumentos, `t("chave")`, props com tipo, `busy_buttons`, GSS com
  aninhamento, `:not`/`:is`, `@theme` e modo estrito; o `fill` num contêiner sem `width` enche em vez de colapsar.
  Ferramentas `glacier check`, `glacier fmt --migrate` e `glacier test --layout`. Plano e referência em `glacier-ui/docs/`.
- **As 73 telas do app** migradas pelo `glacier fmt --migrate`; `glacier check` sem forma antiga. O `busy.luau` fica (o
  `busy_buttons` libera no fim do handler, não no primeiro toast; ver AGENTS.md).
- **Três bugs do glacier achados migrando o app**, corrigidos antes da release: `textarea_end("x")` na forma de chamada não
  fazia nada (0.169.1); `one_of = @chave` migrava para `in ["@chave"]` (0.169.1); e texto entre aspas dentro de expressão
  não interpolava `@chave` — o `TabButton` (`if @current == "@target"`, escrito à mão e válido na 0.168) e o menu de
  Configurações perdiam o item ativo sem erro (0.169.2).

**Verificado:** `make lint`; `make test` (daemon 757, GUI, shared); `cargo test --workspace` da GUI e `glacier test` (493);
glacier-ui lib 490 + integração. **App 0.1.91 × 0.1.92 na tela**, os dois binários lado a lado contra o servidor dev (cópia
isolada, outro `app id`, `XDG_DATA_HOME` próprio): Deployments, Em execução, Deploy Engine, Monitoramento, Agendamentos,
Ingress, Runtime, Volumes, Projetos, Configurações e a tela do serviço (Geral, Variáveis, Logs) — mesmo layout, pixel a pixel
fora os números ao vivo. CI sem tag verde (`rustploy-gui 0.1.92-1`, `rustployd 0.1.83-1`, `libc6 >= 2.34`/`2.35`); tag
`v0.1.101`, assinada com a chave da **máquina 2** (shim só para `-S`, dry-run antes, shim apagado) e publicada com 5
arquivos + 4 `.minisig`; pela URL pública, `sha256sum -c` e `minisign -V` OK; `releases/latest` = v0.1.101; comando de uma
linha num `debian:12` (docker): app `0.1.92-1` e daemon `0.1.83-1` com a assinatura conferida pelo `install.sh`;
`install.ps1` até o SHA-256. Docs sem mudança (nenhuma página cita a versão nem a sintaxe do `.gv`), então sem deploy.

**Não verificado:** `install.ps1` num Windows; o app instalado na sessão do dono (nada foi instalado nesta máquina, só as
extensões de VS Code Glacier View 0.33.1 e GSS 0.4.0).

- **Achado pré-existente:** o selo "◐ frio" do cabeçalho do serviço só aparece se um snapshot do SSE chegar *depois* de abrir
  o serviço — em algumas rodadas não aparece em nenhuma das duas versões (0.1.91 e 0.1.92). Não investigado.
- **Armadilha para a próxima migração:** o `glacier test --layout` acusa nós de área zero no app (gaveta lateral recolhida,
  painéis de diálogo) que não mudaram na tela; conferir se são falsos positivos antes de usar `--strict`.

## v0.1.102 (2026-11-26): escolher quais serviços e jobs a limpeza aquece

Daemon **0.1.84**, app **0.1.93**; `rustploy-update-core` e `glacier-ui` sem mudança. Daemon e app no crates.io.

- A limpeza do Docker aquecia todo serviço com build e **nenhum job**: um job de pré-deploy (a migração do Flow, por
  exemplo) segurava o primeiro deploy depois da limpeza por mais de meia hora, construindo a imagem do zero. Agora a
  escolha é por item: `DockerCleanupConfig.warm_after_cleanup_choices` (id → aquecer), com o padrão serviço com build
  **sim**, job de pré-deploy **sim**, outro job **não**. Comandos `WarmAfterCleanupTargets` e
  `WarmAfterCleanupChoiceSet{id, warm}` (o `DockerCleanupConfigSet` preserva as escolhas, para um cliente antigo não as
  apagar). Telas: lista de checkboxes por projeto em Settings → Manutenção e toggle na aba Advanced do serviço, travado
  quando a limpeza ou o aquecimento estão desligados (GUI e webui).
- **Merge pelo worktree:** os checkouts principais de `rustploy-daemon` e `rustploy-gui` tinham trabalho não commitado de
  outra frente (descrição no cartão do projeto, `webui/app.css`/`index.html` inclusive). O trabalho foi feito em worktrees,
  com `git push origin HEAD:main` (fast-forward), e os ponteiros, o índice e as docs num worktree do agregador. Quem
  tiver aquele trabalho pendente vai precisar fazer o merge com a `main` nova (conflito provável em `app.css`/`index.html`).

**Verificado:** `cargo fmt --check` e `clippy -D warnings` no daemon e na GUI; daemon `cargo test -p rustploy --bins`
(760 ok, sem as falhas de ambiente do Chrome desta vez); GUI `cargo test --workspace` e `glacier test` (499, 6 novos em
`tests/format/docker_cleanup.test.luau`); `make index`; site `npm run build` + `check-links` (939 páginas, 0 quebrados).
CI sem tag verde (`rustployd 0.1.84-1` amd64/arm64 `libc6 >= 2.34`, `rustploy-gui 0.1.93-1` `>= 2.35`); tag `v0.1.102`,
assinada com a chave da **máquina 2** (shim só para `-S`, dry-run antes, shim apagado) e publicada com 5 arquivos + 4
`.minisig`; pela URL pública, `sha256sum -c` e `minisign -V` OK; `releases/latest` = v0.1.102; comando de uma linha num
`debian:12` (Docker): app `0.1.93-1` e daemon `0.1.84-1`.

**Não verificado:** as telas novas (lista e toggle) na GUI e na webui não foram abertas, nem no Xvfb; o aquecimento dos
jobs depois de uma limpeza real (só os testes da lista e da decisão); `install.ps1` (não rodado desta vez). **Docs não
reimplantadas:** o `wrangler` desta máquina está sem login válido (`Unable to authenticate request [code: 10001]`); as
páginas estão na `main` do `rustploy-docs` e sobem no próximo `npx wrangler deploy` de quem tiver o login.

## v0.1.103 (2026-11-26): descrição no cabeçalho do serviço e popover nos cartões

Daemon **0.1.85**, app **0.1.94**; `rustploy-update-core` e `glacier-ui` sem mudança. Daemon e app no crates.io.

- **Cartão de projeto (GUI):** o corte da descrição deixa de ser um teto fixo de 180 caracteres — que esticava o cartão,
  porque o `text` do glacier não corta por linhas e o Row não clipa — e passa a sair da largura real do card
  (`description_budget`, a mesma conta de `grid_cols`): **duas linhas** e o resto no popover. Recalculado a cada snapshot,
  como `column_budgets`.
- **Cartão de serviço (os dois clientes):** a primeira linha cortada agora abre um popover com a descrição inteira, como o
  do projeto (`description_whole` / `description_truncated` / `description_popover_key`; na webui
  `descriptionWhole`/`descriptionTruncated` + o mesmo `.description-popover`).
- **Descrição do serviço (os dois clientes):** saiu do painel da aba General com botões e virou o **campo sem borda do
  cabeçalho**, abaixo do nome — três linhas, `resize: none`, grava **sozinha** 0,5 s depois da última tecla, o aviso sai
  depois de 2 s parados, e **esvaziar não pede mais confirmação** (num campo que salva sozinho, interromper a digitação com
  um modal seria pior que o risco). O `titleSave` da webui já fazia isso com o nome; a descrição ganhou o mesmo tratamento,
  inclusive o `watch` que ignora mudança só de nome/descrição para não reiniciar o form da aba.
- **Webui:** `.project-card__description` com clamp real de duas linhas + `overflow-wrap: anywhere`, e o orçamento do
  popover baixado de 180 para 90 caracteres (a largura mínima do card, `minmax(340px, 1fr)`).
- **Merge:** o `v0.1.102` avisava que este checkout tinha trabalho pendente da outra frente. `git pull --rebase` nos quatro
  repos (agregador estava 2 atrás, daemon/GUI/docs 1) — sem conflitos. O app instalado veio do **updater** (dpkg 15:11:56 e
  `~/.cache/rustploy-gui/updates` no mesmo minuto), não deste clone; por isso o `make install-gui` de um checkout velho fez
  *downgrade* 0.1.93 → 0.1.92. Lição: `git fetch` **nos dois sentidos** em cada repo antes de buildar.

**Verificado:** `make lint` (fmt + clippy) verde nos três; daemon `cargo test -p rustploy --bins` **762 ok** e os 32
`web_ui::headless_tests` **sozinhos** (com `make test` rodando junto de tudo, 6 deram `LaunchTimeout` do Chrome — carga,
como registrado na v0.1.61); GUI `cargo test --bins` (14), `app_manifest` (7), `locales` (4) e `glacier test` **503** (5
novas: orçamento por largura, popover do cartão de serviço, autosave sem diálogo); `rustploy-shared` 64; `make index`;
CI sem tag verde (run 45890846122) com `rustployd_0.1.85-1` amd64/arm64 `libc6 >= 2.34` e `rustploy-gui_0.1.94-1` `>= 2.35`
conferidos no artefato baixado; tag `v0.1.103` (run 45896345564) → rascunho → assinada com a chave da **máquina 2**
(`8C7A43C31526B2B5`, `keys/rustploy-update-maquina-2.pub`) → publicada; 9 arquivos baixados da URL pública com
`sha256sum -c` e `minisign -V` OK; crates.io `rustploy 0.1.85` e `rustploy-gui 0.1.94`; comando de uma linha num
`debian:12` limpo (Docker): daemon `0.1.85-1` (token gerado no `config.toml`) e app `0.1.94-1`; `install.ps1` no
PowerShell de Linux achou a v0.1.103, baixou e **conferiu o SHA-256**, parando no `minisign.exe` (Exec format error);
docs **reimplantadas** desta vez (o login do `wrangler` desta máquina voltou a funcionar): 939 páginas, 0 links quebrados,
e `interface/servico` pt e en respondem 200 com o texto novo, sem nenhum "Salvar descrição".

**Não verificado:** nenhuma das telas novas foi **vista rodando** — o campo do cabeçalho e os popovers têm cobertura de
teste (Luau, `--layout`, Chrome headless), mas ninguém abriu a janela; o `after` do debounce não dispara no `glacier test`,
então a gravação é exercitada por `service_description_flush`; a assinatura do `install.ps1` num Windows de verdade; o
e2e do updater não foi rodado (nada do updater mudou); os servidores reais ainda não estão no daemon 0.1.85.

**Achados:** (1) o `minisign` desta máquina (`/usr/local/bin/minisign`) **lê a senha duas vezes** no `-S`: com uma só ele
escreve o `.minisig`, reclama "Password: get_password()" e **sai 2** — o `set -e` do `tools/sign-release.sh` aborta no
primeiro arquivo. O shim tem de despejar a senha duas vezes (`{ cat senha; echo; cat senha; } | minisign ...`) e **não**
pode usar `exec` dentro do pipeline (`{...} | exec minisign` sob `/bin/sh` cai no mesmo erro). (2) `make test` para no
primeiro repo que falha: as falhas de carga do Chrome no daemon deixam GUI e shared sem rodar — rode cada um à parte.
(3) `cargo publish` do app é o passo longo (~20 min de verificação); o do daemon, ~5.

## v0.1.104 (2026-11-30): banco compartilhado nas duas pontas

Daemon **0.1.86**, app **0.1.95**; `rustploy-update-core` e `glacier-ui` sem mudança. Daemon e app no crates.io.
Entrega autônoma; plano em `docs/plano-banco-compartilhado-nas-duas-pontas.md`.

- **`Command::ManagedDatabaseUpdate`** (novo; nada foi removido nem renomeado): edita um database gerenciado **sem
  apagar dados**. Renomeia a env var (a nova recebe a connection string; a antiga sai **só onde ainda tem esta
  connection string**, um valor escrito à mão fica), recusa sobrescrever sem `overwrite_env`, aplica limite de conexões
  e timeout no servidor (`ALTER ROLE … CONNECTION LIMIT`/`SET`/`RESET statement_timeout`; MySQL/MariaDB
  `MAX_USER_CONNECTIONS`) só quando mudam, e `skip_env` muda só o registro. Nível Admin no agente, como o Create.
- **Os dois clientes:** a aba **Databases** aparece também num serviço comum quando há servidor compartilhado (ou o
  projeto já usa um): "Bancos compartilhados deste projeto" (database ← servidor · projeto, env var, URL, Editar, ✕) e
  "Usar um banco compartilhado" (o `ManagedDatabaseCreate` com o projeto do serviço). O lado do servidor ganhou
  **Editar** por database. O modelo não mudou: o database é do **projeto** consumidor, então o uso aparece em todos
  os serviços dele.
- **Teste headless da descrição longa** (`long_project_description_truncates_with_popover`) falhava **nesta máquina
  já no HEAD anterior** (fonte mais estreita: 90 caracteres cabiam em duas linhas mesmo com o grid a 300px; o card tem
  `minmax(340px)`). O teste agora estreita o próprio texto (`max-width: 160px`).

**Atualizar a produção com dados é seguro:** nenhum formato mudou (YAML de infra, SQLite, comandos existentes), nenhum
nome de rede/stack/volume/container mudou, as respostas antigas são as mesmas; os databases existentes só mudam se
alguém usar o Editar. Conferido pelo MCP, só leitura, no Itemize: 2 databases no `pg-central` (`rdo_itemize` →
`URL_BANCO_DADOS`, `gestao` → `DATABASE_URL`), sem limite nem timeout. Um daemon anterior lê o estado depois do uso
(só valores de campos que já existiam). O teste de atualização a partir da versão anterior não se aplica (nada de
proxy, volume, rede ou nomes).

**Verificado:** daemon `cargo test --workspace` 765 ok + o teste da descrição corrigido (rodado sozinho), 3 unitários
novos (`alter_script`, `remove_if_value`, `update` do store) e o headless novo `consumer_side_shared_database`; fmt e
clippy `-D warnings` limpos nos dois; GUI `glacier test` **509** (3 de `format/shared_databases`, 2 de render das duas
pontas, `missing` atualizado), `--layout` sem nó colapsado, `cargo test` (16+14+7+4), `luau-lsp` limpo; **ponta a
ponta num daemon isolado com Postgres 18 de verdade (Podman)**: criar pelo lado do consumidor, editar (env renomeada,
limite `-1` e `statement_timeout=5000ms` conferidos no `pg_roles`, linha gravada antes continua lá), conflito
recusado, valor escrito à mão preservado, `skip_env` e `RESET`; **GUI vista rodando** num Xvfb contra esse daemon: as
duas pontas da aba, o formulário de edição preenchido e o Salvar ("Database atualizado"); `make index`; CI sem tag
verde (run 46355316784) com `rustployd_0.1.86-1` amd64/arm64 `libc6 >= 2.34` e `rustploy-gui_0.1.95-1` conferidos;
tag `v0.1.104` (run 46356957160) → rascunho → assinada com a chave **desta máquina** (`keys/rustploy-update.pub`) →
publicada; 9 arquivos baixados da URL pública com `sha256sum -c` e `minisign -V` OK; `releases/latest` = v0.1.104;
comando de uma linha num `debian:12` limpo (Podman): daemon `0.1.86-1` e app `0.1.95-1`; `install.ps1` no PowerShell
de Linux conferiu o SHA-256 e parou no `minisign.exe` (Exec format error, esperado); docs reimplantadas (939 páginas, 0
links quebrados; `guias/banco-compartilhado` e `referencia/comandos` pt e en respondem 200 com o texto novo).

**Não verificado:** a **webui** não foi aberta num navegador de verdade (o teste headless no Chrome cobre a lógica, a
visibilidade dos formulários e a ausência de erros de JS); MySQL/MariaDB/Mongo na edição (só os scripts, por teste
unitário); capturas novas nas docs (o guia não tinha imagens). **Esta máquina não foi atualizada:** o daemon local
(0.1.81) recusou `ApplyUpdate` e `ApplyAppUpdate` pelo agente (`allow_agent_apply` desligado); pela regra, a trava não
foi contornada — atualize por Settings → Atualizações. Os servidores reais seguem nas versões que estavam.

**Achados:** (1) `glacier-cli` desta máquina estava na 0.28.3 (motor 0.152) e não entendia o `.gv` novo nem tinha
`glacier check`; instalada a 0.29.1 (motor 0.169). (2) O `glacier check` roda `cargo run` do app: com o `target/` limpo
leva vários minutos. (3) Docker não está instalado aqui; o teste do `debian:12` roda igual com `podman run
docker.io/library/debian:12`. (4) O `install.ps1` num contêiner Linux precisa de `TEMP`/`LOCALAPPDATA` no ambiente,
senão para antes ("Cannot bind argument to parameter 'Path'").

## v0.1.105 (2026-11-30): banco compartilhado na tela do projeto

Daemon **0.1.87** (só a webui mudou), app **0.1.96**; `rustploy-update-core` e `glacier-ui` sem mudança. Daemon e app no
crates.io. Entrega autônoma; plano em `docs/plano-banco-compartilhado-na-tela-do-projeto.md`.

- **Correção de lugar da v0.1.104:** o lado de quem usa um banco compartilhado (lista do projeto, URL, Editar, ✕ e
  "Usar um banco compartilhado") saiu da aba Databases de cada serviço e virou a aba **Bancos compartilhados (N)** da
  **tela do projeto**, nos dois clientes. O database gerenciado é do projeto (a env var é do projeto), então no
  serviço a mesma lista aparecia repetida em todos os serviços. Sem servidor compartilhado, a aba avisa no lugar do
  formulário.
- A aba **Databases** do serviço volta a existir **só no servidor compartilhado**, com o Editar da v0.1.104.
- GUI: `shell/project_databases.component.gv` + `handlers/project_databases.luau`; webui: `project_detail.js`. Os
  comandos são os mesmos (`ManagedDatabaseListAll`/`Create`/`Update`/`Delete`).

**Atualizar a produção com dados é seguro:** nenhum comando, formato ou dado mudou; só as telas. Um app desktop antigo
contra o daemon novo continua mostrando o lado de quem usa no serviço, como na v0.1.104. Conferido pelo MCP, só leitura,
no Itemize (daemon 0.1.86): os 2 databases do `pg-central` continuam. O teste de atualização com dados não se aplica.

**Verificado:** daemon `cargo test --workspace` **766** ok (+ os demais crates), headless novo
`project_side_shared_database` (lista só do projeto aberto, Create com o projeto aberto, Update, serviço comum sem a aba)
e os antigos do servidor; clippy e fmt limpos; GUI `glacier test` **509**, `--layout` sem nó colapsado, `cargo test`,
clippy, `busy_actions --check`; **GUI vista rodando** num Xvfb contra um daemon de teste: a aba "Bancos compartilhados
(1)" no projeto, o formulário de edição preenchido, o serviço comum sem a aba Databases e o `pg-central` com ela (o
`single_instance` do `app.gv` foi desligado só localmente porque o app instalado estava aberto, e revertido); CI sem tag
verde (run 46393608271) com `rustployd_0.1.87-1` amd64/arm64 e `rustploy-gui_0.1.96-1`; tag `v0.1.105` (run
46398051596) → rascunho → assinada com a chave desta máquina → publicada; 9 arquivos da URL pública com `sha256sum -c` e
`minisign -V` OK; `releases/latest` = v0.1.105; comando de uma linha num `debian:12` limpo: daemon `0.1.87-1` e app
`0.1.96-1`; `install.ps1` até o SHA-256 conferido (para no `minisign.exe` no Linux, esperado); docs reimplantadas (939
páginas, 0 links quebrados; guia do banco compartilhado e `interface/projetos` pt e en com o texto novo).

**Não verificado:** a webui num navegador de verdade (coberta pelo teste no Chrome sem janela). **Esta máquina não foi
atualizada:** o daemon local (0.1.81) recusou `ApplyUpdate` e `ApplyAppUpdate` pelo agente (`allow_agent_apply`
desligado); a trava não foi contornada.

**Achado:** durante a suíte do daemon (Chrome headless) a carga desta máquina chega a ~33 e o daemon de teste para de
entregar o snapshot à GUI; para a captura visual, espere a suíte terminar.

## v0.1.106 (2026-12-01): HTTPS opcional numa porta TCP do host

Daemon **0.1.88**, app **0.1.97**; `rustploy-update-core` e `glacier-ui` sem mudança. Daemon e app no crates.io.
Entrega autônoma; plano em `docs/plano-porta-tcp-com-https.md`. O app leva também a correção das abas Variáveis e
Secrets vazias (commit `3a3d733`, que estava na `main` sem release).

- **HTTPS numa porta TCP, sem domínio próprio.** `TcpPortRoute.tls`: ligado, o proxy da porta faz o TLS na entrada e
  repassa ao container em texto puro. O certificado é o do nome pedido; sem nome (acesso pelo IP), o do domínio da API
  (`[api] domain`). Uso: `https://<domínio da API>:<porta>`, com certificado válido e sem registro DNS.
- Nos dois clientes, aba Domínios: caixinha "HTTPS (usa o certificado do servidor)" ao adicionar a porta e, em cada
  porta, botão com o modo (**TCP puro** / **HTTPS**) que alterna com confirmação; com HTTPS a linha mostra a URL.
- `IngressRoutes` traz `tls` em cada porta. Manual do agente atualizado.

**Atualizar a produção com dados é seguro:** o campo é opcional e ausente em tudo que já existe, e ausente é o repasse
puro de antes (o mesmo `copy_bidirectional`). Nada muda de nome. Um app desktop antigo que salva o serviço sem o campo
mantém o HTTPS gravado (`None` = não informado). Conferido pelo MCP, só leitura, em `ingress_routes`: Chiquitos
(20000 Postgres, 20001 RabbitMQ), Itemize (20000/20003 Postgres, 20004 HTTP) e o dev Itemize (20000 MySQL, 20001
MongoDB): todas continuam repasse puro.

**Teste de atualização com dados (feito, porque mexe no proxy):** daemon **0.1.87** (binário do `.deb` da v0.1.105)
isolado, com um nginx com volume nomeado, domínio e duas portas TCP; arquivo gravado no volume; servido pela porta.
Parado; o binário novo subiu no mesmo `db_path`: serviço `Running`, mesmas rotas, o arquivo da 0.1.87 servido pela
porta. Ligado o HTTPS numa porta por `ServiceUpdate`: `https://<nome da API>:21005` com o certificado verificado,
pelo IP cai no certificado da API, HTTP puro na porta TLS é recusado, a outra porta continua em texto puro. Um
`ServiceUpdate` sem o campo (como o app antigo) manteve `tls: true`. Redeploy `Live` e reinício do daemon: dado e
HTTPS continuam. O daemon de teste rodou dentro do `podman unshare --rootless-netns` (sem isso o proxy não alcança o
IP do container no Podman rootless desta máquina).

**Voltar de versão:** o daemon 0.1.87 sobe com o estado gravado pela 0.1.88 (testado): serviço `Running`, a porta
volta a ser repasse puro; se ele regravar o YAML, o `tls` some. Nada se perde.

**Verificado:** daemon `cargo test --workspace` **769** ok, entre eles dois de ponta a ponta do proxy com TLS de
verdade (decifra e repassa, reserva da API para nome desconhecido, alternar sem reabrir o listener), o do merge e o
headless da webui (confirmação recusada não salva, aceita liga só a porta clicada, URL); clippy e fmt limpos; GUI
`glacier test` **517**, layout estrito, `busy_actions --check`; **GUI vista rodando** num Xvfb contra um daemon de
teste: a lista de portas com HTTPS e a URL, a caixinha nova, a confirmação "Ligar HTTPS na porta 21006?" e o daemon
gravando só aquela porta; site: 939 páginas, 0 links quebrados.

**Publicação:** CI sem tag verde (run 46748626707: `rustployd_0.1.88-1` amd64/arm64, `rustploy-gui_0.1.97-1`, zip);
tag `v0.1.106` (run 46751288526) → rascunho → assinada com a chave desta máquina (shim com `minisign.pass`, apagado
depois) → publicada; 9 arquivos da URL pública com `sha256sum -c` e `minisign -V` OK; `releases/latest` = v0.1.106;
comando de uma linha num `debian:12` limpo: daemon `0.1.88-1` e app `0.1.97-1`, assinaturas conferidas pelo
`install.sh`; `install.ps1` até o SHA-256 conferido (para no `minisign.exe` no Linux, esperado; no contêiner do
PowerShell é preciso `TEMP` e `LOCALAPPDATA`, senão para antes com "Path is null"); docs reimplantadas (939 páginas,
0 links quebrados; guia de domínios e tela do serviço, pt e en, com a seção nova; o endereço sem parâmetro ainda
serviu o cache do Cloudflare por alguns instantes).

**Não verificado:** HTTPS numa porta num servidor real com certificado do Let's Encrypt (o teste usou um
autoassinado no lugar do da API); a webui num navegador de verdade (coberta pelo teste no Chrome sem janela); a
captura da aba Domínios no site continua a antiga (sem a caixinha nova). **Esta máquina não foi atualizada:** o daemon
local (0.1.87) recusou `ApplyUpdate` e `ApplyAppUpdate` pelo agente (`allow_agent_apply` desligado); a trava não foi
contornada.

## v0.1.107 (2026-12-01): tela de Ingress em abas, com a coluna TLS das portas

Daemon **0.1.89** (só a webui embutida mudou), app **0.1.98**; `rustploy-update-core` e `glacier-ui` sem mudança.
Daemon e app no crates.io. Entrega autônoma; plano em `docs/plano-tela-ingress-em-abas.md`.

- **Ingress em três abas**, nos dois clientes e na mesma ordem: **Domínios (N)** · **Portas TCP (N)** ·
  **Rotas próprias (N)**. Abre em Domínios. O editor de rota própria fica dentro da aba dele e não esconde mais a
  tabela de domínios.
- **Coluna TLS na aba Portas TCP**: `HTTPS` quando `TcpPortRoute.tls` está ligado, `—` no repasse puro. Fecha o item
  do `TODO.md` deixado pela v0.1.106.
- Webui: a chave de linha da tabela de portas era o nome do serviço (repetia num serviço com duas portas); agora é
  serviço + porta.

**Atualizar a produção com dados é seguro:** só interface. Sem campo, comando, migração ou mudança no proxy; as
tabelas saem do snapshot que os clientes já recebem. O teste de atualização com dados não se aplica (não toca proxy,
volumes, rede nem nomes). Portas de produção sem `tls` (conferidas na v0.1.106) aparecem com `—`. Um app desktop
antigo continua com a tela antiga contra o daemon novo. Voltar de versão: não há estado novo.

**Verificado:** `make lint` limpo; daemon **769** testes ok, entre eles o headless da webui no Chrome (abre em
Domínios, cada aba mostra só a sua tabela, rótulos `Domains (1)`/`TCP ports (2)`/`Custom routes (0)`, linhas
`20002|9000|HTTPS` e `20003|9001|—`; trocar a expectativa faz o teste falhar, então ele roda de verdade); GUI
`glacier test` **519** (tela/missing, render das três abas, nav, coluna TLS), locales e layout estrito; **GUI vista
rodando** num Xvfb contra um daemon de teste: as três abas, a coluna TLS com HTTPS e o editor de rota dentro da aba.
O primeiro `make test` pegou a chave `ingress.host_tcp_ports` sem uso; removida. Site: 939 páginas, 0 links
quebrados; captura nova da tela (aba Portas TCP, dados de teste).

**Publicação:** CI sem tag verde (run 46776324127: `rustployd_0.1.89-1` amd64/arm64, `rustploy-gui_0.1.98-1`, zip);
tag `v0.1.107` (run 46778384239) → rascunho → assinada (shim com `minisign.pass`, apagado) → publicada; 9 arquivos
da URL pública com `sha256sum -c` e `minisign -V` OK; `releases/latest` = v0.1.107; comando de uma linha num
`debian:12` limpo: daemon `0.1.89-1` e app `0.1.98-1`, assinaturas conferidas; `install.ps1` até o SHA-256 (para no
`minisign.exe` no Linux, esperado); docs reimplantadas, páginas novas conferidas com `curl`.

**Não verificado:** a webui em captura de tela (coberta pelo teste no Chrome sem janela). **Esta máquina não foi
atualizada:** `ApplyUpdate` e `ApplyAppUpdate` recusados pelo agente (`allow_agent_apply` desligado); não contornado.

## v0.1.108 (2026-12-02): URL https das portas com TLS na aba Portas TCP

Daemon **0.1.90** (só a webui embutida mudou), app **0.1.99**; `rustploy-update-core` e `glacier-ui` sem mudança.
Daemon e app no crates.io. Entrega autônoma; seção nova em `docs/plano-tela-ingress-em-abas.md`.

- Na tela **Ingress → Portas TCP**, a coluna **TLS** mostra a URL `https://<servidor>:<porta>` nas portas com HTTPS
  (app: host da conexão atual; webui: `location.hostname`, o mesmo critério da aba Domínios do serviço), `HTTPS` se o
  host não é conhecido e `—` no repasse puro (sem URL: ali o daemon não sabe o protocolo).
- Uma coluna só: a primeira versão, com TLS e URL separadas, vista na GUI, cortava a URL em "http" por falta de
  largura. O app passou a usar um helper só (`Util.tcp_url`) aqui e na aba Domínios do serviço.
- O teste headless das abas esperava 30 ms fixos pela troca de aba e falhou uma vez com a suíte inteira rodando;
  agora espera a condição (até 3 s).

**Atualizar a produção com dados é seguro:** só interface; nada muda no daemon, no proxy nem no estado gravado.
Nenhuma porta de produção tem HTTPS (conferido na v0.1.106), então elas continuam com `—`. Teste de atualização com
dados não se aplica (não toca proxy, volumes, rede nem nomes). Voltar de versão: não há estado novo.

**Verificado:** `make lint` e `make test` verdes (daemon **769**, com o headless da webui: URL só na porta com HTTPS,
com o nome por onde a página foi aberta; tirar o host da chamada faz o teste falhar); GUI `glacier test` **520**
(URL com o host da conexão, `HTTPS` sem host, `—` no repasse), layout estrito, `busy_actions --check`; **GUI vista
rodando** num Xvfb contra um daemon de teste: `https://127.0.0.1:21005` e `:21006` na coluna TLS (o app instalado
estava aberto; a trava de instância única foi desligada só localmente no `app.gv` e revertida). Site: 939 páginas,
0 links quebrados; captura nova.

**Publicação:** CI sem tag verde (run 46814923651: `rustployd_0.1.90-1` amd64/arm64, `rustploy-gui_0.1.99-1`, zip);
tag `v0.1.108` (run 46816484154) → rascunho → assinada (shim com `minisign.pass`, apagado) → publicada; 9 arquivos
da URL pública com `sha256sum -c` e `minisign -V` OK; `releases/latest` = v0.1.108; comando de uma linha num
`debian:12` limpo: daemon `0.1.90-1` e app `0.1.99-1`, assinaturas conferidas; `install.ps1` até o SHA-256; docs
reimplantadas, páginas conferidas com `curl` (pt e en).

**Não verificado:** a webui em captura de tela (coberta pelo teste no Chrome sem janela); a URL num servidor real com
o domínio da API. **Esta máquina não foi atualizada:** `ApplyUpdate` e `ApplyAppUpdate` recusados ao agente
(`allow_agent_apply` desligado); não contornado.

## v0.1.109 (2026-12-03): as views na linguagem do glacier-ui 0.171 e os tipos do ctx no editor

Só o app: **0.1.100** (glacier-ui 0.170.1 → **0.171.1** do crates.io); daemon **0.1.90** sem
mudança; `rustploy-update-core` sem mudança. Entrega autônoma (continuação da sessão
10cddef7 do Claude, cortada no limite de uso); plano em `docs/plano-glacier-0.171.md`.

- **Cor do CSS** (`gss_color = css`, padrão da 0.171): `color` é o texto e `background` o
  fundo em todo widget; `--migrate-color` em 8 arquivos, desenho idêntico.
- **Verdade tipada** (`truthy = typed`): os 166 `@x == "true"`/`== "false"` dos `.gv` viraram
  `@x` / `!@x`; as flags `docker_cleanup_*`, `export_values` e `data_backup_enabled` passaram
  a bool no Luau.
- **Forma antiga como erro de parse**: o app já estava na forma nova (migrada na 0.170);
  conferido com o parser da 0.171 nos 77 `.gv`.
- **Os tipos do `ctx` no editor** (a pendência que fechou a sessão anterior): a causa dos
  "ctx marcado como erro" era o `luau-lsp.types.definitionFiles` do `.vscode/settings.json`
  na **lista** antiga — o luau-lsp 1.70 pede um **mapa** `pacote → caminho` e ignorava tudo.
  Consertado no agregador; `ctx` **não** foi para `globals` do `.luaurc` (nome ali é `any` e
  anula o `ctx.d.luau`); o `ctx.d.luau` foi regerado pela 0.171.1 com a reserva
  `[string]: any` reaberta. Os mesmos arquivos+formato saíram publicados no template do
  `glacier new` (glacier-cli 0.30.3).
- **6 erros reais que o ctx tipado achou**, corrigidos: quatro `x == true or x == "true"` em
  Luau (`environments`, `routes` ×3, `services`) via `Helpers.is_true`; `policy_from_values`
  recebia `{ [string]: string }` e agora aceita o `data_backup_enabled` bool; `open_window`
  no `glacier.d.luau` cobriu a forma `(nome, opts)` do prelúdio. Nos testes: helpers sem
  anotação, um `nil` em campo `string`, `tonumber` sem fallback.

**Atualizar a produção com dados é seguro:** só o app desktop muda; o daemon é o mesmo
0.1.90, nenhum comando, campo de protocolo, YAML ou tabela foi tocado (detalhes no plano).
Teste de atualização com dados não se aplica (não há daemon novo). Voltar de versão:
reinstalar o `.deb` 0.1.99 do app basta.

**Verificado:** `make lint` e `make test` verdes (daemon **769** — os 4 headless da webui
que falharam numa rodada foram `LaunchTimeout` do Chrome por saturação com builds
paralelos: re-rodados sozinhos, 32/32; shared **64**; GUI `cargo test` + `app_manifest`
**7** (um teste esperava o `on_validation_error` com parênteses; a 0.171 resolve a chamada
e entrega o nome — atualizado) + `glacier test` **505** + layout estrito **6**);
`luau-lsp analyze` com os dois `.d.luau`: **zero achados** em `views/` e `tests/`;
`glacier check`: 65 achados, **zero novos** contra a árvore da 0.170 com o mesmo motor
(33 sumiram com a migração; os 65 são dívida antiga — classes órfãs, handlers chamados só
do Luau), `--strict` reprova só por eles; **GUI vista rodando** num Xvfb contra um daemon de
teste isolado: login → Conectar → Deployments, Ingress em abas e Settings, desenho igual ao
da 0.170.

**Publicação:** CI verde no push (run 47192612516, com um re-run dos headless flaky);
pré-check sem tag (run 47193875466, 6 artefatos); tag `v0.1.109` (run 47196502998) →
rascunho → assinada (shim com `minisign.pass`, apagado) → publicada; 9 arquivos da URL
pública com `sha256sum -c` e `minisign -V` OK (comentários confiáveis por pacote);
`releases/latest` = v0.1.109; comando de uma linha num `debian:12` limpo (podman): daemon
`0.1.90-1` e app `0.1.100-1`; `install.ps1` até o SHA-256 conferido (para no
`minisign.exe` no Linux, esperado); `rustploy-gui 0.1.100` no crates.io. Docs do site:
nenhuma página cita versão e nenhum comportamento visível mudou — nada a reimplantar.

**Não verificado:** o HTTPS/TLS em servidor real (nada do daemon mudou); as capturas do
site continuam as antigas (o desenho não mudou). **Esta máquina não foi atualizada:** a
sessão não tem o MCP `rustploy-localhost` e as duas últimas releases já tiveram
`ApplyAppUpdate` recusado pela trava `allow_agent_apply` do dono — não contornado; o app
instalado segue na 0.1.99 até rodar o updater ou reinstalar o `.deb`.

## v0.1.110 (2026-12-04): flags e contadores com tipo (app 0.1.101, daemon 0.1.90 sem mudança)

**O que entrou:** na GUI, as flags `"1"`/`"0"` viraram booleanos, os contadores do `ctx` viraram
número e as views testam `@x`, `!@x`, `@x_count == 0`; quatro props passaram a `type = bool`
(`docs/plano-flags-e-contadores-tipados.md`). No glacier-ui ficou só o item no `TODO.md`
(texto `"0"` passar a ser verdadeiro e o `app(truthy = …)` sair da API), commit `7642b3c`.

**Dá para atualizar a produção sem medo:** sim. O daemon não mudou (mesma versão 0.1.90, nenhum
arquivo dele tocado); a mudança vive no contexto das janelas do app e nada dela é gravado em disco
ou enviado ao servidor. Por isso não houve teste de atualização com dados nem consulta aos
servidores remotos. Voltar à versão anterior do app é seguro.

**Verificado:** `make lint` e `make test` (1051 testes Rust, 0 falhas; layout estrito 6);
`glacier test` 506; `luau-lsp analyze` sem erro além dos `FunctionUnused` dos testes;
`glacier check` com os mesmos 65 achados de antes; `glacier fmt --check` limpo; GUI vista num Xvfb
contra um daemon de teste isolado (Ingress: contadores, editor de rota abrindo e fechando;
Projects: cartões; Runtime → Images: "Remover" nas imagens sem uso), sem erro no log; CI e
pré-check sem tag verdes; release assinada (shim, apagado) e publicada; 5 arquivos da URL pública
com `sha256sum -c` e `minisign -V`; `releases/latest` = v0.1.110; comando de uma linha num
`debian:12` (podman): daemon `0.1.90-1` e app `0.1.101-1`; `install.ps1` até o SHA-256 (para no
`minisign.exe` no Linux, esperado); `rustploy-gui 0.1.101` no crates.io.

**Aprendido:** na rodada da tag, o job do Windows ficou mais de 1h20 parado em "Install LLVM 20
toolchain and NASM"; `gh run cancel` + `gh run rerun --failed` resolveu em menos de 10 minutos.

**Não verificado / pendente:** nenhuma página do site mudou (sem deploy das docs; capturas
antigas). O app desta máquina **não** foi atualizado: `ApplyAppUpdate` recusado pela trava
`allow_agent_apply` do dono (não contornada) — atualize em Settings → Atualizações ou com o `.deb`
da release. Visto de passagem, sem relação com esta versão: na primeira visita à tela Runtime
nenhuma aba vem escolhida, e o `DockerImages` desta máquina leva ~39 s, segurando o primeiro
carregamento.

## v0.1.111 (2026-12-04): Settings vira abas na janela estreita (app 0.1.102, daemon 0.1.91)

**O que entrou:** a tela **Settings** troca de arranjo pela largura da janela, igual nos dois clientes
(`docs/plano-settings-responsivo.md`). Acima de 1100px, menu vertical à esquerda da seção (como o app já
era); até 1100px, as seções viram abas acima do conteúdo, que passa a usar a largura toda, com rolagem
horizontal se não couberem. Antes, numa janela de ~930px com a barra lateral aberta, o formulário ficava com
~350px e cada ajuda quebrava em cinco ou seis linhas. A webui, que só tinha as abas, ganhou o menu vertical
na janela larga. Na GUI a tela tem as duas navegações e o `@media` esconde uma (o motor não troca
`row`↔`column`); na webui é uma navegação só, que o CSS vira de coluna em linha.

**Dá para atualizar a produção sem medo:** sim. Só interface: nenhum comando, campo do protocolo, tabela,
YAML de infra, volume, rede, nome ou rota muda; o daemon sobe de versão só porque a webui vem embutida nele.
A aba escolhida não é gravada em disco. Por isso não houve consulta aos servidores remotos nem teste de
atualização com dados (não há nada gravado que a versão nova leia de outro jeito). Voltar de versão é seguro.

**Verificado:** `make lint` e `make test` (1052 testes Rust, 0 falhas; layout estrito 6); `glacier test` 507,
com o teste novo dos dois arranjos (em 1400px menu visível e abas ocultas; em 980px o contrário, clique troca a
seção); `glacier check` com os mesmos 65 achados de antes; headless da webui 33/33, com o teste novo que mede
pelo `getBoundingClientRect` o menu ao lado da seção (1400px) e acima dela (980px) e a aba ativa azul (a regra
do fundo das inativas apagava o azul; restrita a `:not(--active)`); capturas da webui no Chrome sem janela nas
duas larguras. **GUI vista rodando** no display, com `app id` de teste e `single_instance = false` só
localmente (revertidos; armazenamento do app de teste apagado), contra um daemon de teste isolado 0.1.91: 1280px
com o menu, 934px com as abas e o formulário na largura toda, clique em Git troca a seção, de volta a 1280px o
menu volta com Git aceso. Foi a tela que mostrou a barra de rolagem encostando nas abas (respiro de 10px).

**Publicação:** CI sem tag verde (run 47399708716: `rustployd_0.1.91-1` amd64/arm64 com `libc6 >= 2.34`,
`rustploy-gui_0.1.102-1`, zip); `rustploy` 0.1.91 e `rustploy-gui` 0.1.102 no crates.io (`--dry-run` antes);
tag `v0.1.111` (run 47403852981, sem travar no LLVM desta vez) → rascunho → assinada com a chave da máquina 2
(shim com `minisign.key`, `--dry-run` antes, shim apagado) → publicada; 9 arquivos da URL pública com
`sha256sum -c` e `minisign -V` OK; `releases/latest` = v0.1.111; comando de uma linha num `debian:12` (Docker):
daemon `0.1.91-1` e app `0.1.102-1`, assinaturas conferidas pelo `install.sh`; `install.ps1` até o SHA-256 (para
no `minisign.exe` no Linux, esperado); docs reimplantadas (939 páginas, 0 links quebrados), `interface/configuracoes`
pt e en com o texto novo conferidas com `curl`.

**Aprendido:** o `install.ps1` no contêiner `mcr.microsoft.com/powershell` cai antes do download com "Cannot bind
argument to parameter 'Path' because it is null": é o `$env:LOCALAPPDATA`, que só existe no Windows. Rode com
`docker run -e LOCALAPPDATA=/root/appdata …`.

**Não verificado / pendente:** a webui servida por um daemon instalado (coberta pelo headless com os mesmos bytes
embutidos). **Esta máquina não foi atualizada:** a sessão não tinha o MCP `rustploy-localhost`, e chegar à API
local exigiria tirar o token do `config.toml` (root) ou do armazenamento do app — não contornado. O daemon
local está na **0.1.67** e o app na 0.1.101; atualize pelo botão em Settings → Atualizações ou pelo `install.sh`.
Visto de passagem, sem relação com esta versão: na webui em ~980px a barra do topo aperta ("Stop All" em duas
linhas).

## v0.1.112 (2026-12-05): o app no glacier-ui 0.172, a verdade vem do tipo (app 0.1.103, daemon 0.1.91)

**O que entrou:** só o `rustploy-gui`, que sobe para o **glacier-ui 0.172.0** (`docs/plano-glacier-0.172.md`). No
motor novo o texto `"false"` e `"0"` são verdadeiros e o `app(truthy = typed)` deixou de existir: toda flag que o app
gravava no `ctx` como texto virou booleano (atribuições, campos das linhas de lista, `data` das janelas, sementes
por `== nil`). Sem mudança visível. O daemon não mudou (a release leva o mesmo 0.1.91).

**Dá para atualizar a produção sem medo:** sim. Nenhum comando, protocolo, tabela, YAML de infra, volume, rede, nome
ou rota muda, e o daemon é o mesmo da v0.1.111. O que o app grava em disco (servidores salvos e idioma) não tem
flag, então o app novo lê o que o antigo gravou e voltar de versão é seguro. Por isso não houve consulta aos
servidores remotos nem teste de atualização com dados.

**Verificado:** `make lint` e `make test` (o teste do `app_manifest` que media o `open` da gaveta com os textos
antigos foi atualizado); `glacier test` 507, 0 falhas; layout estrito 6; `glacier fmt --check` sem mudanças;
`glacier check` com os mesmos 65 achados de antes. GUI num Xvfb contra um daemon de teste isolado: login,
Deployments, gaveta abrindo e fechando, Settings → Web Server e Sync. CI sem tag verde (run 47487727626); tag
`v0.1.112` (run 47488874259) → rascunho → assinada com a chave da máquina 1 (shim com `minisign.pass`, `--dry-run`
antes, shim apagado) → publicada; arquivos da URL pública com `sha256sum -c` e `minisign -V` OK;
`releases/latest` = v0.1.112; comando de uma linha num `debian:12` (podman): daemon `0.1.91-1` e app `0.1.103-1`;
`install.ps1` até o SHA-256 (para no `minisign.exe` no Linux, esperado). `rustploy-gui` 0.1.103 no crates.io.

**Não verificado / pendente:** as janelas secundárias e as telas de serviço só pelos testes de árvore, sem captura.
Docs não reimplantadas (nada visível mudou e nenhuma página cita a versão). **Esta máquina não foi atualizada:** o
daemon local (0.1.90) recusou `ApplyUpdate` e `ApplyAppUpdate` com `forbidden` (`allow_agent_apply` desligado) —
trava do dono, não contornada. Instalados: daemon 0.1.90, app 0.1.100; atualize em Settings → Atualizações ou pelo
`install.sh`.


## v0.1.113 (2026-12-05): a tela principal em arquivo próprio, app no glacier-ui 0.173 (app 0.1.104, daemon 0.1.91)

**O que entrou:** só o `rustploy-gui` (`docs/plano-glacier-0.173.md`). A tela principal saiu do `views/app.gv` para
`views/main_window.screen.gv`, importada como as outras, e os `style` passaram para o bloco `style { … }` da 0.173.
O motor novo também faz o `component("views/app.gv")` dos testes achar o script da tela principal. Sem mudança
visível. O daemon não mudou (a release leva o mesmo 0.1.91). A formatação do `app.gv` commitada depois da tag
(uma tela por bloco) não está nesta release.

**Dá para atualizar a produção sem medo:** sim. Nenhum comando, protocolo, tabela, YAML de infra, volume, rede, nome
ou rota muda, o daemon é o mesmo da v0.1.112 e o app não grava nada em formato novo. Voltar de versão é seguro. Por
isso não houve consulta aos servidores remotos nem teste de atualização com dados.

**Verificado:** `make lint` e `make test`; `glacier test` 507, 0 falhas; layout estrito 6; `glacier fmt --check` sem
mudanças; `glacier check` com os mesmos 65 achados de antes. GUI num Xvfb com `HOME` isolado: titlebar e login
desenhados a partir do arquivo novo. CI sem tag verde (run 47542924844), com o zip do Windows conferido contendo
`main_window.screen.gv`; tag `v0.1.113` (run 47544232185) → rascunho → assinada com a chave desta máquina (shim com
`minisign.pass`, `--dry-run` antes, shim apagado) → publicada; arquivos da URL pública com `sha256sum -c` e
`minisign -V` OK; `releases/latest` = v0.1.113; comando de uma linha num `debian:12` (podman): daemon `0.1.91-1` e app
`0.1.104-1`, assinaturas conferidas; `install.ps1` até o SHA-256 (para no `minisign.exe` no Linux, esperado).
`rustploy-gui` 0.1.104 no crates.io.

**Não verificado / pendente:** no Xvfb só a tela de login; o shell e as janelas secundárias pelos testes de árvore.
Docs não reimplantadas (nada visível mudou). **O app desta máquina não foi atualizado:** o daemon local recusou
`ApplyAppUpdate` com `forbidden` (`allow_agent_apply` desligado), trava do dono, não contornada. Instalados: daemon
0.1.91, app 0.1.103; atualize em Settings → Atualizações ou pelo `install.sh`.

## v0.1.114 (2026-12-05): `key` nas listas, `match` nas telas e `computed` no Git, glacier-ui 0.174 (app 0.1.105, daemon 0.1.91)

**O que entrou:** só o `rustploy-gui` (`docs/plano-glacier-0.174.md`). O motor 0.174.0 faz o `each (key = …)` ser a
identidade do item (a 0.173 dividia o `state` entre itens de `each` aninhado) e ganha `match` e `computed`. No app, as
listas com identificador único ganharam `key`, o roteador do `shell.component.gv` virou `match @view` e o formulário
de contas Git usa `computed { is_github = … }`. Sem mudança visível. O daemon não mudou.

**Dá para atualizar a produção sem medo:** sim. Nenhum comando, protocolo, tabela, YAML de infra, volume, rede, nome
ou rota muda, o daemon é o mesmo da v0.1.113 e o app não grava nada em formato novo. Voltar de versão é seguro. Por
isso não houve consulta aos servidores remotos nem teste de atualização com dados.

**Verificado:** `make lint` e `make test` (1052, 0 falhas); `glacier test` 508, 0 falhas; layout estrito 6;
`glacier fmt --check` sem mudanças; `glacier check` com os mesmos 65 achados de antes. GUI num Xvfb contra um daemon de
teste isolado, com dados: Ingress (domínios e rotas), jobs, secrets de projeto e de serviço, domínios, volumes e a aba
Git trocando de Gitea para GitHub. CI sem tag verde (run 47557951692), `.deb` com as versões certas; tag `v0.1.114`
(run 47559568188) → rascunho → assinada com a chave desta máquina (shim com `minisign.pass`, `--dry-run` antes, shim
apagado) → publicada; arquivos da URL pública com `sha256sum -c` e `minisign -V` OK; `releases/latest` = v0.1.114;
comando de uma linha num `debian:12` (podman): daemon `0.1.91-1` e app `0.1.105-1`; `install.ps1` até o SHA-256 (para
no `minisign.exe` no Linux, esperado). `rustploy-gui` 0.1.105 no crates.io.

**Não verificado / pendente:** na tela, deploys, containers, backups, secrets de job e contas Git (o daemon de teste
não tinha esses dados; só os testes de árvore). Docs não reimplantadas (nada visível mudou). **Defeito antigo visto e
não corrigido:** nas abas Domains e Data do serviço o texto da direita das linhas sai espremido na vertical (o 0.1.103
mostra o mesmo); está no `TODO.md` (R0 do plano do ViewModel). **O app desta máquina não foi atualizado:** o daemon
local recusou `ApplyAppUpdate` com `forbidden` (`allow_agent_apply` desligado), trava do dono, não contornada.
Instalados: daemon 0.1.91, app 0.1.103; atualize em Settings → Atualizações ou pelo `install.sh`.

## v0.1.119 (2026-12-07): glacier-ui 0.181 (app 0.1.110, daemon 0.1.91)

**O que entrou:** só o `rustploy-gui`, com o motor glacier-ui 0.181.0, sem mudança em telas. Fora do app: os presets do
`glacier new` e os exemplos executáveis do glacier passaram para MVVM (glacier-cli 0.36.0), a extensão 0.41.0 liga
`tab_active_class`/`label_class` e demais `*_class` ao `.gss`, e o motor corrigiu o ViewModel em tela sem `script` (não
montava nem respondia) e o padrão do `state` que não chegava aos widgets.

**Dá para atualizar a produção sem medo:** sim. Só o app desktop muda; nenhum comando, protocolo, tabela, YAML, volume,
rede, nome ou rota; o daemon é o mesmo e voltar de versão é seguro. Sem consulta aos servidores remotos nem teste de
atualização com dados (não se aplica).

**Verificado:** `make lint`, `make test`, `glacier test -s` (564), `check` com os 62 achados da base, `fmt --check`
limpo; app num Xvfb contra daemon de teste (login, projetos, abas General, Domains, Healthcheck, Advanced, Environment e
Settings). No glacier: `make test` (1039), 7 presets gerados contra o crates.io (testes, `check`, `fmt`), capturas e
cliques nos exemplos. CI sem tag (47744312598) e da tag (47745251097) verdes; assinatura, `sha256sum -c` e `minisign -V`
nos arquivos da URL pública; `releases/latest` = v0.1.119; `install.sh --dry-run` num `debian:12`; `install.ps1` até o
SHA-256 (para no `minisign.exe` no Linux, esperado; o contêiner precisa de `TEMP` e `LOCALAPPDATA`).

**Não verificado:** instalação real no `debian:12`, Windows, janelas do glacier com preset `android` num aparelho. Docs
do site sem mudança (nada visível), então sem deploy. `ApplyAppUpdate` nesta máquina foi **recusado**
(`allow_agent_apply` desligado): o app local segue na 0.1.109 até usar Settings → Atualizações.

## v0.1.118 (2026-12-06): ViewModel no nível do component, glacier-ui 0.180 (app 0.1.109, daemon 0.1.91)

**O que entrou:** só o `rustploy-gui`, com o motor glacier-ui 0.180.0. O `viewmodel` saiu do `resources` e mora no nível do
`component`; healthcheck, runtime e volume_attach têm o ViewModel inline no `.gv` (`viewmodel { return { … } }`, Luau normal
entre chaves, com recuo — o `glacier fmt` antigo achatava o corpo); os outros seis usam `viewmodel(src = …)`. Sem mudança
visível nem de comportamento. O indexador (`tools/indexer`) passou a ler os comandos do ViewModel inline. O daemon não mudou.
No glacier-cli 0.35.2/extensão 0.40.2 (fora da release do app): realce do Luau do ViewModel e F12 de `@nome` até a
declaração no `state`.

**Dá para atualizar a produção sem medo:** sim. Só o app desktop muda; nenhum comando, protocolo, tabela, YAML, volume,
rede, nome ou rota; o daemon é o mesmo da v0.1.117 e voltar de versão é seguro. Sem consulta aos servidores remotos nem
teste de atualização com dados (não se aplica: nada de dados ou daemon mudou).

**Verificado:** `cargo fmt`, `clippy -D warnings` e `cargo test` do gui verdes, `glacier test --layout --strict` (8) e
`glacier test -s` (564); `glacier check` 62 achados (igual à base), `glacier fmt --check` limpo; suíte completa do glacier-ui
verde; testes do indexador (17). Daemon e shared não mudaram desde a v0.1.117, então `make test` do daemon (770) não foi
repetido. CI sem tag (47692735495) e da tag (47693790484) verdes, `.deb` com app 0.1.109-1 e daemon 0.1.91-1; rascunho
assinado (dry-run antes), `sha256sum -c` e `minisign -V -p keys/rustploy-update.pub` conferidos nos arquivos baixados da URL
pública; `releases/latest` = v0.1.118; `install.sh` e `install.sh gui` num `debian:12` (podman) com `--dry-run` resolvem a
v0.1.118. `ApplyAppUpdate` nesta máquina foi **recusado** (`allow_agent_apply` desligado, trava do dono): o app local
continua na versão antiga até alguém usar Settings → Atualizações.

**Não verificado:** smoke visual no Xvfb desta versão (só testes de tela e de ViewModel; a refatoração não muda widgets);
healthcheck, formulário Avançado, montar volume, bancos compartilhados e linhas de env ao vivo; `install.ps1`; instalação real
no `debian:12`. Docs do site não mudaram (nada visível para o usuário), então não houve deploy delas.

## v0.1.117 (2026-12-06): R4 do ViewModel (9 telas), toggles de estado que gravam, glacier-ui 0.177 (app 0.1.108, daemon 0.1.91)

**O que entrou:** só o `rustploy-gui` (`docs/plano-viewmodel.md`, seção R4). Em ViewModel agora: contas Git, healthcheck,
destino S3 dos backups, bancos compartilhados do projeto, formulário de execução (Avançado), montar volume (Data),
variáveis de ambiente editáveis no lugar (uma instância por linha) e Manutenção. Fora, de propósito: regras de rota do
Ingress (tentado e revertido: falta vínculo por campo de item de `each` no motor), secrets, General e as janelas novas.
O glacier-ui 0.177.0 corrige `toggle`/`checkbox` com `::checked` sem `on_toggle`, que não gravavam ao clicar (valia para
o piloto da aba Domains da v0.1.116 também: o "Usar HTTPS" não mexia). Corrigido ainda o Redirect URI de Git, que vinha vazio.

**Dá para atualizar a produção sem medo:** sim. Só o app desktop muda; nenhum comando, protocolo, tabela, YAML, volume,
rede, nome ou rota; o daemon é o mesmo e voltar de versão é seguro. Sem consulta aos servidores remotos nem teste de
atualização com dados (não se aplica: nada de dados ou daemon mudou).

**Verificado:** `make lint`, `make test` (770 do daemon) e `glacier test -s` (564) verdes; `glacier check` 62 achados (base 65);
smoke visual no Xvfb com o app de debug contra um daemon isolado: contas Git (digitar, trocar Gitea/GitHub, Redirect URI),
Manutenção (interruptor e caixas gravam com o glacier 0.177) e Backups (digitar).

**Publicação:** `rustploy-gui` 0.1.108 e `glacier-ui` 0.177.0 no crates.io; CI sem tag (47661575144) e da tag
(47665651344) verdes; rascunho assinado (dry-run antes), `sha256sum -c` e `minisign -V` conferidos nos arquivos
baixados da URL pública; `releases/latest` = v0.1.117; `install.sh` e `install.sh gui` num `debian:12` (podman) com
`--dry-run` resolvem a v0.1.117. `ApplyAppUpdate` nesta máquina foi **recusado** (`allow_agent_apply` desligado, trava
do dono): o app local continua na versão antiga até alguém usar Settings → Atualizações.

**Não verificado ao vivo:** healthcheck, formulário Avançado, montar volume, bancos compartilhados e as linhas de env
(só testes de ViewModel e de tela); `install.ps1`; instalação real no `debian:12`.

## v0.1.116 (2026-12-06): digitar em campo de componente com estado deixou de reavaliar a tela, glacier-ui 0.176 (app 0.1.107, daemon 0.1.91)

**O que entrou:** só o `rustploy-gui`, com o motor glacier-ui 0.176.0 (`docs/plano-viewmodel.md`, seção "Medição"). O motor
reavaliava a tela inteira a cada tecla digitada num componente com estado (6,8 ms em release) e passou a reavaliar só o
que lê o campo; além disso pula a passada de cálculo de um ViewModel quando nada que ela leu mudou. Na aba Domains, digitar
foi de 3,59 ms para 0,14 ms por tecla (o `ctx` global fazia 0,21 ms). Sem mudança visível. O daemon não mudou.

**Dá para atualizar a produção sem medo:** sim. Só o app desktop muda; nenhum comando, protocolo, tabela, YAML de infra,
volume, rede, nome ou rota; o daemon é o mesmo da v0.1.115 e voltar de versão é seguro. Por isso não houve consulta aos
servidores remotos nem teste de atualização com dados.

**Verificado:** `make lint`/`make test` e `glacier test -s` verdes; CI sem tag (run 47648971478) e CI da tag (47650245029)
verdes, `.deb` com as versões certas (app 0.1.107-1, daemon 0.1.91-1); rascunho assinado com `tools/sign-release.sh`
(dry-run antes), `sha256sum -c` e `minisign -V -p keys/rustploy-update.pub` conferidos nos arquivos baixados da URL
pública; `releases/latest` = v0.1.116; `install.sh gui` e `install.sh daemon` num `debian:12` com `--dry-run` resolvem a
v0.1.116 e os nomes certos. Medição em release no app real: tabela da seção "Medição" do plano.

**Não verificado:** `install.ps1` (nada no Windows mudou além da versão); instalação de verdade no `debian:12` (só
`--dry-run`). `ApplyAppUpdate` nesta máquina foi **recusado** (`allow_agent_apply` desligado, trava do dono): o app local
continua na versão antiga até alguém usar Settings → Atualizações.

## v0.1.115 (2026-12-05): ViewModel na aba Domains, glacier-ui 0.175 (app 0.1.106, daemon 0.1.91)

**O que entrou:** só o `rustploy-gui` (`docs/plano-viewmodel.md`). O glacier-ui 0.175.0 (CLI 0.32.0, extensão 0.38.0)
ganhou ViewModel por componente (`.vm.luau`: estado, validação e comandos por instância). A aba Domains é o piloto: o
formulário de domínios e portas TCP saiu do `ctx` global, e o que fala com a API foi para `models/service_spec.luau`.
Corrigido o texto espremido na vertical à direita das linhas da aba Domains (o nome ocupava 400 px fixos). Mudanças de
comportamento na aba: erro de porta TCP no campo errado, o digitado fica se o daemon recusar e um refetch não o apaga.
O indexador passou a reconhecer os comandos de um `.vm.luau`. O daemon não mudou.

**Dá para atualizar a produção sem medo:** sim. Nenhum comando, protocolo, tabela, YAML de infra, volume, rede, nome ou
rota muda, o daemon é o mesmo da v0.1.114 e o app não grava nada em formato novo. Voltar de versão é seguro. Por isso
não houve consulta aos servidores remotos nem teste de atualização com dados.

**Verificado:** `make lint` e `make test` (1052, 0 falhas; layout estrito 8); `glacier test -s` 530; `glacier check` nos
65 achados da base e `tipos-check`; CI completa do glacier-ui verde. GUI num Xvfb com `kwin_x11` contra um daemon de
teste isolado (`RUSTPLOY_FW_SOCKET` desviado, para não tocar o `ufw`): defeito reproduzido antes e corrigido depois na
aba Domains; erro de campo vazio, adicionar e remover domínio e porta com confirmação, trocar de aba preserva o
digitado, trocar de serviço limpa. CI sem tag verde (run 47596644545), `.deb` com as versões certas; tag `v0.1.115`
(run 47597967486) → rascunho → assinada com a chave desta máquina (shim com `minisign.pass`, `--dry-run` antes, shim
apagado) → publicada; arquivos da URL pública com `sha256sum -c` e `minisign -V` OK; `releases/latest` = v0.1.115;
comando de uma linha num `debian:12` (podman): daemon `0.1.91-1` e app `0.1.106-1`; `install.ps1` até o SHA-256 (para
no `minisign.exe` no Linux, esperado; o contêiner precisa de `TEMP` definido). `rustploy-gui` 0.1.106 no crates.io.

**Não verificado / pendente:** o texto espremido na aba Data não reproduziu na largura testada (1280); portas TCP com
firewall real e com HTTPS ligado na tela; Windows. Docs não reimplantadas (nenhuma página descreve o que mudou). O
custo de avaliação com ViewModel no app real não foi medido (ver R3 no plano). **O app desta máquina não foi
atualizado:** o daemon local recusou `ApplyAppUpdate` com `forbidden` (`allow_agent_apply` desligado), trava do dono,
não contornada. Instalados: daemon 0.1.91, app 0.1.103; atualize em Settings → Atualizações ou pelo `install.sh`.

## v0.1.120 (2026-12-07): descrição do job e tela "Jobs" (daemon 0.1.92, app 0.1.111)

- Job ganhou **descrição** (até 4000 caracteres): campo no app e na web UI, comando `JobDescriptionSet`, ferramenta MCP `list_jobs`.
- A sidebar e o título "Schedules" passaram a **"Jobs"**, o mesmo nome do resto do produto.

**Verificado:** `make lint` e `make test`; daemon isolado atualizado a partir do pacote da v0.1.119 com um job e um secret
(job idêntico, YAML do projeto intacto até a primeira edição, job rodou); a versão anterior abriu o estado depois do teste;
web UI e app em display virtual; pacotes, SHA-256 e assinaturas; `install.sh` num `debian:12` limpo.

**Não verificado:** `install.ps1` até o fim (o `minisign.exe` não roda em Linux; download e SHA-256 passaram); app no Windows;
instalação nesta máquina (o daemon local recusa atualização por agente).

**Atualizar é seguro:** o campo é opcional e nada é regravado na subida. Voltar para a versão anterior perde as descrições
quando o daemon antigo regravar o projeto.

## v0.1.121 (2026-12-07): seção Infra (daemon 0.1.93, app 0.1.112)

- Nova seção **Infra** nos dois clientes: bancos, brokers e armazenamentos fora dos projetos, com acesso por projeto.
  Comandos `Infra*`. Um banco compartilhado que já existe é **movido** com prévia e confirmação (só liga marcas no estado).
- Guia em pt e en: `guias/infra`. Plano: `docs/plano-infra-gerenciada.md` (§9 atualização, §10 o que ficou para depois).

**Verificado:** lint; testes do daemon, importador, update-core e app (`glacier test` 564), layout; teste de atualização a
partir da v0.1.120 com um Postgres compartilhado e dados (containers, volume e `DATABASE_URL` idênticos após mover; dados
íntegros após redeploy); Redis, RabbitMQ e bucket criados pela Infra e alcançados pelo app; a versão anterior lê o estado;
webui em Chrome sem cabeça e app num display virtual; pacotes, SHA-256, assinaturas; `install.sh` (daemon e app) num
`debian:12`; páginas das docs no ar.

**Não verificado:** MinIO, MySQL/MariaDB/Mongo criados pela Infra; Docker (o teste foi em Podman); app no Windows;
`install.ps1` até o fim (`minisign.exe` não roda no Linux); instalação nesta máquina (daemon local recusa agente).

**Atualizar é seguro:** as marcas novas nascem desligadas e nada é regravado na subida. Voltar de versão perde só as
variáveis **entregues** no deploy (recursos novos criados pela Infra).

## v0.1.122 (2026-12-07): backup do Postgres compartilhado sem parar (daemon 0.1.94)

- O backup/export de um **Postgres compartilhado** usa `pg_basebackup` com o servidor no ar. Antes parava o container,
  o que derrubou um app que dependia dele (e ele não voltou sozinho). O pacote e a restauração não mudam.
- MySQL, MariaDB e Mongo compartilhados **continuam** sendo parados.

**Verificado:** suíte do daemon e clippy; cópia no ar e restauração em Postgres 18 e 16; num daemon isolado, o export
não reiniciou o container e o pacote restaurou 3000 linhas num servidor novo.
**Não verificado:** o import pelo daemon (o AppArmor desta máquina não deixa o Podman parar o container); Docker.
**Atualizar é seguro:** nada no estado muda; só o jeito de copiar. Voltar de versão traz de volta a parada.

## v0.1.123 (2026-12-08): Infra em cards + campos de senha do app (daemon 0.1.95, app 0.1.113, glacier-ui 0.181.1)

- **App:** campos de senha/token e vários `select` não recebiam nada (token PAT do Git, senhas do wizard, de backup,
  de recuperação). Defeito do `glacier-ui`, corrigido na 0.181.1.
- **Infra** (app e webui): cards como os de um projeto, categoria vazia escondida, "Novo item" no wizard de serviço,
  tela do item igual à de serviço com a aba **Acessos**.
- Daemon: recusa (`InUse`) excluir recurso, acesso ou o item enquanto um projeto consumidor tiver serviço no ar.
  `InfraList` ganhou `running_by_project`.

**Verificado:** testes do daemon, do app (Rust e `glacier test`) e de navegador; no app, com teclado e mouse num X
virtual e daemon isolado: token PAT, wizard Postgres, card, aba Acessos, trava do excluir (tela e API).
**Não verificado:** webui só pelos testes de navegador com API simulada; broker e storage pelo wizard; colar com
Ctrl+V; Windows. Não houve teste de atualização com dados: nada no estado muda (só uma recusa e um campo de resposta).
**Atualizar é seguro**; voltar de versão perde só a recusa e as telas.

Release publicada e assinada (9 arquivos). Comando de uma linha num `debian:12` (podman): daemon 0.1.95 e app
0.1.113 com SHA-256 e assinatura conferidos; `install.ps1` num PowerShell de Linux até o SHA-256. Docs no ar
(0 links quebrados). Esta máquina **não** foi atualizada: o daemon local recusa (`allow_agent_apply` desligado).

## v0.1.124 (2026-12-08): destaque do menu num item de infra (daemon 0.1.96, app 0.1.114)

Ao abrir um item de infra, a barra lateral destacava "Projetos"; agora destaca "Infra" (app e webui).
Publicada **sem testes** a pedido do dono. Só interface: atualizar é seguro.

## v0.1.125 (2026-12-08): campos de entrada e barra lateral da webui (daemon 0.1.97, app 0.1.115)

- **Web UI:** a v0.1.124 saiu com a barra lateral quebrada (aspas duplas num comentário dentro de `x-data="…"`).
  **Quem está na v0.1.124 deve atualizar.** Os testes de navegador (`headless_tests`) pegam isso: não publicar sem eles.
- **App:** Settings → Web Server → Salvar não fazia nada; `Enter` no login não conectava.
- App e web UI pedem confirmação ao limpar o e-mail ACME ou o domínio do registry.

**Verificado:** lint; testes do daemon (os 34 de navegador de novo depois do conserto), do importador, do app (Rust e
567 `glacier test`); no app, com teclado num X virtual e daemon isolado: colar/copiar/`Tab` no login, Web Server e
Variáveis, `Enter` no login, Salvar (conferido por `GetDaemonSettings`) e a confirmação. Release assinada; instalador
no `debian:13` (daemon, podman) e `debian:12` (app) com SHA-256 e assinatura; `install.ps1` até o SHA-256.
**Não verificado:** as demais telas do app uma a uma; a confirmação nova da web UI (sem teste); Windows de verdade.
**Atualizar é seguro:** só interface. Esta máquina **não** foi atualizada (`allow_agent_apply` desligado).

## v0.1.126 (2026-12-08): jobs em cards (daemon 0.1.98, app 0.1.116)

- App e web UI: **Jobs** (menu e aba do projeto) viram cards com executar/cancelar, pausar agendamento, aquecer,
  reconstruir, logs, variáveis, editar e remover. A confirmação de remover nomeia os serviços que perdem o pré-deploy.
- O nome do projeto fica ao lado do botão "‹ Projetos". A tabela perdeu a ordenação por coluna (ordem: projeto, nome).

**Verificado:** lint; 779 testes do daemon (com os de navegador), importador, `glacier test` (568) e testes Rust do app
(o de idiomas falhou por 3 chaves órfãs, removidas e rodado de novo); no app, num X virtual com daemon isolado: os
cards, o ▶ e o cabeçalho do projeto. Assinatura e instaladores (`debian:13`; `install.ps1` até o SHA-256); docs no ar.
**Não verificado:** a web UI **visualmente** (só pelo teste de navegador); janela estreita e celular; a captura das docs
pt está com o app em inglês. **Atualizar é seguro:** só interface.

## v0.1.127 (2026-12-08): conferências estáticas do app e sintaxe nova das ações (app 0.1.117; daemon segue 0.1.98)

- Interno, sem mudança de tela: 64 ações na forma de chamada (`action = tab("domains")`), `type = action` nas 4 props,
  avisos do `luau-lsp` zerados e `tools/check-gui.sh` (`make check-gui` e CI, com o CLI do glacier em 0.36.0).

**Verificado:** `glacier test` (568), layout (8), testes Rust e clippy do app, CI verde, cliques no app em X virtual
(menu, abas do projeto, do serviço, do provedor e do Runtime); a barreira falha com handler inexistente e com tipo
errado; assinatura e instaladores. **Atualizar é seguro:** só o app.

## v0.1.128 (2026-12-08): tela do job e aba Jobs no serviço (daemon 0.1.99, app 0.1.118)

- **Tela do job** nos dois clientes (card → Abrir): nome e descrição editados no lugar; Geral, Variáveis, Execuções e
  Avançado. Comando novo **`JobRename`** (num daemon anterior o nome fica só leitura).
- **Aba Jobs (N) no serviço:** a fila de pré-deploy saiu de Avançado, mais os jobs ligados ao serviço e "+ Novo job"
  já preenchido. Escolhas conservadoras em `docs/plano-jobs-como-servicos.md`.

**Verificado:** lint e testes (780 no daemon, com os de navegador), `glacier test` (573), CI verde; no app, com daemon
isolado: abrir, renomear (gravou no daemon), abas, montar a fila, abrir/voltar e o novo job preenchido; web UI por teste
de navegador e capturas; assinatura e instaladores; docs no ar.
**Não verificado:** janela estreita e celular; app novo contra daemon antigo; remover job pela tela; capturas novas nas
docs (a antiga da fila em Avançado foi tirada). Sem teste de atualização com dados: nada gravado muda, só há um comando
a mais. **Atualizar é seguro.**

## Relatório da sessão de 2026-12-08

- Publicadas v0.1.125 (campos de entrada; conserta a barra lateral da web UI quebrada na v0.1.124), v0.1.126 (cards de
  jobs), v0.1.127 (conferências do app na CI) e v0.1.128 (tela do job e aba Jobs).
- **Não feito:** do plano de tipagem/ViewModel, F1.3 em diante (só F0, F1.1 e F1.2 saíram).
- **Esta máquina não foi atualizada:** o daemon recusa pelo agente (`allow_agent_apply` desligado). Atualize em
  Settings → Atualizações.

## v0.1.129 (2026-12-08): tela do job (daemon 0.1.100, app 0.1.119)

- O destaque da barra lateral sai certo no clique (Jobs, Projetos ou Infra) e **Voltar** cai direto na aba de origem.
- O job é configurado na própria tela (Geral com **Salvar**, aba de variáveis e secrets). Saíram a janela de edição, a
  de variáveis e o botão de variáveis dos cards, no app e na web UI.

**Verificado:** lint e testes (780 no daemon), CI; no app, com daemon isolado: os três destaques, o voltar quadro a
quadro e o Salvar (gravou, variáveis preservadas); web UI por testes de navegador e capturas; assinatura,
instaladores e docs no ar. **Não verificado:** job de fonte Git contra uma conta real, janela estreita e celular.

## v0.1.130 (2026-12-08): criar item de Infra na web UI (daemon 0.1.101)

- `InfraCreate` aceita `project_id` ausente ou `null` (a web UI mandava `null` e o comando falhava).

**Verificado:** lint e testes (781), CI, assinatura e instaladores; criação de um banco pelo app com o daemon
corrigido. **Não verificado:** o clique na web UI de ponta a ponta (coberto por teste do campo no daemon).

**Atualizar um servidor com dados é seguro nas duas:** nada gravado muda, por isso não houve teste de atualização.
Esta máquina não foi atualizada (`allow_agent_apply` desligado).

## v0.1.131 (2026-12-08): o agente orienta o deploy (daemon 0.1.102, app 0.1.119 sem mudança)

- **Entrou:** ferramenta MCP `deploy_guide` (infra compartilhada e volumes, segredos, API/frontend/worker/agendados,
  jobs de lint, testes, migrações e seed); instruções e manual mandam lê-la antes de criar algo; `aviso` na
  resposta quando se cria banco/fila/storage havendo instância compartilhada do mesmo motor. Plano em
  `docs/plano-roteiro-de-deploy-para-o-agente.md`.
- **Verificado:** `make lint` e `make test`; MCP num daemon isolado (instruções, ferramenta, aviso para Postgres e
  Redis, ausência dele nos outros casos, senha de 8 recusada); CI sem tag; somas e assinaturas; `install.sh` num
  `debian:12`; `install.ps1` até o SHA-256; docs pt/en no ar.
- **Não verificado:** um agente real seguindo o roteiro num repositório de verdade; os exemplos de Compose do
  roteiro rodando como job.
- **Atualizar com dados:** seguro. Sem mudança de dados, de formato ou de comando; voltar de versão também.
- Esta máquina **não** foi atualizada: `allow_agent_apply` desligado.

## v0.1.134 (2026-12-08): campos do app em ViewModel; Enter volta a enviar (app 0.1.124)

- **Entrou:** os formulários e campos que faltavam passaram para ViewModel; correção do Enter, que na v0.1.132 não
  enviava os formulários já migrados (glacier-ui 0.182.3). Só o app muda; o daemon continua 0.1.102.
- A **v0.1.133 ficou em rascunho** e não deve ser publicada: tem o defeito do Enter.
- **Verificado:** `glacier test`, lint, CI sem tag; na tela, contra um daemon isolado: formulários, `.env` e renomear
  secret (projeto, serviço, job), variáveis do job novo, cabeçalhos, "usar volume existente" (lista simulada).
- **Não verificado:** conta conectada, registry e zip na General; "esquecer" no login; mover para a Infra, aceitar
  vínculos, aquecimento, webhook, busca de template, filtros de volumes e redes; Windows.
- **Atualizar com dados:** seguro. Daemon, protocolo e dados não mudam; os servidores não precisam ser atualizados.

## v0.1.135 (2026-12-09): seletores restantes em ViewModel (app 0.1.125)

- **Entrou:** servidor salvo no login, conta e repositório Git e repositório e tag do registry passaram para
  ViewModel. Só o app muda; o daemon continua 0.1.102.
- **Verificado:** `glacier test`, lint, CI; na tela, contra um daemon isolado com conta Git e registry simulados:
  escolher e salvar nos dois casos; servidor salvo, digitar sobre ele e "esquecer".
- **Não verificado:** conta Git e registry reais; Gitea instalado num subcaminho da URL; envio de zip; Windows.
- **Atualizar com dados:** seguro. Daemon, protocolo e dados não mudam.

## v0.1.136 (2026-12-13): app sem `ctx` (MVVM), login preenchido após desconectar (app 0.1.126, daemon 0.1.103)

- **Entrou:** o app deixou de usar o `ctx` global (todo o estado em `app_store`/ViewModel; `ctx.d.luau` fechado e
  `glacier check --sem-ctx` no `tools/check-gui.sh`); "Disconnect" usa `app_reset()` e o login volta com servidor
  e chave preenchidos; código das views em até 79 colunas. glacier-ui 0.183.1 / glacier-cli 0.37.1. O daemon leva
  o `Docker*` → `Runtime*` que estava na `main` desde a v0.1.135 (comandos antigos aceitos, SSE com nomes antigos
  salvo `names=runtime`). Detalhes em `docs/plano-mvvm-por-area.md` ("Entrega v0.1.136").
- **Verificado:** `make lint`, `make test` (todos os repos), `glacier test` 588/0, `make check-gui`; smoke no Xvfb
  contra daemon isolado (conectar, abrir Projects, Disconnect → login preenchido, reconectar abre em Deployments);
  `workflow_dispatch` verde antes da tag; release assinada (9 arquivos), `sha256sum -c` e `minisign -V` (máquina 1)
  nos 4 pacotes; `install.sh` e `install.sh -- gui` pela URL pública num `debian:12` limpo (podman) instalaram
  `rustployd 0.1.103-1` e `rustploy-gui 0.1.126-1` com assinatura conferida; `install.ps1` no Linux até o SHA-256
  (para no `minisign.exe`, como sempre; precisa `LOCALAPPDATA` definido); docs com a referência regenerada no ar.
- **Não verificado:** a GUI instalada nesta máquina e o daemon local na versão nova — o `ApplyUpdate` e o
  `ApplyAppUpdate` pelo agente foram recusados (`allow_agent_apply` desligado, trava do dono; não foi ligada);
  Windows de verdade; as telas além do login/desconectar numa GUI real.
- **Atualizar com dados:** seguro. Nenhum nome de stack, rede, volume ou id muda, nenhuma migração; as chaves
  gravadas `docker_cleanup_*` são as mesmas. App antigo × daemon novo e app novo × daemon antigo funcionam
  (`protocol/legacy.rs` e `views/scripts/infra/net/legacy.luau`). Os quatro servidores (Chiquitos, Itemize,
  rustploy-dev, local) estavam no daemon 0.1.102. Teste de atualização com dados não se aplica (nada de proxy,
  volume, rede ou formato). Voltar de versão: o estado não muda de formato.

## v0.1.137 (2026-12-13): app sem funções globais além dos ganchos do motor (app 0.1.127)

- **Entrou:** `disconnect`, `tab` (abas do serviço) e `cancel` (janela de novo projeto) viraram comandos de
  ViewModel; `project_title_change` ficou local no módulo; `nav` saiu (ninguém a chamava). Em `views/scripts/` só
  restam `init`, `on_back` e `on_broadcast`. Documentação (`AGENTS.md`, README do app, TODO, planos) sem `ctx`.
  Só o app muda; o daemon continua 0.1.103.
- **Verificado:** `make lint`, `make test`, `glacier test` 589/0 (teste novo do Cancelar, que falha sem o
  comando), `make check-gui` (24 achados antigos, lista-base enxugada); smoke no Xvfb contra daemon isolado:
  Disconnect volta ao login preenchido e Cancel fecha a janela de novo projeto; CI sem tag verde; release
  assinada (9 arquivos), `sha256sum -c` e `minisign -V` nos 4 pacotes; `install.sh` e `-- gui` num `debian:12`
  limpo instalaram `rustployd 0.1.103-1` e `rustploy-gui 0.1.127-1` com assinatura conferida; `install.ps1` no
  Linux até o SHA-256.
- **Não verificado:** a troca de aba do serviço na tela (a bancada não tem serviço; coberta por teste); o app
  instalado nesta máquina (`ApplyAppUpdate` pelo agente recusado: `allow_agent_apply` desligado); Windows.
- **Atualizar com dados:** seguro. Daemon, protocolo e dados não mudam; os servidores não precisam ser atualizados
  por causa desta versão.

## v0.1.138 (2026-12-14): stores gravam só por `Stores.x.set` (app 0.1.128, glacier-ui 0.184)

- **Entrou:** no app, o módulo de stores passou a se chamar `Stores` (era `Screens`). Toda gravação
  agora é explícita: `Stores.x.set { … }`, ou `Stores.x.set("campo", v)` quando `v` pode ser `nil`, e
  `.reset()`. No glacier-ui 0.184.0 (glacier-cli 0.38.0), `Stores.x.campo = v` e `Store:set(…)` passam
  a ser erro, e o módulo é devolvido congelado. O plano está em
  `docs/plano-app-store-gravacao-explicita.md`. Só o app muda; o daemon continua 0.1.103.
- **Achado no smoke:** o script de conversão não reconhecia o `+=`. Em `stream.luau`, isso
  abortava todo snapshot e o painel ficava em "Loading data…" para sempre. O mesmo acontecia em
  `recover.luau`. Os 589 testes Luau passavam, porque nenhum passa por esses caminhos. Os dois
  foram corrigidos e ganharam testes que falham no código antigo. Depois de uma conversão mecânica,
  o passeio pelas telas é obrigatório.
- **Verificado:**
  - glacier-ui: `cargo test --workspace` verde, com 5 testes novos de `app_store`.
  - Rustploy: `make lint` e `make test`; `glacier test` 591/0; `make check-gui` (24 achados antigos).
  - Smoke no Xvfb contra daemon isolado: login, as 12 telas da barra, projeto com as 6 abas, job com as
    4 abas, as 9 abas de Settings, as 5 do Runtime (listas preenchidas, que dependem do `snap_rev`
    corrigido) e Disconnect, sem nenhum erro no log.
  - CI sem tag verde; release assinada (9 arquivos); `sha256sum -c` e `minisign -V` nos 4 pacotes.
  - `install.sh` e `-- gui` num `debian:12` limpo instalaram `rustployd 0.1.103-1` e
    `rustploy-gui 0.1.128-1`.
  - `install.ps1` no Linux até o SHA-256 (precisa de `-e LOCALAPPDATA=… -e TEMP=…`, que o
    contêiner não define).
  - Docs: build com 941 páginas e 0 links quebrados; deploy feito.
- **Não verificado:** telas que exigem serviço de verdade (a bancada não tem serviço; o `+=` nelas teria
  sido achado pela busca, que hoje volta vazia); o app instalado nesta máquina (`ApplyAppUpdate` pelo
  agente recusado: `allow_agent_apply` desligado); Windows.
- **Atualizar com dados:** seguro. Daemon, protocolo e dados não mudam; os servidores não precisam ser
  atualizados por causa desta versão. Voltar o app para a 0.1.127 também é seguro: os stores vivem só
  na memória da janela.

## v0.1.139 (2026-12-14): janelas auxiliares sem script; o `init` é do ViewModel (app 0.1.129)

- **Entrou:** as 5 janelas auxiliares (logs, novo projeto, novo token do registry, novo serviço e novo job) não têm
  mais script de tela. O que cada uma prepara ao abrir é o `init` do ViewModel do corpo, e o único script de tela que
  sobra é o da janela principal (`app.luau`). O `job_config` acha o cliente da API sozinho (o `JobConfig.setup`
  acabou). O passo inicial dos wizards vem do padrão do store ou de quem abre a janela (`new_service_start` saiu).
  Só o app muda; o daemon continua 0.1.103. Plano: `docs/plano-mvvm-por-area.md` ("Entrega v0.1.139").
- **Achado:** quando o `init` de um ViewModel grava um campo do próprio store que o markup usa num `if`, o
  `glacier test` não remonta a tela quando o campo muda depois (no app real remonta). Registrado em
  `docs/limites-dos-testes-luau.md` §5. Também: todo `require` entre módulos vira `any` no `luau-lsp analyze`
  (item novo no `TODO.md`).
- **Verificado:**
  - `make lint` e `make test`; `glacier test` 592/0 (com o `init` dos 4 ViewModels desligado, 8 testes falham);
    `make check-gui` (24 achados antigos).
  - Smoke no Xvfb contra daemon isolado: as 5 janelas (novo serviço: tipo → Template → busca → escolher, e Import;
    novo job: projeto → autônomo → formulário → Git; logs com histórico, "live"; novo projeto; novo token).
  - CI sem tag verde; release assinada (9 arquivos); `sha256sum -c` e `minisign -V` nos 4 pacotes.
  - `install.sh` e `-- gui` num `debian:12` limpo instalaram `rustployd 0.1.103-1` e `rustploy-gui 0.1.129-1`, com
    as assinaturas conferidas; `install.ps1` no Linux até o SHA-256.
- **Não verificado:** a janela de novo job listando contas Git de verdade (a bancada não tem conta; coberto por
  teste); o app instalado nesta máquina (`ApplyAppUpdate` pelo agente recusado: `allow_agent_apply` desligado);
  Windows. Docs sem mudança: sem deploy.
- **Atualizar com dados:** seguro. Daemon, protocolo e dados não mudam (Chiquitos, Itemize, rustploy-dev e esta
  máquina conferidos pelo MCP na 0.1.103); os servidores não precisam ser atualizados por causa desta versão. Voltar
  o app para a 0.1.128 também é seguro.

## v0.1.140 (2026-12-14): tipos de ponta a ponta no Luau (app 0.1.130, glacier-ui 0.185.0)

- **Entrou:** o daemon gera os tipos Luau do protocolo (`views/scripts/types/protocol.luau`, feature `schema`,
  `make luau-types`; o teste `luau_types` roda na CI do agregador e falha se o arquivo estiver velho). O app passou
  a usá-los: `api:fetch(command)` devolve a resposta tipada; `domain/` e os ViewModels ficaram sem nenhum `any`; o
  snapshot tem tipo (`types/snapshot.luau`). A contagem de `any` por pasta só pode descer (`make check-gui`,
  `tools/luau-any.baseline`). O app foi para o glacier-ui 0.185.0 do crates.io (glacier-cli 0.39.0). O daemon
  continua 0.1.103: o que mudou nele é só a feature `schema`, desligada no binário. Plano:
  `docs/plano-tipagem-viewmodel-sintaxe.md` ("Entrega de 2026-12-14"); o que falta (`any` de `handlers/` e
  `presentation/`, dividir `stream.luau` e `job_env_core.luau`) está no `TODO.md`.
- **Achado pela tipagem:** `infra_store.is_infra` comparava `item.service`, campo que o `InfraItem` não tem;
  corrigido para `service_id`.
- **Verificado:**
  - `luau-lsp analyze` sem erro; `glacier test` 597/0; `make check-gui`; `cargo test`/clippy/fmt no daemon (com e
    sem a feature) e no app; CI do agregador verde nos dois commits.
  - Smoke no Xvfb contra daemon isolado, conferindo no daemon o que foi gravado: Ingress → rota própria (lista,
    editor preenchido, desmarcar 301 grava `permanent: false` na mesma rota); Settings → Manutenção (semanal +
    contêineres parados gravados e relidos ao reabrir); job (recorrência diária salva sem perder a variável `A`);
    variáveis do projeto (remover `B` pede confirmação e grava só `C`); Infra abre.
  - CI sem tag verde; release assinada (4 assinaturas); `sha256sum -c` e `minisign -V` nos 4 pacotes.
  - `install.sh` e `-- gui` num `debian:12` limpo (via Podman) instalaram `rustployd 0.1.103-1` e
    `rustploy-gui 0.1.130-1`; `install.ps1` no Linux até o SHA-256.
- **Não verificado:** o app instalado nesta máquina (`ApplyAppUpdate` pelo agente recusado: `allow_agent_apply`
  desligado); Windows. Docs sem mudança: sem deploy.
- **Atualizar com dados:** seguro. Daemon, protocolo e dados não mudam (Chiquitos, Itemize, rustploy-dev e esta
  máquina conferidos pelo MCP: todos na 0.1.103); os servidores não precisam ser atualizados por causa desta
  versão. Voltar o app para a 0.1.129 também é seguro.

## v0.1.141 (2026-12-14): ingress sem o atraso de ~50 ms (`TCP_NODELAY`, daemon 0.1.104)

- **Entrou:** o ingress desliga o algoritmo de Nagle em todo socket que aceita ou abre: proxy HTTP (cliente e
  backend), HTTPS (cliente) e portas TCP com e sem TLS (cliente e backend). Sem isso, um app que responde em dois
  pedaços (cabeçalhos e corpo, como o uvicorn) tinha o segundo pedaço retido até o cliente confirmar o primeiro, o
  que leva até 40 ms: no chiquitos, 26% das respostas keep-alive chegavam ~50 ms mais tarde (3000 requisições
  sequenciais: p50 14 ms, p95 69 ms). Plano e investigação: `docs/plano-ingress-tcp-nodelay.md`. App sem mudança
  (0.1.130).
- **Verificado:**
  - Teste novo `small_write_latency_tests`: 39/40 respostas lentas no código antigo, nos dois proxies; nenhuma com a
    correção. `concurrency_tests`: 30 requisições simultâneas contra backend de 300 ms em ~0,35 s (o ingress atende
    em paralelo). `make lint` e `make test` verdes (daemon 788 testes).
  - **Teste de atualização com dados** (daemon isolado, Docker): o 0.1.103 publicado (do `.deb` da v0.1.140) com
    Application com domínio, porta TCP e secret, Compose com volume e arquivo gravado, e job; o binário novo no mesmo
    banco: containers (id e hora de início), rotas, respostas, secret e arquivo **idênticos**; redeploy dos dois
    serviços Live, rota seguiu o IP novo, arquivo intacto. Voltar para o 0.1.103 no mesmo estado: tudo igual.
  - `cargo publish` do `rustploy` 0.1.104; CI sem tag verde (`rustployd 0.1.104-1` amd64/arm64, `libc6 >= 2.34`);
    release assinada com a chave da máquina 2 (shim só para `-S`, `--dry-run` antes, shim apagado); `sha256sum -c` e
    `minisign -V` nos 4 pacotes pela URL pública; `releases/latest` → v0.1.141; `install.sh` e `-- gui` num
    `debian:12` limpo (Docker) instalaram `rustployd 0.1.104-1` e `rustploy-gui 0.1.130-1` com a assinatura
    conferida; `install.ps1` no Linux até o SHA-256.
- **Não verificado:** a medição no chiquitos com a versão nova (produção: o dono atualiza; o plano tem a seção
  "Resultado no chiquitos" para anotar); o daemon desta máquina (não há MCP `rustploy-localhost` registrado e o token
  em `/etc/rustploy` não é legível pelo usuário: não atualizado por comando); Windows. Docs sem mudança de página:
  sem deploy.
- **Atualizar com dados:** seguro. Nada no estado muda (só a opção dos sockets do ingress); teste de atualização
  acima. Chiquitos, rustploy-ms e rustploy-dev conferidos pelo MCP: todos na 0.1.103. Voltar para a 0.1.103 também
  é seguro.
- **Armadilha:** `rustployd --version` **não** mostra a versão: sem subcomando conhecido o binário sobe o daemon. Um
  `/usr/bin/rustployd` velho (0.1.67) rodou assim por engano nesta entrega, como usuário comum, caiu na pasta reserva
  `~/.local/share/rustploy` (um banco antigo de desenvolvimento, migrado por ele com backup
  `rustploy.db.pre-yaml.bak`) e começou a subir os serviços dela. Para saber a versão, use `dpkg -s rustployd` ou o
  `DaemonStatus` da API.

## v0.1.142 (2026-12-14): botão principal do Deploy volta a funcionar (app 0.1.131, glacier-ui 0.185.1)

- **Entrou:** na tela de um serviço, a parte grande do botão **Deploy** não fazia nada (só Reload/Rebuild/Warm do
  menu funcionavam); o mesmo com o **Run now** da tela de um job e os **Copiar** de caixa com botão (URL do webhook,
  login do registry, redirecionamento do Git). A causa era do motor: o `dropdownbutton`/`inputgroup` usado dentro de
  um componente com ViewModel mandava a ação para a tela de fora. Corrigido no glacier-ui 0.185.1 (publicado no
  crates.io e no GitHub); o app só subiu a versão do motor. Daemon sem mudança (0.1.104). Plano:
  `docs/plano-acao-de-widget-em-componente.md`. Achado à parte, no `TODO.md`: o Rebuild do menu faz o mesmo que o
  Deploy (não força a reconstrução sem cache).
- **Verificado:**
  - glacier-ui: teste novo `test_acao_de_widget_dentro_de_componente_chega_no_componente` falhava antes e passa
    depois; a suíte inteira passa. App: `cargo fmt --check`, clippy `-D warnings`, `cargo test`, `glacier test -vvv`
    (597/0) e `glacier test --layout --strict` (8/0). Daemon e shared não mudaram: não recompilados (o `make test`
    inteiro passou na v0.1.141).
  - App de verdade contra daemon isolado (Docker), cliques com `xdotool`: com o motor novo, Deploy principal criou o
    deploy no daemon (0 → 1) e Run now rodou o job ("never ran" → "ok"); com o app 0.1.130 publicado, na mesma tela,
    Deploy principal **não** criou (1 → 1) e Rebuild criou (1 → 2). A bancada `tools/smoke` foi rodada à mão: ela liga
    `RUSTPLOY_CONTAINER_ENGINE=podman` (aqui só há Docker) e não há Xvfb instalado (a janela abriu no display `:0`).
  - `cargo publish` do `glacier-ui` 0.185.1 e do `rustploy-gui` 0.1.131; CI sem tag verde (`rustploy-gui 0.1.131-1`,
    `rustployd 0.1.104-1` amd64/arm64); release assinada com a chave da máquina 2 (shim só para `-S`, `--dry-run`
    antes, shim apagado); `sha256sum -c` e `minisign -V` nos 4 pacotes pela URL pública; `releases/latest` →
    v0.1.142; `install.sh` e `-- gui` num `debian:12` limpo (Docker) instalaram `rustployd 0.1.104-1` e
    `rustploy-gui 0.1.131-1` com a assinatura conferida; `install.ps1` no Linux até o SHA-256.
- **Não verificado:** o app e o daemon desta máquina (não há MCP `rustploy-localhost` registrado: não atualizados por
  comando); Windows. Docs sem mudança de página: sem deploy.
- **Atualizar com dados:** seguro. Daemon, protocolo e dados não mudam; teste de atualização não se aplica. Chiquitos
  na 0.1.104, rustploy-ms e rustploy-dev na 0.1.103 (conferidos pelo MCP); os servidores não precisam ser
  atualizados por causa desta versão. Voltar o app para a 0.1.130 é seguro (volta só o defeito do botão).
- **Armadilha:** para testar o `install.ps1` no container do PowerShell, passe `LOCALAPPDATA`, `APPDATA` e
  `USERPROFILE` (`-e LOCALAPPDATA=/tmp/la …` e crie as pastas); sem elas o script para em "Cannot bind argument to
  parameter 'Path' because it is null", antes do download.

## v0.1.143 (2026-12-20): Explorador e área de trabalho (app 0.2.0), rede de servidores, Infra reservado (daemon 0.1.105)

- **Entrou:** três frentes que estavam na `main` desde a v0.1.142, descritas em `docs/plano-entrega-v0.1.143.md`:
  - **Rede de servidores** (etapas 1–5 de `docs/plano-rede-entre-servidores.md`): o daemon guarda tokens de outros
    rustploy (`remotes.yml`), lê e cria coisas neles, copia secrets selados e liga um serviço daqui a um de lá
    (`remote_links`). Daemon, webui e GUI.
  - **Explorador de projetos e área de trabalho** (app 0.2.0): árvore com abas, seleção múltipla, menus, arrastar item
    da Infra para dar acesso, área de trabalho em grade. **Só na GUI**; a webui continua no painel antigo (pendência no
    `TODO.md`).
  - **Correções desta rodada:** "Infra" é nome reservado (criar e renomear recusam; um projeto que já se chama Infra
    continua editável) e o hospedeiro da Infra some das listas da GUI; "em uso" de um item da Infra conta só quem usa
    de fato; diálogos do motor com o visual do Explorador, Esc cancela, clique direito não atravessa diálogo, "Cancelar"
    traduzido (glacier-ui 0.189–0.190); o Explorador lembra a vista de cada pasta, as barras e a largura da árvore;
    `glacier test` dá a cada teste um storage vazio (glacier-ui 0.191).
- **Verificado:**
  - Daemon: `cargo test` do workspace inteiro, clippy `-D warnings`, `cargo fmt --check`; teste novo do nome
    reservado (inclui o "Infra" antigo sem `infra_host`, que precisa continuar editável). App: `cargo test`
    (largura de linha e chaves pt-BR inclusas), clippy, fmt, `glacier test` em todas as pastas (715/0) e
    `--layout --strict` (12/0). Shared: testes e clippy.
  - **Teste de atualização com dados:** o binário da 0.1.104 (tirado do `.deb` da v0.1.142) subiu num daemon isolado
    dentro do `podman unshare --rootless-netns`, com projeto, secret, serviço Redis com volume nomeado `/data`
    (arquivo gravado dentro), domínio e job; parado; o binário novo subiu no mesmo `db_path`. Projeto, secret, job,
    domínio (rota no `IngressRoutes`, ingress respondendo 301 para HTTPS) e volume intactos; redeploy chegou a Running
    e o arquivo gravado pela 0.1.104 continuava lá.
  - Servidores pelo MCP, só leitura: o Chiquitos tem um projeto "Infra" antigo sem `infra_host` (por isso a regra
    deixa editar quem já tem o nome); o Itemize e o rustploy-dev têm o hospedeiro marcado.
  - `cargo publish` do `rustploy` 0.1.105 e do `rustploy-gui` 0.2.0; CI sem tag verde (`rustployd 0.1.105-1`
    amd64/arm64, `rustploy-gui 0.2.0-1`); release assinada com a chave da máquina 1 (shim só para `-S`, `--dry-run`
    antes, shim apagado); `sha256sum -c` e `minisign -V` nos 4 pacotes pela URL pública; `releases/latest` →
    v0.1.143; `install.sh` e `-- gui` num `debian:12` limpo (Podman) instalaram `rustployd 0.1.105-1` e
    `rustploy-gui 0.2.0-1`; `install.ps1` no Linux até o SHA-256.
- **Não verificado:** o app e o daemon **desta máquina** não foram atualizados: `ApplyUpdate` e `ApplyAppUpdate`
  responderam `forbidden` (`allow_agent_apply` desligado; é trava do dono, não foi mexida). Windows. **Docs do site
  não publicadas** nesta entrega, por pedido do dono (faltam as capturas do Explorador, da área de trabalho e da rede
  de servidores).
- **Atualizar com dados:** seguro. O formato só cresce (`remote_links` com `serde(default)` e
  `skip_serializing_if`; `remotes.yml` é arquivo novo); nenhum nome de stack, rede, volume ou container muda; o teste
  acima passou. **Voltar para a 0.1.104:** funciona, mas ela ignora `remote_links` e `remotes.yml`, e ao regravar o
  YAML perde os vínculos remotos criados na 0.1.105.

## v0.1.144 (2026-12-21): "em uso" da Infra pelo valor, não pelo nome; Propriedades mais largo (daemon 0.1.106, app 0.2.1)

- **Entrou:**
  - **Daemon:** no Chiquitos, um banco de teste num item da Infra (`teswteeeee`, variável `DATABASE_URL`) não podia
    ser excluído: a env do projeto Chiquitos já tinha `DATABASE_URL` (secret do próprio banco dele), e o nome igual
    bastava para contar os 8 serviços como usuários do item. Agora a variável de um recurso só prende o item se o
    valor apontar para ele: texto que cita o endereço do item, ou secret que, decifrado, o cita. Secret que não dá
    para decifrar continua prendendo (o lado seguro). Vale para excluir o item, excluir o banco dele e tirar o acesso
    de um projeto.
  - **App:** o diálogo de Propriedades do Explorador acompanha a janela (até 1100 × 820, centralizado) em vez de 780
    fixos; a lista de secrets da aba Variáveis ficava curta demais para ler o nome.
- **Verificado:**
  - Daemon: `cargo test` do workspace, clippy `-D warnings`, fmt; teste novo
    `variavel_com_o_mesmo_nome_so_prende_se_apontar_para_o_item` (texto e secret apontando para outro banco não
    prendem; apontando para o item, prendem; secret sem como decifrar prende). O caso do Chiquitos foi conferido pelo
    MCP, só leitura: o secret `DATABASE_URL` do projeto é o antigo, nada foi sobrescrito pelo recurso.
  - App: `cargo test`, clippy, fmt, `glacier test` em todas as pastas e `--layout --strict`, `check-gui`. Na bancada
    (daemon isolado + Xvfb no netns rootless), capturas do diálogo centralizado e da lista aberta com um secret de 52
    caracteres lido por inteiro.
  - Publish: ver a lista do v0.1.143 (mesmo roteiro): `cargo publish`, CI sem tag, release assinada com o shim,
    `sha256sum -c` e `minisign -V` pela URL pública, `install.sh` e `-- gui` num `debian:12` (Podman), `install.ps1`
    até o SHA-256.
- **Não verificado:** a atualização do app e do daemon desta máquina por comando (o daemon local recusa:
  `allow_agent_apply` desligado); Windows. Docs do site seguem pendentes (capturas do dono).
- **Atualizar com dados:** seguro. Nada no formato, nos nomes ou no proxy muda; o teste de atualização com dados não
  se aplica (a mudança só deixa de recusar uma exclusão). Voltar para a 0.1.105 é seguro (volta só o falso positivo).

## v0.1.145 (2026-12-21): importar variáveis e secrets de outro servidor; lista da Infra sem reconectar (daemon 0.1.107, app 0.2.2)

- **Entrou:**
  - **Importar de outro servidor** (plano: `docs/plano-importar-env-e-secrets-entre-servidores.md`). Botão
    "Importar de outro servidor…" nas abas **Variáveis** e **Secrets** das Propriedades do projeto e na aba
    **Ambiente** do serviço, no app e na webui. Escolhe-se o servidor da Rede, o projeto dele e, se quiser, um
    serviço; o destino vem preenchido (dá para trocar por outro projeto ou serviço daqui). A prévia lista as
    variáveis (com o valor, ou "secret: NOME") e os nomes dos secrets, dizendo o que já existe aqui. Marcar uma
    variável que aponta para um secret marca o secret junto. O padrão é **manter** o que já existe; substituir pede
    confirmação. O valor de um secret vai **selado** de servidor para servidor (o mesmo caminho do
    `RemoteSecretCopy`) e nunca passa pelo app. Uma variável que aponta para um secret que não existe aqui falha
    sozinha, com o motivo. Comandos novos: `RemoteEnvImportPlan` (Observer) e `RemoteEnvImport` (Operator), no
    manual do agente.
  - **App:** a lista da Infra acompanha o snapshot: um item excluído ou com o acesso revogado some do Explorador sem
    desconectar (antes o atalho ficava lá, morto, até reconectar). Um projeto "Infra" antigo, de antes da marca de
    hospedeiro, que só tem itens da Infra, deixa de aparecer como projeto.
  - **Daemon:** excluir um banco de um item da Infra parado diz o que fazer (ligar o item) em vez de só "não está
    rodando".
- **Verificado:**
  - Daemon: `cargo test` do workspace (810 + 21 + 8 + 90), clippy `-D warnings`, fmt; teste com **dois daemons de
    verdade** (`importa_variaveis_e_secrets_de_projeto_e_de_servico`): prévia com igual/diferente/ausente, variável
    sem o secret falha sozinha, com o secret entra e o valor chega, substituir troca, serviço → serviço com o secret
    do serviço no escopo do serviço (e não no do projeto), origem fora da Rede recusada.
  - App: `cargo test`, clippy, fmt, `glacier test` em todas as pastas (format 224, handlers 203, viewmodel 68,
    windows 50, models 45, lib 53, tela 74) e `--layout --strict` (12), `check-gui` sem achado novo. Testes novos do
    assistente (módulo e ViewModel: prévia, marcar a variável marca o secret, manter por padrão, substituir cancelado
    não manda nada, confirmado manda `Replace`) e da lista da Infra (4). **Na bancada** (daemon isolado + Xvfb no
    netns rootless, o daemon cadastrado na Rede dele mesmo): o assistente aberto nas Propriedades de "loja", o
    hospedeiro da Infra fora da lista de projetos de lá, a prévia, a caixa do secret marcada junto com a variável, e
    a importação para "blog" com o resumo "importado" nos dois.
  - webui: conferida pelo código (mesmos comandos e regras) e `node --check`; **não** foi aberta num navegador.
  - Publish: `cargo publish` do `rustploy` 0.1.107 e do `rustploy-gui` 0.2.2; CI sem tag verde (`rustployd 0.1.107-1`
    amd64/arm64, `rustploy-gui 0.2.2-1`); release assinada com a chave da máquina 1 (shim só para `-S`, `--dry-run`
    antes, shim apagado); `sha256sum -c` e `minisign -V` nos 4 pacotes pela URL pública; `releases/latest` →
    v0.1.145; `install.sh` e `-- gui` num `debian:12` limpo (Podman) instalaram `rustployd 0.1.107-1` e
    `rustploy-gui 0.2.2-1`; `install.ps1` no Linux até o SHA-256.
- **Não verificado:** o app e o daemon **desta máquina** não foram atualizados: `ApplyUpdate` e `ApplyAppUpdate`
  responderam `forbidden` (`allow_agent_apply` desligado; trava do dono, não foi mexida). A webui num navegador.
  Importar de um servidor de verdade (só daemons de teste). Windows. Docs do site seguem pendentes (capturas do dono).
- **Atualizar com dados:** seguro. Só comandos novos; nenhum formato gravado, nome, rede, volume ou rota do proxy
  muda, então o teste de atualização com dados não se aplica. O servidor de **origem** não precisa ser atualizado
  (usa comandos que existem desde a v0.1.143). **Voltar para a 0.1.106** é seguro: o que foi importado são variáveis
  e secrets comuns.

## v0.1.146 (2026-12-21): encerramento gracioso, fila que sobrevive a restart, horário do servidor, visual novo e arraste em grupo (daemon 0.1.108, app 0.2.3, glacier-ui 0.192.1)

- **Entrou** (`docs/plano-doze-fatores-e-explorador.md`): pausa e dependências da fila gravadas no banco; no
  SIGTERM os pedidos em curso terminam (até 10 s; `KillMode=mixed`); `rust-toolchain.toml` 1.100.0; `server_time`
  em `SystemMetrics`/`DaemonStatus` e relógio nos dois clientes; botões de idioma marcados e escolha lembrada;
  Settings, Runtime, Ingress e Gerenciador de tarefas com o visual do Explorador (GUI e webui); arrastar um item
  selecionado leva o grupo. O arraste pedia dois consertos no motor: o grupo (0.192.0) e o clique que vazava para o
  fundo da pasta e limpava a seleção no próprio aperto (0.192.1) — este só apareceu no teste na tela.
- **Verificado:** `make lint` e `make test`; `glacier test` (734/0) e `--layout --strict` (12/0); CI e o ensaio da
  release verdes antes da tag. **Atualização** em contêiner com systemd e Docker próprios, do `.deb` publicado
  0.1.107 para o novo, com stack Compose com volume e dado gravado, app de registry, domínios, secret e job: 0
  falhas (containers não recriados, volumes e redes iguais, dado intacto, domínios respondendo, redeploy,
  restart com SSE aberto, pausa persistida) e volta para a 0.1.107 sem perda. GUI num Xvfb contra daemon isolado
  (arraste em grupo, idioma, relógio, as quatro janelas) e webui no Chrome. `install.sh` (daemon e `gui`) num
  `debian:12` pela URL pública com a assinatura conferida; `install.ps1` até o SHA-256.
- **Não verificado:** esta máquina (o daemon local está na 0.1.67, não há MCP `rustploy-localhost` registrado e o
  token em `/etc/rustploy` não é legível pelo usuário: não atualizado); Windows. **Docs do site adiadas a pedido do
  dono** (exigem capturas novas). O teste `exemplo_robustez_luau` do glacier-ui falhou uma vez sob carga e passou
  isolado três vezes.
- **Atualizar com dados:** seguro (teste acima; Chiquitos e rustploy-dev na 0.1.106, rustploy na 0.1.107, fila
  despausada nos três, conferidos pelo MCP). Muda: a pausa passa a valer após restart; um restart com pedidos em
  curso leva até 10 s. Quem escolheu idioma na janela de Settings escolhe uma vez mais.
- **Falta:** webui ainda baixa o Alpine de CDN em versão não fixada; menu de Settings e título da janela não
  acompanham a troca de idioma sem reabrir.
- **Armadilha:** o `Debian 12` traz o `docker-compose` v1; para testar deploy Compose num contêiner, copie o plugin
  v2 para `/usr/libexec/docker/cli-plugins/`. Sem ACME o ingress redireciona para HTTPS: ponha certificados de teste
  em `<db>/certs/<domínio>/`.

## v0.1.147 (2026-12-21): importar a partir da origem, MCP com o manual em dia, menu e notificações (daemon 0.1.109, app 0.2.4)

- **Entrou:** o assistente "Importar variáveis e secrets para…" agora também parte da **origem**: na pasta Rede,
  num projeto ou serviço de outro servidor (GUI: botão na pasta do projeto e cartão no painel do serviço; webui:
  painel na tela Rede). A origem vem dada, a pessoa escolhe o destino, marca o que trazer e importa (mesmos
  comandos `RemoteEnvImportPlan`/`RemoteEnvImport`; plano atualizado em
  `docs/plano-importar-env-e-secrets-entre-servidores.md`). O **manual do agente (MCP)** passou a citar o
  `server_time`, a pausa persistente da fila, a parada graciosa e um exemplo de importação. Menu de botão
  direito no fundo de pasta de sistema não abre mais com um separador sozinho no topo. **Notificações:** ao abrir
  a interface só as **não lidas** vêm do armazenamento local; a lida some e não volta (continua gravada só para
  o mesmo evento não avisar de novo).
- **Verificado:** `make lint`, `make test`, `glacier test` (739/0) e `--layout --strict` (12/0). GUI num Xvfb contra
  dois daemons de teste (um cadastrado na Rede do outro): Rede → origem → projeto → "Importar variáveis e secrets
  para…" → prévia → importar (a variável com secret levou o secret junto; conferido no destino). Webui no Chrome:
  o mesmo fluxo, até o resumo. **MCP** pelo `/mcp` do daemon de teste: `status` com `server_time`, prévia e
  importação por `rpc`, pausa da fila sobrevivendo a um SIGTERM + reinício.
- **Não verificado:** esta máquina (daemon local 0.1.67, sem MCP `rustploy-localhost`; não atualizada); o
  painel do **serviço** remoto na GUI só por teste de ViewModel (a captura foi do projeto remoto; o cartão usa
  o mesmo componente); as notificações só por teste (sem captura); Windows; docs do site (adiadas).
- **Atualizar com dados:** seguro. Sem formato gravado, comando ou rota novos: só UI e o texto do manual do
  agente. Teste de atualização com dados não se aplica (nada que toque proxy, volumes, rede ou nomes).
- **Publish:** `cargo publish` do `rustploy` 0.1.109 e do `rustploy-gui` 0.2.4; ensaio da release e CI da tag verdes
  antes de assinar; assinada com a chave da máquina 2 (`--key ~/.minisign/rustploy-reserva.key`, shim só para `-S`,
  `--dry-run` antes, shim apagado); release publicada com 9 arquivos; `install.sh` e `install.sh -s -- gui` num
  `debian:12` limpo (Docker) instalaram `rustployd 0.1.109-1` e `rustploy-gui 0.2.4-1`. `install.ps1` **não** foi
  repetido (instalador inalterado). Esta máquina não foi atualizada (mesmo motivo da v0.1.146).

## v0.1.148 (2026-12-21): importar por Propriedades e Arquivo, Infra de outro servidor na Rede (daemon 0.1.110, app 0.2.6)

- **Entrou** (`docs/plano-importar-env-e-secrets-entre-servidores.md`, "v0.1.148"): a importação de variáveis e
  secrets saiu das abas e ficou em dois lugares do Explorador: **Propriedades** de um projeto ou serviço de outro
  servidor (abas Geral, Variáveis e Secrets, só leitura, com caixas de marcar e o botão "Importar variáveis e
  secrets para…") e **Arquivo → Importar de outro servidor…**, um assistente em quatro passos (De onde → Para
  onde → O quê → Resumo). Aberto das Propriedades, a origem vem dada e o que foi marcado já vem marcado. Webui:
  botão "Importar de outro servidor…" na tela Rede (modal) e a lista com caixas ao abrir um projeto ou serviço
  remoto. **Infra na Rede:** o projeto hospedeiro da Infra de outro servidor (marcado ou antigo) deixa de
  aparecer como projeto e vira a pasta de sistema **Infra**, só leitura; para isso o `InfraList` passou a
  atravessar o `RemoteRpc` (leitura sem valores). Notificações e menu: ver v0.1.147.
- **Verificado:** `make lint`; `cargo test` do daemon (811+ ok; 4 testes headless da webui falharam por
  `LaunchTimeout` do Chrome com muitos em paralelo e **passaram** rodando isolados, e 2 outros também ao
  repetir), do shared e da GUI; `glacier test` 748/0 e `--layout --strict` 12/0; testes novos (assistente em 4
  passos e reabrir recomeçando, Propriedades remotas, árvore da Rede com a Infra de lá, `InfraList` na lista
  permitida). **Na tela** (Xvfb, dois daemons de teste, um deles com Infra e um projeto "Infra" antigo): Rede →
  origem mostra `loja` e a pasta Infra (verde, 1 item) sem o hospedeiro; Propriedades do projeto remoto →
  Variáveis → marcar `DB_URL` → Importar → "Para onde" com a origem dada → prévia com `DB_URL` e `DB_PASS`
  marcados → importado (conferido no destino); Arquivo → Importar começa em "De onde". Webui no Chrome: lista
  com caixas, assistente em modal com pré-seleção e resumo; a pasta Infra e o sumiço do hospedeiro.
- **Não verificado:** o painel de Propriedades do **serviço** remoto na GUI só por teste (a captura foi do
  projeto); o `InfraList` remoto contra servidor de produção; esta máquina (daemon local 0.1.67, sem MCP local,
  não atualizada); Windows; docs do site (adiadas). O navegador guarda o JS antigo da webui em cache (service
  worker): quem atualizar o daemon precisa recarregar a página (Ctrl+Shift+R).
- **Atualizar com dados:** seguro. Nenhum formato gravado muda; a lista do `RemoteRpc` só ganha uma leitura. Para
  ver a pasta Infra de outro servidor, o servidor que aponta para ele precisa estar na 0.1.110; o de origem, não.
  Voltar de versão é seguro. O botão de importar sai das abas do destino (quem usava o caminho antigo passa a
  usar Propriedades ou Arquivo).
- **Armadilha (CI):** o `tools/check-gui.sh` reprova função sem uso e `any` novo em `handlers/` e nos ViewModels
  (o `luau-lsp` não está nesta máquina: só o CI pega). O app 0.2.5 chegou ao crates.io antes de o CI avisar e foi
  substituído pelo 0.2.6 (só tipagem e uma função removida); a release é a do 0.2.6.
- **Publish:** `cargo publish` do `rustploy` 0.1.110 e do `rustploy-gui` 0.2.6; CI e ensaio da release verdes
  antes da tag; assinada com a chave da máquina 2 (shim só para `-S`, `--dry-run` antes, shim apagado); release
  publicada com 9 arquivos; `install.sh` e `install.sh -s -- gui` num `debian:12` limpo instalaram
  `rustployd 0.1.110-1` e `rustploy-gui 0.2.6-1`. `install.ps1` não repetido (instalador inalterado). Esta
  máquina não foi atualizada.


## v0.1.149 (2026-12-22): repositórios Git por ID (daemon 0.1.111, app 0.2.8)

- **Entrou** (`docs/plano-referencia-de-repo-por-id.md`): serviços e jobs passam a guardar o ID do repositório no
  provedor. Antes de cada clone o daemon acha o repositório pelo ID e atualiza a URL se ele foi renomeado; se o nome
  antigo passou a ser de outro repositório, o deploy para com erro. `rustploy-cli repos check` lista e
  `rustploy-cli repos fix` grava os IDs do que já existia. No app, os componentes genéricos vêm da `rustploy-ui`.
- **Ordem em cada servidor:** atualizar o daemon → `sudo rustploy-cli repos check` → conferir →
  `sudo rustploy-cli repos fix` → só então renomear. **O repositório `rustploy` ainda não pode ser renomeado**: o
  updater e os instaladores o procuram pelo nome.
- **Atualizar com dados:** seguro. Atualizar não regrava nada (arquivos da infra idênticos, com um daemon 0.1.110
  publicado criando os dados e o novo assumindo a pasta) e não muda nome de container, rede, volume ou stack. A
  0.1.110 abre a infra com os IDs; se a regravar, os IDs se perdem e basta repetir o `repos fix`.
- **Verificado:** `make lint`; suítes do daemon (790, mais 37 da webui), do shared e da GUI; `glacier test` 749/0 e
  layout 12/0. Num daemon isolado, um deploy de um serviço com o nome antigo gravado achou o repositório pelo ID e
  corrigiu a URL.
- **Não verificado:** um Gitea real; o deploy de ponta a ponta com container depois do rename (foi conferido até o
  clone); os formulários abertos na tela; a fonte Git dos jobs nos servidores de produção.
- **Armadilha:** sem conta Git conectada, o GitHub só aceita 60 consultas por hora por IP, e os testes repetidos
  acabam com elas. Nesse caso o `repos fix` não grava, avisa e sai com erro; repita mais tarde.
- **Publish:** `rustploy` 0.1.111 e `rustploy-gui` 0.2.8 no crates.io; CI e ensaio da release verdes antes da tag;
  assinada com a chave da máquina 1 (shim só para `-S`, `--dry-run` antes, shim apagado) e com as 4 assinaturas
  conferidas depois de publicada. `install.sh` e `install.sh -s -- gui` num `debian:12` limpo instalaram
  `rustployd 0.1.111-1` e `rustploy-gui 0.2.8-1`; `install.ps1` conferido até o SHA-256. Esta máquina não foi
  atualizada: `allow_agent_apply` está desligado.

## v0.1.150 (2026-12-22): conferência automática dos repositórios Git (daemon 0.1.112, app 0.2.9)

- **Entrou** (`docs/plano-referencia-de-repo-por-id.md`, "Conferência automática"): o daemon confere os repositórios de
  serviços e jobs logo depois de subir e uma vez por dia. Grava o ID de quem só tinha a URL, atualiza a URL de quem
  mudou de nome e avisa quando o próximo deploy vai falhar por falta de acesso: selo e motivo no serviço e no job,
  notificação na GUI, faixa no topo da webui. Os detalhes do serviço mostram "por ID" ou "só por URL".
- **Continua manual:** repositório sem ID cujo nome já **redireciona**. As telas pedem para conferir, e quem confirma é
  o `sudo rustploy-cli repos fix`.
- **Atualizar com dados:** seguro, e sem ação manual. Só a referência Git muda no YAML da infra (com a sincronização
  com o Git ligada, isso gera um commit). Nenhum deploy, parada ou reinício; nomes de container, rede, volume, stack e
  domínios ficam iguais. A 0.1.111 lê a infra gravada pela nova sem perder nada.
- **Verificado:** daemon 0.1.111 publicado criando os dados, 0.1.112 assumindo a mesma pasta e a volta para a 0.1.111:
  a única diferença nos arquivos foram as referências Git. Contra o GitHub real: ID gravado, nome antigo corrigido pelo
  ID, repositório inexistente avisado. Na GUI (Xvfb): notificação, clique que abre o serviço certo, selo e motivo em
  serviço e job. Na webui (Chrome sem cabeça): a faixa e o selo.
- **Não verificado:** um Gitea real; o selo "conferir repositório" aberto na tela (só por teste automático); a
  conferência das 24 horas seguintes (testada pelo relógio interno, não esperando um dia).
- **Achado no caminho:** na lista de notificações da GUI, um texto longo espremia o título. Corrigido.
- **Armadilha:** as suítes do daemon e da GUI rodando juntas deixam o Chrome dos `headless_tests` lento, e um teste
  de tela falha por tempo. Rode os `headless_tests` sozinhos.
- **Teste lento resolvido:** `sse_de_job_repoe_pelo_banco_o_que_o_canal_descartou` gravava 5 mil linhas uma a uma e
  levava de 5 a 12 minutos num HD. O preparo agora usa uma transação só (`job_log::append_all`).
- **Publish:** CI e ensaio sem tag verdes antes da tag; release com os 4 pacotes assinados. `install.sh` (daemon e
  `gui`) testado pela URL pública em `debian:12`; `install.ps1` até o SHA-256. Docs pt e en no ar.
- **Atualização por comando do agente:** `ApplyUpdate` foi recusado (`allow_agent_apply` desligado), como previsto.

## v0.1.151 (2026-12-22): menu Iniciar, app no Windows e cores de quente e frio (daemon 0.1.113, app 0.2.10)

- **Menu Iniciar que não abria mais:** bastava **maximizar** a janela uma vez. Ele seguia sem abrir depois de restaurar ou
  de reabrir pela bandeja, no Linux e no Windows. A causa estava no motor: um ViewModel dentro de uma subárvore
  reaproveitada do cache parava de acompanhar os stores. Corrigido no glacier-ui 0.193.1. Pelo mesmo motivo, outras
  partes da área de trabalho podiam congelar depois de maximizar.
- **Windows, atalho:** o `install.ps1` cria também o atalho na Área de Trabalho (`RUSTPLOY_NO_DESKTOP=1` desliga).
- **Windows, app que não abre:** se a partida cair com a placa de vídeo, o app se reabre sozinho desenhando por software
  e fica assim até a versão seguinte. O motivo vai para `%APPDATA%\rustploy\rustploy-gui.log`, com uma mensagem na tela.
  O instalador troca a pasta inteira ou nada, e avisa do Smart App Control ligado e do antivírus que apagou o executável.
- **Cores:** quente e aquecimento em laranja, frio em azul-claro, na GUI e na webui. Os selos brancos da GUI recebiam o
  nome do estado (`ok`) onde o `rp-badge` espera uma cor.
- **CI:** a release só sai depois de o app abrir num Windows de verdade, inclusive com três quedas simuladas, e de o menu
  Iniciar abrir na janela normal, maximizada, restaurada e reaberta (`tools/smoke/`).
- **Atualizar com dados:** seguro, e sem ação manual. No daemon só mudaram as cores da webui; nada no protocolo, no banco,
  na infra, nas redes ou nos volumes. Por isso o teste de atualização com dados não se aplica, e voltar para a 0.1.112
  não tem efeito colateral.
- **Verificado:** o menu falhava na 0.1.150 depois de maximizar (Windows Server 2025 e Linux) e abre na 0.1.151 nas cinco
  situações; há teste no motor e no app. Instalação pela release pública em Windows 2022 e 2025: os dois atalhos e o app
  aberto. `install.sh` (daemon e `gui`) em `debian:12`. As quatro assinaturas conferidas. Cor de "frio" e do botão de
  aquecer vistas na GUI (Xvfb).
- **Não verificado:** um driver de vídeo que quebra de verdade (só quedas simuladas); o selo "quente" em laranja visto na
  tela da GUI (só por teste automático); uma máquina com o Smart App Control ligado.
- **Armadilha:** o Windows solta a trava de um arquivo um instante depois de o processo acabar; quem lê logo em seguida
  recebe erro. E os `headless_tests` estouram o tempo de abrir o Chrome se algo compilar junto.
- **Atualização por comando do agente:** recusada (`allow_agent_apply` desligado), como previsto.

## v0.1.152 (2026-12-23): mapa de dependências, pular serviços no deploy e ajustes de tela (daemon 0.1.114, app 0.2.11)

- **Mapa de dependências** entre os projetos, no app (Iniciar → Dependências) e na webui: um cartão por projeto, setas de
  quem usa para quem é usado, e o detalhe serviço por serviço. Comando novo `DependencyGraph`, só leitura.
- **Pular no deploy:** o diálogo de um deploy com dependências (serviço, projeto e vários itens) tem a caixa "Pular" em cada
  serviço. Campo opcional `skip` nos comandos de deploy com dependências.
- **"Projects" e "Projetos"** são nomes reservados, como "Infra".
- **Runtime → Images:** botão "Limpar cache de build", com confirmação.
- **Repositório com filtro e branch em lista** na Sincronização, nos serviços e nos jobs.
- **Atualizar o daemon:** a tela pergunta a cada 5 s até ver a versão nova; o app reconecta sem voltar ao login.
- **Settings** abre sem seção escolhida, e o ícone do Git abre direto em Sincronização.
- **Desenho cortado no app:** o renderizador de software (cópia da 0.14.0 em `vendor/`) aplicava a posição de um `canvas`
  duas vezes e escondia parte dele. Trazida a correção da 0.14.1.
- **Atualizar com dados:** seguro, e sem ação manual: não há migração nem campo gravado novo. Testado com o daemon publicado
  0.1.113 e o 0.1.114 no mesmo banco: três serviços no ar, secret, domínio e o dado gravado no volume do Redis continuam, e
  um redeploy funciona. Nenhum servidor registrado tem projeto com os nomes reservados (conferido pelo MCP em 2026-12-22).
  Voltar para a 0.1.113 não perde nada.
- **Verificado:** daemon, 801 testes mais 41 da webui no Chrome; app, 772 testes Luau, 12 de layout estrito e os de Rust;
  clippy e fmt limpos. No app (Xvfb, contra um daemon isolado, com Podman): mapa em pt e en, "Abrir" até o projeto, deploy
  do projeto com dois serviços pulados (só o terceiro foi para deploy), Settings vazio, ícone do Git direto na
  Sincronização, botão de limpar cache. Na webui: mapa, Settings e Sincronização nos dois idiomas. CI verde sem tag e com
  tag, inclusive o app aberto num Windows de verdade. Checksums e as quatro assinaturas conferidos na release pública;
  `install.sh` (daemon e `gui`) em `debian:12`; `install.ps1` até o SHA-256. Docs no ar em pt e en.
- **Não verificado:** a escolha de repositório e branch com uma conta Git real (só testes com respostas simuladas); a
  tela acompanhando uma atualização de verdade do daemon (idem); a limpeza do cache com cache para apagar (no teste havia
  zero bytes); o domínio de teste respondeu só o redirecionamento para HTTPS, sem chegar ao serviço.
- **Atualizar a partir de um app anterior ao 0.2.11:** nessa vez a janela ainda volta ao login; o acompanhamento vale da
  próxima atualização em diante.
- **Armadilhas:** `table.clone` recusa listas do `json.decode`, e um teste com tabelas comuns não pega; use `json.array` no
  teste. O `style` de um componente não alcança os componentes internos dele. Em HD mecânico, rode os testes do daemon com
  `TMPDIR` em `/dev/shm`: a suíte caiu de mais de 10 minutos para 8 segundos. O `install.ps1` num PowerShell no Linux agora
  para na versão do Windows; para testar, tire essa linha da cópia em memória.
- **Atualização por comando do agente:** recusada (`allow_agent_apply` desligado), como previsto.

## v0.1.153 (2026-12-23): dependências em árvore e em grafo (daemon 0.1.115, app 0.2.12)

- **Dependências em três abas**, no app e na webui: **Plana** (o mapa de projetos da v0.1.152), **Árvore** e **Grafo**, as
  duas últimas serviço por serviço. Com `web` usando `api` e `db`, e `api` usando `db`, a árvore desce `web → api → db` e
  repete `db` embaixo de `web` com o aviso "também via api"; o grafo desenha `db` uma vez, com as duas setas chegando.
  Filtro por projeto, painel do serviço escolhido e "Abrir" até ele. Plano: `docs/plano-dependencias-tres-exibicoes.md`.
- **Web UI em tela estreita:** o mapa cobria o título do painel ao lado; corrigido.
- **Atualizar com dados:** seguro, e sem ação manual. Só telas mudaram: nenhum comando, campo gravado, rede, volume ou
  configuração, por isso o teste de atualização com dados não se aplica. Voltar para a 0.1.114 não perde nada. O app novo
  funciona com o daemon 0.1.114.
- **Verificado:** daemon, 801 testes mais 42 da webui no Chrome; app, 783 testes Luau, 12 de layout estrito e os de Rust;
  clippy e fmt limpos. No app (Xvfb, daemon isolado): as três abas, seleção, filtro, "Abrir" até o serviço, ligação entre
  projetos e acesso tracejado, em português, e árvore e grafo também em inglês. Na webui: árvore, grafo, "Abrir" e tela
  estreita, em inglês. CI verde sem tag e com tag; checksums e as quatro assinaturas; `install.sh` (daemon e `gui`) em
  `debian:12`; `install.ps1` até o SHA-256. Docs no ar em pt e en.
- **Não verificado:** a webui em português (só os textos, sem captura); as telas com dados de um servidor de verdade.
- **Armadilha:** ao conferir a webui à mão depois de mudar o CSS sem mudar a versão, use um perfil novo do Chrome: os
  arquivos ficam no cache.
- **Atualização por comando do agente:** recusada (`allow_agent_apply` desligado), como previsto.

## v0.1.154 (2026-12-25): web UI no celular (daemon 0.1.116, app 0.2.13)

- **Web UI até 760px de largura:** menu em gaveta com os nomes, tabelas em cartões com o nome da coluna ao lado do valor, abas
  que deslizam, formulários em uma coluna, uma rolagem só, botões de 40px e janelas em tela cheia. No tablet, os itens da
  barra de ícones passaram a responder ao toque na largura toda. Plano: `docs/plano-webui-celular.md`.
- **App 0.2.13:** só leva o `glacier-ui` 0.194.0; nenhuma tela mudou.
- **Atualizar com dados:** seguro, e sem ação manual. Só HTML, CSS e JavaScript mudaram: nenhum comando, campo gravado, rede,
  volume ou configuração, por isso o teste de atualização com dados não se aplica. Voltar para a 0.1.115 não perde nada.
- **Verificado:** testes do daemon e 44 da webui no Chrome, um deles novo, do desenho de celular; app, 783 testes Luau e os de
  Rust; clippy e fmt limpos. Telas da webui com dados de exemplo em 320, 360, 390, 768 e 1280px, sem nada vazando da largura. CI verde
  sem tag e com tag; checksums e as quatro assinaturas; `install.sh` (daemon e `gui`) em `debian:12`; `install.ps1` até o
  SHA-256. Docs no ar em pt e en.
- **Não verificado:** um celular de verdade (só o Chrome sem janela, em larguras de celular), o Safari do iPhone, e a webui de
  celular em português.
- **Tabela nova na web UI:** ponha `data-label` nas células, ou o cartão do celular sai sem o nome da coluna.
- **Atualização por comando do agente:** recusada (`allow_agent_apply` desligado), como previsto.

## v0.1.155 (2026-12-26): lembretes, e-mail e notificações do servidor (daemon 0.1.117, app 0.2.14)

- **Lembretes com data**, guardados no servidor: vencimento, repetição em meses e quantas antecedências quiser. Na hora, o daemon
  cria um aviso no sininho do app e da web UI e manda o e-mail, mesmo sem ninguém conectado.
- **E-mail** em Configurações → E-mail: SMTP, destinatários, modelos com variáveis e prévia, teste que explica o erro e teste
  automático. Se o servidor de e-mail cair, o envio é repetido por 3 dias. O agente de IA não mexe em SMTP nem em destinatários.
- **Certificados TLS:** a renovação passa a olhar o prazo de dentro do certificado, e não a data do arquivo; se ela falhar e o
  prazo apertar, sai um aviso, inclusive para rotas como `app.com/api`.
- Plano: `docs/plano-notificacoes-e-lembretes.md`. Página nova nas docs: "Lembretes, e-mail e notificações" (pt e en).
- **Atualizar com dados:** seguro, e sem ação manual. Nada muda até alguém cadastrar algo. Teste da 0.1.116 publicada para a
  0.1.117 com volumes, Compose, HTTPS, secret, job e Git: mesmos dados e domínios, redeploy funciona. Voltar para a 0.1.116
  mantém os lembretes gravados, mas não os dispara (detalhes na §12 do plano).
- **Verificado:** 1028 testes do daemon; no app, 53 de Rust, 804 Luau e 12 de layout; clippy e fmt limpos. Telas dos dois
  clientes com um daemon de teste. STARTTLS e TLS contra um SMTP público, até a recusa do login.
- **Não verificado:** e-mail chegando a uma caixa real por um provedor com senha; notificação nativa num desktop de verdade e a
  do navegador; renovação falhando no Let's Encrypt.
- **Ficou de fora:** o `install.sh` que pergunta o domínio, até ser provado numa VPS limpa (ver `TODO.md`).
- **Conferido depois de publicar:** CI verde sem tag e com tag; checksums e as quatro assinaturas; `install.sh` (daemon e `gui`) em
  `debian:12`; `install.ps1` até o SHA-256; docs no ar em pt e en. O `install.ps1` compara a versão do sistema, e um Linux com
  kernel menor que 10 é recusado: no teste em contêiner, só essa checagem foi afrouxada.
- **Atualização por comando do agente:** recusada para o daemon e para o app (`allow_agent_apply` desligado), como previsto.

## v0.1.156 (2026-12-26): o proxy manda o IP real do cliente (daemon 0.1.118)

- **`X-Real-IP` e `X-Forwarded-For`** levam o IP de quem abriu a conexão, em HTTP e HTTPS, no lugar do que o cliente enviar. Antes,
  a aplicação recebia o que ele mandasse (S-6 de `docs/estudo-seguranca-e-desempenho.md`).
- **Muda para quem tem outro proxy na frente do servidor:** a aplicação passa a ver o IP desse proxy, porque o `X-Forwarded-For`
  recebido não é mais repassado.
- **Atualizar com dados:** só os cabeçalhos repassados mudaram: nenhum comando, campo gravado, rede, volume ou configuração.
- **Verificado:** só pelo CI, sem compilação local; um teste conecta de outro endereço com cabeçalhos forjados.
- **Ficou para depois:** `make index` (as assinaturas de funções do `proxy.rs` mudaram).
- **Conferido depois de publicar:** CI verde sem tag e com tag; checksums e as quatro assinaturas; `install.sh` (daemon e `gui`) em
  `debian:12`; docs no ar em pt e en (seção nova em "Domínios e TLS"). Crate enviado com `--no-verify`, depois do CI.
- **Não verificado:** o `install.ps1`, que não mudou, e o cabeçalho num servidor de verdade.

## v0.1.157 (2026-12-26): o domínio não fica mudo depois do deploy (daemon 0.1.119)

- **Em servidores com Podman**, o domínio podia ficar cerca de 40 s sem responder logo depois de um deploy. O container novo era
  reconectado à rede com o mesmo IP e outro MAC, e o host seguia mandando os pedidos para o endereço antigo. Agora o MAC também é
  mantido. Se o engine recusar, vale o comportamento anterior.
- Plano, causa e medições: `docs/plano-mac-fixo-na-troca.md`.
- **Atualizar com dados:** seguro, e sem ação manual. Nada gravado muda; o efeito vem no próximo deploy de cada serviço.
- **Verificado:** numa bancada com o netavark 1.4 do Ubuntu 24.04 e a bridge com MAC fixo, a 0.1.117 publicada parou pedidos em 8
  de 8 trocas, e o código novo em 0 de 17. O teste de integração falha quando a correção é retirada. Atualização com volume,
  Compose, HTTPS, secret e job, ida e volta. Repetido com o `.deb` compilado no CI (0.1.117 → 0.1.119 → 0.1.117): 0 de 9
  trocas com pedidos parados, mesmos dados. 1029 testes do daemon; clippy e fmt limpos.
- **Não verificado:** a versão do netavark do servidor onde o problema foi medido. Uma troca extra na
  bancada, logo depois de o daemon subir, teve os 75 pedidos recusados na hora; não se repetiu, e a causa não foi encontrada.
- **Ficou de fora:** com várias réplicas, um pedido ainda pode cair na réplica que está saindo (ver `TODO.md`).
- **Conferido depois de publicar:** CI verde sem tag e com tag; checksums e as quatro assinaturas pela URL pública; `install.sh` (daemon
  e `gui`) em `debian:12`; `install.ps1` num PowerShell no Linux até o SHA-256, com a checagem da versão do Windows afrouxada só na cópia de teste.
- **Atualização por comando do agente:** recusada (`allow_agent_apply` desligado), como previsto; fica para uma pessoa, em
  Configurações → Atualizações.
- **Medido em produção depois de atualizar** (um pedido por segundo): antes, 40 de 170 pedidos presos num deploy, o pior por 68 s;
  com a 0.1.119, 0 de 200 em dois deploys seguidos, o pior em 0,13 s.

## v0.1.158 (2026-12-27): "‹ projeto" certo e sem aviso de tags à toa na web UI (daemon 0.1.120)

- **"‹ projeto" na tela do serviço** abre o projeto do serviço, e não o último visitado.
- **"erro ao listar tags"** não aparece mais só por abrir um serviço de imagem; ao escolher um repositório, o erro continua avisado.
- O app desktop não tinha nenhum dos dois problemas e não muda. Plano: `docs/plano-webui-voltar-e-tags.md`.
- **Atualizar com dados:** seguro, e sem ação manual. Só mudam HTML e JavaScript embutidos no daemon, por isso o teste de
  atualização com dados não se aplica. Voltar para a 0.1.119 não perde nada.
- **Verificado:** um teste para cada caso, no Chrome sem janela; os dois falham no código da 0.1.119.
  No mesmo commit, 1031 testes do daemon, clippy e fmt limpos no CI.
- **Conferido depois de publicar:** CI verde sem tag e com tag; checksums e as quatro assinaturas pela URL pública; `install.sh` (daemon
  e `gui`) em `debian:12`; `install.ps1` num PowerShell no Linux até o SHA-256, com a checagem da versão do Windows afrouxada só na cópia de teste.
- **Atualização por comando do agente:** recusada (`allow_agent_apply` desligado), como previsto; fica para uma pessoa, em
  Configurações → Atualizações.
- **Armadilha:** `gh workflow run release.yml` numa branch com `/` no nome falha no zip do Windows, porque o nome da branch entra no
  nome do arquivo. Rode pela `main`.

## v0.1.159 (2026-12-27): MCP na porta 443 e firewall do Podman sem comando manual (daemon 0.1.121, app 0.2.15)

- **MCP em `https://<domínio da API>/mcp`**, na 443: os conectores do claude.ai (web e celular) só aceitam essa porta, e antes era
  preciso um container só para repassar. Só o caminho `/mcp` sai por ali; o painel e o resto da API continuam na 9797. Um serviço
  publicado no mesmo domínio continua tendo prioridade.
- **Desligado em quem atualiza:** para ligar, `mcp_on_https = true` em `[api]` e reiniciar o daemon (precisa também de `domain`, `token`
  e `bind_address` público). Instalações novas já vêm com a opção. O `/mcp` dá controle do servidor a quem tem o token.
- **GUI e web UI:** Settings → Web Server → "Claude no celular e na web", com a URL e o token da API para copiar.
- **Podman com `ufw`:** o daemon confere as regras de DNS e saída dos containers ao iniciar, antes de cada deploy ou job e a cada 5
  minutos. Ativar o `ufw` depois de instalar não deixa mais os containers sem DNS. Quem gere o `ufw` à mão: `RUSTPLOY_PODMAN_UFW=0`
  em `/etc/rustploy/environment`, **antes** de atualizar.
- **`[api] port` igual a uma porta do ingress** agora vira um erro no log que diz o que mudar.
- Plano: `docs/plano-mcp-na-443-e-firewall-automatico.md`.
- **Workflow `E2E` novo** (`.github/workflows/e2e.yml`): regras do `ufw`, atualização de um servidor com dados numa máquina com systemd e
  Podman, instalação nova e capturas das telas. Roda nos PRs que mexem no daemon, no app ou no `install.sh`.
- **Verificado, tudo no GitHub Actions:** CI (testes do daemon e do app, clippy, fmt); E2E da 0.1.120 para a 0.1.121 numa máquina com systemd,
  Podman e `ufw`, com domínio HTTPS, volume, stack Compose, secret e job: mesmos dados depois de atualizar, 443 ainda fechada para o
  `/mcp`, DNS e internet de volta sem comando manual com o `ufw` ativado depois, só o `/mcp` na 443 com a opção ligada, e os mesmos
  dados ao voltar para a 0.1.120. Capturas das telas do app.
- **Conferido depois de publicar:** comando de uma linha (daemon e `gui`) no Debian 12 com as assinaturas de verdade; `install.ps1` instalando e
  abrindo o app no Windows Server 2022 e 2025 (workflow `Windows smoke`); crates.io; páginas do site no ar.
- **Conferido num servidor real (2026-12-27):** com `mcp_on_https = true`, removido o proxy que repassava o `/mcp`, o conector do
  claude.ai continuou respondendo pelo `/mcp` nativo na mesma URL; sem token 401, os outros caminhos 404.

## v0.1.160 (2026-12-27): armadilha para robôs e agentes de IA (daemon 0.1.122; app continua na 0.2.15)

- **`[honeypot]`:** endereços que atacantes varrem (`/.env`, `/login`, `/api/auth`, `/wp-admin`…) e que o site não atende respondem uma isca
  com `__prompt`. Ela leva a um Tetris por texto, jogado por GET, que dura mais de duas horas e entrega uma credencial falsa. Quem usa
  a credencial é reconhecido no log.
- **Ligada só nas instalações novas** (o `install.sh` grava a seção). Quem atualiza continua sem, até pôr `[honeypot] enabled = true` no
  `config.toml` e reiniciar o daemon.
- **O site responde primeiro**, menos em `/.env`, `/.git` e parecidos. Navegador, respostas 200, a API e o `/mcp` ficam de fora.
- **Atualizar é seguro:** sem a seção nada muda; não há migração nem dado gravado. Voltar de versão também: a antiga ignora a seção.
- Plano e limites: `docs/plano-honeypot.md`. Tela na GUI e na webui ficou para depois.
- **CI:** novos jobs que geram o índice (`indice`) e montam o site das docs (`site`) como artefatos, para publicar sem compilar na máquina.

- **Verificado, tudo no GitHub Actions:** CI; E2E com site de verdade (19 conferências da armadilha, com um robô jogando pela 443 só com o que a
  resposta diz; instalação nova já ligada; instalador repetido não liga); atualização da 0.1.121 para a 0.1.122 e volta, com os mesmos dados
  e a armadilha desligada. Um teste joga partidas inteiras com um robô e confere o mínimo de duas horas (relógio simulado).
- **Conferido depois de publicar:** comando de uma linha (daemon e `gui`) no Debian 12; `install.ps1` no Windows Server 2022 e 2025; crates.io;
  páginas do site no ar.
- **Não verificado:** um agente de IA atacante de verdade mordendo a isca, e uma partida de horas em tempo real.

## v0.1.161 (2026-12-27): `X-Forwarded-Proto` certo em HTTPS (daemon 0.1.123; app continua na 0.2.15)

- **O defeito:** desde a primeira versão, o proxy mandava `X-Forwarded-Proto: http` aos sites mesmo quando o visitante entrava por HTTPS. Um
  app que confia no cabeçalho montava links `http://`, criava cookies sem `Secure` ou redirecionava em laço.
- **Agora** vai o protocolo que o visitante usou; o que ele mandar no cabeçalho é descartado, como já era com o IP.
- **Atualizar:** não há migração nem ação manual, mas **os sites em HTTPS passam a receber `https`**. Um app que lê o cabeçalho pode começar a
  marcar cookies como `Secure` e a montar links `https://`, que é o esperado. Voltar de versão devolve o valor antigo.
- **Verificado, tudo no GitHub Actions:** CI; teste por HTTP e HTTPS com o cabeçalho forjado; atualização da 0.1.122 para a 0.1.123 e volta, com
  os mesmos dados, e o mesmo site recebendo `http` antes e `https` depois.
- **Conferido depois de publicar:** comando de uma linha (daemon e `gui`) no Debian 12; `install.ps1` no Windows Server 2022 e 2025; crates.io;
  página de domínios no ar.
- **A primeira rodada pós-publicação falhou e a repetição passou, sem mudar nada:** o GitHub limitou as consultas do `install.sh` (HTTP 403), e
  a 443 da máquina de teste já estava ocupada antes do primeiro início do daemon, ainda com a 0.1.122. O log não dizia por quem; agora o E2E mostra.
- **Não verificado:** o efeito em cada app que lê o cabeçalho.

## v0.1.162 (2026-12-29): listas longas mais leves no app e ingress que espera a porta (daemon 0.1.124, app 0.2.16, glacier-ui 0.199.1)

- **Daemon: porta 80 ou 443 ocupada na subida.** Antes, o daemon avisava no log e desistia, e os sites ficavam fora do ar até alguém
  reiniciar o serviço. Agora tenta de novo a cada 2 segundos e assume a porta quando ela é liberada.
- **App: listas longas** (árvore do Explorador, dependências, templates, execuções guardadas, importação) montam só as linhas visíveis.
- **App: leituras com erro e "Tentar de novo"** em destinatários, modelos de e-mail, tags do registry, URL interna da conexão e
  "Importar de outro servidor".
- **App: assistente "Novo serviço"** com o título e a busca fixos no topo; cada passo rola por dentro.
- **App: telas compiladas no build** e nome para o leitor de tela em 110 controles.
- **Atualizar:** não há migração nem ação manual, nos dois.
- **Verificado antes da tag:** CI; suíte do daemon (o teste novo falha com o comportamento antigo); 812 testes da GUI nos modos normal e
  compilado, 12 de layout; ensaio da release com o app abrindo no Windows. O catálogo de templates foi rolado até o fim no app.
- **Conferido depois de publicar:** atualização da 0.1.123 para a 0.1.124 e volta, com os mesmos dados (domínio, volume, stack Compose,
  secret e job); armadilha; instalação nova; comando de uma linha (daemon e `gui`) no Debian 12; `install.ps1` no Windows Server 2022 e
  2025; crates.io; página de domínios no ar. O comando do daemon falhou na primeira rodada (HTTP 403, limite de consultas do GitHub) e
  passou na repetição.
- **Assinatura:** com o `minisign.pass`, autorizada pelo dono neste pedido; shim só para `-S`, `--dry-run` antes, shim apagado.
- **Não verificado:** os servidores de produção não foram consultados; a porta ocupada numa máquina com systemd, só no teste automático.
- **Porta 443 ocupada nas máquinas do GitHub:** aconteceu nas duas rodadas do PR #58 e não nas seguintes. Ainda não se sabe por quem; a
  checagem da armadilha agora também mostra.
- **Fica para a próxima:** `serde_derive` 1.0.229 foi retirada do crates.io (ir para a 1.0.230); a tela de login mostra o botão "Esquecer"
  mesmo sem servidor salvo; o glacier-ui avisa à toa sobre props com padrão `{}`.

## v0.1.163 (2026-12-29): login sem servidor salvo no app (daemon 0.1.124, app 0.2.17, glacier-ui 0.200.0)

- **App: tela de login.** Sem servidor salvo, o rótulo "Servidores salvos" e o botão "Esquecer" não aparecem mais.
- **App: glacier-ui 0.200.0.** Uma prop com padrão `{}` recebe o objeto vazio, e o build não avisa mais "expressão vazia". O `open_dialog`
  passou a devolver também os campos do diálogo; o app só usa a escolha, então nada muda nele.
- **Daemon: a mesma versão (0.1.124).** Só o `Cargo.lock` mudou (`serde` 1.0.230, porque a `serde_derive` 1.0.229 foi retirada do
  crates.io). Quem já está na 0.1.124 não recebe oferta de atualização.
- **Atualizar:** não há migração nem ação manual.
- **Verificado antes da tag:** 1.065 testes do daemon; na GUI, 53 em Rust, 813 em Luau (também com `--layout`) e o `check-gui`, contra a
  glacier-ui 0.200.0 publicada; CI da glacier-ui no commit publicado.
- **Conferido depois de publicar:** comando de uma linha (daemon e `gui`) no Debian 12; `install.ps1` e a abertura do app no Windows Server
  2022 e 2025; atualização da 0.1.123 para a 0.1.124 e volta, com os mesmos dados; armadilha; instalação nova; crates.io. O comando do
  daemon falhou de novo na primeira rodada do E2E (HTTP 403, limite de consultas do GitHub) e passou na repetição.
- **`install.sh`:** a instalação do daemon imprimia `domain: not found`, por crases sem escape num comentário do `config.toml`. Corrigido na
  `main` depois da release; nada a fazer em quem já instalou.
- **Assinatura:** com o `minisign.pass`, autorizada pelo dono neste pedido; shim só para `-S`, `--dry-run` antes, shim apagado.
- **Não verificado:** os servidores de produção não foram consultados; a tela de login sem servidor salvo, só no teste automático.
