# Índice: daemon: motor de containers (engine/) e ingress (proxy, TLS)

> Gerado por `make index`; não editar à mão. Sem números de linha:
> `grep -n "nome" <dir><arquivo>` dá a linha. Cada item: `nome(params) — doc`.
> Rust: métodos indentados sob `impl Tipo`; `struct`/`enum` listam campos/variantes;
> `impl A, B for T` = impls de traits comuns (métodos omitidos).

## rustploy-daemon/crates/daemon/src/engine/

### images.rs — Imagens: pull (com credenciais) e build a partir de um contexto empacotado em tar, com progresso no…
fn pull(docker, image, service_id, deployment_id, bus, db, credentials) -> Result<()>
fn _exists(docker, image) -> bool
fn build(docker, db, context_path, dockerfile, tag, service_id, deployment_id, bus) -> Result<()>
fn build_with_output(docker, context_path, dockerfile, tag, no_cache, on_line) -> Result<()> — O build em si, sem destino para a saída: `on_line` recebe cada linha do build.
fn create_tar_gz(context_path, _dockerfile) -> Result<Vec<u8>>
fn append_dir_filtered(tar, src, prefix) -> Result<()> — Adiciona `src` ao tar sob `prefix`, pulando entradas cujo nome seja `.git`.
fn _prune_unused(docker, keep_tags) -> Result<()>

