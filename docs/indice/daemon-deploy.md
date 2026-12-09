# Índice: daemon: deploy, jobs, manutenção e ciclo de vida do serviço

> Gerado por `make index`; não editar à mão. Sem números de linha:
> `grep -n "nome" <dir><arquivo>` dá a linha. Cada item: `nome(params) — doc`.
> Rust: métodos indentados sob `impl Tipo`; `struct`/`enum` listam campos/variantes;
> `impl A, B for T` = impls de traits comuns (métodos omitidos).

## rustploy-daemon/crates/daemon/src/features/deploy/

### autostart.rs — Orquestrador de **subida em ordem**: religa serviços respeitando as dependências.
struct Policy { retry_delays, ready_timeout, deploy_timeout, poll } — Tempos do orquestrador.
enum Progress { Starting, Ready, Failed, Blocked } — O que acontece com um serviço durante a subida (para a UI e os logs).
trait Bringer — Como subir **um** serviço de verdade.
  fn bring_up(svc) -> Result<(), String> — Sobe o serviço e só retorna quando ele está pronto.
  fn report(_svc, _progress) — Notificação de progresso (status na UI, evento).
struct Outcome { ready, failed, blocked } — Resultado da última rodada.
impl Outcome
  fn all_ready() -> bool
fn orchestrate(services, implicit, bringer, policy) -> Outcome — Sobe `services` na ordem das dependências.
fn implicit_edges(access, all_services) -> Vec<(String, String)> — Arestas `(dependente, dependência)` que não estão no `depends_on`: - de `shared_access`: todo…
fn link_edges(all_services) -> Vec<(String, String)> — Só as arestas dos vínculos (ver [`implicit_edges`]).
struct DockerBringer { ctx, policy }
impl Bringer for DockerBringer: bring_up, report
impl DockerBringer
  fn deploy_and_wait(svc) -> Result<(), String>
  fn wait_ready(svc, container_id) -> Result<(), String> — "Pronto": healthcheck do serviço; sem healthcheck, a porta responde (TCP); sem porta, container…
fn boot_candidates(db) -> anyhow::Result<Vec<Service>> — Serviços que o boot deve religar: `desired_state = Running` e `autostart = true`.
fn spawn_boot(ctx) — Dispara o religamento do boot numa task (não bloqueia a subida do daemon).
impl Default for Policy
(10 testes)

### context.rs — O que o motor de deploy (fila, executor, start, stop) precisa do resto do daemon.
type ActiveDeploys = Arc<Mutex<HashMap<String… — Handles de abort para deploys activos: deployment_id → AbortHandle.
struct DeployContext { db, docker, ingress, bus, secrets, tls, db_path, drain_secs, registry_internal_token, active_deploys, deploy_queue }

### deps.rs — Grafo de dependências entre serviços: ordenação em **ondas**, detecção de ciclo e validação.
type Graph = BTreeMap<String, BTreeSet<String>> — `id do serviço → ids dos quais ele depende`.
fn waves(graph) -> Result<Vec<Vec<String>>, Vec<String>> — Ordena em ondas: a onda 0 não depende de ninguém; a onda *n* só depende de ondas anteriores.
fn dependents_transitive(graph, id) -> BTreeSet<String> — Quem depende (direta ou indiretamente) de `id`.
struct DepError { code, message } — Erro de validação de `depends_on`: código estável + mensagem para a pessoa.
fn shared_cycle(all, implicit, self_id, depends_on) -> Result<(), Vec<String>> — Ciclo no grafo **completo**: o `depends_on` de todos os serviços (de todos os projetos) mais as…
fn validate(project_services, self_id, depends_on) -> Result<(), DepError> — Valida o `depends_on` de um serviço (novo ou editado) contra os do projeto.
fn direct_dependents(project_services, id) -> Vec<(String, String)> — Serviços que dependem diretamente de `id` (para a guarda de exclusão).
(14 testes)

