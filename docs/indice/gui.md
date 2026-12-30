# Índice: rustploy-gui (Rust)

> Gerado por `make index`; não editar à mão. Sem números de linha:
> `grep -n "nome" <dir><arquivo>` dá a linha. Cada item: `nome(params) — doc`.
> `.gv`: `<app>`/`<screen>`/`<component>`, `props`, `imports` (`link(rel = import)`), `usa` (componentes instanciados), `script`, `telas` (as `screen(name = …)` do app), `views` (valores de `@view ==`), `abas` (valores de `@tab`/`@*_tab`), `handlers` (`on_*` e `action`, funções Luau) e `motor` (ações do glacier: `window.close`…).
> HTML: `seções` = comentários `── X ──`; `x-data` = componentes Alpine; `chama` = métodos usados em `@click`/`@submit`/….
> Luau: `function x(a)` = global (handler que o `.gv` chama pelo nome), `local x(a)` = privada, `function M.x(a)` = exportada pelo módulo.
> Rust: métodos indentados sob `impl Tipo`; `struct`/`enum` listam campos/variantes;
> `impl A, B for T` = impls de traits comuns (métodos omitidos).

## rustploy-gui/

### build.rs — Build script: logos dos blueprints para o release, `.desktop` no `cargo install` e recursos do…
fn main()

## rustploy-gui/design/rustploy_design/rustploy_configura_es/

### code.html

## rustploy-gui/design/rustploy_design/rustploy_gerenciador_de_tarefas/

### code.html

## rustploy-gui/design/rustploy_design/rustploy_gerenciador_de_volumes/

### code.html

## rustploy-gui/design/rustploy_design/rustploy_ingress/

### code.html

## rustploy-gui/design/rustploy_design/rustploy_login/

### code.html

## rustploy-gui/design/rustploy_design/rustploy_o_explorador/

### code.html

## rustploy-gui/design/rustploy_design/rustploy_rea_de_trabalho/

### code.html

## rustploy-gui/design/rustploy_design/rustploy_runtime/

### code.html

## rustploy-gui/design/rustploy_design/rustploy_servi_o_worker/

### code.html

## rustploy-gui/src/