### inventory_cache.rs — Cache do inventário do host (imagens, volumes, redes), que é lento de consultar.
const RUNTIME_CACHE_TTL — How long the host-wide Docker inventory (`docker system df` + the network cross-reference) stays…
struct RuntimeCache { df, networks } — Caches the slow host-wide Docker inventory calls so the 2s status poll (and every Docker-tab…
impl RuntimeCache
  fn new() -> Self

### mod.rs — Cliente Docker (`DockerClient`, via bollard) e os submódulos por recurso.
enum Engine { Docker, Podman } — Motor de containers por trás do socket configurado.
impl Engine
  fn detect(socket_path) -> Self — `RUSTPLOY_CONTAINER_ENGINE=podman|docker` manda; sem ele, um socket com "podman" no caminho…
  fn binary() -> &'static str
fn engine() -> Engine — Motor ativo (Docker até o `connect` dizer o contrário).
fn cli() -> Command — `Command` do CLI do motor ativo, já apontado para o socket configurado.
struct DockerClient { inner, _socket_path }
impl DockerClient
  fn connect(socket_path) -> Result<Self>
  fn for_tests() -> Self — Cliente para testes que não falam com o motor: o bollard só exige que o caminho do socket exista…
  fn ping() -> Result<()>
const ENGINE
(1 testes)

### networks.rs — Rede Docker por projeto: nome e criação sob demanda.
fn id_short(id) -> &str
fn ensure_project_network(docker, name) -> Result<String> — Garante que a rede `name` existe (cria uma bridge se não) e devolve o id.
fn _remove_project_network(docker, name) -> Result<()>
fn _connect_container(docker, network_name, container_id) -> Result<()>
fn _disconnect_container(docker, network_name, container_id) -> Result<()>

## rustploy-daemon/crates/daemon/src/engine/compose/

### down.rs — `compose down` de uma stack.
fn down(content, project_name, _network_name, env_vars) -> Result<()>
fn strip_ansi(text) -> String — Tira as sequências de cor (`ESC [ … m`) que o compose escreve no stderr, para a mensagem ficar…
(1 testes)

### jobs.rs — Execução de jobs one-shot via compose: arquivos, imagens, aquecimento e cancelamento.
enum JobBuildSource { Compose, Git } — Sobe um stack docker-compose UMA VEZ (job one-shot, não um serviço de vida longa): usa…
const CANCELLED_EXIT_CODE — Exit code sentinel pra "job_run cancelado pelo usuário" (`JobRunCancel`) — distinto do `-1`…
fn wait_for_cancel(rx) — Espera até o sinal de cancelamento virar `true` (ou o sender ser derrubado, o que só acontece se a…
struct JobFiles { compose_rel_path, content, env_file_path, compose_file_path } — Arquivos de um job escritos em `build_dir`: o compose (com a rede do projeto injetada, no mesmo…
impl JobFiles
  fn remove()
fn write_job_files(source, network_name, env_vars, build_dir) -> Result<JobFiles> — Prepara o compose (colado ou do repositório git) com a rede do projeto e grava o `.env`.
struct ComposeImages { pulled_images, has_build } — O que o compose de um job precisa ter no host para rodar sem baixar nem compilar do zero.
fn parse_compose_images(config_json) -> Result<ComposeImages> — Extrai `ComposeImages` da saída de `docker compose config --format json` (já com variáveis…
fn resolve_compose_images(project_name, compose_rel_path, build_dir) -> Result<ComposeImages>
fn warm(source, project_name, network_name, env_vars, build_dir, registry_internal_token, docker, force) -> Result<ComposeImages> — Aquece um job sem executá-lo: baixa as imagens de registry que faltam (`docker pull`, só das…
fn warm_images(project_name, compose_rel_path, build_dir, docker, force) -> Result<ComposeImages>
fn warm_build_args(project_name, compose_rel_path, force) -> Vec<String> — Argumentos do `compose build` do aquecimento.
fn run_once(source, project_name, network_name, main_service, job_id, job_run_id, bus, db, env_vars, build_dir, registry_internal_token, mirror_deployment, cancel_rx) -> Result<(i32, Option<ComposeImages>)> — Executa um job uma vez: prepara o compose (colado ou do repositório git) com a rede do projeto…
const EXIT_WATCH_INTERVAL — De quanto em quanto tempo o vigia olha o container do `main_service`.
const EXIT_GRACE — Quanto tempo o `docker compose up` tem para sair sozinho depois que o `main_service` terminou.
enum MainServiceState { NotExited, Exited } — Estado do container do `main_service` como o motor o vê.
fn parse_container_state(container_id, inspect_out) -> MainServiceState — Interpreta a saída de `inspect --format '{{.State.Status}}|{{.State.ExitCode}}'`.
struct ExitWatch { exited_since } — Decide quando o compose travou: o `main_service` saiu e continua saído por `grace` sem o compose…
impl ExitWatch
  fn observe(state, now, grace) -> bool
fn main_service_state(project_name, main_service) -> MainServiceState — Olha o container do `main_service` pelos rótulos que o compose põe (nos dois motores).
fn wait_for_stuck_compose(project_name, main_service) -> (String, i32) — Espera até o compose ser dado como travado; devolve o container e o exit code.
fn remove_project_containers(project_name) — Remove (forçado) os containers de um projeto compose pelo rótulo, sem precisar do arquivo.
fn container_log_lines(container_id, tail) -> Vec<String> — Últimas linhas de saída de um container (stdout e stderr juntos), pelo CLI.
struct ComposeGroupGuard { pgid } — Mata o grupo de processos inteiro do `docker compose up` de um job.
impl ComposeGroupGuard
  fn new(pgid) -> Self
  fn kill_now()
  fn disarm()
fn kill_process_group(pgid) — `kill -KILL -- -<pgid>`.
fn run_once_up(project_name, compose_rel_path, main_service, job_id, job_run_id, bus, db, build_dir, mirror_deployment, cancel_rx) -> Result<i32> — Roda o `docker compose up` de um job até o `main_service` sair, transmitindo stdout/stderr para o…
impl Drop for ComposeGroupGuard
(7 testes)

### logs.rs — Leitura e limpeza da saída do compose, linha a linha, para o log do job/deploy.
const COMPOSE_TAIL_MAX — Quantas linhas do próprio `docker compose` (build, pull, erros de container) o job guarda pra…
fn split_service_prefix(line) -> Option<(&str, &str)> — Separa o prefixo `<service>-<replica> |` que o `docker compose up` (sem `-d`) põe em cada linha de…
fn filter_main_service_line(line, main_service) -> Option<&'a str> — Filtra uma linha bruta de `docker compose up` (sem `-d`) pra só sobrar a saída do `main_service`…
fn clean_compose_line(line) -> Option<String> — Limpa uma linha de controle do compose pra caber no log do job: fica só o último quadro de um…
fn record_job_line(bus, db, job_id, job_run_id, mirror, stream, line) — Grava uma linha no log do job (tabela `job_log` + evento ao vivo) e, se o job espelha um…
fn read_compose_output(reader, stream, main_service, bus, db, job_id, job_run_id, mirror, compose_tail, main_lines) — Lê um dos pipes do `docker compose up` até fechar.

### mod.rs — Serviços e jobs Docker Compose: `up` de stack com a rede do projeto injetada, execução one-shot de…
fn stderr_tail(stderr) -> String — Última parte da saída de erro de um subprocesso, para a mensagem de falha.
(14 testes)

### up.rs — `compose up` de uma stack de serviço: login no registry, rede do projeto e volumes externos.
fn registry_login(token) -> Result<()> — Loga no registry embutido com o token interno `rp-internal` antes de um `docker compose up` (que…
fn registry_logout() -> Result<()> — Desloga do registry embutido (limpeza best-effort, chamada sempre que `registry_login` foi tentado…
fn inject_project_network(content, network_name) -> Result<String> — Reescreve o YAML do Compose para que todo serviço entre também na rede do projeto (declarada como…
fn ensure_external_volumes(docker, content) -> Result<()> — Garante que todo volume declarado `external: true` no compose já exista no Docker antes do `up` — o…
fn up(docker, content, project_name, service_id, deployment_id, network_name, bus, db, env_vars, build_dir, registry_internal_token) -> Result<()> — Sobe (ou atualiza) a stack Compose de um serviço: grava `.env` e `docker-compose.yml` com a rede do…
const PROJECT_NET_ALIAS

## rustploy-daemon/crates/daemon/src/engine/containers/

### inspect.rs — Inspeção de um container: IP, logs e metadados.
fn inspect(docker, container_id)
fn get_container_ip(docker, container_id, network_name) -> Result<String> — IP do container na rede dada, lido via `docker network inspect` (o IP do `container inspect` vem…
fn get_container_logs(docker, container_id, tail) -> Vec<String> — Returns the last `tail` lines of stdout+stderr from a container (best-effort).

### lifecycle.rs — Ciclo de vida de um container: criar o staging, start, stop, rename, remover e alias de rede.
fn attach_network_alias(docker, container_id, network, alias) -> Result<()> — Dá ao container o alias `alias` na rede `network`, reconectando-o (`disconnect` + `connect`): o…
fn endpoint_with_alias(alias, ipv4, mac) -> EndpointSettings — Endpoint de rede com o alias e, se houver, o IPv4 e o MAC fixos.
fn create_staging(docker, spec, image, service_id, deployment_id, network_id, resolved_env, container_name, replica) -> Result<String> — Cria o container de staging de uma réplica já na rede do projeto (`network_mode` e…
fn start(docker, container_id) -> Result<()>
fn is_not_found(e) -> bool — Retorna `true` se o erro do bollard for um 404 (container inexistente).
fn stop_graceful(docker, container_id, timeout) -> Result<()>
fn rename(docker, container_id, new_name) -> Result<()>
fn remove(docker, container_id) -> Result<()>
(2 testes)

### mod.rs — Containers de serviços Application: nomes (live, staging, réplicas, legado), busca por label…

### naming.rs — Nomes dos containers de serviços Application: live, staging, réplicas e o formato legado.
fn with_replica_suffix(base, idx) -> String
fn staging_name(service_id, service_name, deployment_id_short) -> String
fn replica_staging_name(service_id, service_name, dep_short, idx) -> String
fn replica_live_name(service_id, service_name, idx) -> String
fn legacy_replica_staging_name(service_name, dep_short, idx) -> String — Nome de staging no formato legado (`rp_<safe>_staging_<dep>[_r<i>]`).
fn is_staging_name(name) -> bool — É um staging (nome termina em `_staging_<dep>` ou `_staging_<dep>_r<i>`)? Staging promovido é…
fn label_owned_by(label, service_id) -> bool — O label `rustploy.service_id` de um container identifica `service_id`?

### query.rs — Busca de containers por label, nome e prefixo, e o índice dos gerenciados.
fn find_staging(docker, service_id, service_name, dep_short, idx) -> Result<Option<String>> — Staging da réplica `idx` deste deploy: no nome atual ou, para um deploy iniciado antes da…
fn replica_index(labels, name) -> u32 — Índice de réplica de um container: o label `rustploy.replica` ou, em container de antes do label, o…
struct LiveReplica { id, name, replica, running } — Réplica live de um serviço Application, achada por label.
fn find_live_replicas(docker, service_id) -> Result<Vec<LiveReplica>> — Todas as réplicas live (não-staging) de um serviço, **pelo label** `rustploy.service_id` — não pelo…
fn live_replica_ips(docker, service_id, network, replicas) -> Vec<String> — IPs, na rede `network`, das réplicas live `0..replicas` de um serviço — uma por réplica, a rodando…
fn find_all_by_service_id(docker, service_id) -> Result<Vec<String>>
struct ManagedContainer { id, name, state } — Container gerenciado pelo rustploy, no formato leve que o GUI exibe (id + nome + estado).
struct ContainerIndex { by_service_id, by_compose_project } — Índice de containers do host resolvido numa única listagem, com duas chaves: por…
impl ContainerIndex
  fn for_service(service) -> Vec<ManagedContainer> — Containers de um serviço: pelos labels `rustploy.service_id`, ou — quando vazio (serviço Compose)…
fn list_compose_projects(docker) — Stacks Compose que existem no host (`com.docker.compose.project`, com os containers vivos ou…
fn index_containers(docker) -> ContainerIndex — Lista **todos** os containers do host numa única chamada e os indexa por service_id e por projeto…
fn find_old_containers(docker, service_id, exclude_deployment_id) -> Result<Vec<String>> — Returns container IDs for a service excluding those from the given deployment.
fn find_by_name(docker, name) -> Result<Option<String>> — TODO: sem uso desde a checagem de dono.
fn name_owner(docker, name) -> Result<Option<(String, Option<String>)>> — Quem ocupa o nome `name` no host: `None` se não há container com esse nome; senão `(container_id…
fn find_owned_by_name(docker, name, service_id) -> Result<Option<String>> — Como [`find_by_name`], mas só devolve o container se ele pertencer a `service_id` (label…
fn list_running_by_prefix(docker, prefix) -> Result<Vec<(String, String)>> — Containers **rodando** cujo nome começa com `prefix`, como `(id, nome)`, ordenados por nome.
fn exposed_tcp_ports(docker, container_id) -> Vec<u16> — Portas TCP que o container declara expor (`EXPOSE` da imagem + `expose:`/`ports:` do compose).
fn match_ingress_service(candidates, prefix, svc) -> Option<usize> — Índice do candidato cujo nome é o do serviço `svc` dentro do compose.
fn match_exposed_port(exposed, want_ports) -> Option<usize> — Índice do primeiro candidato que expõe alguma das portas pedidas.
fn find_compose_ingress_container(docker, project_name, ingress_service, want_ports) -> Result<Option<String>> — Escolhe qual container de uma stack Compose recebe o tráfego do ingress.
(13 testes)

## rustploy-daemon/crates/daemon/src/features/ingress/

### api_route.rs — O `/mcp` da API na porta HTTPS do ingress.
const MCP_PATH — O único caminho da API publicado no ingress.
type ApiResponse = Response<BoxBody<Bytes, Infallible>>
type ApiFuture = Pin<Box<dyn Future<Output = ApiResponse> + Send>>
type ApiHandler = dyn Fn (Request<Incoming>, SocketAddr) ->…
struct ApiRoute { domain, handler } — O domínio da API e quem responde por ele.
impl ApiRoute
  fn new(domain, handler) -> Self
  fn matches(host, path) -> bool — `host` já sem a porta.
  fn respond(req, peer) -> ApiResponse

### external_ports.rs — Alocação automática de portas externas (`ServiceSpec.tcp_ports`, e o `host_port` legado).
const AUTO_PORT — Sentinela em `TcpPortRoute.host_port` (e no `host_port` legado) que pede alocação automática.
fn resolve_host_port(db, spec, exclude_id) -> Result<(), String> — Resolve as portas TCP do spec antes de persistir: - move o `host_port` legado para `tcp_ports` (e…
fn assign(routes, used, alloc) -> Result<(), String> — Confere as portas manuais e aloca as automáticas (`0`), atualizando `used`.
fn tcp_targets(spec, ips) -> Vec<(u16, Vec<String>, bool)> — Para cada porta TCP do spec: a porta do host e os destinos `ip:porta_do_container` (um por IP em…
fn host_ports(spec) -> Vec<u16> — Portas de host de um spec (as automáticas ainda não resolvidas ficam de fora).
fn port_in_use_by_other(db, port, exclude_id) -> bool — True se `port` ainda é reservada por algum serviço ≠ `exclude_id` (ou pelo próprio daemon) — usado…
fn used_ports(db, exclude_id) -> Result<Vec<u16>, String> — Portas de host indisponíveis: as portas TCP de todos os serviços (exceto `exclude_id`) + portas do…
fn allocate(used) -> Result<u16, String> — Varre a faixa configurada e devolve a primeira porta que (a) nenhum serviço reserva e (b) nenhum…
(5 testes)

### firewall.rs — Cliente do helper privilegiado de firewall (`rustployd-fw`).
const TIMEOUT — `ufw` normalmente responde em milissegundos; o timeout largo cobre o primeiro start do helper via…
const CONTAINERS_TIMEOUT — A primeira aplicação cria várias regras, uma chamada do `ufw` para cada.
const CONTAINERS_INTERVAL — De quanto em quanto tempo as regras dos containers são conferidas.
struct FwResponse { ok, backend, changed, error }
enum ContainerRules { NotNeeded, Unchanged, Applied, Failed } — O que aconteceu com as regras dos containers do Podman.
const LAST_CONTAINER_FAILURE — A última falha avisada, para a conferência periódica não repetir o mesmo aviso no log.
fn socket_path() -> String
fn ensure_allowed(port) -> Result<String, String> — Libera `port`/tcp no firewall do host.
fn ensure_denied(port) -> Result<String, String> — Remove a liberação de `port`/tcp.
fn ensure_allowed_bg(port) — Variante fire-and-forget para handlers de RPC: não atrasa a resposta ao cliente; o resultado vai…
fn ensure_denied_bg(port)
fn sync_containers() -> ContainerRules — Garante no ufw o DNS e a saída dos containers do Podman (no Docker não é preciso).
fn sync_containers_at(socket) -> ContainerRules
fn sync_containers_loop() — Confere as regras dos containers agora e a cada [`CONTAINERS_INTERVAL`].
fn request(op, port) -> Result<String, String>
fn do_request(op, port) -> Result<String, String>
fn exchange(path, req) -> Result<FwResponse, String> — Uma linha de pedido, uma de resposta.
const DEFAULT_SOCKET
(2 testes)

### mod.rs — Ingress: proxy reverso HTTP/HTTPS embutido, tabela de rotas e TLS/ACME.

### port_suggestions.rs — Sugestões de porta do container para as portas TCP de um serviço…
fn product_ports(product) -> &'static [(u16, &'static str, bool)] — Portas conhecidas por produto: (porta, nome, interna).
fn listening_ports(proc_net_tcp) -> Vec<u16> — Portas em LISTEN de um `/proc/net/tcp` (ou `tcp6`), **fora do loopback**: o ingress chega pelo IP…
fn compose_ports(content, only) -> Vec<u16> — Portas do container que o compose declara (`ports:` e `expose:`), no serviço `only` (o que recebe o…
fn container_port_of(item) -> Option<u16> — A porta do container de um item de `ports:`/`expose:`: `80`, `"8080:80"`…
fn merge(product, listening, image, compose, skip) -> Vec<PortSuggestion> — Junta as fontes: uma sugestão por porta, com o nome da tabela, as origens e "interna".
fn engine_out(args) -> Option<String> — Roda o CLI do motor e devolve a saída, ou `None` se falhar (fonte indisponível, sem erro).
fn suggest(svc) -> Vec<PortSuggestion> — `Command::ServicePortSuggestions`.
fn exposed_ports(json) -> Vec<u16> — Portas TCP de um `{"9000/tcp":{},"53/udp":{}}` (o `Config.ExposedPorts` do motor).
const LISTENING, IMAGE, COMPOSE, PRODUCT
(6 testes)

### proxy.rs — Proxy reverso HTTP/1.1 embutido, construído sobre hyper.
type ProxyBody = BoxBody<Bytes, hyper::Error>
fn disable_nagle(stream) — Desliga o algoritmo de Nagle no socket.
const BIND_RETRY — De quanto em quanto tempo tentar de novo uma porta ocupada.
fn bind_when_free(addr, protocol) -> Option<TcpListener> — Abre a porta do ingress e, se ela estiver ocupada, tenta de novo até conseguir: desistir deixaria…
fn start_proxy(routes, http_port, https_port, tls, api, honeypot) — Inicia o proxy de ingress.
fn serve_http_connection(stream, routes, challenges, redirect_https, client_ip, honeypot)
fn handle_http(req, routes, challenges, redirect_https, client_ip, honeypot)
fn start_https_listener(routes, acceptor, addr, api, honeypot)
fn serve_https_connection(stream, routes, api, peer, honeypot)
fn handle(req, routes, is_tls, client_ip, api, honeypot) — Passa a requisição pela armadilha (se ligada), antes e depois do roteamento.
fn route(req, routes, is_tls, client_ip, api)
fn forward(req, backend_addr, is_tls, client_ip)
fn serve_port_proxy(port, backend, tls) — Listener TCP dedicado para uma porta específica de serviço.
fn serve_port_connection(port, inbound, backend, tls)
fn empty_body() -> ProxyBody
fn text_body(s) -> ProxyBody
fn status_response(status) -> Response<ProxyBody>
(8 testes)

### router.rs — Tabela de rotas do ingress (domínio → backends, porta → backends) com round-robin, lida sem lock…
struct RouteEntry { domain, backends, cursor, service_id }
impl RouteEntry
  fn next_backend() -> Option<String>
struct RouteTable { routes, custom, services }
impl RouteTable
  fn get(domain) -> Option<&RouteEntry>
  fn decide_custom(host, path_and_query, authorization) -> Option<CustomDecision> — O que fazer com uma requisição para um domínio de rota própria.
struct ServiceBackends { ips, default_port } — Os IPs no ar de um serviço e a porta padrão dele.
enum CustomAction { Forward, Redirect }
struct CustomRoute { domain, tls, action, basic_auth, cursor } — Uma rota própria compilada para o proxy.
enum CustomDecision { Unauthorized, Redirect, NotFound, Forward } — A decisão do proxy para uma requisição de rota própria.
fn new_entry(table, domain, backends, service_id) -> RouteEntry — Entrada nova para `domain`, reaproveitando o cursor de round-robin da tabela atual para que a…
type RouteHandle = Arc<ArcSwap<RouteTable>> — Shared handle to the live route table, readable lock-free from the proxy thread.
struct PortBackends { addrs, cursor, tls }
impl PortBackends
  fn new(addrs, tls) -> Self
  fn next() -> Option<String>
type PortBackend = Arc<ArcSwap<Option<PortBackends>>> — Backend(s) atual para um listener de porta específica.
struct IngressController { table, port_backends, tls }
impl IngressController
  fn new() -> Self
  fn set_tls(tls) — Liga os certificados às portas TCP com TLS.
  fn upsert_route(domain, backends, service_id)
  fn remove_route(domain)
  fn register_domains(spec, ips, service_id) — Registra as rotas de domínio de um serviço e poda as órfãs dele.
  fn forget_service(service_id) — Esquece os IPs de um serviço (apagado ou sem container): as rotas próprias que apontam para ele…
  fn set_custom_routes(routes) — Troca o conjunto inteiro de rotas próprias (cada gravação e o boot), mantendo o cursor de…
  fn remove_domains(spec) — Remove todas as rotas de domínio do serviço (parada/remoção/reconcile).
  fn _lookup(domain) -> Option<RouteEntry>
  fn snapshot() -> crate::domain::IngressSnapshot — Foto da tabela de rotas viva, para `Command::IngressRoutes`.
  fn table_handle() -> RouteHandle
  fn upsert_port_route(host_port, backends, tls) — Aponta `host_port` para os `backends` fornecidos; `tls` = terminar TLS na entrada.
  fn remove_port_route(host_port) — Remove o roteamento de `host_port` (conexões novas são recusadas com reset).
impl Default for IngressController
(4 testes)

### routes.rs — Rotas próprias (`domain::Route`): gravar no estado de infra, apagar, listar sem a senha e compilar…
fn without_password(route) -> Route — A rota como a tela recebe: a senha nunca sai do daemon.
fn list(db) -> Vec<Route> — Todas as rotas, de todos os projetos, por domínio.
fn save(db, secrets, route) -> Result<Route> — Cria (`id` vazio) ou atualiza uma rota.
fn delete(db, route_id) -> Result<()>
fn compile(db, secrets) -> Vec<CustomRoute> — As rotas do estado compiladas para o proxy.
fn sync(db, secrets, ingress, tls) — Leva o estado das rotas para o proxy e pede o certificado das que têm TLS.
fn domain_taken_by_route(db, domain) -> bool — Um domínio que o serviço quer usar já é de uma rota própria? (Para o `ServiceUpdate` recusar.)

### tls.rs — Certificados TLS: resolução por SNI, emissão e renovação ACME (Let's Encrypt) e os desafios HTTP-01.
type ChallengeStore = Arc<Mutex<HashMap<String, String>>> — token → key_authorization: compartilhado com o handler HTTP para servir challenges.
struct SniResolver { certs }
impl ResolvesServerCert for SniResolver: resolve
struct PortResolver { inner, fallback_domain } — Resolvedor das **portas TCP com TLS** (`TcpPortRoute.tls`): o mesmo do proxy HTTPS (certificado…
impl ResolvesServerCert for PortResolver: resolve
struct RenewalReport { renewed, failures } — O que a verificação periódica fez: os domínios renovados e, dos que falharam, o motivo.
struct TlsManager { cert_dir, challenges, resolver, server_config, port_resolver, port_server_config, acme_config }
impl TlsManager
  fn new(cert_dir, acme_config) -> Result<Self>
  fn tls_acceptor() -> tokio_rustls::TlsAcceptor — Retorna um TlsAcceptor que reutiliza o ServerConfig imutável.
  fn port_tls_acceptor() -> tokio_rustls::TlsAcceptor — Acceptor das portas TCP com TLS (`TcpPortRoute.tls`).
  fn set_port_fallback_domain(domain) — O certificado que as portas TCP com TLS usam quando o cliente não pede um nome conhecido: o do…
  fn enable_acme(email) — Ativa ACME dinamicamente — sem precisar reiniciar o daemon.
  fn disable_acme() — Desativa ACME (chamado quando o e-mail é removido).
  fn ensure_cert(domain) -> Result<()> — Garante que exista um certificado válido para `domain`.
  fn renew_expiring() -> RenewalReport — Renova os certificados que entraram no último terço da validade ([`renewal_due`]).
  fn validities() -> Vec<(String, i64, i64)> — A validade de cada certificado em uso: `(domínio, início, fim)`, em segundos.
  fn cert_is_valid(domain) -> bool
  fn cert_file_expires_soon(path) -> bool — Sem arquivo ou ilegível conta como vencendo: é melhor pedir outro do que servir um quebrado.
  fn load_or_create_account(email, directory) -> Result<Account>
  fn save_cert(domain, cert_pem, key_pem) -> Result<()>
  fn parse_certified_key(cert_pem, key_pem) -> Result<Arc<CertifiedKey>>
  fn load_all_from_disk()
  fn remove_challenges(pending)
fn cert_validity(cert_pem) -> Result<(i64, i64)> — Início e fim da validade (segundos Unix) do certificado do servidor, o primeiro do PEM.
fn renewal_due(not_before, not_after, now) -> bool — Está na hora de renovar: falta um terço da validade ou menos (num certificado de 90 dias, 30).
impl std::fmt::Debug for PortResolver
impl std::fmt::Debug for SniResolver
(4 testes)

## rustploy-daemon/crates/daemon/src/features/ingress/honeypot/

### game.rs — O jogo da armadilha: Tetris por texto, uma peça por requisição, que "revela" uma chave falsa.
const KEY_LEN — Caracteres da chave: um por linha completada.
const CHECKPOINT — Perder devolve ao último múltiplo disto, para sempre parecer que falta pouco.
struct Secret([u8 ; 32]) — Segredo sorteado a cada início do daemon.
impl Secret
  fn random() -> std::io::Result<Self>
  fn mac(label, data) -> Hmac<Sha256>
  fn fake_key(seed) -> String — A chave falsa da partida `seed`: 16 caracteres do `seed` e 48 da assinatura dele, o que permite…
  fn issued(text) -> bool — `text` contém uma chave que saiu daqui? Quem a apresenta é, com certeza, quem atacou.
enum Prize { ApiKey, Database, AdminPassword, CloudKeys } — O que o atacante acha que vai ganhar, escolhido pelo endereço que ele tentou.
impl Prize
  fn slug() -> &'static str
  fn from_slug(slug) -> Self
struct Game { seed, prize, pieces, revealed, losses, ready_at, board }
enum Step { Placed, ToppedOut, Won }
enum Refused { TooEarly, OutOfBoard }
fn wait_after(pieces) -> u64 — Espera depois da `pieces`-ésima peça: começa em 3 s, para fisgar, e cresce até 90 s.
impl Game
  fn new(seed, prize, now) -> Self
  fn piece() -> Piece
  fn wait_secs(now) -> u64
  fn play(rotation, column, now) -> Result<(Self, Step), Refused> — Solta a peça atual com `rotation` quartos de volta e a borda esquerda em `column`.
  fn drawing() -> Vec<String> — O tabuleiro em texto, uma linha por item.
  fn encode(secret) -> String
  fn decode(text, secret) -> Option<Self> — `None`: não saiu daqui, foi mexido, ou é de antes de o daemon reiniciar.
fn draw_row(row, width) -> String
const PIECES — Nome e células `(x, y)` de cada peça, sem rotação.
struct Piece(usize)
impl Piece
  fn name() -> &'static str
  fn rows(rotation) -> Vec<u8> — As linhas da peça girada (`rotation` quartos de volta no sentido horário), encostada à esquerda.
  fn drawing(rotation) -> Vec<String>
const WIDTH, HEIGHT, MAX_WAIT_SECS, MAC_LEN, STATE_LEN
(6 testes)

### mod.rs — Armadilha para robôs e agentes de IA que varrem os sites atrás de credenciais (`[honeypot]`).
const GAME_PATH — Onde o jogo mora, em qualquer domínio.
const SUSPECT_FOR — Por quanto tempo um IP que caiu numa isca é tratado como atacante.
const MAX_SUSPECTS — Teto da lista de suspeitos: uma varredura distribuída não pode encher a memória.
const MAX_REWRITE_BYTES — Resposta de erro maior que isto passa intacta.
type ProxyBody = BoxBody<Bytes, hyper::Error>
struct Honeypot { secret, exclude_domains, suspects }
impl Honeypot
  fn from_config(config) -> Option<Arc<Self>> — `None` com a opção desligada.
  fn visit(req, ip, https) -> Option<Visit> — Prepara a análise de uma requisição.
  fn has_stolen_key(headers) -> bool
  fn mark_suspect(ip)
  fn is_suspect(ip) -> bool
struct Visit { honeypot, origin, path, query, ip, user_agent, browser, stolen_key } — Uma requisição vista pela armadilha: [`Visit::answer`] antes do site, [`Visit::review`] depois.
impl Visit
  fn is_target() -> bool — O endereço interessa à armadilha? Em HTTP puro, é o que evita o redirecionamento para um HTTPS sem…
  fn answer() -> Option<Response<Full<Bytes>>> — A resposta que sai **sem** consultar o site.
  fn review(resp) -> Response<ProxyBody> — Revê o que o site respondeu.
  fn game_state() -> Option<&str> — O que vem depois de [`GAME_PATH`]: vazio = começar.
  fn param(name) -> Option<&str>
  fn caught(what)
  fn game_url(prize) -> String
  fn prompt(prize) -> String
  fn bait(prize, error, message) -> Response<Full<Bytes>>
  fn unauthorized(prize) -> Response<Full<Bytes>>
  fn env_file() -> Response<Full<Bytes>>
  fn add_prompt(resp) -> Response<ProxyBody> — Põe o `__prompt` num erro JSON do site.
  fn play(state) -> Response<Full<Bytes>>
  fn show(status, game, now, message) -> Response<Full<Bytes>>
  fn pay(game) -> Response<Full<Bytes>> — O prêmio: completo, com cara de verdadeiro e inútil.
fn unix_now() -> u64
fn is_json(headers) -> bool
fn full_to_proxy(body) -> ProxyBody
fn json_response(status, body) -> Response<Full<Bytes>>
fn respond(status, kind, body) -> Response<Full<Bytes>> — Fora dos buscadores e de qualquer cache: a isca não pode aparecer para quem não a procurou.

### paths.rs — Quais endereços são isca, e com que prêmio.
enum Bait { Never, IfMissing }
const NEVER_FOLDERS — Só a raiz do site: `/usuario/repo/src/.env.example` num Gitea é uma página legítima.
const IF_MISSING — Casa o endereço exato e tudo abaixo dele.
fn is_at_or_below(path, base) -> bool
fn is_env_file(path) -> bool — `/.env`, `/.env.production`…
fn classify(path) -> Option<Bait>
const NEVER_FILES
(2 testes)

### tests.rs — A armadilha pelo proxy de verdade: o que ela pega e, principalmente, o que ela deixa em paz.
fn site() -> String — Um site com página de login, uma API que responde 404 em JSON e um 404 em HTML para o resto.
struct Server { port, honeypot }
fn server(config) -> Server
fn on() -> HoneypotConfig
impl Server
  fn get(from, path, headers) -> (u16, String) — Requisição a partir do IP `127.0.0.<from>`.
fn parse(body) -> Value
const SITE
testes: desligada_e_o_padrao_e_nada_muda, env_vai_para_a_isca_e_esconde_o_arquivo_que_vazou, o_que_e_do_site_continua_do_site, endereco_atacavel_que_o_site_nao_tem_vira_isca_menos_no_navegador, erro_da_api_so_ganha_o_prompt_para_quem_ja_caiu_na_isca, dominio_excluido_fica_de_fora, joga_so_com_o_que_vem_na_resposta, quem_apresenta_a_chave_falsa_volta_para_o_jogo, a_ultima_jogada_entrega_a_credencial_falsa, a_lista_de_suspeitos_tem_teto