### env_resolve.rs — Resolução de env vars com secrets decifradas — extraído de `DeployExecutor::resolve_env` pra ser…
fn secret_value(secrets, project_id, service_id, secret_name, env_key, owner) -> Result<String> — Resolve o valor de uma env `Secret(nome)`.
fn resolve_project_env(db, secrets, project_id) -> Result<HashMap<String, String>> — Só as env vars do projeto (base), secrets decifradas — sem nenhuma específica de serviço.
fn resolve(db, secrets, svc) -> Result<Vec<(String, String)>> — Funde env vars do projeto (base) com as do serviço (sobrescreve por chave), decifrando…
fn link_env(db, secrets, svc) -> Vec<(String, String)> — As variáveis que os **vínculos** do serviço entregam (`<PREFIXO>_HOST`, `_PORT`, `_URL`).
fn managed_url_for(db, server, project_id) -> Option<String> — A URL do database gerenciado de `project_id` no servidor compartilhado `server`, se houver…
fn resolve_own(db, secrets, svc) -> Result<Vec<(String, String)>> — Projeto + serviço, **sem** os vínculos (o que o serviço declara por si).
fn resolve_stored(db, secrets, svc) -> Result<HashMap<String, String>> — As envs **gravadas** do projeto e do serviço, sem o que a Infra entrega.
fn resolve_project_only(db, secrets, project_id) -> Result<Vec<(String, String)>> — Só as env vars do projeto — usado por jobs sem serviço gatilho (`Job::trigger_service_id: None`…
fn resolve_job(db, secrets, job) -> Result<Vec<(String, String)>> — Env vars completas de um `Job`: base (projeto, + serviço gatilho quando houver) por baixo…
(4 testes)

### git.rs — Clone de repositório git para build, com progresso, credenciais de provedor conectado ou secret, e…
struct CloneOptions { url, branch, token, username, dir }
struct CloneProgress { _phase, percent, description }
fn clone(opts, on_progress) -> Result<()> — Clone a git repository into `opts.dir`, calling `on_progress` for each stderr line emitted by git.
fn resolve_clone_credentials(db, secrets, clone_url, provider_id, credentials, manual_username, project_id) -> (Option<String>, Option<String>) — Resolve o token + username de clone a partir de `provider_id` (conta git conectada — tem…
fn inject_token(url, token, username) -> String — Embeds a personal-access token into an HTTPS URL.
fn redact_url(url) -> String — Returns the URL with any embedded credentials replaced by `***`.
fn parse_progress(line) -> CloneProgress — Maps a raw git stderr line to a `CloneProgress` value.
fn extract_percent(line) -> u8 — Extracts the integer percentage from a git progress line.

### mod.rs — Motor de deploy: fila global, executor, recuperação no boot, clone git e resolução de env vars.

### queue.rs — Fila **global** de deploys: no máximo um deploy rodando por vez no daemon.
type QueueTaskFuture = Pin<Box<dyn Future<Output = ()> + Send>> — O que roda quando a vez de um item que **não é deploy** chega (a execução de um job ou o…
type QueueTaskFn = Box<dyn FnOnce () -> QueueTaskFuture + Send>
struct QueueTaskInfo { kind, job_id } — Para a tela (Deploy Engine) saber o que é cada item que não é deploy.
struct QueueTask { run, on_cancel } — Um item da fila que não é deploy: o que rodar na vez dele e o que fazer se for tirado da fila antes…
struct QueueInner { tasks, infos, queued, running, paused, waits }
struct DeployQueue { inner, notify, slot, paused_tx } — Handle compartilhado da fila (fica no `DeployContext`).
impl DeployQueue
  fn new() -> Arc<Self>
  fn lock() -> std::sync::MutexGuard<'_, QueueInner> — Trava o estado da fila.
  fn set_waits(dep_id, waits) — Registra de quais deployments `dep_id` depende (um lote).
  fn take_waits(dep_id) -> Vec<String> — Tira (e devolve) os deployments de que `dep_id` depende.
  fn enqueue(dep_id) — Enfileira um deployment e acorda o worker.
  fn enqueue_task(id, info, run, on_cancel) — Enfileira um item que **não é deploy** (a execução de um job, o aquecimento de um): entra na mesma…
  fn take_task(id) -> Option<QueueTask> — Tira (e devolve) o que rodar do item `id`, se ele é um que não é deploy.
  fn task_infos() -> HashMap<String, QueueTaskInfo> — Os itens que não são deploy e ainda não terminaram (esperando ou rodando), por id.
  fn cancel_queued(id) -> Option<QueueTaskFuture> — Tira da fila um item que não é deploy **e ainda não começou**.
  fn remove_queued(dep_id) -> bool — Remove um deployment **enfileirado** (não afeta o que está rodando — abortar o running é papel do…
  fn promote(dep_id) — Move um enfileirado para o início da fila ("furar fila").
  fn reorder(order) — Reordena a fila para a ordem dada.
  fn set_paused(paused) — Pausa/retoma a fila.
  fn snapshot() -> (Option<String>, Vec<String>, bool) — Snapshot para o handler de status: `(running, queued_em_ordem, paused)`.
  fn is_idle() -> bool — Nada rodando, nada esperando e a fila não está pausada: um item novo começa na hora.
  fn has_ready() -> bool — Há algo na fila e ela não está pausada?
  fn acquire_next() -> (OwnedSemaphorePermit, String) — Espera a vaga e o próximo deploy da fila, nesta ordem: só depois de ter a vaga o deployment sai da…
  fn acquire_job_slot() -> OwnedSemaphorePermit — A vaga para um **job avulso**: espera a fila estar despausada e a vaga livre, em ordem de chegada.
  fn try_job_slot_now() -> Option<OwnedSemaphorePermit> — Versão sem espera de [`acquire_job_slot`]: `None` se a vaga está ocupada ou a fila pausada (o…
  fn take_next() -> Option<String> — Tira o próximo da fila e marca como running.
  fn clear_running()
  fn wait()
fn run_worker(state) — Worker único da fila global.
fn run_one(state, dep_id) — Roda um deployment: marca o serviço como `Deploying`, spawna o executor como task (guardando o…
(16 testes)

### recovery.rs — Recuperação no boot: aborta deploys interrompidos, reconcilia status com o Docker e restaura as…
fn recover(db, docker, ingress, bus, secrets, tls, db_path, drain_secs, registry_internal_token) -> Vec<String> — Recuperação no boot: devolve os deployments que estavam só na fila (para re-enfileirar), aborta os…
fn reconcile(db, docker, ingress, tls) — Reconciles every service's DB status against actual Docker container state.
fn compose_ingress_ip(docker, svc, net) -> Option<String> — IP do container que atende o ingress numa stack Compose, ou `None` quando a stack não está no ar.
fn reconcile_routes(svc, ips, ingress, tls)
fn restore_routes(db, docker, ingress, tls) — Recria no ingress as rotas de domínio e de porta dos serviços no ar (réplicas live, ou o container…
fn services_with_deploy_in_flight(db) — IDs dos serviços que têm um deploy fora de estado terminal.
(1 testes)

### release.rs — Releases fora do executor: a lista com o estado de cada uma (é a atual? a imagem ainda existe?) e o…
const RELEASE_LIST_LIMIT — Quantas releases a lista devolve, no máximo.
fn image_status(docker, release) -> ReleaseImageStatus — A disponibilidade da imagem de uma release.
fn list(db, docker, service_id) -> Result<Vec<Release>> — As releases do serviço, da mais nova para a mais velha, com `is_current` e `image_status`.
fn diff(db, release_id, against_release_id) -> Result<ReleaseDiff> — O que muda indo de `release_id` para `against_release_id` — ou, sem ele, indo do que está…
fn current_release(db, service_id) -> Result<Option<Release>> — A release do deploy que está Live agora no serviço (`None` = nada no ar, ou o deploy no ar é de…

### shared_net.rs — Servidor de banco compartilhado: conecta o container dele às redes dos projetos autorizados, sob o…
fn alias_of(svc) -> String — Alias global do servidor (`crate::domain::shared_alias` sobre a stack gravada).
fn server_container(docker, svc) -> Option<String> — Container do servidor: o mesmo que o deploy elege como alvo da stack.
fn alias_holder(docker, network, alias, me) -> Option<String> — Outro container (≠ `me`) que já responde por `alias` em `network`.
fn connect_with_alias(docker, container_id, network, alias) -> Result<()> — Conecta `container_id` à rede com `alias` — e só com ele, sem o alias curto do Compose.
fn connect_to_project(db, docker, svc, container_id, project_id) -> Result<String> — Conecta o servidor à rede de um projeto (cria a rede se preciso).
fn sync_server(db, docker, svc) -> usize — Garante a conexão do servidor a **todas** as redes autorizadas.
fn disconnect_from_project(db, docker, svc, project_id) -> Result<()> — Desconecta o servidor da rede de um projeto (revogação de acesso).

### start.rs — Iniciar um deploy (`Command::DeployStart`): valida a fonte do serviço, cria o deployment e o…
fn handle(state, service_id) -> RpResponse
fn handle_with_waits(state, service_id, waits) -> RpResponse — Como [`handle`], para um deploy de **lote**: `waits` são os deployments de que este depende (a…
fn handle_from_release(state, service_id, release_id) -> RpResponse — Deploy que é um "voltar para a release `release_id`": o executor pula pull e build e usa a imagem…
fn start(state, service_id, waits, from_release_id) -> RpResponse

### stop.rs — Parar um serviço (`Command::ServiceStop`): para um serviço (todas as réplicas live, ou a stack…
fn handle(state, service_id) -> RpResponse
fn stop(state, service_id) -> RpResponse
fn stop_compose(state, service_id, project_name, content, network_name, env_vars) -> RpResponse
fn finish_stop(state, service_id, container_id) -> RpResponse

### tree.rs — Deploy com a árvore de dependências (`Command::DeployWithDependencies` e `Command::ProjectDeploy`).
struct PlanStep { id, name, wave, depends_on, skip } — Um passo do plano: um serviço, a onda dele na árvore e de quais outros passos ele depende.
enum PlanError { NotFound, Cycle }
fn plan(services, implicit, targets, skip_running) -> Result<Vec<PlanStep>, PlanError> — Monta o plano para `targets`: eles e **todas** as suas dependências (diretas e indiretas), em ordem…
fn run_plan(ctx, steps) -> Vec<DeployBatchItem> — Enfileira o plano, na ordem.
fn plan_from_db(ctx, targets, skip_running) -> Result<Vec<PlanStep>, RpResponse> — Carrega o necessário do banco e devolve o plano para `targets`.
fn plan_response(steps) -> RpResponse — O plano como a resposta (`DeployBatch`), **sem enfileirar**: `Queued` = entraria na fila.
fn plan_for_service(ctx, service_id, skip_running) -> RpResponse — `Command::DeployWithDependenciesPlan`: o que o `DeployWithDependencies` faria, sem fazer.
fn plan_for_project(ctx, project_id, skip_running) -> RpResponse — `Command::ProjectDeployPlan`: o que o `ProjectDeploy` faria, sem fazer.
fn deploy_with_dependencies(ctx, service_id, skip_running) -> RpResponse — `Command::DeployWithDependencies`.
fn project_deploy(ctx, project_id, skip_running) -> RpResponse — `Command::ProjectDeploy`.
fn failed_dependency(db, waits) -> Option<String> — Algum dos deployments de que o deploy depende terminou **mal** (falhou ou foi interrompido)?…
fn skip_for_dependency(state, dep_id, motivo) — Não roda o deploy `dep_id`: o marca como `Failed` com o `motivo` e devolve o serviço ao estado que…
(8 testes)

## rustploy-daemon/crates/daemon/src/features/deploy/executor/

### compose_flow.rs — Caminho Compose: `compose up` da stack e espera do healthcheck.
impl DeployExecutor
  fn step_composing_up(dep, svc) -> Result<DeployState>

### drain.rs — Estágio `Draining`: espera as conexões do container antigo terminarem.
impl DeployExecutor
  fn step_draining(dep, _svc) -> Result<DeployState>

### healthcheck.rs — Estágio de healthcheck: espera o staging (ou a stack Compose) ficar saudável.
impl DeployExecutor
  fn step_healthcheck_polling(dep, svc) -> Result<DeployState>
  fn wait_compose_healthcheck(ip, svc, dep) — Espera o container de staging ficar saudável (healthcheck do spec ou o HEALTHCHECK nativo da…
  fn report_stopped_container(dep, svc, container_id, exit_code, quando) -> anyhow::Error — O container de staging parou: grava as últimas linhas dele no build log (antes do rollback…
  fn poll_healthcheck(ip, container_id, svc, dep) -> Result<()>
fn stopped_container_message(exit_code, quando, last_line) -> String — Mensagem do deploy que falhou porque o container de staging parou.
(2 testes)

### mod.rs — `DeployExecutor`: roda um deployment pela máquina de estados (clone/pull/build, staging…
struct DeployExecutor { db, docker, ingress, bus, secrets, tls, db_path, drain_secs, registry_internal_token }
fn is_embedded_registry_image(image, port, domain) -> bool — Reconhece se `image` aponta para o registry Docker embutido do próprio rustployd, seja por loopback…
impl DeployExecutor
  fn clone_dir(deployment_id) -> PathBuf
  fn short(id) -> &'a str
  fn ensure_live_names_free(svc) -> Result<()> — Falha o deploy se algum nome live que ele vai ocupar (`rp_<id8>_<safe>`, `…_r<i>`) já for de um…
  fn describe_service(service_id) -> String — "o serviço `api` do projeto `loja`", para mensagens de erro.
  fn ensure_firewall(deployment_id, service_id, host_port) — Garante a liberação da porta externa no firewall do host (helper `rustployd-fw`) e registra o…
  fn log_step(deployment_id, service_id, line) — Persiste uma linha de log de build no banco e a publica no event bus.
  fn registry_credentials_for(image) -> Option<bollard::auth::DockerCredentials> — Se `image` aponta pro registry embutido do próprio rustployd, devolve as credenciais do token…
  fn image_for(dep, svc) -> String
  fn archive_dir(service_id, archive_id) -> PathBuf
  fn network_name(project_id) -> Result<String> — Nome da rede do projeto — o gravado em `project.network_name`.
  fn ensure_network(project_id) -> Result<String>
  fn resolve_env(svc) -> Result<Vec<(String, String)>> — Wrapper fino: a lógica de verdade mora em `deploy::env_resolve::resolve` (reaproveitada pelo…
  fn load_deployment(id) -> Result<Deployment>
  fn load_service(id) -> Result<Option<Service>>
  fn transition(deployment_id, from, to, message) -> Result<()>

### promote.rs — Estágios de promoção: troca do tráfego para o container novo e promoção a live.
impl DeployExecutor
  fn step_swapping_in(dep, svc) -> Result<DeployState>
  fn step_promoting(dep, svc) -> Result<DeployState>

### provision.rs — Recursos dos vínculos (`ServiceLink::resource`): no deploy do consumidor, antes dos pré-deploy…
const PROVISION_TIMEOUT — Quanto o provisionamento de um recurso pode levar antes de o deploy desistir com a causa.
impl DeployExecutor
  fn ensure_link_resources(dep, svc) -> Result<()> — Garante os recursos de todos os vínculos do serviço.
  fn provider_container(target) -> Option<String> — O container do provedor: o alvo da stack (Compose) ou a primeira réplica no ar.
  fn ensure_bucket(target, container, env, resource) -> Result<bool> — Bucket: pela API S3 do próprio provedor, no IP do container na rede do projeto.
fn s3_credentials(product, env) -> Option<(String, String)> — As credenciais de administrador de um S3 local, pelas convenções de cada imagem.
fn ensure_database(target, container, name) -> Result<bool> — Database: SQL no cliente de administração dentro do container.
fn database_scripts(engine, name) -> Result<(&'static str, String, String)> — `(sh do cliente em modo "só valores", SQL que imprime algo se existe, SQL que cria)`.
(3 testes)

### release.rs — Releases no executor: gravar a release quando o deploy chega a Live e, num deploy que é um "voltar…
impl DeployExecutor
  fn record_release(dep, svc) — Grava a release de um deploy que acabou de virar Live.
  fn prepare_release_image(dep, svc) -> Result<bool> — Deploy que é um "voltar para a vN" (`deployment.from_release_id`), de fonte que não é Compose…

### resolve.rs — Estágios iniciais: rede do projeto, pré-deploy checks e escolha do caminho pela fonte do serviço.
impl DeployExecutor
  fn step_pending(dep, svc) -> Result<DeployState>
  fn step_pre_deploy_check(dep, svc) -> Result<DeployState>
  fn step_resolving_deps(dep, svc) -> Result<DeployState>

### rollback.rs — Estágio `RollingBack`: remove o staging e restaura o estado anterior, guardando a causa.
impl DeployExecutor
  fn step_rolling_back(dep, svc) -> Result<DeployState>
fn compose_stack_was_touched(dep) -> bool — O deploy chegou a mexer no stack Compose (entrou em `ComposingUp`)? Antes disso — pré-deploy check…
fn rollback_cause(dep) -> String — Texto que vai para `ServiceStatus::Error` quando um deploy cai em rollback.
fn truncate_chars(s, max) -> String — Trunca por CARACTERE (não por byte): cortar um `&str` com índice de byte no meio de um multibyte…

### source.rs — Estágios de obtenção da imagem: pull do registry, clone do Git e build.
impl DeployExecutor
  fn step_pulling_image(dep, svc) -> Result<DeployState>
  fn step_cloning_repo(dep, svc) -> Result<DeployState>
  fn step_building_image(dep, svc) -> Result<DeployState>
fn copy_dir_all(src, dst) -> Result<()>
fn missing_dockerfile_msg(source, dockerfile_path) -> String — Mensagem de "Dockerfile não encontrado", especializada por fonte.

### staging.rs — Estágio `Staging`: sobe o container novo ao lado do live.
impl DeployExecutor
  fn step_staging(dep, svc) -> Result<DeployState>

### state_machine.rs — Máquina de estados do deploy: o laço `execute` e o despacho de cada `DeployState` para o seu…
impl DeployExecutor
  fn run(deployment_id)
  fn execute(deployment_id) -> Result<()> — Laço da máquina de estados: chama `step` até um estado terminal, persistindo cada transição e, se…
  fn step(dep, svc) -> Result<DeployState> — Executa o trabalho do estado atual do deployment e devolve o próximo.
fn failure_log_lines(state_label, err) -> Vec<String> — Quebra a causa de um step falho nas linhas que vão para o `build_log`.

### tests.rs
testes: reconhece_loopback_com_porta_certa, nao_reconhece_porta_errada, reconhece_localhost, reconhece_dominio_configurado_sem_porta, nao_reconhece_dominio_com_porta_5100_anexada, imagem_externa_nao_bate, fila_vazia_e_no_op, job_inexistente_falha_o_step, fila_para_no_primeiro_job_ausente_sem_chegar_no_segundo, legado_pre_deploy_job_id_ainda_funciona_via_fallback, causa_de_uma_linha_vira_um_marco_com_o_estado, causa_multilinha_vira_varios_registros_indentados, causa_vazia_ainda_produz_uma_linha, mensagem_do_git_cita_o_branch, mensagem_cita_o_build_context_quando_ele_nao_e_a_raiz, causa_do_rollback_vem_da_transicao_que_entrou_em_rollingback, causa_do_rollback_cai_no_texto_generico_quando_nao_ha_mensagem, falha_no_pre_deploy_nao_mexeu_no_stack_compose, falha_no_compose_up_mexeu_no_stack, causa_longa_e_truncada_por_caractere, step_building_image_falha_com_mensagem_util_sem_dockerfile, causa_do_step_falho_e_persistida_no_build_log

## rustploy-daemon/crates/daemon/src/features/jobs/

### context.rs — O que os jobs (runner, agendador, aquecimento) precisam do resto do daemon.
type ActiveJobs = Arc<Mutex<HashMap<String… — Sinais de cancelamento para `job_run`s em execução: job_run_id → sender de um `watch<bool>` (valor…
struct JobsContext { db, docker, bus, secrets, db_path, registry_internal_token, active_jobs, warming_jobs, deploy_queue }

### mod.rs — Jobs one-shot (Schedules): execução (`runner`) e agendamento (`scheduler`).
fn recover_interrupted(db) -> anyhow::Result<usize> — Fecha, como **interrompidas**, as execuções que ficaram sem fim: um daemon que acabou de subir não…
const INTERRUPTED_EXIT_CODE — Exit code de uma execução interrompida por reinício (o mesmo `-1` que o runner grava quando a…
(1 testes)

### runner.rs — Execução de um `Job` (tarefa one-shot via docker-compose): resolve rede + env vars do serviço…
struct JobRunner { db, docker, bus, secrets, db_path, registry_internal_token }
fn spawn(state, job) -> Result<JobRun> — Cria o `job_run` e dispara a execução em background (`tokio::spawn`) — usado tanto pelo…
impl JobRunner
  fn run(job, run_id, cancel_rx)
  fn run_inner_mirrored(job, run_id, mirror_deployment, cancel_rx) -> Result<i32> — Roda `job` até o `main_service` terminar e devolve o exit code — sem tocar em…
  fn linha(job_id, run_id, texto) — Uma linha no log da execução (banco + evento ao vivo).
  fn cancelar_antes_de_comecar(job, run_id) — Cancelada enquanto esperava a vez: nunca começou.
  fn reschedule(job)
struct PreDeployRunGuard { db, bus, job_id, run_id, build_dir, armed } — Fecha o `job_run` de um pré-deploy check se o deploy for **abortado** no meio.
impl PreDeployRunGuard
  fn new(db, bus, job_id, run_id) -> Self
  fn with_build_dir(db_path) -> Self — Diretório de build do job (`<db_path>/jobs/<run_id>`), para limpar no abort.
  fn disarm()
fn close_aborted_run(db, bus, job_id, run_id) — Fecha como cancelada (mesmo exit code do `JobRunCancel`) uma execução que ainda não terminou, com…
fn clean_aborted_run(run_id, build_dir) — O resto do que o `run_once` faria no fim e a future abortada não fez: os containers do job (o…
impl Drop for PreDeployRunGuard
(3 testes)

### scheduler.rs — Ticker de agendamento dos jobs one-shot — mesmo formato de `metrics.rs`/`env_backup.rs`…
fn scheduler_loop(state)
const TICK_SECS

### source.rs — Checkout do repositório de um job git-sourced, compartilhado pela execução (`runner`) e pelo…
fn clone_git_source(db, secrets, job, git, build_dir, on_progress) -> Result<()> — Clona `git` para dentro de `build_dir` (vira o checkout do job).

### warm.rs — Aquecimento de jobs: deixar no host as imagens e o cache de build que um job usa, para a próxima…
const WARM_TIMEOUT — Teto de um aquecimento: ele segura a vaga única da fila de deploy.
struct WarmRecord { fingerprint, warmed_at, pulled_images, has_build }
fn fingerprint(job) -> String — O que identifica "o mesmo job" para o cache: o compose colado, ou o repositório, a branch e o…
fn record_key(job_id) -> String
fn load(db, job_id) -> Option<WarmRecord>
fn record(db, job, images) — Marca o job como aquecido agora, com o que o compose dele precisa ter no host.
fn forget(db, job_id) — Esquece o aquecimento de um job apagado.
enum Verdict { Warm, Cold }
fn cache_pruned_since(warmed_at, prune) -> bool — O corte de idade da limpeza poupa o cache usado nas últimas N horas: o aquecimento sobreviveu se…
fn judge(job, record, missing_image, prune) -> Verdict — A decisão, sem tocar em Docker nem no banco: `missing_image` é a primeira imagem do registro…
fn status(state, job) -> JobWarmStatus — Fonte única da verdade: se o job está quente agora, e por que não, se frio.
fn request(state, job, force) -> Result<bool, String> — Pede o aquecimento de `job`.
fn finish(state, job, result) — Fecha um aquecimento (feito, falho ou tirado da fila): solta o "aquecendo" e avisa as telas.
fn warm_once(state, job, force) -> Result<()> — Aquece com a vaga já em mãos.
fn warm_in_dir(state, job, project_name, network_name, env_vars, build_dir, force) -> Result<ComposeImages>
(9 testes)

## rustploy-daemon/crates/daemon/src/features/maintenance/

### context.rs — O que a limpeza do Docker precisa do resto do daemon.
struct MaintenanceContext { db, docker, bus, docker_cache, deploy_queue, secrets, db_path, warming_services, jobs }

### mod.rs — Limpeza automática (agendada) de recursos Docker não usados — ver…

### prune.rs — Limpeza de containers, volumes, imagens, build cache e redes do Docker: o miolo que o botão manual…
const BUILD_CACHE_PRUNE_TIMEOUT — Teto de um `docker builder prune`: um processo pendurado seguraria a vaga única da fila de deploy e…
struct PruneStat { count, reclaimed_bytes } — Resultado tipado de uma limpeza — o denominador comum entre o botão manual (embrulhado em…
fn prune_containers_core(state) -> Result<PruneStat, String>
fn prune_volumes_core(state, all) -> Result<PruneStat, String>
fn prune_images_core(state, all, older_than_hours) -> Result<PruneStat, String> — `older_than_hours > 0` só considera imagens CRIADAS há mais tempo que isso (filtro `until` do…
struct ImageCandidate { id, repo_tags, repo_digests, created, size } — Uma imagem do inventário, só com o que a escolha da limpeza precisa.
fn images_to_remove(images, used_image_ids, protected, all, created_before) -> Vec<&'a ImageCandidate> — Quais imagens a limpeza remove, poupando as protegidas: só as sem container (nem parado); com `all…
fn prune_images_sparing(state, all, older_than_hours, protected) -> Result<PruneStat, String>
fn image_prune_filters(all, older_than_hours)
fn build_cache_prune_args(older_than_hours) -> Vec<String>
fn build_cache_prune_args_for(engine, older_than_hours) -> Vec<String> — O Podman não tem `builder prune`: o cache do Buildah sai por `system prune --build`.
fn prune_build_cache_core(state, older_than_hours) -> Result<PruneStat, String> — `older_than_hours > 0` mantém o cache usado nas últimas N horas (BuildKit guarda o que foi usado há…
struct BuildCachePrune { at, older_than_hours } — Última limpeza do cache de build, gravada em `daemon_settings`.
fn record_build_cache_prune(db, older_than_hours)
fn last_build_cache_prune(db) -> Option<BuildCachePrune>
fn parse_reclaimed_space(output) -> u64
fn prune_networks_core(state) -> Result<PruneStat, String>
(5 testes)

### run.rs — Execução de uma limpeza (agendada ou "Executar agora"): roda os recursos marcados em…
const RUN_TIMEOUT — Teto de uma limpeza inteira: ela segura a vaga única da fila de deploy, e uma limpeza pendurada…
fn run_holding_slot(state, config, permit) -> RuntimeCleanupConfig — Roda a limpeza segurando a vaga única da fila (`permit`): enquanto ela executa, nenhum deploy…
fn finish_timed_out(state, config) -> RuntimeCleanupConfig
fn run(state, config) -> RuntimeCleanupConfig — Ordem importa: containers primeiro (libera imagens/redes em uso por eles), depois imagens, depois…
fn record(resource, result) -> RuntimeCleanupResourceResult
fn save_config(state, config) -> anyhow::Result<()>
fn load_config(state) -> anyhow::Result<RuntimeCleanupConfig>
fn load_last_run(state) -> Option<RuntimeCleanupLastRun>

### scheduler.rs — Ticker que verifica se a limpeza automática de Docker está devida — mesmo idioma de…
fn scheduler_loop(state)
const TICK_SECS

### service_warm.rs — Aquecimento de serviços: deixar no host o cache de build da imagem de um serviço com fonte Git ou…
const WARM_TIMEOUT — Teto de um aquecimento: ele segura a vaga única da fila de deploy.
struct WarmRecord { fingerprint, warmed_at, image }
fn fingerprint(source) -> Option<String> — O que identifica "o mesmo build" para o cache: repositório e branch (ou só o zip), Dockerfile e…
fn is_warmable(svc) -> bool — Só serviços com Dockerfile para construir têm o que aquecer.
fn warm_tag(svc) -> String
fn record_key(service_id) -> String
fn load(db, service_id) -> Option<WarmRecord>
fn record(db, svc, image) — Marca o serviço como aquecido agora, com a imagem recém-construída `image`.
enum Verdict { Warm, Cold }
fn judge(source, record, image_present, prune) -> Verdict — A decisão, sem tocar em Docker nem no banco: `image_present` diz se a imagem do registro ainda…
fn status(state, svc) -> Option<ServiceWarmStatus> — Fonte única da verdade: se o serviço está quente agora, e por que não, se frio.
fn status_all(state) -> Result<Vec<ServiceWarmStatus>> — O status de todos os serviços que têm build.
fn begin(state, service_id) -> bool — Marca `service_id` como aquecendo e avisa os clientes.
fn request(state, svc, force) -> Result<bool, String> — Pede o aquecimento de `svc`.
fn warm_cold_services(state) — Depois de uma limpeza: aquece o que está marcado na lista "aquecer depois da limpeza"…
fn run_warm(state, svc, force) — Pega a vaga, constrói e avisa o fim.
fn warm_once(state, svc, force) -> Result<()> — Aquece com a vaga já em mãos.
fn build_in_dir(state, svc, build_dir, force) -> Result<String> — Obtém o código da fonte do serviço e constrói a imagem de aquecimento.
(8 testes)

### warm_targets.rs — Quem a limpeza aquece em seguida: a lista de serviços (com build) e jobs, com a escolha de cada um.
enum ChoiceError { NotFound, Database }
fn load(state) -> anyhow::Result<WarmAfterCleanupTargets> — A lista, a partir do que está gravado agora.
fn set_choice(state, id, warm) — Grava a escolha de `id`.
fn build(config, services, jobs, projects) -> Vec<WarmAfterCleanupTarget> — A decisão, sem banco nem Docker.
(3 testes)

## rustploy-daemon/crates/daemon/src/features/services/

### context.rs — O que criar, atualizar e remover um serviço precisam do resto do daemon.
struct ServicesContext { db, docker, ingress, tls, deploy }

### create.rs — `Command::ServiceCreate`: cria um serviço, alocando a porta externa automática e liberando-a no…
fn handle(state, spec) -> RpResponse

### delete.rs — `Command::ServiceDelete`: para e REMOVE os containers do serviço (ou a stack Compose), apaga o…
fn remove_containers(state, id) -> Result<(), RpResponse> — Containers do serviço: para (réplicas, ou `compose down`, que já os remove) e remove o que sobrar…
struct VolumeChoice { own, borrowed } — O que fazer com os volumes ao apagar: os **próprios** do serviço e os **emprestados** (externos do…
fn handle(state, id, choice) -> RpResponse

### description.rs — `Command::ServiceDescriptionSet`: grava só a descrição do serviço, sem reenviar o spec.
fn set(db, service_id, description) -> Result<Service> — Troca a descrição (texto vazio apaga) e devolve o serviço gravado.

### links.rs — Validação dos **vínculos** de um spec que vai ser gravado (`ServiceSpec::links`).
struct LinkPlan { grant_servers } — O que a gravação precisa fazer além de salvar: os servidores compartilhados (de outros projetos)…
fn check(db, spec, self_id) -> Result<LinkPlan, RpResponse>
fn plan_links(spec, self_id, all, access, stored_links) -> Result<LinkPlan, RpResponse> — As regras que não precisam de grafo (separadas para teste).
(7 testes)

### mod.rs — Ciclo de vida de um serviço: criar, atualizar (com a sincronização do firewall) e remover.
fn project_deps(db, project_id) — `(id, nome, depends_on)` de todos os serviços do projeto, para a validação de dependências.
fn check_depends_on(db, spec, self_id) -> Result<(), crate::protocol::Response> — Valida o `depends_on` de um spec que vai ser gravado (`self_id`: `None` na criação).

### update.rs — `Command::ServiceUpdate`: grava um ServiceSpec novo (porta externa, TLS dos domínios, firewall) sem…
fn handle(state, id, spec) -> RpResponse
fn merge_description(stored, incoming) -> Result<Option<String>, String> — A descrição que fica gravada depois de um `ServiceUpdate`.
fn merge_tcp_tls(stored, incoming) — Porta TCP que chega sem `tls` (cliente de antes do campo, que não o conhece): fica com o que estava…
fn routes_changed(old, new) -> bool — As rotas que o proxy precisa (portas TCP com a porta do container e o TLS, e domínios) mudaram?
fn clear_stale_mirror(stored, incoming) — O cliente esvaziou a lista de portas TCP: o `host_port` que ainda vem no spec é só o **espelho…
fn sync_firewall(state, id, old, new) — Portas que saíram da lista → fecha cada uma (se mais ninguém a usa) e o listener do ingress; portas…
(5 testes)

### volumes.rs — Montar e desmontar volumes de um serviço Application (`ServiceVolumeAttach`/`Detach`): o jeito de…
fn other_owner(db, docker, service_id, name) -> Result<Option<String>> — Outro serviço que já é dono do volume nomeado (pelo spec, pela etiqueta ou pela stack Compose).
fn attach(db, docker, service_id, mount) -> Result<Service>
fn detach(db, service_id, container_path) -> Result<Service> — Tira a montagem em `container_path`.