### embedded.rs — Assets embutidos no binário — modo standalone (só em builds de release).
fn assets() -> EmbeddedDirs — Cada pasta sob o prefixo lógico que o markup usa: `views/` (templates `.gv`, estilos e scripts…
(2 testes)

### main.rs — Rustploy (glacier-ui) — desktop client whose UI is described in XML templates and rendered by the…
fn main() -> iced::Result
fn limit_malloc_arenas() — Limita o malloc do glibc a 2 arenas (o mesmo que `MALLOC_ARENA_MAX=2`), antes de subir qualquer…

## rustploy-gui/src/app/

### mod.rs — Rustploy (glacier-ui) — desktop client whose UI is described in XML templates and rendered by the…
fn run() -> iced::Result — Sobe o daemon multi-janela e roda o loop do iced até a última janela fechar.

### updater.rs — A ponte nativa do "Atualizar app": o que o Luau não consegue fazer sozinho (baixar o pacote pela…
const REPOSITORY — Repositório das releases do app.
const HELPER — O helper root e o binário que ele troca.
const CACHE_SUBDIR — Relativo ao cache do usuário.
const PORTABLE_DIR_NAME — Windows: a pasta que o `install.ps1` cria em `%LOCALAPPDATA%` e o helper que vem no zip.
enum InstallKind { Deb, Zip, Other } — Como este executável foi instalado: só `.deb` e o zip do `install.ps1` se atualizam pelo app.
impl InstallKind
  fn label() -> &'static str
fn install_kind_of(executable, portable_dir) -> InstallKind
fn portable_dir() -> Option<PathBuf> — `%LOCALAPPDATA%\Rustploy`, só no Windows.
fn staging_dir(install_dir) -> PathBuf — `<pasta-do-app>-update`.
fn install_kind() -> InstallKind
fn can_update() -> bool — O app pode se atualizar sozinho? `.deb` + helper + `pkexec`, ou zip + helper.
fn find_in_path(program) -> Option<PathBuf>
fn without_console(command) -> &mut Command — Sem janela de console piscando quando o app roda um programa no Windows.
fn updates_dir() -> Result<PathBuf, String> — `$XDG_CACHE_HOME` ou `~/.cache`, resolvido como o helper espera.
struct InstallState { running, phase, done, total, abort, result } — O andamento da instalação, lido pelo Luau (`app_update.install_status`) enquanto a thread de…
fn install_state()
fn set_phase(phase)
fn download(url, destination, max_bytes, abort) -> Result<(), String> — Baixa `url` para `destination` pela camada de rede do glacier (`glacier_ui::net`), seguindo até 5…
fn validate_package_name(name, start, end) -> Result<(), String> — O nome vira parte de um caminho: só letras, dígitos e `._+-~`, com o começo e o fim dados.
fn validate_deb_name(deb_name) -> Result<(), String>
fn validate_zip_name(zip_name) -> Result<(), String>
fn select_windows_zip(assets, tag) — O zip do Windows da release (`rustploy-gui-windows-<tag>.zip`) e a `.minisig` dele, só entre os…
struct PendingSwap { helper, install_dir, zip, signature } — A troca já conferida, esperando o `restart` (que fecha esta janela para o helper agir).
fn install(package_url, signature_url, package_name, abort) -> Result<String, String> — Baixa o pacote certo para este jeito de instalar.
fn install_start(package_url, signature_url, package_name) -> Result<(), String> — Começa a instalação numa thread (o download e o `pkexec` bloqueiam: na thread da UI a janela…
fn install_cancel()
fn prepare_portable(zip_url, signature_url, zip_name, abort) -> Result<String, String>
fn last_line(stderr) -> String
fn take_last_result() -> Option<(bool, String)> — O resultado da última troca no Windows (`result.json` do helper), lido uma vez só.
fn parse_last_result(text) -> Option<(bool, String)>
fn install_deb(deb_url, signature_url, deb_name, abort) -> Result<String, String> — Baixa o pacote e a assinatura para o cache do usuário e chama o helper por `pkexec`.
fn restart() -> Result<(), String> — Abre uma nova instância do app e encerra esta.
fn install_lua(lua) -> LuaResult<()> — Instala o global `app_update` numa VM Luau nova.
const INSTALLED_BINARY, MAX_DEB_BYTES, PORTABLE_HELPER, WINDOWS_PACKAGE, INSTALL, PENDING_SWAP
(17 testes)

## rustploy-gui/src/bin/rustploy-gui-update/

### helper.rs — O helper de verdade (só Unix: `geteuid`, `getpwuid_r`, dpkg).
const USER_CACHE_SUBDIR — Relativo à home do usuário que chamou.
fn trusted_keys() -> Vec<String> — As chaves em que este helper confia: as de produção embutidas em `update-core`.
fn home_of(uid) -> Result<PathBuf, String> — A home de `uid` na tabela de usuários (`getpwuid_r`), nunca de `$HOME`.
fn allowed_dir() -> Result<PathBuf, String> — De onde este helper aceita um `.deb`: o cache do usuário que rodou o `pkexec`.
fn run() -> ExitCode
const STATE_DIR, BINARY, MAX_DEB_BYTES
(3 testes)

### main.rs — `rustploy-gui-update` — o helper root que instala o `.deb` **assinado** do app desktop.
fn main() -> std::process::ExitCode
fn main() -> std::process::ExitCode

### portable.rs — O helper no Windows: troca a pasta do app portátil (`%LOCALAPPDATA%\Rustploy`) pela do zip…
const PACKAGE — O que o comentário assinado do zip tem de dizer (`tools/sign-release.sh`).
const ZIP_ROOT — A pasta de topo do zip (`release.yml`, passo "Package").
const WAIT_FOR_APP — Quanto o `swap` espera o app fechar (a pasta só pode ser renomeada sem o `.exe` aberto).
fn staging_dir(install_dir) -> PathBuf — `<pasta-do-app>-update`, ao lado da pasta do app (mesmo volume, para o `rename` funcionar).
fn check(install_dir, zip, signature, keys) -> Result<String, String> — Confere a assinatura do zip e o que ela afirma; devolve a versão (a da tag, `0.1.22`).
fn read_limited(path, max_bytes) -> Result<Vec<u8>, String>
fn extract(zip, destination) -> Result<PathBuf, String> — Extrai o zip em `destination` (que não pode existir).
fn swap(install_dir, zip, signature, keys, wait) -> Result<String, String> — Confere, extrai e troca a pasta do app.
fn write_result(install_dir, result)
fn reopen(install_dir)
fn run() -> ExitCode
const ARCH, BINARY, MAX_ZIP_BYTES, MAX_SIGNATURE_BYTES, RESULT_FILE
(11 testes)

## rustploy-gui/src/startup/

### mod.rs — A partida do app no Windows, onde não há terminal: sem isto, um driver de vídeo que derruba o…
fn run(app) -> iced::Result
enum Renderer { Gpu, Software } — Com o que desenhar nesta partida.
impl Renderer
  fn choose(previous_state, version) -> Self — Decide pelo que a partida anterior deixou escrito.
  fn state(version) -> String — O que fica escrito durante a partida.
(3 testes)

### windows.rs — A parte do Windows: a trava, o vigia da janela, o filtro de exceções e a mensagem de erro.
const RETRY — Posta no processo que o app reabre depois de cair: ele espera o anterior sair.
const SIMULATE — Só para o teste no CI (`windows-smoke.yml`): `panic`, `fault` ou `abort` derrubam a partida com a…
const STEADY — Janela visível por este tempo: os primeiros quadros saíram e a placa aguentou.
const CAN_RETRY — Esta partida pode ser refeita por software: está na placa e a janela ainda não firmou.
const STATE — O `startup-state`, travado até o processo acabar.
fn run(app) -> iced::Result
fn choose_renderer(path)
fn lock_state(path) -> Option<File>
fn write_state(file, text)
fn startup_succeeded() — A partida com a placa deu certo: apaga a marca.
fn watch_window()
fn has_visible_window() -> bool
fn install_crash_handlers()
fn on_fault(information) -> i32 — Queda dentro de código nativo (o driver de vídeo, quase sempre), que o Rust não vê.
fn retry_or_explain() — Reabre o app por software se a partida ainda não tinha firmado; senão, diz o que houve.
fn message_box(text)
fn log(message) — Acrescenta ao log; recomeça o arquivo quando passa de 1 MB.
fn simulate_crash()
const VERSION, CREATE_NO_WINDOW, LOG

## rustploy-gui/tests/

### app_manifest.rs — O que o Luau não alcança: o manifesto do `app(...)` (título, tamanho e fontes das janelas), a…
fn boot() -> GlacierUI — Boots the engine the way `main.rs` does, but from the workspace root so the workspace-relative…
fn cd_ws_root() — Cd's to the workspace root (idempotent — safe alongside `boot`).
fn comments_outside(src) -> String — Remove os comentários (`//` e `/* … */`) para que "a primeira tag" seja a primeira tag de verdade…
fn after_file_types(source) -> &str — O que vem depois das declarações `type X = …`/`type X from …` do topo do arquivo.
fn gv_files(dir, out)
testes: explorer_list_with_every_menu_builds_iced_elements, every_screen_builds_iced_elements, only_the_active_screen_is_evaluated, windows_declare_title_and_size, app_declares_fonts_and_daemon_settings, every_template_starts_with_a_header, context_menus_belong_to_a_view_model, explorer_menu_actions_exist, on_submit_is_only_used_on_forms, mini_apps_import_the_shared_components_they_use, child_windows_declare_a_minimum_size, child_windows_can_be_resized

### columns.rs — Nenhuma linha de `.gv`, `.gss` ou `.luau` passa de 79 colunas.
fn sources(folder, files)
fn is_import_path(line) -> bool — `href = "…",` sozinho na linha.
const LIMIT, GENERATED
testes: no_line_is_wider_than_the_limit

### layers.rs — A arquitetura em camadas de `views/scripts/`: cada camada só requer as de baixo.
fn cd_gui_root()
fn luau_files(dir, out)
fn normalize(path) -> PathBuf — `a/b/../c` → `a/c`, sem tocar no disco.
fn module_file(base, request) -> Option<PathBuf>
fn resolve(from, request) -> Option<PathBuf> — Como o motor acha o arquivo de um `require`.
fn rank(path) -> usize — 0 = a mais baixa; a entrada (os arquivos soltos da raiz) fica acima de todas.
fn requires(source) -> Vec<(usize, String)> — Os `require("…")` literais de um arquivo, com a linha.
const SCRIPTS, LAYERS
testes: layers_only_depend_downwards, module_paths_kept_as_text_resolve

### locales.rs — Os catálogos de idioma (`locales/en.json` e `locales/pt-BR.json`) e as views que os usam.
fn read_catalog(name) -> BTreeMap<String, String>
fn view_files(directory, out)
fn keys_used_in_views() -> BTreeSet<String> — Toda chave de `t("chave"…)` (glacier-ui 0.169) ou `{t('chave'…)}` escrita nas views, e de…
fn looks_semantic(key) -> bool
testes: every_key_used_in_the_views_exists_in_both_languages, no_semantic_key_is_left_unused, both_languages_have_the_same_semantic_keys, every_source_text_translated_to_english_also_exists_in_portuguese

### start_menu.rs — O menu Iniciar abre com a janela maximizada e depois de restaurada.
fn find(node, pick) -> Option<T>
fn write(engine, key, value)
fn menu_is_open(engine) -> bool
testes: start_menu_opens_after_maximizing_and_restoring

## rustploy-gui/tests/fixtures/

### every_view.component.gv — A tela de cada visão, pela chave `view` do store.
<component>
imports: DeploymentsView, Desktop, Explorer, HomeDependencies, HomeDeployEngine, HomeInfra, HomeIngress, HomeMonitoring, HomeNotifications, HomeRunning, HomeRuntime, HomeSchedules, HomeSettings, HomeVolumes, JobScreen, Login, ProjectProperties, ServiceDetail
usa: ServiceDetail
views: desktop, running, notifications, monitoring, dependencies, ingress, deploy_engine, runtime, volumes, infra, settings, schedules, deployments, explorer, project_services, service, job

### stores_de_tela.luau — Os testes semeiam e leem estado de tela por nome.
local adapta(tela)
function M.e_campo(nome) — - o nome é um campo de store?
function M.wrap(component) — - envolve o `component` do runner

### views.gv — O app dos testes: os estilos do app de verdade e uma janela só, que mostra a tela da visão pedida…
<app>
telas: app

### views.screen.gv — A janela única dos testes, com o script da janela principal.
<screen "Rustploy">
imports: EveryView
script: ../../views/scripts/app.luau

## rustploy-gui/tests/format/

### dashboard.test.luau
local par(nome, projeto, extras)
function test_deployments__filtra_por_servico_ou_projeto_e_formata_o_estado() — - filtra por serviço ou projeto e formata o estado
function test_cards_de_servico__status_porta_e_metricas() — - status, porta e métricas
function test_cards_de_servico__sem_metricas_o_card_mostra() — - sem métricas o card mostra —
function test_cards_de_servico__o_container_primario_e_o_live_senao_o() — - o container primário é o live; senão o primeiro em execução; +N quando há - mais
function test_cards_de_servico__descricao_cortada_leva_o_popover() — - a linha cortada do cartão leva a descrição inteira no popover
function test_cards_de_servico__o_selo_de_aquecimento_so_existe_quando_ha() — - o selo de aquecimento só existe quando há warm
function test_cards_de_servico__a_busca_casa_servico_ou_projeto() — - a busca casa serviço ou projeto
local linhas_para(n)
function test_grade__1_a_3_colunas_todas_as_fileiras_com_a_mesma_largura() — - 1 a 3 colunas, todas as fileiras com a mesma largura
function test_grade__a_ultima_fileira_e_completada_com_cards_vazios_a_grade() — - a última fileira é completada com cards vazios (a grade não tem grid)
function test_grade__o_card_vazio_carrega_os_campos_do_cartao_como_texto() — - o card vazio carrega os campos do cartão, como texto
function test_grade__sem_servicos_nao_ha_fileiras() — - sem serviços não há fileiras
function test_runtime__runtime_rows_ordena_por_nome_e_resume_a_imagem() — - runtime_rows ordena por nome e resume a imagem
function test_runtime__imagens_ordenadas_por_tag_sem_sha256_com_none() — - imagens: ordenadas por tag, sem sha256: e com <none> para as sem tag
function test_runtime__imagens_em_uso_dono_e_tamanhos_crus_para_ordenar() — - imagens: em uso, dono e tamanhos crus para ordenar
function test_runtime__imagens_somente_em_uso_esconde_as_orfas_e_a_busca_olha() — - imagens: 'somente em uso' esconde as órfãs, e a busca olha tags e dono
function test_runtime__volumes_filtro_de_uso_tamanho_desconhecido_e_dono() — - volumes: filtro de uso, tamanho desconhecido e dono
function test_runtime__redes_ordem_contagem_de_containers_e_filtro() — - redes: ordem, contagem de containers e filtro
function test_runtime__containers_dono_removivel_so_parado_imagem_sem_sha256() — - containers: dono, removível só parado, imagem sem sha256:
function test_runtime__containers_a_busca_olha_nome_imagem_estado_e_dono() — - containers: a busca olha nome, imagem, estado e dono
function test_ingress_portas_e_monitoramento__ingress_uma_linha_por_rota_com() — - ingress: uma linha por rota, com a porta do upstream
function test_ingress_portas_e_monitoramento__ingress_ignora_dominio_em() — - ingress ignora domínio em branco e entende o campo legado
function test_ingress_portas_e_monitoramento__portas_de_host_so_quem_tem_host() — - portas de host: só quem tem host_port, em ordem numérica
function test_ingress_portas_e_monitoramento__uma_linha_por_porta_tcp() — - portas de host: uma linha por porta da lista nova, com a porta do container - e o rótulo
function test_ingress_portas_e_monitoramento__coluna_tls_das_portas() — - portas de host: a coluna TLS diz HTTPS só quando a porta tem tls ligado
function test_ingress_portas_e_monitoramento__url_https_das_portas() — - portas de host: a URL https só nas portas com tls, com o host da conexão
function test_ingress_portas_e_monitoramento__monitoramento_so_servicos_com() — - monitoramento: só serviços com métricas vivas, com valores crus
local info(estado, extras)
local status_dos_passos(i)
function test_motor_de_deploy__sao_oito_passos_do_fila_ao_live() — - são oito passos, do 'Fila' ao 'Live'
function test_motor_de_deploy__em_andamento_os_anteriores_feitos_o_atual() — - em andamento: os anteriores feitos, o atual marcado, os seguintes pendentes
function test_motor_de_deploy__os_quatro_estados_de_obter_caem_no_mesmo_passo() — - os quatro estados de 'Obter' caem no mesmo passo
function test_motor_de_deploy__live_stopped_e_pruning_terminam_com_tudo_feito() — - Live, Stopped e Pruning terminam com tudo feito
function test_motor_de_deploy__falha_marca_o_passo_em_que_estava_achado_no() — - falha marca o passo em que estava, achado no histórico
function test_motor_de_deploy__falha_sem_historico_nao_marca_nenhum_passo() — - falha sem histórico não marca nenhum passo como atual
function test_motor_de_deploy__estado_desconhecido_deixa_tudo_pendente() — - estado desconhecido deixa tudo pendente
function test_motor_de_deploy__detalhe_duracao_entre_transicoes_tipo_e_motivo() — - detalhe: duração entre transições, tipo e motivo
function test_motor_de_deploy__detalhe_a_transicao_corrente_mostra_o_tempo_no() — - detalhe: a transição corrente mostra o tempo no estado e fica 'info'
function test_motor_de_deploy__detalhe_timestamp_invalido_nao_da_duracao() — - detalhe: timestamp inválido não dá duração negativa
function test_motor_de_deploy__executando_agora_traz_estado_tempos_e_os() — - executando agora traz estado, tempos e os passos
function test_motor_de_deploy__a_fila_numera_de_1_e_guarda_o_id_para_cancelar() — - a fila numera de 1 e guarda o id para cancelar
function test_motor_de_deploy__job_e_aquecimento_levam_selo_nas_tres_listas() — - job e aquecimento entram nas três listas, com o selo antes do nome; só - deploy tem "Detalhes"
function test_motor_de_deploy__o_historico_escolhe_o_icone_pelo_resultado() — - o histórico escolhe o ícone pelo resultado
function test_motor_de_deploy__o_historico_leva_o_id_do_projeto() — - o histórico leva o id do projeto, achado pelo serviço
function test_motor_de_deploy__ativos_e_fila_levam_o_id_do_projeto() — - ativos e fila levam o id do projeto, achado pelo serviço

### explorer_search.test.luau — A busca por nome (presentation/explorer_search.luau).
local arvore()
local nomes(termo)
function test_fold__sem_caixa_e_sem_acento() — - maiúsculas e acentos não contam
function test_find__comeco_do_nome_vem_antes() — - começar com o termo vale mais do que só o conter
function test_find__acento_nos_dois_lados() — - acha com acento o que se digitou sem, e o contrário
function test_find__ignora_as_pastas_fixas() — - as pastas fixas da árvore não são resultado
function test_find__vazio() — - termo vazio não acha nada
function test_find__caractere_de_padrao() — - um caractere de padrão é texto comum

### explorer_tree.test.luau — A árvore do Explorador (docs/plano-explorador.md): projetos como pastas, ambientes como subpastas…
local servico(id, nome, projeto, extras)
local entrada()
local nomes(lista)
function test_explorador__raiz() — - os projetos comuns ficam na pasta Projetos, em ordem; a Infra e a Rede - vêm depois
function test_explorador__conteudo_do_projeto() — - dentro do projeto: serviços, atalhos da Infra, jobs e, por último, os - ambientes como subpastas
function test_explorador__indice_por_caminho() — - o caminho é a chave do índice e o que o treeview devolve
function test_explorador__lista_da_pasta() — - a lista da direita mostra a pasta do nó escolhido
function test_explorador__infra() — - a Infra se divide nas três categorias e mostra quantos projetos têm acesso
function test_explorador__ambiente_sem_origem() — - um ambiente cuja origem sumiu fica em Projetos, para não desaparecer
function test_explorador__arvore_achatada() — - a árvore desenhada: só os nós visíveis, com a profundidade, a seta e a - linha divisória antes da…
function test_explorador__endereco_ida_e_volta() — - o endereço `rp://` de um item leva de volta a ele, sem ligar para caixa
function test_explorador__detalhe_longo_cortado() — - um detalhe longo aparece cortado, com o texto inteiro no balão
local com_rede() — A pasta Rede (docs/plano-rede-entre-servidores.md): um servidor remoto por subpasta; os projetos e…
function test_explorador__rede_vazia() — - sem servidor cadastrado a pasta existe e fica vazia
function test_explorador__rede_servidores_e_servicos() — - os servidores em ordem de nome, com o estado da última verificação; só - o servidor buscado tem…
local com_infra_remota(hospedeiro, outros) — A Infra de outro servidor (docs/plano-importar-env-e-secrets-entre-servidores.md, "v0.1.148"): o…
local filhos_do_servidor(dados)
function test_explorador__rede_infra_remota_marcada() — - o hospedeiro marcado some dos projetos e a pasta Infra aparece
function test_explorador__rede_infra_remota_antiga() — - um hospedeiro antigo (sem a marca) só com itens da Infra também some
function test_explorador__rede_projeto_infra_com_servico_comum_fica() — - com outro serviço dentro, o projeto continua à vista
function test_explorador__rede_sem_infra_remota_sem_pasta() — - servidor velho (sem InfraList): nada de pasta Infra

### git_registry.test.luau
function test_provedor_conectado_mostra_o_login() — - provedor conectado mostra o @login
function test_provedor_sem_conta_diz_que_nao_esta_conectado() — - provedor sem conta diz que não está conectado
function test_tipo_desconhecido_aparece_como_veio_e_ausente_como_git() — - tipo desconhecido aparece como veio, e ausente como Git
function test_listas_vazias_viram_e_nao() — - listas vazias viram [] e não {}
function test_repositorios_marcam_private_public_e_branches_so_carregam_o() — - repositórios marcam private/public e branches só carregam o nome
function test_repositorio_renomeado_e_reconhecido_pelo_id() — - repositório renomeado é reconhecido pelo ID, e sem ID vale a URL
function test_format_registry__repos_filtra_pelo_termo_e_formata_contagem_e() — - repos filtra pelo termo e formata contagem e tamanho
function test_format_registry__repos_sem_termo_traz_todos_com_defaults() — - repos sem termo traz todos, com defaults seguros
function test_format_registry__tags_encurtam_o_digest_para_12_e_guardam_o() — - tags encurtam o digest para 12 e guardam o completo
function test_format_registry__tokens_que_nunca_foram_usados_dizem_nunca() — - tokens que nunca foram usados dizem nunca
function test_format_runtime_cleanup__resource_label_traduz_os_conhecidos_e() — - resource_label traduz os conhecidos e devolve o resto
function test_format_runtime_cleanup__sem_execucao_anterior() — - sem execução anterior
function test_format_runtime_cleanup__resumo_soma_os_bytes_e_lista_cada() — - resumo soma os bytes e lista cada recurso
function test_format_runtime_cleanup__um_recurso_com_erro_avisa_e_nao_soma() — - um recurso com erro avisa e não soma contagem
function test_format_runtime_cleanup__execucao_sem_resultados_mostra_so_o() — - execução sem resultados mostra só o cabeçalho

### jobs.test.luau
function test_recorrencia__sem_recorrencia_e_manual() — - sem recorrência é manual
function test_recorrencia__intervalo_diaria_e_semanal() — - intervalo, diária e semanal
function test_recorrencia__o_dia_da_semana_da_a_volta_modulo_7() — - o dia da semana dá a volta (módulo 7)
function test_recorrencia__forma_desconhecida_vira_traco() — - forma desconhecida vira traço
function test_estado__ultima_execucao_nunca_rodando_ok_falhou() — - última execução: nunca, rodando, ok, falhou
function test_estado__aquecimento_aquecendo_vence_quente_e_nil_conta_como() — - aquecimento: aquecendo vence quente, e nil conta como frio
function test_estado__servico_sem_build_nao_tem_selo() — - serviço sem build não tem selo
function test_estado__motivo_de_frio_traduzido() — - o motivo de frio vem do daemon em português: os formatos conhecidos são - traduzidos, o resto…
local resumo(sobrescrita)
function test_tela_schedules__uma_linha_por_job_com_o_total() — - uma linha por job, com o total
function test_tela_schedules__o_dono_mostra_projeto_servico_gatilho_ou_so_o() — - o dono mostra projeto / serviço gatilho, ou só o projeto quando autônomo
function test_tela_schedules__o_nome_comprido_e_truncado_na_exibicao_e() — - o nome comprido é truncado na exibição e guardado inteiro
function test_tela_schedules__running_reflete_o_servidor_ou_o_clique_em_voo() — - running reflete o servidor OU o clique em voo
function test_tela_schedules__proxima_execucao_e_aquecimento() — - próxima execução e aquecimento
function test_tela_schedules__sem_next_run_at_nem_aquecimento_os_campos_tem() — - sem next_run_at nem aquecimento, os campos têm padrão seguro
function test_tela_schedules__job_que_nunca_rodou() — - job que nunca rodou
function test_tela_schedules__sem_jobs_da_e_zero() — - sem jobs dá [] e zero
function test_fila_de_pre_deploy__a_fila_respeita_a_ordem_configurada_e() — - a fila respeita a ordem configurada e resolve o nome
function test_fila_de_pre_deploy__um_job_apagado_por_fora_aparece_como() — - um job apagado por fora aparece como removido, para dar para tirá-lo da - fila
function test_fila_de_pre_deploy__o_id_legado_vale_quando_a_fila_nova_esta() — - o id legado vale quando a fila nova está vazia
function test_fila_de_pre_deploy__os_disponiveis_sao_os_que_ainda_nao_estao() — - os disponíveis são os que ainda não estão na fila
function test_fila_de_pre_deploy__fila_e_disponiveis_juntos_cobrem_todos_os() — - fila e disponíveis juntos cobrem todos os jobs, sem repetir
function test_fila_de_pre_deploy__sem_jobs_da() — - sem jobs dá []
function test_historico__cada_execucao_com_seu_estado_codigo_de_saida_e() — - cada execução com seu estado, código de saída e horários
function test_historico__sem_execucoes_da() — - sem execuções dá []
function test_grade_de_jobs__ordena_e_completa_a_fileira() — - a grade de cards ordena por projeto e nome e completa a fileira

### legacy_names.test.luau — Um daemon de antes do nome "Runtime" (infra/net/legacy.luau).
function test_nomes_antigos__comando_e_resposta() — - comando e resposta antigos
function test_nomes_antigos__quadros_do_sse() — - snapshot, patch e evento antigos

### links.test.luau — Vínculos (aba Advanced): docs/plano-recursos-e-vinculos.md.
local par(id, nome, projeto, extras)
function test_vinculos__prefixo_padrao_igual_ao_do_daemon() — - prefixo padrão igual ao do daemon
function test_vinculos__opcoes_do_mesmo_projeto_e_banco_compartilhado_aberto() — - opções: o mesmo projeto e só banco compartilhado destravado de fora
function test_vinculos__quem_usa_e_quem_pode_passar_a_usar() — - quem usa: lista e opções, com outros projetos só para banco compartilhado
function test_vinculos__linha_mostra_o_recurso() — - Fase 2: a linha mostra o recurso e a variável a mais; o tipo vem do product
function test_vinculos__campo_de_recurso_segue_o_servico_escolhido() — - o campo de recurso segue o tipo do serviço escolhido em "Vincular a"
function test_vinculos__nome_da_variavel_trocado_ou_omitido() — - nomes das variáveis: trocado, não entregar e o padrão (igual a - ServiceLink::env_name)
function test_vinculos__linha_mostra_nomes_efetivos_e_aviso() — - a linha do vínculo mostra os nomes efetivos e avisa a variável já digitada

### remote_network.test.luau — Os textos da rede entre servidores (docs/plano-rede-entre-servidores.md): o endereço de um remote…
local link(extras)
function test_rede__endereco() — - a porta padrão do esquema some; a outra aparece
function test_rede__variaveis() — - prefixo + sufixo; sem secret não há _API_KEY; um nome vazio em - env_names não entrega
function test_rede__linha_do_remote_link() — - a linha da lista mostra o servidor pelo nome cadastrado e a impressão - digital, nunca o valor

### repo_refs.test.luau
local ref(campos)
function test_repo_refs__sem_dado_nada_aparece() — - sem conferência (daemon antigo) nada aparece
function test_repo_refs__saudavel_nao_avisa() — - por ID mostra o ID; provedor fora do ar não é problema
function test_repo_refs__notificacoes() — - a notificação abre o serviço ou o job, e um provedor fora do ar não resolve
function test_repo_refs__cada_problema_explica_o_motivo() — - cada defeito tem o próprio texto; redirecionamento é só atenção

### runtime_cleanup.test.luau
local target(id, kind, project_id, warm, extra)
function test_lista_agrupa_por_projeto() — - um cabeçalho por projeto e os itens embaixo, na ordem do daemon
function test_escolha_pendente_vence() — - a escolha ainda não salva vence a do daemon
function test_sem_lista() — - sem lista ainda, nada
function test_toggle_travado_sem_limpeza() — - toggle do serviço: travado e desmarcado quando a limpeza está desligada
function test_toggle_travado_sem_aquecimento() — - toggle do serviço: travado quando o aquecimento geral está desligado
function test_toggle_editavel() — - toggle do serviço: editável com tudo ligado, com a escolha do daemon

### server_clock.test.luau
function test_mostra_a_hora_no_fuso_do_servidor()

### service_detail.test.luau
local postgres_vars()
function test_origem_e_healthcheck__source_summary_parts_de_cada_origem() — - source_summary_parts de cada origem
function test_origem_e_healthcheck__source_summary_parts_de_origem_ausente() — - source_summary_parts de origem ausente
function test_origem_e_healthcheck__healthcheck_desligado() — - healthcheck desligado
function test_origem_e_healthcheck__healthcheck_http_mostra_caminho_e_status() — - healthcheck HTTP mostra caminho e status esperado
function test_origem_e_healthcheck__healthcheck_tcp_docker_e_tipo() — - healthcheck TCP, Docker e tipo desconhecido
function test_containers__cor_por_estado_e_id_encurtado() — - cor por estado e id encurtado
function test_containers__sem_containers_da() — - sem containers dá []
function test_variaveis_de_ambiente__segredo_aparece_por_referencia_com() — - segredo aparece por referência, com cadeado, e se distingue do texto igual
function test_variaveis_de_ambiente__a_chave_longa_trunca_so_na_exibicao() — - a chave longa trunca só na exibição
function test_variaveis_de_ambiente__comentarios_voltam_para_junto_da_chave_a() — - comentários voltam para junto da chave a que estavam ancorados
function test_variaveis_de_ambiente__o_env_sai_com_segredo_entre_secret_e() — - o .env sai com segredo entre <secret:> e comentários nos lugares
function test_variaveis_de_ambiente__o_env_faz_ida_e_volta_com_o_parser_de() — - o .env faz ida e volta com o parser de .env
function test_variaveis_de_ambiente__vazio_da_e_string_vazia() — - vazio dá [] e string vazia
function test_variaveis_de_ambiente__secret_rows_so_carrega_nomes() — - secret_rows só carrega nomes
function test_logs__stderr_e_vermelho_ansi_some_e_a_hora_e_formatada() — - stderr é vermelho, ANSI some e a hora é formatada
function test_logs__so_a_cauda_de_500_linhas_e_materializada() — - só a cauda de 500 linhas é materializada
function test_logs__linha_absurda_e_cortada_em_2000_caracteres() — - linha absurda é cortada em 2000 caracteres
function test_logs__build_logs_json_e_o_mesmo_formatador() — - build_logs_json é o mesmo formatador
function test_logs__join_log_lines_junta_tudo_sem_o_teto_de_linhas() — - join_log_lines junta tudo, sem o teto de linhas
function test_deployments_e_dominios__linha_de_deployment_id_estado_duracao_e() — - linha de deployment: id, estado, duração e se pode apagar
function test_deployments_e_dominios__todo_estado_terminal_pode_ser_apagado() — - todo estado terminal pode ser apagado, nenhum em andamento
function test_deployments_e_dominios__a_rota_sem_porta_propria_herda_a_do() — - a rota sem porta própria herda a do serviço
function test_deployments_e_dominios__sem_dominio_da() — - sem domínio dá []
function test_deployments_e_dominios__portas_tcp_lista_e_legado() — - portas TCP: a lista nova, ou o host_port legado virando uma porta para a - porta do serviço
function test_deployments_e_dominios__porta_tcp_com_https() — - HTTPS na porta: rótulo do modo e a URL com o host do daemon (sem a porta - da API); sem TLS, sem…
function test_deployments_e_dominios__sugestoes_de_porta() — - sugestões: o texto do botão traz porta, nome e "escutando agora" ou - "interna"
function test_nomes_e_hosts__safe_name_minusculas_nao_alfanumerico_vira() — - safe_name: minúsculas, não-alfanumérico vira _ colapsado e sem bordas
function test_nomes_e_hosts__compose_host_ingress_service_declarado_vence() — - compose_host: ingress_service declarado vence
function test_nomes_e_hosts__compose_host_primeira_chave_de_services() — - compose_host: primeira chave de services:
function test_nomes_e_hosts__compose_host_sem_services_ou_com_o_bloco_vazio() — - compose_host: sem services: ou com o bloco vazio dá nil
function test_url_interna__esquema_por_tipo_de_banco_e_host_rp_nome() — - esquema por tipo de banco e host rp_<nome>
function test_url_interna__servico_comum_e_http_e_kafka_e_host_porta_puro() — - serviço comum é http, e kafka é host:porta puro
function test_url_interna__servico_compose_usa_o_nome_do_yaml_nao_rp_nome() — - serviço compose usa o nome do YAML, não rp_<nome>
function test_url_externa__dominio_http_tem_prioridade_e_respeita_o_tls() — - domínio HTTP tem prioridade e respeita o TLS
function test_url_externa__dominio_so_com_espacos_nao_conta() — - domínio só com espaços não conta
function test_url_externa__sem_dominio_nem_porta_publicada_nao_ha_url() — - sem domínio nem porta publicada, não há URL
function test_url_externa__postgres_vira_string_jdbc_com_as_credenciais_das() — - postgres vira string JDBC com as credenciais das env vars
function test_url_externa__postgres_sem_credenciais_devolve_a_base_intacta() — - postgres sem credenciais devolve a base intacta
function test_url_externa__mysql_e_mariadb_usuario_senha_e_banco_no_userinfo() — - mysql e mariadb: usuário, senha e banco no userinfo
function test_url_externa__redis_so_tem_senha_userinfo_comeca_em() — - redis só tem senha: userinfo começa em :
function test_url_externa__mongodb_leva_barra_final_e_authsource_admin_quando() — - mongodb leva barra final e authSource=admin quando há usuário
function test_url_externa__rabbitmq_e_nats() — - rabbitmq e nats
function test_url_externa__sem_esquema_de_banco_kafka_servico_comum_e_host() — - sem esquema de banco (kafka, serviço comum) é host:porta puro
function test_url_externa__senha_com_caracteres_reservados_e_percent_encoded() — - senha com caracteres reservados é percent-encoded
function test_url_externa__segredo_referencia_nao_vira_credencial() — - segredo (referência) não vira credencial
function test_url_externa__o_host_sai_do_api_url_ou_host_quando_ele_falta() — - o host sai do api_url, ou <host> quando ele falta
function test_logs__history_rows_marca_a_troca_de_container() — - history_rows marca onde o container muda e devolve o último container
function test_logs__a_fachada_format_exporta_history_rows() — - a fachada `format` reexporta history_rows (open_logs_window a chama por - ela; faltou uma vez)
function test_logs__log_execution_rows_monta_a_lista_de_execucoes() — - lista "Execuções anteriores": resumo, desfecho com cor, parcial e seleção
function test_logs__join_log_lines_com_data_completa() — - a data completa só entra nas linhas quando pedida (janela de uma execução - passada)
function test_logs__fachada_format_exporta_execution_rows_e_date_time_full() — - a fachada `format` reexporta o que a aba Logs usa (o bug da 0.1.41: faltar - aqui)
function test_env_dotenv__herdadas_embaixo_sem_repetir() — - o `.env` salvo: o que se herda vem embaixo, separado, sem repetir uma chave - que o dono já…

### shared_databases.test.luau — Banco compartilhado do lado de quem usa (aba Databases num serviço comum)…
local par(id, nome, projeto, proj_nome, extras)
function test_banco_compartilhado__opcoes_sao_os_servidores() — - só servidores compartilhados entram no <select>, com o projeto de onde vêm
function test_banco_compartilhado__linhas_do_projeto() — - só os databases do projeto do serviço, com o servidor de origem e os - limites em texto
function test_banco_compartilhado__servidor_desconhecido_pelo_id() — - servidor que não está no snapshot aparece pelo id (não some)

### state_git.test.luau
function test_state_git__sem_status_ou_desligado_nao_ha_aviso() — - sem status ou desligado: nenhum aviso
function test_state_git__avisos_por_prioridade() — - pausa, commit recusado e commits suspensos viram aviso (nessa ordem de - prioridade)
function test_state_git__pending_ids() — - conjunto de serviços com mudança pendente de deploy
function test_state_git__removed_rows() — - removidos no git: nome, tipo, projeto e sha curto; vazio vira "[]"
function test_state_git__audit_rows() — - auditoria: certeza não pode ser liberada; suspeita sim; liberada pode - voltar a travar
function test_state_git__audit_target() — - cada achado leva à aba em que se edita; sem dono no snapshot, a lugar - nenhum
function test_state_git__container_owner() — - dono do container: o órfão é dito como tal
function test_state_git__context_padroes_e_booleans() — - contexto: as flags saem booleanas e os padrões não deixam `nil`
function test_state_git__runtime_containers_can_stop_so_no_orfao_rodando() — - Runtime → Containers: só o órfão que ainda roda oferece "Parar"

### time.test.luau
function test_duracoes__format_seconds() — - format_seconds
function test_duracoes__format_seconds_aceita_string_fracao_e_lixo() — - format_seconds aceita string, fração e lixo
function test_duracoes__format_uptime_escolhe_a_maior_unidade() — - format_uptime escolhe a maior unidade
function test_duracoes__format_bytes() — - format_bytes
function test_duracoes__format_duration_subtrai_instantes_mesmo_com_fuso() — - format_duration subtrai instantes, mesmo com fuso explícito
function test_duracoes__format_duration_nunca_e_negativa() — - format_duration nunca é negativa
function test_duracoes__format_duration_sem_started_at_valido_da_0s() — - format_duration sem started_at válido dá 0s
function test_hora_local__aceitam_nil_e_devolvem_vazio_finished_at_ainda_nao() — - aceitam nil e devolvem vazio (finished_at ainda não preenchido)
function test_hora_local__a_forma_do_texto_e_fixa_qualquer_que_seja_o_fuso_da() — - a forma do texto é fixa, qualquer que seja o fuso da máquina
function test_hora_local__os_minutos_e_segundos_nao_dependem_do_fuso_inteiro() — - os minutos e segundos não dependem do fuso inteiro
function test_ponte_do_timeedit__hour_minute_join_formata_com_zeros() — - hour_minute_join formata com zeros
function test_ponte_do_timeedit__hour_minute_join_satura_fora_da_faixa_e() — - hour_minute_join satura fora da faixa e tolera lixo
function test_ponte_do_timeedit__hour_minute_split_e_o_inverso_de_join() — - hour_minute_split é o inverso de join
function test_ponte_do_timeedit__hour_minute_split_de_chave_vazia_malformada() — - hour_minute_split de chave vazia, malformada ou fora da faixa vira 0h00
function test_dias_da_semana__weekdays_e_uma_lista_de_sete_id_label_com() — - WEEKDAYS é uma lista de sete {id,label} com segunda = 0

### util.test.luau
function test_busca__termo_vazio_ou_nil_sempre_casa_a_busca_e_filtro_nao() — - termo vazio ou nil sempre casa (a busca é filtro, não requisito)
function test_busca__casa_por_trecho_sem_diferenciar_caixa_do_campo() — - casa por trecho, sem diferenciar caixa do campo
function test_busca__o_termo_e_literal_nao_padrao_lua() — - o termo é literal, não padrão Lua
function test_busca__campos_que_nao_sao_texto_sao_ignorados() — - campos que não são texto são ignorados
function test_texto__ellipsis_nao_mexe_no_que_cabe() — - ellipsis não mexe no que cabe
function test_texto__ellipsis_corta_em_caracteres_nao_em_bytes_e_anexa() — - ellipsis corta em caracteres, não em bytes, e anexa …
function test_texto__short_reason_fica_com_a_primeira_linha_nao_vazia_aparada() — - short_reason fica com a primeira linha não vazia, aparada
function test_texto__short_reason_trunca_no_limite_pedido_e_tem_padrao_de_140() — - short_reason trunca no limite pedido e tem padrão de 140
function test_texto__short_reason_devolve_vazio_sem_motivo() — - short_reason devolve vazio sem motivo
function test_texto__strip_ansi_tira_cor_cursor_osc_cr_e_nul() — - strip_ansi tira cor, cursor, OSC, CR e NUL
function test_texto__strip_ansi_nao_mexe_em_texto_limpo() — - strip_ansi não mexe em texto limpo
function test_arrays__encode_array_forca_quando_vazio_tabela_vazia_viraria() — - encode_array força [] quando vazio (tabela vazia viraria {})
function test_arrays__encode_array_codifica_a_lista_quando_ha_itens() — - encode_array codifica a lista quando há itens
function test_estados__status_label_color_e_status_kind_concordam_em_todos_os() — - status_label_color e status_kind concordam em todos os estados
function test_estados__status_com_erro_tabela_ou_desconhecido_cai_em_error() — - status com erro (tabela) ou desconhecido cai em Error/bad
function test_estados__estado_de_deploy_rotulo_cor_e_kind() — - estado de deploy: rótulo, cor e kind
function test_estados__deploy_state_terminal() — - deploy_state_terminal espelha domain::DeployState::is_terminal
function test_estados__in_use_kind() — - in_use_kind
function test_estados__container_state_normaliza_a_caixa_e_classifica() — - container_state normaliza a caixa e classifica
function test_estados__container_state_parado_ou_desconhecido_e_muted_vazio() — - container_state: parado ou desconhecido é muted; vazio vira exited
function test_estados__container_stopped_so_ativo_running_restarting_paused() — - container_stopped: só ativo (running/restarting/paused) não é removível
function test_dominio_do_servico__source_summary_de_cada_origem() — - source_summary de cada origem
function test_dominio_do_servico__source_summary_de_origem_ausente_ou() — - source_summary de origem ausente ou desconhecida é —
function test_dominio_do_servico__domain_routes_usa_a_lista_nova_e_converte() — - domain_routes usa a lista nova e converte tls para booleano
function test_dominio_do_servico__domain_routes_cai_no_domain_tls_enabled() — - domain_routes cai no domain/tls_enabled legado
function test_dominio_do_servico__a_lista_nova_vence_o_legado_e_vazio_nao() — - a lista nova vence o legado, e vazio não gera rota
function test_dominio_do_servico__pre_deploy_checks_a_fila_nova_vence_o_id() — - pre_deploy_checks: a fila nova vence o id legado
function test_dominio_do_servico__service_pair_list_normaliza_o_snapshot() — - service_pair_list normaliza o snapshot
function test_orcamento_de_colunas__segue_os_breakpoints_560_900_da_largura() — - segue os breakpoints 560/900 da largura da janela

## rustploy-gui/tests/handlers/

### connection.test.luau — Sessão e login (handlers/shell/connection.luau).
local sessao(tela, campo) — campos que a sessão guarda fora dos stores (`State.session`)
local nova(ctx_inicial)
function test_init__a_janela_nasce_no_login_na_area_de_trabalho() — - a janela nasce no login, na área de trabalho, desconectada
function test_init__o_init_nao_pisa_no_que_ja_estava_no_contexto() — - o init não pisa no que já estava no contexto
function test_init__as_listas_nascem_como_e_nao_nil_o_for_each_nao_pode_ler() — - as listas nascem como [] e não nil (o for-each não pode ler literal)
function test_init__os_contadores_nascem_e_nao_0_0_afirmaria_vazio_antes_do() — - os contadores nascem … e não 0: 0 afirmaria vazio antes do primeiro - snapshot
function test_init__o_contador_ja_publicado_nao_e_trocado_por() — - o contador já publicado não é trocado por …
function test_init__os_dias_da_semana_sao_json_de_id_label() — - a coleção fixa que ainda é global (dias da semana) é JSON de {id,label}; as - demais são `state`…
function test_init__o_init_aponta_o_servidor_da_chave_semeada() — - o init aponta o servidor da chave semeada
function test_campo_do_token__digitar_uma_chave_valida_mostra_o_servidor_e() — - digitar uma chave válida mostra o servidor e limpa o erro
function test_campo_do_token__uma_chave_invalida_nao_mostra_servidor_nenhum() — - uma chave inválida não mostra servidor nenhum
function test_campo_do_token__escolher_um_servidor_salvo_preenche_o_campo_do() — - escolher um servidor salvo preenche o campo do mesmo jeito
function test_campo_do_token__a_lista_de_servidores_salvos_e_um_array_json() — - a lista de servidores salvos é um array JSON
function test_servidores_salvos__so_aparecem_quando_ha_algum() — - sem servidor salvo, nem o rótulo nem o botão "Esquecer" aparecem
function test_connect_so_o_que_falha_antes_da_rede__sem_token_pede_para_colar() — - sem token pede para colar
function test_connect_so_o_que_falha_antes_da_rede__o_token_da_api_no_lugar() — - o token da API no lugar do de conexão é explicado
function test_connect_so_o_que_falha_antes_da_rede__chave_corrompida_avisa_e() — - chave corrompida avisa e não muda de tela
function test_disconnect__apaga_o_contexto_da_sessao_e_volta_ao_login() — - apaga o contexto da sessão e volta ao login
function test_disconnect__nao_enumera_chaves_o_init_semeia_os_defaults_de() — - não enumera chaves: o init semeia os defaults de novo, como no boot
function test_forget_server__recusar_a_confirmacao_nao_apaga() — - "Esquecer este servidor" pede confirmação: recusar não apaga nada (o - caminho que confirma não é…
function test_disconnect__o_login_volta_preenchido() — - depois de desconectar, o login volta com o token lembrado e o servidor - dele (o `init` do…

### dados.test.luau — Aba Dados: sem conexão os handlers são inertes (o botão pode ser clicado quando a sessão cai).
local nova(ctx_inicial)
function test_dados_sem_conexao__nada_acontece() — - sem sessão, exportar, conferir e importar não fazem nada

### daemon_restart.test.luau — A atualização do daemon: a janela pergunta a cada 5 s até a versão nova responder, e aí a tela muda…
local nova()
local conferir(tela, mudanca)
local versao(tela)
local esperando(tela)
function test_reiniciando() — - enquanto o daemon não responde, a tela diz que ele está reiniciando
function test_a_versao_nova_aparece_sozinha() — - voltou na versão nova: a tela muda sozinha, sem "Check for updates"
function test_falhou() — - falhou antes de reiniciar: para de perguntar e avisa

### deploy_plan.test.luau — "Deploy com dependências": start_deploy pede o plano ao daemon, mostra a ordem num `dialog`…
local nova()
local com_api(tela, respostas) — Injeta o api falso.
local enviados(tela) — Os comandos enviados ao daemon, na ordem, separados por vírgula.
local linhas(tela) — As linhas do diálogo, "ordem.
local pular(tela, ids) — Marca "Pular" nas linhas dadas, como a caixa da tela faz.
function test_deploy_plan__sem_conexao_o_deploy_e_inerte() — - sem conexão, pedir o deploy não prepara dialog nenhum (nem toast)
function test_deploy_plan__com_dependencias_semeia_o_plano_e_espera_a_escolha() — - com dependências: pede o plano, semeia a ordem no corpo e para no diálogo, - sem deployar nada
function test_deploy_plan__ordem_indica_o_que_nao_entra_na_fila() — - o plano marca ao lado do nome o que não entra na fila
function test_deploy_plan__sem_dependencias_vai_direto_ao_deploy_simples() — - sem dependências (plano de um item só): o deploy simples de sempre, sem - abrir diálogo
function test_deploy_plan__plano_com_erro_cai_no_deploy_simples() — - plano indisponível (erro do daemon): também cai no deploy simples
function test_deploy_plan__aceitar_deploya_com_dependencias() — - Aceitar: deploya com as dependências, na ordem mostrada, para o serviço - pedido
function test_deploy_plan__so_o_servico_faz_o_deploy_simples() — - Só o serviço: o deploy simples do serviço pedido, sem o lote
local daemon_que_pula(tela, sabe_pular) — O daemon do teste: `sabe_pular` = devolve os marcados fora da fila.
function test_deploy_plan__pular_manda_os_marcados() — - marcar "Pular" manda os marcados em `skip` no deploy
function test_deploy_plan__daemon_antigo_nao_deploya_o_que_se_mandou_pular() — - um daemon antigo ignora `skip`: avisa e não faz deploy de nada
function test_deploy_plan__pular_todos_nao_deploya() — - pular todos não manda nada
function test_deploy_plan__rejeitar_nao_deploya_nada() — - Rejeitar (ou fechar o diálogo): nada mais é enviado ao daemon, nem toast
function test_deploy_plan__sem_dialogo_pendente_answer_lanca() — - sem diálogo aberto não há o que responder

### desktop_layout.test.luau — A área de trabalho numa grade só: a leitura do layout antigo, o arrasto que empurra e o que fica…
local nova(layout)
local atalhos(tela)
local salvo(tela)
function test_desktop__le_o_formato_antigo() — - o layout antigo vira células, sem perder atalho
function test_desktop__arrastar_empurra_e_grava() — - soltar um atalho sobre outro o empurra, e tudo é gravado no formato novo
function test_desktop__widget_empurra_atalhos() — - arrastar um widget empurra os atalhos da frente
function test_desktop__ordem_por_nome_preserva_as_celulas() — - por nome, os atalhos fluem; a posição guardada volta na ordem livre
function test_desktop__o_que_fica_fixado() — - um item da Infra fixado não some por a lista da Infra não ter chegado, e - um projeto excluído…
function test_desktop__esconder_widget() — - esconder um widget tira da grade e guarda a escolha
function test_desktop__mover_pelo_menu() — - "mover para a direita" troca uma célula

### desktop_notifications.test.luau — Avisos da área de trabalho (domain/desktop_notifications.luau): quando nascem, quando se repetem e…
local nova(servidor) — O `storage` do teste é um só para todos: cada teste usa um servidor seu.
local roda(tela, codigo)
local total(tela)
function test_git__avisa_uma_vez() — - o mesmo problema do git avisa uma vez só
function test_git__contagem_nao_e_problema_novo() — - uma contagem que muda continua o mesmo problema; outro problema avisa
function test_git__esquece_quando_resolve() — - resolvido, o problema pode avisar de novo
function test_atualizacao__uma_por_versao() — - cada versão nova avisa uma vez
function test_abrir__marca_lida_e_leva_ao_assunto() — - abrir uma notificação a marca como lida e diz aonde ela leva
function test_abrir__sem_destino() — - as antigas, sem destino, só são marcadas
function test_reabrir__so_traz_as_nao_lidas() — - ao abrir, só as não lidas vêm do armazenamento; a lida não volta
function test_reabrir__lida_nao_e_avisada_outra_vez() — - a lida continua gravada: o mesmo evento não avisa de novo
function test_repositorio__avisa_uma_vez_e_esquece_quando_resolve() — - repositório inacessível avisa uma vez, a lista vazia de um daemon recém - iniciado não apaga…
function test_daemon__avisa_uma_vez() — - a do daemon entra no sininho e avisa uma vez, mesmo reabrindo o app
function test_daemon__resume_quando_sao_muitas() — - muitas de uma vez viram um aviso só do sistema
function test_daemon__bolinha_marca_sem_abrir() — - a bolinha marca como lida no daemon e não abre janela nenhuma
function test_daemon__card_marca_e_abre() — - o card marca como lida e abre a janela do assunto
function test_daemon__recusa_devolve_a_notificacao() — - se o daemon recusa, a notificação volta
function test_daemon__marcar_todas() — - "marcar todas" limpa as locais e as do daemon
function test_daemon__antigo_nao_quebra() — - um daemon antigo não manda a seção: nada muda

### env_rows.test.luau — Linha de variável editável no lugar (handlers/projects/env_rows.luau + o ViewModel…
local nova()
local publica(tela, secrets) — Publica as linhas do projeto e os secrets que o select oferece (o que stream.luau faz).
local linha(tela, n, campo) — Um campo (`campo`) da linha publicada `n` (1 = A, 2 = SENHA).
local com_api(tela)
local enviados(tela)
local aba(tela, n) — Abre a aba Variáveis do projeto com as linhas publicadas e devolve a VM da linha `n` (1 = A, 2 =…
function test_env_rows__a_linha_nasce_com_o_valor_gravado() — - a linha nasce com o que está gravado e sem alteração
function test_env_rows__digitar_marca_a_linha_sem_gravar() — - digitar só muda o rascunho: aparece o OK, nada vai ao daemon
function test_env_rows__o_rascunho_sobrevive_ao_snapshot() — - o snapshot republica a lista sem apagar o que está sendo digitado
function test_env_rows__desfazer_volta_ao_gravado() — - ✕ desfaz: volta ao gravado e o OK some
function test_env_rows__usar_secret_liga_e_desliga() — - marcar "usar secret" troca o valor pela lista; desmarcar de novo não deixa - alteração
function test_env_rows__secret_sumido_fica_na_lista() — - um secret que a variável usa mas sumiu continua na lista, marcado
function test_env_rows__secret_sem_escolha_nao_grava() — - "usar secret" sem escolher um secret não grava nem pede confirmação
function test_env_rows__recusar_a_confirmacao_mantem_o_rascunho() — - recusar a confirmação não manda nada e mantém o rascunho
function test_env_rows__confirmar_grava_valor_e_depois_a_chave() — - confirmar grava o valor (pelo nome antigo) e depois a chave, e limpa o - rascunho
function test_env_rows__deixar_de_usar_secret_grava_valor_em_claro() — - desmarcar "usar secret" numa variável secret grava um valor em claro
local job(tela) — Abre o job "job_1" (gatilho svc_1) com um daemon falso: os secrets do job são J, os do serviço S e…
function test_env_rows__job_lista_secrets_do_job_servico_e_projeto() — - a lista do job traz os secrets dele, os do serviço gatilho e os do projeto, - sem repetir nome
function test_env_rows__job_ok_grava_com_job_id() — - no job, o OK pede confirmação e grava com o job_id
function test_env_rows__job_adicionar_com_secret() — - adicionar no job: "usar secret" grava a referência ao secret - escolhido

### explorer.test.luau — O menu de botão direito da lista do Explorador (docs/plano-explorador.md, etapa 2): cada entrada…
local nova()
local menu(tela, acao, caminho)
local enviados(tela)
function test_menu__reiniciar_servico() — - Reiniciar manda ServiceReload sem perguntar
function test_menu__parar_cancelado() — - Parar pergunta antes; cancelar não manda nada
function test_menu__parar_confirmado() — - Parar confirmado manda ServiceStop
function test_menu__remover_servico() — - Parar e remover: para, pergunta pelos volumes e remove
function test_menu__deploy_do_projeto_pede_o_plano() — - Deploy de tudo começa pelo plano do projeto
function test_menu__excluir_job() — - Excluir job pergunta antes, como na tela de jobs
function test_menu__abrir_pasta_entra_nela() — - "Abrir" numa pasta entra nela, sem sair do Explorador
function test_menu__caminho_inexistente() — - um caminho que não existe mais (o item sumiu) não faz nada
local chama(tela, codigo)
local campo(tela, nome) — Um campo do store do Explorador, com o tipo de verdade.
function test_explorador__raiz_na_lista() — - na raiz, a lista mostra Projetos e a Infra
function test_explorador__clique_de_novo_abre() — - o primeiro clique no ícone escolhe; o segundo, numa pasta, entra nela
function test_explorador__abre_servico_e_job() — - abrir um serviço ou um job troca o painel, sem sair do Explorador
function test_explorador__voltar_e_avancar() — - voltar e avançar percorrem os lugares da aba
function test_explorador__barra_de_endereco() — - o endereço digitado leva ao item; um que não existe deixa tudo como está
function test_explorador__abas_independentes() — - cada aba tem lugar, vista e histórico próprios
function test_explorador__fechar_a_ultima_aba_fecha_a_janela() — - fechar a última aba fecha a janela do Explorador, mas não a principal
function test_explorador__renomear_e_desfazer() — - segundo clique no nome renomeia; desfazer volta o nome
function test_menu__projeto_com_servico_nao_e_excluido() — - um projeto com serviço ou job dentro não chega a pedir a exclusão
function test_menu__copiar_e_colar_job() — - copiar e colar um job cria outro no projeto, com nome livre
local escolhidos(tela)
function test_explorador__selecao() — - selecionar todos e inverter
function test_explorador__barra_do_item_escolhido() — - os botões do topo seguem o item escolhido: logs e deploy num serviço, - deploy de tudo num…
function test_explorador__modo_da_vista() — - a vista só aceita os três modos
function test_explorador__aberto_por_atalho_sobe_um_nivel() — - aberto por um atalho da área de trabalho, o projeto não tem para onde - voltar, mas sobe até…
local com_tres_servicos(recusa) — Três serviços e um job; `recusa` faz o daemon negar a gravação.
local nomes(tela)
local ordem_enviada(tela)
function test_ordem__livre_segue_o_servidor() — - na ordem livre, os serviços seguem o servidor e vêm antes do resto
function test_ordem__mover_servico_grava_no_servidor() — - mover um serviço manda a ordem inteira do projeto
function test_ordem__na_ponta_nao_grava() — - na ponta da lista não há o que gravar
function test_ordem__recusa_mantem_a_ordem() — - se o servidor recusa, a linha fica onde estava

### explorer_environments.test.luau — Ambientes e jobs pelo menu do Explorador (docs/plano-paridade-desktop.md, etapa 2): criar, levar…
local nova(par) — `par` troca campos do único par que o daemon devolve na comparação.
local menu(tela, acao, caminho)
local enviados(tela)
local campo(tela, nome)
function test_ambiente__servico_sabe_que_esta_no_ambiente() — - o ambiente fica sob a origem, e os serviços dele sabem que estão nele
function test_ambiente__criar() — - Novo ambiente usa o diálogo de nome e cria na origem
function test_ambiente__nao_se_cria_dentro_de_outro() — - um ambiente não tem ambientes: a entrada só vale para a origem
function test_ambiente__promover_servico() — - Promover compara, pergunta e leva do ambiente para a origem
function test_ambiente__trazer_da_origem() — - Trazer faz o caminho contrário
function test_ambiente__sem_versao_nao_promove() — - sem versão para levar, avisa e não manda nada
function test_ambiente__destruir_pede_o_nome() — - Destruir abre a confirmação que pede o nome

### explorer_grant.test.luau — Levar um item da Infra a um projeto: quem aceita, o diálogo de cada tipo, o que vai ao daemon e o…
local nova()
local solta(tela, origem, destino)
local campo(tela, nome)
local envia(tela, nome)
local enviados(tela)
function test_soltar__banco_no_projeto() — - um banco solto num projeto abre o diálogo com o nome sugerido
function test_soltar__invalido() — - destino ou origem que não serve não faz nada
function test_enviar__banco() — - enviar com o nome em branco usa o sugerido, e o limite vai junto
function test_enviar__nome_invalido() — - o nome errado ou repetido é barrado antes de enviar
function test_enviar__erro_do_daemon() — - o erro do daemon aparece no diálogo, que continua aberto
function test_enviar__instancia() — - a instância inteira não leva nome; quem já tem acesso não o duplica
local com_atalho(tela)
local menu(tela, acao)
function test_atalho__acesso_e_recurso() — - o atalho sabe o que o projeto tem no item
function test_atalho__remover_e_excluir() — - remover o acesso e excluir o recurso perguntam antes

### explorer_group.test.luau — A seleção múltipla do Explorador: os gestos da `surface`, o menu do grupo e o que cada ação manda…
local nova() — `recusa` é o id que o daemon falso recusa.
local chama(tela, codigo)
local campo(tela, nome)
local gesto(tela, fonte, caminhos, extras)
local escolhidos(tela)
local enviados(tela)
local acoes(tela)
function test_grupo__gestos() — - Ctrl soma, Shift pega o intervalo, o vazio desfaz
function test_grupo__o_clique_que_escolhe_nao_abre() — - a `surface` escolhe no aperto: o clique que escolheu não abre, o próximo - abre
function test_grupo__clique_num_dos_escolhidos() — - com vários escolhidos, clicar num deles volta a escolher só ele
function test_grupo__menu() — - o menu do grupo só mostra o que vale para todos
function test_grupo__acoes_completas() — - toda ação de grupo tem quem a execute e um nome
function test_grupo__parar() — - parar vários pergunta uma vez e manda um comando por serviço; a falha de - um não impede os outros
function test_grupo__parar_cancelado() — - cancelar não manda nada
function test_grupo__excluir_jobs() — - excluir jobs: uma confirmação, um pedido por job
function test_grupo__ativar_jobs() — - ativar só alcança o pausado
function test_grupo__acao_de_um_so() — - uma ação de um item só, com vários escolhidos, não faz nada
function test_grupo__deploy_soma_os_planos() — - deploy de vários: soma os planos, sem repetir, e só enfileira os - escolhidos, na ordem
function test_grade__mover_grava_e_empurra() — - a grade guarda a célula pelo id, e arrastar passa à ordem livre

### explorer_remote.test.luau — As Propriedades de um projeto ou serviço de OUTRO servidor (handlers/shell/explorer_remote.luau)…
local nova()
local no(path, kind, ref)
local campo(tela, nome)
function test_projeto_remoto_lista_variaveis_e_secrets()
function test_marcar_e_importar_leva_origem_e_marcado()

### explorer_view_prefs.test.luau — O Explorador lembra, neste computador, a vista de cada pasta (por servidor) e as barras de…
local abre() — Uma "abertura do app": instância nova, módulos novos, mesmo `storage`.
local vai(tela, caminho)
local vista(tela)
function test_vista_por_pasta_sobrevive_a_reabrir() — - cada pasta guarda a sua vista, e ela volta ao reabrir o app
function test_pasta_nova_usa_a_ultima_vista() — - a pasta sem vista escolhida abre na última escolhida em qualquer pasta
function test_barras_e_largura_sobrevivem_a_reabrir() — - barra de ferramentas, de status e largura da árvore voltam ao reabrir

### infra_refresh.test.luau — A lista da Infra (InfraList) acompanha o snapshot: um item excluído some do projeto sem reconectar.
local nova(com_servico_comum)
local projetos(tela)
function test_infra__hospedeiro_sem_a_marca_nao_e_listado() — - o "Infra" antigo, só com itens da Infra, sai das listas como o marcado
function test_infra__infra_com_servico_comum_continua_a_vista() — - com um serviço comum dentro, o "Infra" antigo continua à vista
function test_infra__item_excluido_some_sem_reconectar() — - o item excluído sai da lista da Infra no próximo snapshot, sem reconectar
function test_infra__snapshot_igual_nao_busca_a_infra() — - snapshot igual não busca a Infra de novo

### jobs.test.luau — Ações dos jobs: Remover e Reconstruir pedem confirmação antes de mandar.
local nova()
local enviados(tela)
function test_job_delete__cancelar_nao_manda_nada() — - Remover: cancelar não manda nada
function test_job_delete__confirmar_remove() — - Remover: confirmar manda JobDelete
function test_job_rebuild__cancelar_nao_manda_nada() — - Reconstruir sem cache: a mesma regra
local formulario(tela)
local aberta() — Tela do job (handlers/jobs/job_screen.luau).
function test_job_open__abre_a_tela_com_nome_e_fonte()
function test_job_description__grava_quando_muda()
local com_job(campos) — Aba Geral: o formulário do job aberto.
function test_job_form__recorrencia_semanal()
function test_job_form__recorrencia_de_intervalo_e_diaria()
function test_job_form__fonte_git()
function test_job_config_save__grava_com_job_update()
function test_job_config_save__sem_main_service_nao_grava()
function test_job_form__trocar_fonte_e_recorrencia() — - os botões do formulário (fonte e recorrência) funcionam na tela do job

### language.test.luau — A janela de Settings não passa pelo `restore` da principal: o botão do idioma em uso tem de vir…
local abre(locale)
local marcado(tela, label)
function test_ingles_vem_marcado()
function test_portugues_vem_marcado()

### metrics.test.luau — As métricas chegam pelo bus e a tela aberta se redesenha sem esperar um snapshot: o daemon só manda…
function test_monitoring_enche_sem_snapshot_novo()

### misc.test.luau — Handlers que só mexem nos stores, ou que não fazem nada sem conexão: deploy_queue, secrets e bundle.
local sessao(tela, campo)
local fila()
local vm_da_aba(tela, aba, alias) — Abre a aba `aba` das configurações e devolve o ViewModel `alias` dela.
local nova(ctx_inicial)
function test_deploy_queue_sem_conexao__cancelar_promover_reordenar_e_pausar() — - cancelar, promover, reordenar e pausar são inertes
function test_deploy_queue_sem_conexao__id_vazio_tambem_nao_faz_nada() — - id vazio também não faz nada
function test_deploy_queue_detalhe_do_deploy__sem_um_deploy_ativo_com_esse_id() — O painel só faz sentido para um deploy ATIVO: open_detail marca o serviço e logo em seguida…
function test_deploy_queue_detalhe_do_deploy__fechar_limpa_o_id_e_desmarca() — - fechar limpa o id e desmarca aberto
function test_secrets__adicionar_sem_projeto_ou_sem_conexao_nao_faz_nada() — - adicionar sem projeto ou sem conexão não faz nada
function test_secrets__apagar_sem_projeto_ou_com_nome_vazio_nao_pergunta_nem() — - apagar sem projeto ou com nome vazio não pergunta nem faz nada
function test_bundle_exportar_servico__sem_conexao_ou_sem_servico_escolhido() — - sem conexão ou sem serviço escolhido não abre janela nem avisa
function test_atualizacoes__o_init_semeia_as_chaves_e_a_aba() — Aba Atualizações (Command::CheckUpdate).
function test_atualizacoes__verificar_sem_conexao_nao_faz_nada() — - verificar sem conexão não faz nada
function test_atualizacoes__o_init_nao_pisa_no_resultado_anterior() — - o init não pisa numa consulta que já estava no contexto
function test_atualizacoes__atualizar_e_reverter_sem_conexao_nao_fazem_nada() — - atualizar e reverter sem conexão não fazem nada (nem pedem confirmação)
function test_atualizacoes__atualizar_o_app_sem_ponte_nativa_nao_faz_nada() — - atualizar o app sem a ponte nativa (como nos testes) não faz nada
function test_project_env__acoes_da_aba_existem_no_vm() — - as ações da aba Variáveis do projeto existem no VM (editor .env abre e - fecha; apagar/reordenar…
function test_service_jobs__fila_no_padrao_do_store_nao_aborta() — - a aba Jobs do serviço se refaz com a fila de pré-deploy ainda no padrão do - store (uma tabela…
function test_stream__rebuild_lists_sobe_a_revisao_do_runtime() — - cada snapshot sobe a revisão das listas do Runtime: a gravação no store é - por `set` (um…
function test_recover__apply_sobe_a_revisao() — - o andamento da recuperação sobe a revisão que faz a aba reler (mesma - armadilha do `+=` num…

### nav.test.luau — A visão de cada janela, as abas e o "voltar" (handlers/shell/nav.luau), sem conexão.
local nova()
local abre(tela, visao)
function test_visoes__cada_mini_app_mostra_a_sua() — - cada mini-app mostra a própria visão
function test_visoes__abrem_na_primeira_aba() — - o Deploy Engine e o Ingress abrem na primeira aba; as Configurações, sem - seção nenhuma, até a…
function test_abas_e_campos__cada_aba_grava_a_sua_chave() — - cada aba grava a sua chave
function test_voltar__fora_do_explorador_nao_faz_nada() — - fora do Explorador, voltar não muda nada (o histórico é das abas dele)
function test_mini_apps__a_janela_fechada_sai_da_barra() — - o aviso de fechamento de um mini-app tira só a pill dele da barra de - tarefas
function test_mini_apps__a_janela_de_logs_entra_na_barra() — - a janela de logs, que qualquer janela abre, pede a própria pill; o título - longo entra cortado

### network_export.test.luau — "Exportar para cá" (handlers/network/network.luau): busca o pacote no remoto, copia os secrets que…
local nova(itens)
local exporta(tela)
local preset(tela)
local mensagens(tela)
function test_exportar__copia_os_secrets_e_avisa_o_conflito() — - copia os secrets e avisa os que ficaram como estavam
function test_exportar__falha_na_copia_nao_impede_o_import() — - daemon sem o comando: avisa e segue para o import

### project_name.test.luau — "Infra" e "Projects"/"Projetos" são pastas do sistema: nenhum projeto da pessoa pode ter esses…
local nova()
local enviados(tela)
function test_infra__o_hospedeiro_nao_e_listado() — - o hospedeiro sai da lista na entrada; o resto do app só vê os da pessoa
function test_infra__nome_reservado() — - a regra do nome: qualquer caixa, com espaços; um nome que só começa com - "Infra" serve
function test_infra__criar_com_o_nome_reservado() — - o diálogo "Novo projeto" avisa enquanto se digita e não envia
function test_infra__ambiente_pode_se_chamar_infra() — - num ambiente o nome vira "loja (infra)": não é o reservado
function test_infra__renomear_para_o_nome_reservado() — - renomear para "Infra" é recusado antes de ir ao daemon

### recover.test.luau — Settings → Recuperar: sem conexão os handlers são inertes (o botão pode ser clicado quando a sessão…
local nova(ctx_inicial)
function test_recover__sem_conexao_e_inerte() — - sem sessão, nada acontece (nem toast)
function test_recover__sem_envio_a_chave_fica() — - sem envio (sem sessão), a chave e o token ficam no campo
function test_recover__estado_inicial() — - a tela nasce no estado "nada em curso"
function test_recover__linha_do_servico() — - a linha de um serviço: banco/volume, projeto/nome, backup achado (ou "sobe - vazio") e a etapa
function test_recover__etapa_desconhecida_aparece_como_veio() — - etapa desconhecida aparece como veio (nunca some)

### recovery_key.test.luau — Settings → Chave de recuperação: sem conexão os handlers são inertes, a tela nasce sem chave, e…
local sessao(tela, campo)
local vm_da_aba(tela, aba, alias)
local nova(ctx_inicial)
function test_recovery_key__sem_conexao_e_inerte() — - sem sessão, gerar não faz nada (nem toast, nem privada na tela)
function test_recovery_key__dismiss_esquece_a_privada() — - "Guardei em lugar seguro" apaga a privada e o conteúdo do arquivo do estado - da tela
function test_recovery_key__recusar_a_confirmacao_mantem_a_privada() — - fechar pede confirmação: recusar mantém a chave privada na tela
function test_recovery_key__formulario_comeca_com_o_git_sync() — - o formulário do arquivo de recuperação começa com o repositório, a branch e - a conta que o Git…
function test_recovery_key__o_que_falta_para_gerar() — - sem repositório, com SSH ou sem conta (para https), o que falta é dito - antes de ir ao daemon…

### recovery_kit.test.luau — O arquivo de recuperação (`.rpkit`): o leitor em Luau abre o MESMO vetor de bytes que o teste do…
local from_hex(hex)
local nova(ctx_inicial)
function test_recovery_kit__crc32_de_referencia() — - o CRC-32 é o IEEE de sempre (o "check value" da especificação)
function test_recovery_kit__le_o_vetor_do_daemon() — - abre o vetor do daemon com todos os campos
function test_recovery_kit__qualquer_byte_mudado_e_recusado() — - qualquer byte mudado é recusado, com mensagem (nunca um kit errado)
function test_recovery_kit__mensagens_de_cada_estrago() — - truncado, com sobra, em modo texto ou sem ser um kit: cada um diz o quê
function test_recovery_kit__preenche_a_tela_recuperar() — - a tela Recuperar preenche os quatro campos com o que o arquivo trouxe

### registry_picker.test.luau — Sub-aba Registry do serviço: o select de repositório/tag monta a imagem do registry embutido.
local nova(ctx_inicial)
local aba(tela)
function test_registry_picker__repo_e_tag_montam_a_imagem() — - repo + tag viram a imagem pelo loopback do registry
function test_registry_picker__trocar_o_repo_limpa_a_imagem() — - trocar o repositório limpa a imagem montada
function test_registry_picker__carrega_a_imagem_atual() — - a imagem existente perde o host e volta pelo loopback

### registry_retention.test.luau — Retenção de tags do registry (views/home/runtime/retention_form/retention_form.component.gv).
local form(props)
function test_o_formulario_parte_do_salvo()
function test_salvar_sem_conexao_e_inerte() — - sem conexão, salvar não faz nada (a conexão pode cair no instante do - clique)

### service_backup.test.luau — Aba Dados → Backup no S3: sem conexão os handlers são inertes (o botão pode ser clicado quando a…
local nova(ctx_inicial)
function test_service_backup__sem_conexao_e_inerte() — - sem sessão, fazer backup, restaurar e apagar não fazem nada (nem toast)
function test_service_backup__estado_inicial() — - a aba nasce sem lista e sem o botão pronto (o markup nunca lê nil)
function test_service_backup__linha_da_ultima_operacao() — - a última operação vira uma linha legível nos três estados
function test_service_backup__formulario_da_politica_ida_e_volta() — - o formulário da política ida e volta: semanal, a cada N horas, diário e - "nunca configurada"…
local formulario()
function test_service_backup__formulario_parte_do_salvo() — - o formulário parte da política gravada

### service_deploy_timer.test.luau — O cronômetro de deploy na tela do serviço vale para qualquer deploy dele, também o que outra pessoa…
local com_deploy_em(servico)
local campo(tela, nome)
function test_cronometro__deploy_de_fora() — - um deploy deste serviço, não pedido daqui, mostra o tempo
function test_cronometro__deploy_de_outro_servico() — - o deploy de outro serviço não aparece nesta tela

### service_description.test.luau — Descrição do serviço no cabeçalho (handlers/services/service_description.luau): grava sozinha…
local sessao(tela, campo)
local nova()
local com_api(tela)
local descricao(tela, codigo)
local carrega(tela, texto, service_id)
local enviados(tela)
function test_descricao__carrega_o_texto_gravado() — - carregar põe o texto gravado no editor
function test_descricao__digitar_nao_grava_na_hora() — - digitar não grava na hora: é o debounce que segura a escrita
function test_descricao__flush_manda_so_a_descricao() — - grava só a descrição, aparada; sem mudança não manda nada
function test_descricao__esvaziar_grava_sem_confirmacao() — - esvaziar grava direto, sem diálogo
function test_descricao__fetch_nao_atropela_rascunho() — - um fetch durante o debounce não atropela o que está sendo digitado; outro - serviço troca o campo

### service_detail.test.luau — Abrir um serviço no Explorador: o detalhe inteiro é publicado nos stores.
function test_service_detail__carrega_ate_o_fim() — - o detalhe carrega até o fim e publica o nome, o projeto e a porta

### settings_claude_connector.test.luau — Settings → Web Server → "Claude no celular e na web": a URL vem do daemon (`mcp_https_url`) e o…
local nova(url)
function test_settings_claude_connector__mostra_a_url_do_daemon()
function test_settings_claude_connector__sem_publicacao_fica_vazio() — - Daemon antigo (sem o campo) ou MCP não publicado: fica vazio e a tela - explica o que falta.

### settings_save.test.luau — Settings → Web Server → Salvar (`handlers/settings/settings.save`).
local nova()
local salvar(tela, email) — O botão Salvar do formulário do servidor web: digita o e-mail e dispara o comando do ViewModel.
local enviados(tela)
function test_settings_save__envia_o_que_foi_digitado()
function test_settings_save__apagar_pede_confirmacao()
function test_settings_save__sem_leitura_inicial_nao_envia()

### start_menu.test.luau — A busca do menu Iniciar e o filtro do Explorador.
local nova()
local menu(tela, codigo)
local campo(tela, nome)
function test_busca__acha_servico() — - digitar o nome de um serviço o traz, com o projeto dele
function test_busca__enter_abre() — - Enter abre o resultado aceso numa janela e fecha o menu
function test_busca__acha_aplicativo() — - aplicativos também são achados
function test_busca__nada_encontrado() — - sem resultado, o Enter não faz nada
function test_filtro__alcanca_subpastas() — - o filtro do Explorador procura nas subpastas e some ao navegar

### state_git_clear.test.luau — Settings → Sincronização → "Limpar configuração" (`state_git_clear`) e o projeto editado no lugar…
local sessao(tela, campo)
local nova()
local com_api(tela)
local enviados(tela)
function test_state_git_clear__flag_de_configurado() — - o botão só aparece com algo gravado: modo ligado, repositório ou conta
function test_state_git_clear__recusar_nao_envia() — - recusar a confirmação não manda nada ao daemon
function test_state_git_clear__confirmar_desliga_e_limpa_o_formulario() — - confirmar manda StateGitConfigure em `off` sem repositório/branch/conta e - limpa o formulário
function test_project_description__digitar_marca_pendente_sem_gravar_na_hora() — - projeto: digitar a descrição marca "pendente" (o stream não pisa no campo) - e não grava na hora

### stop_all.test.luau — "Parar tudo" (handlers/services/stop_all.luau).
local nova(rodando)
local pedidos(tela)
function test_parar_tudo__confirmado() — - confirmado, para tudo
function test_parar_tudo__cancelado() — - cancelado, não para nada
function test_parar_tudo__nada_rodando() — - sem serviço rodando, nem pergunta

## rustploy-gui/tests/layout/

### abas_do_projeto.test.luau — As abas do projeto têm ÁREA (largura e altura) quando abertas.
local projeto()

### abas_do_servico.test.luau — Linhas de lista das abas Domains e Data: o nome ocupa o que sobra da linha.
local servico(aba)
local confere(aba, texto)
function test_aba_domains_nome_ocupa_a_sobra()
function test_aba_dados_volume_ocupa_a_sobra()

### pin_desktop.test.luau — "Fixar na área de trabalho" (menu de contexto do Explorador → desktop): o pin grava no storage do…
local nova()
local atalhos(tela) — - Os atalhos publicados, sem os widgets: "loja,api".
function test_pin__fixar_projeto_cria_o_primeiro_atalho()
function test_pin__fixar_de_novo_nao_duplica() — - Fixar o mesmo item de novo não duplica o atalho.

### pin_desktop_janelas.test.luau — "Fixar na área de trabalho" a partir do Explorador aberto como mini-app: o storage do glacier é um…
local principal()
local explorador()
local layout_da(tela)
local atalhos(tela)
function test_pin__do_mini_app_o_layout_fica_no_storage_da_janela()
function test_pin__o_broadcast_leva_o_pin_a_janela_principal()

## rustploy-gui/tests/lib/

### access_key.test.luau
function test_address_of__a_porta_sempre_vai_mesmo_a_padrao() — - a porta sempre vai, mesmo a padrão
function test_address_of__caminho_query_e_fragmento_nao_entram() — - caminho, query e fragmento não entram
function test_address_of__sem_esquema_vale_como_https() — - sem esquema vale como https
function test_address_of__ipv6_entre_colchetes_os_do_endereco_nao_sao_porta() — - IPv6 entre colchetes: os : do endereço não são porta
function test_encode__e_o_base64_padrao_de_host_porta_token() — Os valores esperados saem do `base64.b64encode` do Python, que é o formato que o daemon escreve no…
function test_encode__token_vazio_api_aberta_ainda_gera_uma_chave() — - token vazio (API aberta) ainda gera uma chave
function test_encode__o_separador_e() — - o separador é ::
function test_decode__le_o_que_o_python_gera() — - lê o que o Python gera
function test_decode__encode_e_decode_sao_inversos() — - encode e decode são inversos
function test_decode__aceita_o_alfabeto_url_safe_e_a_falta_de_padding() — - aceita o alfabeto url-safe e a falta de padding
function test_decode__apara_espacos_em_volta_da_chave_colada() — - apara espaços em volta da chave colada
function test_decode__um_esquema_posto_a_mao_e_pulado() — - um esquema posto à mão é pulado
function test_decode__endereco_e_token_com_espacos_sao_aparados() — - endereço e token com espaços são aparados
function test_decode__token_vazio_vale_daemon_sem_api_token() — - token vazio vale (daemon sem [api].token)
function test_decode__vazio_pede_para_colar() — - vazio pede para colar
function test_decode__caractere_fora_do_alfabeto_ou_comprimento_impossivel() — - caractere fora do alfabeto ou comprimento impossível = corrompido
function test_decode__o_token_da_api_colado_no_lugar_do_de_conexao_e() — - o token da API colado no lugar do de conexão é reconhecido
function test_decode__bytes_que_nao_sao_texto_tambem_caem_nesse_aviso() — - bytes que não são texto também caem nesse aviso
function test_decode__endereco_vazio_e_corrompido() — - endereço vazio é corrompido
function test_hint__mostra_o_servidor_e_as_pontas_da_chave() — - mostra o servidor e as pontas da chave

### api.test.luau
function test_auth_headers__so_com_token_vira_bearer() — - sem token não há cabeçalho; com token, é Bearer
function test_failure_text__mensagem_do_motor_ou_status() — - a mensagem do motor vence; sem ela, o status HTTP
function test_new__guarda_base_e_trata_token_vazio() — - o cliente guarda a base e o token; token vazio vira nil

### dependency_layout.test.luau — A conta do mapa de dependências: colunas, posições e traços.
local graph(edges, extra)
local columns(layout)
function test_o_usado_fica_a_esquerda() — - quem é usado fica à esquerda, e quem não se liga a ninguém sai do mapa
function test_uma_linha_por_par() — - várias ligações entre os mesmos projetos viram uma linha; basta uma de uso - para ela ser contínua
function test_ciclo() — - um ciclo não trava, e as duas linhas não ficam uma em cima da outra
function test_so_acesso_e_tracejado() — - só acesso é tracejado: vários traços no lugar de uma curva
function test_sem_ligacoes() — - sem ligação nenhuma, o mapa não tem tamanho

### grid_layout.test.luau
local blocks(...)
local at(cells, key)
local move(keys)
function test_o_grupo_anda_junto_e_empurra_quem_estava_la()
function test_sem_grupo_so_o_solto_anda()

### helpers.test.luau
function test_trim__apara_as_pontas_e_aceita_nil_e_nao_texto() — - apara as pontas e aceita nil e não-texto
function test_referencia_a_segredo__aceita_secret_x_e_secret_x() — - aceita <secret:x> e secret:x
function test_referencia_a_segredo__o_que_nao_e_referencia_devolve_nil() — - o que não é referência devolve nil
function test_env__separa_chaves_valores_e_segredos() — - separa chaves, valores e segredos
function test_env__o_valor_pode_conter() — - o valor pode conter =
function test_env__comentarios_ficam_ligados_a_chave_que_vem_depois() — - comentários ficam ligados à chave que vem depois
function test_env__comentario_no_fim_nao_tem_chave_seguinte() — - comentário no fim não tem chave seguinte
function test_env__linhas_vazias_e_sem_sao_ignoradas() — - linhas vazias e sem = são ignoradas
function test_env__linha_ruim_vira_erro_com_numero_da_linha() — - o que não pôde ser lido vem em errors, com o número da linha
function test_env__chave_repetida_vira_erro() — - chave repetida aponta a linha da primeira definição e não duplica a var
function test_env__valor_vazio_nao_e_erro() — - valor vazio é legítimo
function test_env__entrada_vazia_ou_nil_da_listas_vazias_que_codificam_como() — - entrada vazia ou nil dá listas vazias que codificam como array
function test_env__aceita_final_de_linha_sem_n() — - aceita final de linha sem \\n
function test_urls__oauth_redirect_uri_monta_o_callback_do_provedor() — - oauth_redirect_uri monta o callback do provedor
function test_urls__provedor_desconhecido_cai_em_gitea_e_base_vazia_avisa() — - provedor desconhecido cai em gitea, e base vazia avisa
function test_urls__looks_like_git_url_reconhece_os_esquemas_e_o_sufixo_git() — - looks_like_git_url reconhece os esquemas e o sufixo .git
function test_urls__normalize_url_fixa_o_esquema_e_descarta_caminho_query_e() — - normalize_url fixa o esquema e descarta caminho, query e fragmento
function test_urls__normalize_url_recusa_vazio_e_esquema_que_nao_e_http_s() — - normalize_url recusa vazio e esquema que não é http(s)
function test_booleanos__is_true_aceita_boolean_e_texto() — - is_true aceita o boolean (checkbox/toggle) e o texto "true"; o resto é - falso
function test_booleanos__is_false_nao_confunde_ausente_com_falso() — - is_false só é verdadeiro para o false explícito; ausente não é falso - (padrão ligado)
function test_env_value_from_draft__plain_secret_e_variavel_que_ja_era_secret() — - o valor digitado na edição no lugar vira Plain ou Secret

### remote_env_import.test.luau — As contas do "Importar de outro servidor" (domain/remote_env_import).
local plano()
function test_linhas__valor_em_texto_ou_secret() — - o valor aparece como texto ou como "secret: NOME"
function test_marcar__variavel_leva_o_secret() — - marcar a variável que aponta para um secret marca o secret junto
function test_substituir__so_quando_ha_conflito() — - só pede confirmação de substituir quando algo escolhido já existe
function test_local__campos_vazios_nao_vao() — - a origem leva o servidor; o destino daqui e o projeto inteiro não levam
function test_resumo__conta_falhas() — - o resumo conta as falhas e mostra a causa

### save_dotenv.test.luau — O botão ".env": pergunta onde salvar e grava o texto, sem abrir o editor.
local save(answer, owner, dotenv)
function test_grava_o_env_no_lugar_escolhido()
function test_cancelar_nao_grava()
function test_sem_variaveis_nao_pergunta_nada()
local click(vm_name, state) — O clique em cada tela: o nome do dono e o texto que chegam a quem grava.
function test_o_botao_do_projeto_salva_as_variaveis_dele()

### service_graph.test.luau — As dependências serviço por serviço: a árvore e o grafo.
local model(edges, extra) — `edges`: { de, para, tipo }; "projeto/serviço", ou só "projeto" no acesso.
local drawn(rows)
function test_arvore() — - web é a raiz, cai para api e depois para db; a ligação direta continua, com - o aviso
function test_fechar_um_ramo() — - fechar um ramo esconde o que está embaixo, e só naquele lugar
function test_ramo_repetido_nasce_fechado() — - um ramo que já apareceu aberto na pasta nasce fechado
function test_ciclo() — - um ciclo não tem raiz: começa no primeiro e para na volta
function test_entre_projetos() — - o serviço de outro projeto diz de qual é, e quem só tem acesso mostra o - servidor direto na pasta
function test_grafo() — - no grafo cada serviço aparece uma vez, e quem usa fica acima do usado
function test_sem_sobreposicao() — - nenhum cartão cai em cima de outro, mesmo com muitos serviços
function test_vazio() — - sem ligação nenhuma não há o que desenhar

## rustploy-gui/tests/models/

### explorer_selection.test.luau — As regras da seleção múltipla do Explorador: o que cada gesto escolhe e o que o menu de um grupo…
local gesture(source, keys, modifiers)
local applied(sent, selection, anchor)
local items(...)
local ids(list)
function test_gesto__clique_troca() — - um clique simples troca a seleção e vira a âncora
function test_gesto__ctrl_alterna() — - Ctrl+clique liga e desliga um item, sem mexer nos outros
function test_gesto__shift_pega_o_intervalo() — - Shift+clique pega da âncora até o item, nos dois sentidos, e mantém a - âncora
function test_gesto__shift_sem_ancora() — - Shift sem âncora é um clique comum
function test_gesto__laco() — - o laço troca a seleção; com Ctrl, soma
function test_gesto__vazio_desfaz() — - clicar no vazio desfaz a escolha, menos com Ctrl
function test_grupo() — - o grupo dos itens escolhidos
function test_acoes__servicos() — - serviços: nada de job, e recortar não aparece
function test_acoes__infra() — - serviços da Infra não se copiam
function test_acoes__jobs() — - jobs: pausar e ativar contam só quem muda
function test_acoes__mistas() — - misto: só o que vale para todos
function test_acoes__separadores() — - uma linha separa as seções, sem sobrar no começo
function test_bloqueio() — - o motivo de uma ação não valer
function test_botao_principal() — - o botão azul segue o grupo

### grid_layout.test.luau — A grade do Explorador e da área de trabalho: onde os itens ficam, quem é empurrado numa colisão e o…
local icon(key)
local cell(column, row)
local shown(blocks, positions) — "a=1,1 b=2,1", na ordem da lista.
function test_place__ordem_de_leitura() — - sem nada gravado, a ordem de leitura
function test_place__respeita_o_gravado() — - quem tem lugar gravado fica nele e os novos ocupam o que sobra
function test_place__janela_menor() — - a janela encolheu: o que não cabe vai para uma célula livre, sem cair em - cima de ninguém
function test_place__bloco_maior_que_a_grade() — - um bloco mais largo que a grade ocupa a largura toda
function test_drop__celula_livre() — - soltar numa célula livre não mexe em mais ninguém
function test_drop__empurra_a_cadeia() — - soltar em cima de outro empurra a cadeia até a primeira célula livre
function test_drop__vira_a_linha() — - no fim da linha, o empurrão continua na de baixo
function test_drop__widget_empurra_varios() — - um widget solto sobre vários atalhos empurra todos, sem sobreposição
function test_drop__atalho_pula_o_widget() — - um atalho não empurra um widget: pula por cima dele
function test_drop__encosta_na_borda() — - soltar fora da largura encosta na última coluna que cabe
function test_read__formato_antigo() — - o layout antigo guardava a posição corrida: vira coluna e linha
function test_read__ignora_invalidos() — - lixo no storage não vira posição

### jobs_api.test.luau — O Model de jobs (views/scripts/domain/jobs_api.luau): o comando certo na API, sem store.
local fake(responses)
function test_run_now_e_cancel_mandam_o_id()
function test_set_enabled_reenvia_o_job_com_enabled_trocado()
function test_warm_devolve_se_ja_estava_quente_e_force_so_quando_pedido()
function test_run_logs_sem_resposta_e_lista_vazia()

### routes_store.test.luau — O Model das rotas próprias (views/scripts/domain/routes_store.luau): do `Route` do protocolo ao…
local fake(responses)
function test_load_guarda_por_id_e_descreve_o_alvo()
function test_nova_rota_comeca_no_primeiro_projeto_com_uma_linha()
function test_editar_e_gravar_devolve_a_mesma_rota()
function test_redirecionamento()
function test_save_e_delete_devolvem_o_erro()

### service_spec.test.luau — domain/service_spec.luau: o que muda no spec ao mexer em domínios e portas.
local api_falsa(spec, aceita) — API falsa: guarda o que o ServiceUpdate recebeu.
function test_dominio_novo_e_repetido()
function test_dominio_legado_vira_lista()
function test_remover_dominio()
function test_formulario_de_dominio()
function test_portas_validas_e_invalidas()
function test_formulario_de_porta_tcp()
function test_porta_tcp_manual_edita_e_automatica_acrescenta()
function test_https_e_remocao_de_porta()
function test_update_envia_o_spec_inteiro()
function test_update_diz_onde_falhou()

## rustploy-gui/tests/tela/

### missing.test.luau — Toda chave que uma tela LÊ tem de ser publicada por alguém.
local conjunto(...)
local confere(tela, ...)
local app(visao)
function test_login__a_tela_de_login_so_espera_o_erro_opcional_e_o_estado_da() — - a tela de login só espera o erro opcional e o estado da janela
function test_shell_cada_visao__deployments() — - deployments
function test_shell_cada_visao__project_services() — - project_services
function test_shell_cada_visao__service() — - service
function test_shell_cada_visao__running() — - running
function test_shell_cada_visao__monitoring() — - monitoring
function test_shell_cada_visao__ingress() — - ingress
function test_shell_cada_visao__deploy_engine() — - deploy_engine
function test_shell_cada_visao__runtime() — - runtime
function test_shell_cada_visao__settings() — - settings
function test_shell_cada_visao__schedules() — - schedules
local janela(caminho, ctx_inicial) — A janela não tem script: o que ela prepara ao abrir é o `init` do ViewModel do corpo, que roda…
function test_janelas_auxiliares__logs_ao_vivo() — - logs ao vivo
function test_janelas_auxiliares__novo_job() — - novo job
function test_janelas_auxiliares__novo_servico_com_o_projeto_alvo_semeado() — - novo serviço (com o projeto-alvo semeado pelo open_window)
function test_janelas_auxiliares__novo_token_do_registry() — - novo token do registry
function test_janelas_auxiliares__exportar_servico() — - exportar serviço

### render.test.luau — O que a tela MOSTRA, não só o estado que os handlers escrevem.
local app(visao, extra)
local rende(tela) — Avalia a tela com o estado de agora; lança se o markup estiver quebrado.
local seta(tela, dados)
local tem_trecho(lista, trecho)
local contagem(lista, esperados)
function test_o_app_todo_carrega() — - o app e todos os imports carregam (uma view quebrada, mesmo não usada, - falha aqui)
function test_cada_janela_auxiliar_carrega() — - cada janela auxiliar carrega por conta própria
function test_login_renderiza() — - a tela de login aparece sem sessão
function test_visoes_do_shell() — - todas as visões do shell avaliam
function test_explorador_renderiza() — - o Explorador mostra a árvore e a lista da pasta escolhida
function test_explorador_menu_de_botao_direito() — - o botão direito numa linha da lista ou num ícone traz o menu do tipo - dele, um por item.
local janela(caminho, dados)
function test_janela_novo_job_passos_e_recorrencias() — - janela Novo job, em cada passo, e o formulário
function test_janela_de_logs_renderiza() — - janela de logs ao vivo
local wizard(dados)
function test_janela_novo_servico_passos() — - wizard Novo serviço, em cada passo
local rolagens_em_volta(no, texto) — Quantas áreas de rolagem há em volta de um texto; `nil` se ele não aparece.
function test_janela_novo_servico_lista_tem_uma_rolagem_so() — - a lista de templates rola sozinha: dentro de outra rolagem, ela para nos - primeiros itens
function test_janela_novo_servico_valor_da_variavel_chega_ao_create() — - o que se digita numa variável do template chega ao WizardCreate, na ordem - declarada (o valor…
function test_janela_novo_servico_relatorio_de_importacao() — - passo Importar, na tela do relatório (todas as listas e ramos preenchidos)
function test_janela_exportar_servico_renderiza() — - janela Exportar serviço: renderiza com o plano semeado
function test_deploy_engine_abas() — - as três abas do Deploy Engine, com fila, execução (stepper + popup) e - histórico
function test_ingress_portas_do_host() — - portas do host na tela de ingress
local mostra_aba(tela, aba) — - abre a aba do Runtime e, nas que têm lista do snapshot, grava as linhas no - ViewModel dela
local runtime()
function test_runtime_cada_aba() — - cada aba do Runtime avalia
function test_runtime_a_celula_da_linha_e_avaliada() — - a célula da tabela sai avaliada com a linha (`@c.name`), não só o cabeçalho
function test_runtime_a_ordenacao_da_tabela_vem_do_store() — - a ordenação da tabela mora no store (`::sort = @runtime_volumes_sort`): o - que está gravado lá…
function test_runtime_registry_com_repositorio_selecionado() — - o registry com um repositório selecionado lista as tags
local grade(job) — Uma fileira da grade com os campos que o card de job recebe.
local grade_um(job)
function test_agenda_job_parado() — - job parado: estado frio e as ações no card — menos cancelar
function test_agenda_job_rodando() — - job rodando e pausado: cancelável, retomável, sem rodar de novo
local projeto()
function test_projeto_cada_aba() — - cada aba do projeto avalia
function test_projeto_abas_variaveis_e_secrets_mostram_o_conteudo() — - as abas Variáveis e Secrets mostram o conteúdo (o contador "Secrets (2)" - aparecia, mas a área…
function test_projeto_env_em_modo_secret_e_sem_secrets() — - variáveis em modo secret, e sem nenhum secret cadastrado
function test_projeto_linha_editavel_no_lugar() — - linha editável no lugar: chave e valor são campos ligados às chaves da - PRÓPRIA linha; o OK só…
function test_projeto_movimentos_entre_escopos() — - projeto: botões de mover (🔒 ↓ nas variáveis em claro, 🔓 nas que apontam - para secret e nos…
function test_projeto_secrets_mover_so_com_secret() — - projeto: "Mover para o serviço" só aparece com algum secret na lista (sem - nenhum, era um…
function test_projeto_secret_ver_valor() — - projeto: secret escondido mostra 👁 e "encrypted"; revelado mostra o valor, - 🙈 e copiar
function test_configuracoes_menu_vertical() — - Settings: menu vertical (lista à esquerda), um item ativo, clicar troca a - seção
function test_configuracoes_abas_quando_estreito() — - Settings: abaixo de 840px de janela o menu vertical some e as seções - viram abas acima do…
function test_configuracoes_git() — - Git: provedor OAuth e token
function test_configuracoes_web() — - Web Server
function test_configuracoes_backups_chave_e_recuperar() — - Backups, chave de recuperação e recuperar: cada uma sobe, nos estados que - trocam o painel…
function test_configuracoes_manutencao() — - Manutenção: limpeza do Docker em cada recorrência
function test_configuracoes_sincronizacao_git() — - Sincronização com o git: desligada, ligada, pausada (divergência), commit - recusado, removidos…
function test_configuracoes_atualizacoes() — - Atualizações: sem consulta ainda, com versão nova e com erro do daemon
local servico(aba)
function test_servico_cada_aba() — - cada aba da tela de serviço avalia
function test_servico_domains_portas_tcp() — - aba Domains: portas TCP (lista, sugestões clicáveis e botões) e o estado - vazio
function test_servico_environment_secrets_do_servico() — - aba Environment: secrets do serviço aparecem (nome editável no lugar), com - o botão "→ secret"…
function test_servico_advanced_dependencias() — - aba Advanced: dependências (lista, seletor e botão) e a caixa de religar no - boot
function test_dependencias_candidatos_e_removido() — - o formatter: o próprio serviço e as dependências já postas não entram como - candidatos
function test_servico_geral_por_origem() — - aba Geral: origem Git, zip e compose
function test_servico_webhook() — - aba Deployments: webhook sem token e em serviço compose
function test_so_a_tela_ativa_e_avaliada() — - só a tela ativa é avaliada: o login não vaza para dentro do shell
function test_grades_de_cards_com_spread() — - a grade de cards passa o item inteiro (`spread`)
function test_em_execucao_cards_aninhados() — - a tela Em execução: o each aninhado (projeto -> serviços) chega aos cards
function test_servico_aba_logs_lista_execucoes_anteriores() — - aba Logs: a lista "Execuções anteriores" só aparece com execuções, e cada - linha tem Ver logs /…
function test_projeto_mover_so_destrava_com_destino() — - projeto: o ↓ de mover só destrava com um serviço de destino escolhido (a - opção nula "escolha…"…
function test_job_env_tela() — - a tela do job avalia e mostra envs, secrets e os mesmos botões do serviço
function test_databases_aba_do_projeto() — - o lado de quem usa fica nas Propriedades do PROJETO (o database é do - projeto)
function test_databases_sem_aba_no_servico_comum() — - num serviço comum, a aba Databases não aparece mais
function test_databases_lado_do_servidor() — - no servidor compartilhado, cada database ganha Editar e o "usar" some
function test_ingress_rotas_proprias__contador_e_editor_tipados() — - contador ainda carregando não afirma vazio; o editor segue o booleano

### running.test.luau
local service(overrides)
local dashboard(services)
function test_mascara_o_token_do_webhook_por_padrao() — - mascara o token do webhook por padrão
function test_mostra_o_webhook_inteiro_quando_revelado() — - mostra o webhook inteiro quando revelado
function test_lista_os_pre_deploy_checks_na_ordem() — - lista os pré-deploy checks na ordem
function test_banco_mostra_o_motor_e_a_porta() — - banco mostra o motor e a porta
function test_servico_sem_webhook_avisa() — - serviço sem webhook avisa
function test_a_busca_filtra_servicos_e_some_com_projeto_sem_resultado() — - a busca filtra serviços e some com projeto sem resultado

## rustploy-gui/tests/viewmodel/

### add_env.test.luau — AddEnvForm: com on_toggle o motor não grava a caixa; quem grava é o comando.
function test_add_env__usar_secret_marca_e_limpa_o_valor() — - marcar "usar secret" troca de modo e limpa o valor digitado

### backups.test.luau — Settings → Backups pelo ViewModel (views/home/settings/backups/backups.vm.luau): o formulário nasce…
local tela_backups(com_api)
local aba(tela)
local enviados(tela)
function test_o_formulario_nasce_com_padroes_seguros_sem_conexao()
function test_sem_conexao_salvar_testar_e_remover_sao_inertes()
function test_abrir_a_aba_le_o_destino_gravado()
function test_salvar_envia_o_digitado_e_apaga_a_chave_do_campo()
function test_chave_vazia_nao_vai_no_pedido()
function test_remover_pede_confirmacao_e_limpa()

### dependencies.test.luau — O mapa de dependências (views/home/dependencies): o grafo do daemon vira cartões e linhas, e…
local tela_mapa(resposta)
local lista(vm, chave)
function test_mapa() — - os ligados viram cartões no mapa; o solto vai para a lista de baixo
function test_escolher() — - escolher um projeto mostra de que ele depende, serviço por serviço, e - escolher de novo solta
function test_daemon_antigo() — - um daemon anterior não conhece o comando: a tela diz o que fazer
local nomes(linhas)
function test_arvore() — - a tela abre na plana; a árvore mostra web, api e db um abaixo do outro
function test_grafo() — - no grafo db aparece uma vez, com as duas setas chegando nele; o filtro de - um projeto sem…
function test_exibicao_continua() — - a exibição escolhida continua depois de os dados mudarem

### domains.test.luau — A aba Domains pelo ViewModel (views/service/domains/domains.vm.luau): o que se digita é da aba, os…
local tela_domains()
local enviados(tela)
local ultimo(tela)
local aba(tela)
function test_dominio_vazio_mostra_o_erro_e_nao_envia()
function test_dominio_adicionado_limpa_o_formulario_sem_erro()
function test_recusa_do_daemon_mantem_o_que_foi_digitado()
local campo(tela, kind, name) — O widget ligado ao campo `name` do ViewModel.
function test_digitar_e_marcar_pelos_widgets()
function test_porta_tcp_invalida_marca_o_campo_certo()
function test_remover_confirma_antes()
function test_https_da_porta_parte_do_que_a_linha_mostra()
function test_sugestao_preenche_porta_e_rotulo()
function test_trocar_de_aba_preserva_e_trocar_de_servico_limpa()
function test_trocar_de_servico_com_a_aba_fechada_tambem_limpa()

### email.test.luau — Settings → E-mail pelo ViewModel (views/home/settings/email/): a senha nunca volta nem é apagada…
local tela_email(configurado)
local enviados(tela)
function test_salvar_mantem_a_senha_e_o_que_a_tela_nao_mostra()
function test_trocar_a_seguranca_troca_a_porta_padrao_e_so_ela()
function test_testar_usa_o_que_esta_na_tela_sem_gravar()
function test_o_motivo_da_recusa_aparece()
function test_remover_o_servidor_confirma()

### env_reorder.test.luau — Arrastar uma linha: o comando da tela repassa a ordem nova a quem grava.
function test_reordenar_variaveis_do_servico_chega_ao_daemon()

### git.test.luau — Settings → Git pelo ViewModel (views/home/settings/git/git.vm.luau): o formulário de conexão é da…
local tela_git()
local aba(tela)
local enviados(tela)
function test_o_formulario_nasce_em_gitea_com_oauth()
function test_a_redirect_uri_segue_o_provedor()
function test_escolher_github_nomeia_a_conta_sem_pisar_o_que_foi_digitado()
function test_gitea_sem_base_url_nao_envia()
function test_oauth_sem_credenciais_nao_envia()
function test_oauth_cria_a_conta_guarda_a_url_e_limpa_o_formulario()
function test_pat_do_github_usa_o_github_com_por_padrao()
local tem_trecho(tela, trecho)
function test_o_texto_do_token_segue_o_provedor()

### gitsync_form.test.luau — Settings → Git sync: a conta traz os repositórios, o repositório escolhido traz as branches, e nada…
local tela_sync(gravado)
local enviado(tela)
function test_o_que_estava_gravado_continua() — - o repositório gravado aparece pelo nome, e a branch gravada continua, mesmo - fora da lista da…
function test_escolher_repositorio_traz_as_branches() — - escolher outro repositório traz as branches dele, na branch padrão
function test_so_digitar_nao_vale() — - texto digitado que não virou escolha não é gravado

### healthcheck.test.luau — A aba Healthcheck pelo ViewModel (views/service/healthcheck.vm.luau): os campos nascem do…
local tela_hc()
local aba(tela)
local ultimo(tela)
function test_os_campos_nascem_do_healthcheck_gravado()
function test_salvar_envia_o_que_foi_editado()
function test_numero_ilegivel_mantem_o_gravado()
function test_trocar_de_servico_volta_ao_gravado()

### job_card.test.luau — Os botões do cartão de job e da tela do job (job_card.vm.luau, explorer_job.vm.luau): cada comando…
local nova()
local enviados(tela)
local cartao()
function test_rodar_agora_manda_JobRunNow()
function test_pausar_reenvia_o_job_pelo_JobUpdate()
function test_aquecer_manda_JobWarm()
function test_apagar_cancelando_nao_manda_nada()
function test_apagar_confirmando_manda_JobDelete()
function test_a_tela_do_job_tem_os_mesmos_comandos()

### job_env_panel.test.luau — Os botões do painel de envs do job (job_env_panel.vm.luau): cada comando chega ao job_env_core.
local aberta()
function test_o_botao_exportar_abre_e_fecha_o_editor_de_texto()
function test_apagar_secret_cancelando_nao_manda_nada()

### maintenance.test.luau — Settings → Manutenção pelo ViewModel (views/home/settings/maintenance/maintenance.vm.luau): o…
local tela_manutencao()
local aba(tela)
local enviados(tela)
function test_o_formulario_parte_da_config_gravada()
function test_salvar_envia_a_config_no_formato_do_daemon()
function test_intervalo_nunca_menor_que_uma_hora()
function test_executar_agora_sem_recurso_marcado_nao_pergunta_nem_envia()
function test_executar_agora_confirma_antes()
local campo(tela, kind, name)
function test_marcar_pelos_widgets()
local lista_de_aquecer(tela) — Publica a lista "aquecer depois da limpeza" (o que warm_targets_load faz) e devolve os checkboxes…
function test_aquecer_cada_caixa_le_a_propria_linha() — - cada checkbox lê o `checked` da própria linha na lista do store, sem chave - solta no contexto…
function test_aquecer_marcar_guarda_a_escolha() — - marcar um item guarda a escolha pendente como verdadeira (o motor chama o - comando com o id do…

### migration.test.luau — O formulário da aba Migrar (views/service/migrar/migrar.component.gv).
local tela_migrar()
function test_o_banco_de_origem_comeca_preenchido()
function test_sem_destino_nao_envia()
function test_trocar_de_servico_volta_ao_padrao()

### notifications.test.luau — A tela Notificações pelos ViewModels: a caixa de entrada, a lista de lembretes e o formulário…
local tela_notificacoes(aba, editando)
local enviado(tela, nome) — O último pedido `nome` enviado, ou nil.
function test_a_caixa_mostra_o_que_o_daemon_avisou()
function test_a_bolinha_da_caixa_marca_como_lida()
function test_ja_renovei_confirma_e_encerra_o_vencimento()
function test_criar_nasce_com_tres_antecedencias_e_um_ano_a_frente()
function test_um_dia_no_calendario_vira_dias_antes()
function test_remover_uma_antecedencia()
function test_editar_sem_mexer_na_data_mantem_o_fuso_gravado()
function test_variavel_que_falta_e_sugerida()
function test_recusa_do_daemon_fica_no_formulario()

### project_databases.test.luau — A aba "Bancos compartilhados" do projeto pelo ViewModel…
local tela_bancos()
local aba(tela)
local enviados(tela)
function test_usar_sem_servidor_ou_nome_avisa_e_nao_envia()
function test_usar_envia_o_comando_com_o_projeto_e_limpa_o_formulario()
function test_editar_carrega_a_linha_e_cancelar_esvazia()
function test_salvar_a_edicao_envia_so_o_que_a_linha_tem()
function test_mostrar_a_url_e_remover_confirma_antes()
function test_trocar_de_projeto_limpa_o_que_foi_digitado()

### queries.test.luau — As leituras em `queries`: carregando, erro com "tentar de novo" e o dado na tela, sem rede.
local abre(sementes, api)
local textos(tela)
function test_destinatarios() — - a falha aparece com o botão, e tentar de novo traz a lista
function test_modelos() — - editar um modelo lê a linha da consulta
function test_tags_do_registry() — - abrir um repositório busca as tags dele; voltar limpa a lista
function test_url_interna() — - a URL interna é a do daemon; a de outro serviço não vale, e na falha fica a - calculada do spec

### remote_env_import.test.luau — O assistente "Importar de outro servidor" (remote_env_import.vm.luau), em quatro passos: De onde →…
local nova(seed)
local ultimo(tela)
local ate_a_escolha() — Do começo: a origem é escolhida e o assistente anda até a escolha.
function test_abrir_do_menu_comeca_em_de_onde_e_lista_os_servidores()
function test_sem_a_origem_nao_avanca()
function test_os_quatro_passos_e_o_voltar()
function test_sem_destino_nao_pede_a_previa()
function test_a_previa_vira_linhas_desmarcadas()
function test_importar_manda_so_o_marcado_e_mantem_por_padrao()
function test_substituir_cancelado_nao_manda_nada()
function test_substituir_confirmado_manda_Replace()
function test_das_propriedades_a_origem_vem_dada_e_pula_o_de_onde()
function test_das_propriedades_o_que_estava_marcado_vem_marcado()
function test_reabrir_recomeca_do_passo_um() — Abrir de novo (outra sessão) recomeça do "De onde", sem o resumo antigo.
function test_os_projetos_seguem_o_servidor_escolhido() — Trocar de servidor busca os projetos dele; a falha aparece e dá para tentar de novo.

### runtime.test.luau — O formulário de execução da aba Avançado (views/service/runtime.vm.luau): réplicas, comando…
local tela_runtime()
local aba(tela)
local ultimo(tela)
function test_os_campos_nascem_do_spec_gravado()
function test_salvar_envia_o_editado()
function test_replicas_invalida_vira_um()
function test_trocar_de_servico_volta_ao_gravado()

### volume_attach.test.luau — O formulário "montar volume" da aba Data (views/service/volume_attach.vm.luau).
local tela_volume()
local aba(tela)
local enviados(tela)
function test_sem_destino_ou_origem_nao_envia()
function test_o_nome_digitado_vence_o_volume_escolhido()
function test_recusa_mantem_o_formulario()
function test_trocar_de_servico_limpa()

## rustploy-gui/tests/windows/

### new_job.test.luau — Janela "Novo job" (new_job_window.screen.gv): passos do assistente e a validação do formulário.
local assistente(tela) — O ViewModel do formulário, montado na janela já no passo "form".
local formulario(conexao) — O formulário (job_form.vm.luau) sem a janela: o motor de testes só monta ViewModels que a tela…
local nova(ctx_inicial)
function test_novo_job_init__abre_escolhendo_o_projeto_com_o_formulario() — - abre escolhendo o projeto, com o formulário zerado
function test_novo_job_init__os_catalogos_semeados_pelo_pai_ficam_a() — - os catálogos semeados pelo pai ficam à disposição
function test_novo_job_init__sem_catalogo_os_projetos_nascem() — - sem catálogo os projetos nascem []
function test_novo_job_init__o_cliente_da_api_vem_da_conexao_semeada() — - o formulário acha o cliente da API pela conexão que o pai semeou (a - janela é um motor à parte…
function test_novo_job_init__os_dias_da_semana_vem_do_formatador() — - os dias da semana vêm do formatador
local com_catalogo()
function test_novo_job_passos__escolher_o_projeto_filtra_os_servicos_dele_e() — - escolher o projeto filtra os serviços dele e avança
function test_novo_job_passos__outro_projeto_outros_servicos() — - outro projeto, outros serviços
function test_novo_job_passos__projeto_desconhecido_nao_acha_nome_nem_servico() — - projeto desconhecido não acha nome nem serviço, mas o passo avança
function test_novo_job_passos__escolher_o_servico_gatilho_guarda_o_nome_e_vai() — - escolher o serviço gatilho guarda o nome e vai ao formulário
function test_novo_job_passos__job_autonomo_sem_servico_gatilho() — - job autônomo: sem serviço gatilho
function test_novo_job_passos__voltar_recua_um_passo_por_vez() — - voltar recua um passo por vez
function test_novo_job_passos__o_tipo_de_recorrencia() — - o tipo de recorrência
function test_novo_job_fonte_git__trocar_a_fonte_sem_conexao_so_grava_a() — - trocar a fonte sem conexão só grava a escolha
function test_novo_job_fonte_git__escolher_a_conta_zera_repositorio_repos_e() — - escolher a conta zera repositório, repos e branches
function test_novo_job_fonte_git__escolher_o_repositorio_adota_a_branch() — - escolher o repositório adota a branch padrão dele
function test_novo_job_fonte_git__repositorio_sem_branch_padrao_deixa_a() — - repositório sem branch padrão deixa a branch como estava
local erro_ao_criar(campos, fonte) — `api_url` semeado: sem ele o envio para antes de validar qualquer campo.
function test_novo_job_criar_so_ate_a_validacao_recusar__sem_conexao_manda() — - sem conexão manda reabrir a janela
function test_novo_job_criar_so_ate_a_validacao_recusar__o_nome_e_obrigatorio() — - o nome é obrigatório, mesmo só de espaços
function test_novo_job_criar_so_ate_a_validacao_recusar__o_main_service_e() — - o main_service é obrigatório
function test_novo_job_criar_so_ate_a_validacao_recusar__fonte_compose_pede_o() — - fonte compose pede o docker-compose colado
function test_novo_job_criar_so_ate_a_validacao_recusar__fonte_git_pede() — - fonte git pede repositório e branch
function test_novo_job_criar_so_ate_a_validacao_recusar__git_com_repositorio() — - git com repositório que não está na lista pede para selecionar de novo
function test_novo_job_criar_so_ate_a_validacao_recusar__repo_so_digitado() — - texto digitado que não virou escolha não vale como repositório
function test_novo_job_criar_so_ate_a_validacao_recusar__o_formulario() — - o formulário recusado não deixa o botão travado
function test_novo_job_envs_na_criacao__o_formulario_tem_o_form_de_variaveis() — - ir ao formulário de um job novo zera a lista de variáveis e mostra o form - de adicionar
function test_novo_job_envs_na_criacao__escolher_o_servico_zera_a_lista() — - ir ao formulário de um job novo zera a lista de variáveis
function test_novo_job_envs_na_criacao__adicionar_e_remover() — - adicionar, editar e remover mexem só na lista local - (domain/job_draft_env.luau)
function test_novo_job_envs_na_criacao__chave_vazia_e_secret_sem_nome_fora() — - secret sem escolher e chave vazia não entram
function test_novo_job_preset__aberta_pelo_servico_vai_direto_ao_formulario() — - aberta pela aba Jobs de um serviço: o preset do pai pula direto ao - formulário

### windows.test.luau — Janelas auxiliares (cada uma é um motor isolado, aberto por open_window com `data`).
local sessao(tela, campo)
local janela(caminho, ctx_inicial) — A janela não tem script: o que ela prepara ao abrir é o `init` do ViewModel do corpo, que roda…
local exportar(plano)
local linhas(tela)
function test_janela_exportar_servico__o_init_resume_o_plano() — - o init resume o plano
function test_janela_exportar_servico__as_variaveis_do_projeto_nascem() — - as variáveis do projeto nascem marcadas só quando o serviço as cita
function test_janela_exportar_servico__as_etiquetas_dizem_se_e_secret_e_se_o() — - as etiquetas dizem se é secret e se o serviço a cita
function test_janela_exportar_servico__alternar_uma_variavel_inverte_so_ela() — - alternar uma variável inverte só ela
function test_janela_exportar_servico__todas_nenhuma_e_sugeridas() — - todas, nenhuma e sugeridas
function test_janela_exportar_servico__o_plano_bloqueado_repassa_o_motivo() — - o plano bloqueado repassa o motivo
function test_janela_exportar_servico__plano_vazio_ou_ilegivel_nao_quebra_sem() — - plano vazio ou ilegível não quebra: sem variáveis e lista []
function test_janela_exportar_servico__mostrar_o_pacote_sem_conexao_explica_o() — - mostrar o pacote sem conexão explica o que fazer
function test_janela_exportar_servico__os_valores_vao_por_padrao() — - os valores vão no pacote por padrão
local semente(n)
function test_janela_logs__o_historico_semeado_vira_texto_uma_linha_por() — - o histórico semeado vira texto, uma linha por evento, terminado em \\n
function test_janela_logs__sem_semente_a_janela_abre_vazia() — - sem semente a janela abre vazia
function test_janela_logs__semente_ilegivel_e_tratada_como_vazia() — - semente ilegível é tratada como vazia
function test_janela_logs__o_titulo_padrao_e_logs_e_o_que_o_pai_mandou_vale() — - o título padrão é Logs, e o que o pai mandou vale
function test_janela_novo_token_do_registry__o_init_abre_no_formulario_com() — - o init abre no formulário com escopo de leitura
function test_janela_novo_token_do_registry__os_escopos_oferecidos_sao_pull_e() — - os escopos oferecidos são pull e push
function test_janela_novo_token_do_registry__o_host_do_registry_vem_do_pai() — - o host do registry vem do pai, com um padrão local
function test_janela_novo_token_do_registry__criar_sem_conexao_e_a_falha_de() — - criar sem conexão e a falha de validação
local wizard(ctx_inicial)
function test_janela_novo_servico__abre_escolhendo_o_tipo_com_o_formulario() — - abre escolhendo o tipo, com o formulário zerado
function test_janela_novo_servico__pedida_para_importar_abre_direto_no_passo() — - pedida para importar, abre direto no passo de importação: quem decide o - passo é quem abre a…
function test_janela_novo_servico__o_passo_de_importacao_nasce_zerado() — - o passo de importação nasce zerado
function test_janela_novo_servico__a_busca_refiltra_os_templates() — - a busca de templates refiltra a lista visível (store da janela) a partir do - catálogo semeado
function test_janela_novo_servico__catalogo_ilegivel_nao_derruba_a_janela() — - catálogo ilegível não derruba a janela

## rustploy-gui/vendor/iced_tiny_skia/src/

### engine.rs
struct Engine { text_pipeline, raster_pipeline, vector_pipeline }
impl Engine
  fn new() -> Self
  fn draw_quad(quad, background, transformation, pixels, clip_mask, clip_bounds)
  fn draw_text(text, transformation, pixels, clip_mask, clip_bounds)
  fn draw_primitive(primitive, transformation, pixels, clip_mask, clip_bounds)
  fn draw_image(image, _transformation, _pixels, _clip_mask, _clip_bounds)
  fn trim()
fn into_color(color) -> tiny_skia::Color
fn into_transform(transformation) -> tiny_skia::Transform
fn rounded_rectangle(bounds, border_radius) -> tiny_skia::Path
fn maybe_line_to(path, x, y)
fn arc_to(path, x_from, y_from, x_to, y_to, radius)
fn smoothstep(a, b, x) -> f32
fn rounded_box_sdf(to_center, size, radii) -> f32
fn adjust_clip_mask(clip_mask, bounds)

### geometry.rs
enum Geometry { Live, Cache }
struct Cache { text, images, primitives, clip_bounds }
impl Cached for Geometry: load, cache
struct Frame { clip_bounds, transform, stack, primitives, images, text }
impl Frame
  fn new(bounds) -> Self
impl geometry::frame::Backend for Frame: width, height, size, center, fill, fill_rectangle, stroke, stroke_rectangle, fill_text, stroke_text, push_transform, pop_transform, draft, paste, translate, rotate, scale, scale_nonuniform, into_geometry, draw_image, draw_svg
fn transform_rectangle(rectangle, transform) -> (Rectangle, Radians)
fn convert_path(path) -> Option<tiny_skia::Path>
fn into_paint(style) -> tiny_skia::Paint<'static>
fn into_fill_rule(rule) -> tiny_skia::FillRule
fn into_stroke(stroke) -> tiny_skia::Stroke

### layer.rs
type Stack = layer::Stack<Layer>
struct Layer { bounds, quads, primitives, images, text }
impl Layer
  fn draw_quad(quad, background, transformation)
  fn draw_paragraph(paragraph, position, color, clip_bounds, transformation)
  fn draw_editor(editor, position, color, clip_bounds, transformation)
  fn draw_text(text, position, color, clip_bounds, transformation)
  fn draw_text_raw(raw, transformation)
  fn draw_text_group(text, clip_bounds, transformation)
  fn draw_text_cache(text, clip_bounds, transformation)
  fn draw_image(image, transformation)
  fn draw_raster(image, bounds, clip_bounds, transformation)
  fn draw_svg(svg, bounds, clip_bounds, transformation)
  fn draw_primitive_group(primitives, clip_bounds, transformation)
  fn draw_primitive_cache(primitives, clip_bounds, transformation)
  fn damage(previous, current) -> Vec<Rectangle>
impl graphics::Layer for Layer: with_bounds, bounds, flush, resize, reset, start, end, merge
enum Item { Live, Group, Cached }
impl Item<T>
  fn transformation() -> Transformation
  fn clip_bounds() -> Rectangle
  fn as_slice() -> &[T]
impl Default for Layer

### lib.rs
struct Renderer { default_font, default_text_size, layers, engine } — A [`tiny-skia`] graphics renderer for [`iced`].
impl Renderer
  fn new(default_font, default_text_size) -> Self
  fn layers() -> &[Layer]
  fn draw(pixels, clip_mask, viewport, damage, background_color)
impl core::Renderer for Renderer: start_layer, end_layer, start_transformation, end_transformation, fill_quad, reset, allocate_image
impl core::text::Renderer for Renderer: default_font, default_size, fill_paragraph, fill_editor, fill_text
impl graphics::text::Renderer for Renderer: fill_raw
impl graphics::geometry::Renderer for Renderer: new_frame, draw_geometry
impl graphics::mesh::Renderer for Renderer: draw_mesh, draw_mesh_cache
impl core::image::Renderer for Renderer: load_image, measure_image, draw_image
impl core::svg::Renderer for Renderer: measure_svg, draw_svg
impl renderer::Headless for Renderer: new, name, screenshot
impl compositor::Default for Renderer

### primitive.rs
enum Primitive { Fill, Stroke }
impl Primitive
  fn visible_bounds() -> Rectangle — Returns the visible bounds of the [`Primitive`].

### raster.rs
struct Pipeline { cache }
impl Pipeline
  fn new() -> Self
  fn load(handle)
  fn dimensions(handle) -> Option<Size<u32>>
  fn draw(handle, filter_method, bounds, opacity, pixels, transform, clip_mask)
  fn trim_cache()
struct Cache { entries, hits }
impl Cache
  fn allocate(handle)
  fn trim()
struct Entry { width, height, pixels }

### settings.rs
struct Settings { default_font, default_text_size } — The settings of a [`Compositor`].
impl Default, From<graphics::Settings> for Settings

### text.rs
struct Pipeline { glyph_cache, cache }
impl Pipeline
  fn new() -> Self
  fn load_font(bytes)
  fn draw_paragraph(paragraph, position, color, pixels, clip_mask, transformation)
  fn draw_editor(editor, position, color, pixels, clip_mask, transformation)
  fn draw_cached(content, bounds, color, size, line_height, font, align_x, align_y, shaping, pixels, clip_mask, transformation)
  fn draw_raw(buffer, position, color, pixels, clip_mask, transformation)
  fn trim_cache()
fn draw(font_system, glyph_cache, buffer, position, color, pixels, clip_mask, transformation)
fn from_color(color) -> Color
struct GlyphCache { entries, recently_used, trim_count }
impl GlyphCache
  fn new() -> Self
  fn allocate(cache_key, color, font_system, swash) -> Option<(&[u8], cosmic_text::Placement)>
  fn trim()

### vector.rs
struct Pipeline { cache }
impl Pipeline
  fn new() -> Self
  fn viewport_dimensions(handle) -> Size<u32>
  fn draw(handle, color, bounds, opacity, pixels, transform, clip_mask)
  fn trim_cache()
struct Cache { trees, tree_hits, rasters, raster_hits, fontdb }
struct RasterKey { id, color, size }
impl Cache
  fn load(handle) -> Option<&usvg::Tree>
  fn viewport_dimensions(handle) -> Option<Size<u32>>
  fn draw(handle, color, size) -> Option<tiny_skia::PixmapRef<'_>>
  fn trim()
impl std::fmt::Debug for Cache

### window.rs

## rustploy-gui/vendor/iced_tiny_skia/src/window/

### compositor.rs
struct Compositor { context, settings }
struct Surface { window, clip_mask, layer_stack, background_color, max_age }
impl crate::graphics::Compositor for Compositor: with_backend, create_renderer, create_surface, configure_surface, information, present, screenshot
fn new(settings, display) -> Compositor
fn present(renderer, surface, viewport, background_color, on_pre_present) -> Result<(), compositor::SurfaceError>
fn screenshot(renderer, viewport, background_color) -> Vec<u8>
