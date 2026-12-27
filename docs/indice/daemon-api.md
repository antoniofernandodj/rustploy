# Índice: daemon: API HTTP, web UI, agente MCP e handlers de Command

> Gerado por `make index`; não editar à mão. Sem números de linha:
> `grep -n "nome" <dir><arquivo>` dá a linha. Cada item: `nome(params) — doc`.
> Rust: métodos indentados sob `impl Tipo`; `struct`/`enum` listam campos/variantes;
> `impl A, B for T` = impls de traits comuns (métodos omitidos).

## rustploy-daemon/crates/daemon/src/api/

### dispatch.rs — `dispatch`: o `match` que manda cada `Command` para o seu handler em `handlers/`.
fn dispatch(state, cmd) -> RpResponse
(1 testes)

### mod.rs — API do daemon: adaptadores (HTTP, web UI, agente MCP) que traduzem pedidos em chamadas às features.

## rustploy-daemon/crates/daemon/src/api/agent/

### access_key.rs — Token de conexão: o endereço do daemon e o token da API numa string só.
const SEPARATOR — Separa o endereço do token dentro do token de conexão decodificado.
struct AccessKey { address, token }
enum KeyFormatError { Empty, NotBase64, MissingSeparator, MissingField } — Qual parte do token de conexão não confere — cada uma tem uma correção diferente, e é isso que…
impl KeyFormatError
  fn code() -> &'static str
  fn message() -> String
impl AccessKey
  fn encode() -> String
  fn decode(raw) -> Result<Self, KeyFormatError>
fn split_address(text) -> Option<(&str, &str)> — Parte `<endereço>::<token>` no primeiro `::` que não seja do próprio endereço — um IPv6 entre…
(4 testes)

### mcp.rs — Servidor MCP em `POST /mcp` — transporte Streamable HTTP, sempre respondendo `application/json` (o…
const PROTOCOL_VERSIONS — Versões do protocolo que este servidor fala, da mais nova para a mais velha.
fn handle(state, body, server) -> Option<(StatusCode, Value)> — Atende um corpo de `POST /mcp`.
fn error(id, code, message) -> Value
fn initialize(params, server) -> Value
fn tools_list() -> Value
fn tools_call(state, params) -> Result<Value, (i64, String)> — Falha de ferramenta vai no **resultado** (`isError`), não como erro JSON-RPC: é assim que o modelo…
fn resources_read(params) -> Result<Value, (i64, String)>
const MANUAL_URI
(3 testes)

### mod.rs — Acesso de agente servido pelo próprio daemon: a chave de acesso, o `POST /api/login`, o manual e o…
const MANUAL — O manual do agente — fonte única do texto servido em `GET /api/agent/manual`, nas `instructions` do…
const DEPLOY_GUIDE — Roteiro para subir um projeto (ferramenta `deploy_guide`).
fn login(body, expected, host, scheme) -> (StatusCode, Value) — `POST /api/login`: troca o token de conexão pelo token da API.
fn extract_key(body) -> Result<String, KeyFormatError> — Tira o token de conexão do corpo do login.
fn format_error(fail) -> Value — O `400` do login: o que falhou **e** o formato certo, para um agente acertar na tentativa seguinte…
fn public_address(api, fallback_host) -> String — `host:porta` público deste daemon: `[api].domain` quando definido, senão o IP de saída; a porta é…
fn access_key_for(address, token) -> Option<String> — Monta o token de conexão a partir do endereço e do `[api].token`.
const MASTER_TOKEN_KEY — Chave do `config.toml` da chave mestra.
fn generate_master_token() -> anyhow::Result<String> — Gera uma chave mestra (256 bits, hex).
fn with_master_token(contents, master) -> Option<String> — O texto do `config.toml` com `master_token = "<chave>"` logo abaixo do `token` de `[api]` (trocando…
fn print_master_key_and_exit(config) -> ! — `rustployd access-key --master`: imprime o token de conexão da chave **mestra**, gerando-a e…
fn print_access_key_and_exit(config) -> ! — Imprime o token de conexão e sai — `rustployd access-key` (`--master`: o da chave mestra).
const CONNECTION_TOKEN_KEY — Chave do `config.toml` onde o daemon deixa o token de conexão pronto.
fn write_connection_token(config) -> anyhow::Result<()> — Grava `connection_token = "<token de conexão>"` logo abaixo do `token` da seção `[api]` do…
fn config_file_in_use() -> Option<std::path::PathBuf> — O mesmo arquivo que `RustployConfig::load` escolhe: o primeiro da lista que existe **e** faz parse.
fn with_connection_token(contents, api_token, key) -> Option<String> — O texto do `config.toml` com a linha do token de conexão no lugar (logo abaixo do `token` de…
(12 testes)

### policy.rs — Níveis da chave de **visitante** (docs/arquivo/plano-limites-do-agente-mcp.md, itens 0 e D).
enum Level { Observer, Operator, Admin }
impl Level
  fn parse(s) -> Option<Self>
  fn as_str() -> &'static str
enum Caller { Master, Visitor } — Quem está chamando.
impl Caller
  fn level() -> Option<Level> — O nível a impor, ou `None` para quem não tem limite de nível.
fn current_level() -> Option<Level> — O nível a impor agora, vindo do contexto da requisição.
fn required_level(cmd) -> Level — O nível mínimo para executar o comando.
fn check(cmd, have) -> Result<(), String> — `Ok` se um chamador de nível `have` pode executar `cmd`.
const OPERATOR_FROZEN_SPEC_FIELDS — Campos de um serviço que um **operador** não pode mudar: são o que decide **o que roda**.
const OPERATOR_FROZEN_JOB_FIELDS — Campos de um job que um **operador** não pode mudar (o que o job roda).
fn frozen_job_changes(atual, novo) -> Vec<&'static str> — Quais campos congelados diferem entre o job atual e o novo (JSON do `Job`).
fn frozen_spec_changes(atual, novo) -> Vec<&'static str> — Quais campos congelados diferem entre o spec atual e o novo (JSON do `ServiceSpec`).
(5 testes)

### redigir.rs — Redação de segredos nas respostas que vão para o **agente** (MCP/`rpc`).
const MASCARA — O que substitui um valor escondido.
fn chave_sensivel(chave) -> bool — A chave de uma env parece guardar um segredo? Generosa de propósito.
fn mascarar_url(texto) -> String — `scheme://user:senha@host/...` → `scheme://user:***@host/...`.
fn valor_env_para_agente(chave, valor) -> String — O valor `Plain` de uma env como o agente deve vê-lo.
fn eh_referencia(valor) -> bool — É uma referência (não um valor)? Essas ficam como estão.
fn mascarar_linhas(texto) -> String — Para texto de várias linhas (YAML de manifesto, `.env`): `CHAVE=valor` / `CHAVE: valor` com chave…
fn redigir(valor) — Percorre o JSON de uma resposta escondendo o que não pode chegar ao agente: - `{"key": K, "value"…
fn redigir_resposta(resposta) — [`redigir`] mais os pacotes de exportação, que carregam texto (YAML/`.env`) em vez de envs…
fn restaurar_envs(novas, atuais) — Devolve o valor real das envs que o agente reenviou mascaradas (ver o doc do módulo).
fn sobrou_mascara(envs) -> Option<&str> — Sobrou valor mascarado depois de [`restaurar_envs`]? Então o agente está tentando gravar o literal…
(8 testes)

### tools.rs — As ferramentas do agente: os caminhos frequentes já resolvidos ("deployou? por quê não?", "qual é o…
const POLL_INTERVAL — De quanto em quanto tempo o `wait` de um deploy reconsulta o histórico.
const MAX_WAIT — Teto do `timeout_s` aceito em `deploy`.
struct ToolError { code, message }
impl ToolError
  fn new(code, message) -> Self
  fn bad_request(message) -> Self
struct ToolSpec { name, description, input_schema } — Uma ferramenta: nome, descrição para o agente e o JSON Schema dos argumentos.
fn no_arguments() -> Value
fn call(state, name, args) -> Result<Value, ToolError> — Executa a ferramenta `name`.
fn proibido_ao_agente(cmd) -> Option<&'static str> — Comandos que o agente (MCP/`rpc`) **nunca** pode executar, qualquer que seja a configuração.
fn normalize_command(command) -> Value — Aceita o `command` como valor JSON **ou** como texto JSON.
fn rpc(state, command) -> Result<Value, ToolError> — Executa um `Command` (em JSON) e converte `Response::Err` em falha.
fn rpc_current(state, command) -> Result<Value, ToolError>
fn produto_criado(cmd) -> Option<String> — O motor que um comando está subindo como instância nova (banco, fila ou storage).
fn avisar_instancia_existente(state, produto, resposta) — Se já havia uma instância compartilhada do mesmo motor, a resposta diz qual: vale mesmo para o…
fn restaurar_mascaras(state, cmd) -> Result<(), ToolError> — O agente só vê as envs mascaradas (`redigir`), e `ServiceUpdate`/`ProjectEnvSet` substituem tudo…
fn verificar_servico_congelado(state, id, novo) -> Result<(), ToolError> — Um visitante abaixo de `admin` não muda o que um serviço **roda** (fonte, comando, volumes…): isso…
fn verificar_job_congelado(state, id, compose, git_source, main_service) -> Result<(), ToolError> — Idem para um job: o operador liga/desliga, renomeia e edita variáveis e recorrência, mas não muda o…
fn rpc_expect(state, command, variante) -> Result<Value, ToolError> — Como [`rpc`], mas exige a variante `variante` e devolve só o payload dela.
fn status(state) -> Result<Value, ToolError>
fn snapshot(state) -> Result<Value, ToolError> — `Snapshot` devolve JSON **dentro** de uma string.
fn list_deploys(state, args) -> Result<Value, ToolError>
fn deploy(state, args) -> Result<Value, ToolError>
fn resolve_service(state, args) -> Result<String, ToolError> — Aceita o id direto (`service_id`) ou o nome (`service`).
fn wait_for_outcome(state, service_id, deployment_id, limite) -> Result<(Value, bool), ToolError> — Reconsulta o histórico até o deployment chegar a um estado terminal (ou o prazo acabar).
fn build_logs(state, args) -> Result<Value, ToolError>
fn build_log_lines(state, deployment_id) -> Result<Vec<String>, ToolError>
fn compact_summary(sum) -> Value — `DeploymentSummary` → linha compacta com o desfecho resolvido.
fn compact_deployment(dep) -> Value — `Deployment` → o que interessa a quem só quer saber como acabou.
fn outcome_ok(estado) -> Value — `true` = no ar, `false` = falhou, `null` = ainda não decidiu.
fn is_terminal(dep) -> bool
fn failure_reason(dep) -> Value — A causa da falha, tirada do `states_log`.
const DESCRIPTION_SUMMARY_CHARS — Tamanho do resumo da descrição no `list_services` e no `list_jobs`.
fn service_index(snapshot) -> Vec<Value> — Achata o snapshot no índice de serviços que um agente precisa para agir.
fn job_index(summaries) -> Vec<Value> — Achata o `JobListAll` no que um agente precisa para decidir qual job rodar.
fn status_label(status) -> Value — `ServiceStatus` é externally-tagged e só `Error` tem campo — vira `"Running"` ou `"Error: <causa>"`.
fn source_label(source) -> Value — `ServiceSource` achatado no que identifica a origem, sem arrastar o `compose.content` inteiro…
const TOOLS
(11 testes)

## rustploy-daemon/crates/daemon/src/api/handlers/

### mod.rs — Handlers agrupados por assunto: um arquivo por `Command` dentro de cada pasta, e o `dispatch` da…

### state_git.rs — Handlers da sincronização do estado de infra com o git (Fase 6 do plano de estado em git).
fn erro(e) -> RpResponse
fn dispatch(state, cmd) -> RpResponse

## rustploy-daemon/crates/daemon/src/api/handlers/data_backup/

### backup_destination_clear.rs — `Command::BackupDestinationClear`: apaga o destino gravado (os backups já enviados ficam no S3).
fn handle(state) -> Response

### backup_destination_get.rs — `Command::BackupDestinationGet`: o destino S3 dos backups, sem a chave secreta.
fn handle(state) -> Response

### backup_destination_set.rs — `Command::BackupDestinationSet`: grava o destino S3 (chave secreta cifrada).
fn handle(state, destination) -> Response

### backup_destination_test.rs — `Command::BackupDestinationTest`: grava, lê e apaga um objeto pequeno no S3.
fn handle(state, destination) -> Response

### mod.rs — Handlers do backup de dados para S3: o `dispatch` recebe os `Command` da seção e chama o handler…
fn dispatch(state, cmd) -> RpResponse

### recovery_key_generate.rs — `Command::RecoveryKeyGenerate`: gera a chave de recuperação; a privada sai só nesta resposta…
struct InfraAccess { remote, branch, token, warning } — O que vai no arquivo além da chave, já conferido.
fn is_local(remote) -> bool — Remoto local (`file://` ou caminho absoluto): não tem credencial.
fn infra_access(state, infra_remote, infra_branch, provider_id) -> Result<InfraAccess, Response> — Confere repositório, branch e conta e tira o token.
fn handle(state, replace, infra_remote, infra_branch, provider_id) -> Response
fn server_name() -> String — Nome do servidor para o arquivo: o hostname, só com letras/dígitos/`-`/`.`.
(4 testes)

### recovery_key_status.rs — `Command::RecoveryKeyStatus`: há chave de recuperação e qual é a pública (nunca a privada).
fn handle(state) -> Response

### server_recover.rs — Handlers `Command::ServerRecover*`: recuperar um servidor limpo (git + chave de recuperação + S3).
fn provider_for(remote) -> (GitProviderKind, String) — `https://host[:porta]/…` → `(github|gitea, base_url)`.
fn start(state, remote, token, branch, recovery_key) -> Response
fn create_recovery_provider(state, remote, token) -> Result<String, Response> — Cria a conta Git "Recuperação" com o token informado (a chamada valida o token no provedor).
fn keep_sync_credential(state, provider_id, token, remote, branch) — Restaurar a infra do git **substitui** os providers pelos que estão no repositório, e leva embora a…
fn status() -> Response
fn run(state) -> Response
fn cancel(state) -> Response
(1 testes)

### service_backup_delete.rs — `Command::ServiceBackupDelete`: apaga um backup do S3.
fn handle(state, service_id, key) -> Response

### service_backup_list.rs — `Command::ServiceBackupList`: os backups de dados de um serviço no S3 e a última operação.
fn handle(state, service_id) -> Response

### service_backup_now.rs — `Command::ServiceBackupNow`: começa o backup dos dados do serviço (em segundo plano).
fn handle(state, service_id, stop, keep) -> Response

### service_backup_policy_set.rs — `Command::ServiceBackupPolicySet`: grava a política de backup automático do serviço.
fn handle(state, service_id, policy) -> Response

### service_backup_restore.rs — `Command::ServiceBackupRestore`: restaura um backup do S3 **substituindo** os dados atuais (em…
fn handle(state, service_id, key, confirm) -> Response

## rustploy-daemon/crates/daemon/src/api/handlers/databases/

### infra.rs — `Command::Infra*`: a seção Infra.
fn list(state) -> RpResponse
fn dependency_graph(state) -> RpResponse — `Command::DependencyGraph`.
fn plan(state, service_id) -> RpResponse
fn adopt(state, service_id) -> RpResponse
fn release(state, service_id) -> RpResponse
fn delivered_env(state, project_id) -> RpResponse
fn create(state, req) -> RpResponse — Cria um item novo: o wizard de sempre, dentro do projeto hospedeiro, já marcado como infra.

### managed_database.rs — `Command::ManagedDatabase{List,Create,Update,Delete}`: databases (com usuário próprio) dentro de um…
fn server(state, id) -> Result<(Service, Engine), RpResponse>
fn views(state, svc, engine) -> RpResponse
fn open_views(state, svc, engine, rows) — As linhas viram visões (com a connection URL): a senha é aberta aqui, só em memória.
fn list(state, server_service_id) -> RpResponse
fn create(state, req) -> RpResponse
fn valid_env_name(name) -> bool
fn update(state, req) -> RpResponse — Edita sem apagar dados: limites no servidor (só se mudaram), depois a env var (a nova recebe a URL…
fn stopped_message(server, resource) -> String — Por que não dá para excluir o recurso agora, e as duas saídas.
fn delete(state, id) -> RpResponse
fn list_all(state) -> RpResponse

### migration.rs — `Command::Migration*`: assistente de migração para banco compartilhado (ver…
fn err(code, m) -> RpResponse
fn start(state, req) -> RpResponse
fn get(state, id) -> RpResponse
fn list(state, project_id) -> RpResponse
fn rollback(state, id) -> RpResponse — Reverte uma migração concluída: env var e serviços voltam ao banco antigo.
fn discard(state, id) -> RpResponse — Descarta o banco antigo (já parado) — **apaga os dados dele**.

### mod.rs — Handlers de databases: o `dispatch` recebe os `Command` da seção e chama o handler certo.
fn dispatch(state, cmd) -> RpResponse

### shared_access.rs — `Command::SharedAccess{List,Grant,Revoke}`: quais projetos alcançam um servidor de banco…
fn server(state, id) -> Result<Service, RpResponse>
fn view(state, svc) -> Vec<SharedAccess>
fn list(state, server_service_id) -> RpResponse
fn grant(state, server_service_id, project_id) -> RpResponse
fn revoke(state, server_service_id, project_id) -> RpResponse
fn refuse_cycle(state, server_id, project_id) -> Result<(), RpResponse> — `Err` (já como resposta) se conceder `project_id` acesso a `server_id` criaria um ciclo de…

## rustploy-daemon/crates/daemon/src/api/handlers/deploys/

### deploy_abort.rs — `Command::DeployAbort`: aborta um deploy.
fn handle(state, deployment_id) -> RpResponse

### deploy_delete.rs — `Command::DeployDelete`: apaga um deployment terminado e seus logs de build; recusa um em andamento.
fn handle(state, deployment_id) -> RpResponse

### deploy_engine_status.rs — `Command::DeployEngineStatus`: estado da tela Deploy Engine: fila (na ordem da fila), o que está…
fn job_item(state, kind, item_id, job_id, deploy_state, started_at, elapsed_secs, current_state_secs) -> Option<ActiveDeployInfo> — Um item que não é deploy (a execução de um job ou o aquecimento de um) no formato das listas do…
fn item_started_at(state, kind, id) -> chrono::DateTime<Utc> — Quando o item foi criado: a execução de job tem linha no banco; o aquecimento só tem o ULID do id…
fn handle(state) -> RpResponse

### deploy_history.rs — `Command::DeployHistory`: últimos deployments de um serviço, com o `live` velho corrigido por…
fn handle(state, service_id, limit) -> RpResponse

### deploy_queue_pause.rs — `Command::DeployQueuePause`: pausa/retoma a fila global de deploys.
fn handle(state, paused) -> RpResponse — Pausa (`true`) ou retoma (`false`) a fila global.

### deploy_queue_promote.rs — `Command::DeployQueuePromote`: fura a fila (move um enfileirado para o início).
fn handle(state, deployment_id) -> RpResponse — Move um deploy enfileirado para o início da fila ("furar fila").

### deploy_queue_reorder.rs — `Command::DeployQueueReorder`: reordena a fila global (arrastar na GUI).
fn handle(state, order) -> RpResponse — Reordena a fila para a ordem dada (ids de deployment).

### deploy_rollback.rs — `Command::DeployRollback`: acha o deploy Live anterior de um serviço (só consulta; não redeploya).
fn handle(state, service_id) -> RpResponse

### get_build_logs.rs — `Command::GetBuildLogs`: linhas do log de build de um deployment.
fn handle(state, deployment_id) -> RpResponse

### mod.rs — Handlers de deploys: o `dispatch` recebe os `Command` da seção e chama o handler certo.
fn dispatch(state, cmd) -> RpResponse

### recent_deployments.rs — `Command::RecentDeployments`: deployments recentes de todos os serviços, com o Live velho corrigido…
fn handle(state, limit) -> RpResponse

### reconcile.rs — Corrige deployments marcados Live que já não estão no ar (`fix_stale_live`), sem tocar em serviço…
const STOPPED_BY_RECONCILE — Mensagem da transição `Live → Stopped` feita por este reconcile.
const BOOT_GRACE — Janela, depois do boot do daemon, em que um container parado de um serviço que a pessoa quer no ar…
fn spare_during_boot(desired, daemon_uptime) -> bool — Num container parado, o `Live` deve ser poupado? Só quando a intenção é "no ar" **e** o daemon…
fn is_reconcile_stop(dep) -> bool — Este deploy está `Stopped` por obra do reconcile (e não por um "Parar" de uma pessoa, que tem outra…
fn fix_stale_live(state, deployments) -> Vec<Deployment> — Passa para Pruning/Stopped os deployments marcados Live que já não estão no ar (só o mais recente…
fn service_is_deploying(state, service_id) -> bool — True enquanto um deploy do serviço está em curso ou esperando na fila…
fn transition_deployment(state, dep, to, msg)
fn is_container_running(state, service_id) -> bool
const RUNNING_CHECK_RETRIES, RUNNING_CHECK_DELAY
(2 testes)

### releases.rs — `Command::ReleaseList`, `ReleaseDiff` e `ReleaseRollback`.
fn list(state, service_id) -> RpResponse
fn diff(state, release_id, against_release_id) -> RpResponse
fn rollback(state, release_id) -> RpResponse — Voltar para uma release: grava o spec dela no serviço (pela mesma validação de um `ServiceUpdate`)…

## rustploy-daemon/crates/daemon/src/api/handlers/git/

### git_branch_list.rs — `Command::GitBranchList`: branches de um repositório num provedor git conectado.
fn handle(state, provider_id, repo_full_name) -> Response

### git_oauth_start.rs — `Command::GitOAuthStart`: monta a URL de autorização OAuth do provedor git e guarda o `state` CSRF.
fn handle(state, provider_id) -> Response — Produces the provider's authorization URL the client opens in a browser, after stashing a CSRF…
fn pct(s) -> String — Percent-encodes a query-string value (RFC 3986 unreserved set kept as-is).

### git_provider_create.rs — `Command::GitProviderCreate`: conecta um provedor git (Gitea/GitHub) por OAuth ou token pessoal.
fn handle(state, kind, name, base_url, auth_mode, oauth_client_id, oauth_client_secret, pat) -> Response — Registers a Git provider.

### git_provider_delete.rs — `Command::GitProviderDelete`: desconecta (apaga) um provedor git.
fn users_of(db, provider_id) -> anyhow::Result<Vec<String>> — Quem usa a conta: `projeto/serviço` e `projeto/job (job)`, em ordem estável.
fn handle(state, id, force) -> Response
(1 testes)

### git_provider_list.rs — `Command::GitProviderList`: provedores git conectados, sem os tokens.
fn handle(state) -> Response

### git_repo_list.rs — `Command::GitRepoList`: repositórios de um provedor git, com um refresh OAuth e nova tentativa se o…
fn handle(state, provider_id) -> Response

### git_repo_refs.rs — `Command::GitRepoRefList` e `Command::GitRepoRefPin`: conferir e gravar o ID dos repositórios que…
fn list(state) -> Response
fn pin(state, pins) -> Response

### mod.rs — Handlers de git: o `dispatch` recebe os `Command` da seção e chama o handler certo.
fn dispatch(state, cmd) -> RpResponse

## rustploy-daemon/crates/daemon/src/api/handlers/iac/

### mod.rs — `Command`s de IaC (manifesto e pacote de serviço): só roteia para `features::iac`.
fn dispatch(state, cmd) -> RpResponse

## rustploy-daemon/crates/daemon/src/api/handlers/jobs/

### get_job_logs.rs — `Command::GetJobLogs`: linhas do log de uma execução de job.
fn handle(state, job_run_id) -> RpResponse

### job_create.rs — `Command::JobCreate`: cria um job one-shot de um projeto.
fn handle(state, project_id, trigger_service_id, name, description, compose, git_source, main_service, env_vars, env_comments, recurrence) -> RpResponse

### job_delete.rs — `Command::JobDelete`: apaga um job (e o registro de aquecimento dele) e limpa o `pre_deploy_job_id`…
fn handle(state, id) -> RpResponse

### job_description_set.rs — `Command::JobDescriptionSet`: grava só a descrição do job.
fn handle(state, job_id, description) -> RpResponse

### job_list.rs — `Command::JobList`: jobs (Schedules) de um projeto.
fn handle(state, project_id) -> RpResponse

### job_list_all.rs — `Command::JobListAll`: jobs de todos os projetos, com nomes de projeto/serviço resolvidos.
fn handle(state) -> RpResponse

### job_rename.rs — `Command::JobRename`: troca só o nome do job.
fn handle(state, job_id, name) -> RpResponse

### job_run_cancel.rs — `Command::JobRunCancel`: sinaliza o cancelamento de uma execução de job em andamento.
fn handle(state, job_run_id) -> RpResponse — Sinaliza cancelamento pro `job_run` em `state.active_jobs` (ver…
fn abort_item(state, id) -> Option<RpResponse> — `DeployAbort` com o id de um item que não é deploy (o "✕"/"■" da fila e de "Executando" manda o…

### job_run_history.rs — `Command::JobRunHistory`: últimas execuções de um job.
fn handle(state, job_id, limit) -> RpResponse

### job_run_now.rs — `Command::JobRunNow`: dispara uma execução avulsa de um job (`jobs::runner::spawn`).
fn handle(state, id) -> RpResponse

### job_update.rs — `Command::JobUpdate`: edita um job (compose ou fonte git, serviço principal, env, recorrência…
fn handle(state, id, name, description, compose, git_source, main_service, env_vars, env_comments, enabled, recurrence) -> RpResponse

### job_warm.rs — `Command::JobWarm`: aquece um job (baixa as imagens que faltam e popula o cache de build) sem…
fn handle(state, job_id, force) -> RpResponse

### job_warm_status.rs — `Command::JobWarmStatus`: se as imagens e o cache de build de um job já estão no host — a fonte…
fn handle(state, job_id) -> RpResponse

### mod.rs — Handlers de jobs: o `dispatch` recebe os `Command` da seção e chama o handler certo.
fn dispatch(state, cmd) -> RpResponse
fn adopt_repo_id(state, stored, saved) — Referencia por ID o repositório que acabou de ser escolhido (job novo, ou URL trocada).

## rustploy-daemon/crates/daemon/src/api/handlers/notifications/

### email.rs — `EmailSettings*` e `EmailRecipient*`: o servidor de e-mail e quem recebe.
fn settings_reply(result) -> Response
fn get(ctx) -> Response
fn set(ctx, settings) -> Response
fn test(ctx, settings, recipient_id) -> Response
fn clear(ctx) -> Response
fn save_recipient(ctx, recipient) -> Response
fn delete_recipient(ctx, id) -> Response
const INVALID

### inbox.rs — `Notification*`: a caixa de entrada.
fn list(ctx, unread_only, before, limit) -> Response
fn mark_read(ctx, ids) -> Response
fn mark_all_read(ctx) -> Response
fn retry_email(ctx, id) -> Response

### mod.rs — Handlers das notificações, dos lembretes e do e-mail: traduzem o `Command` para…
fn dispatch(state, cmd) -> RpResponse
fn reply(code, result, respond) -> RpResponse — O sucesso como resposta, ou o erro com a causa inteira.

### reminders.rs — `Reminder*`: o cadastro dos lembretes.
fn list(ctx) -> Response
fn preview(ctx, reminder, template) -> Response
fn calendar(ctx, id) -> Response
fn create(ctx, reminder) -> Response
fn update(ctx, id, reminder) -> Response
fn delete(ctx, id) -> Response
fn mark_handled(ctx, id, due_at) -> Response
const INVALID

### templates.rs — `NotificationTemplate*`: os modelos de e-mail.
fn list(ctx) -> Response
fn save(ctx, template) -> Response
fn delete(ctx, id) -> Response
const INVALID

## rustploy-daemon/crates/daemon/src/api/handlers/observability/

### apply_update.rs — `Command::ApplyUpdate`: atualiza o daemon para a última release estável.
fn handle(state, allow_active_deploys) -> RpResponse
fn handle_app(state) -> RpResponse — `Command::ApplyAppUpdate`: atualiza o app desktop desta máquina e espera o resultado.

### check_update.rs — `Command::CheckUpdate`: há release mais nova que este daemon? Só consulta, nunca instala.
fn handle(state, force) -> RpResponse

### daemon_status.rs — `Command::DaemonStatus`: versão, uptime e contagem de serviços rodando/total.
fn handle(state) -> RpResponse

### ingress.rs — Leitura e conserto da tabela de rotas do ingress proxy.
fn routes(state) -> RpResponse — Foto da tabela viva (domínios + portas).
fn reconcile(state, service_id) -> RpResponse — Recalcula as rotas a partir dos containers que existem de fato no Docker e devolve a tabela já…
fn route_save(state, route) -> RpResponse — `RouteSave`: grava e leva ao proxy na hora (sem redeploy).
fn route_delete(state, route_id) -> RpResponse — `RouteDelete`.

### logs_executions.rs — `Command::LogsExecutions` e `Command::LogsExecutionDelete`: as execuções (um container = uma…
fn service_and_store(state, service_id) — Serviço existente e com log persistido ligado, ou a resposta de erro pronta.
fn is_current(live_container_id, meta) -> bool — A execução em curso é a do container `live` do serviço.
fn list(state, service_id) -> RpResponse
fn delete(state, service_id, container_ids) -> RpResponse

### logs_get.rs — `Command::LogsGet`: últimas linhas de log de um serviço, do container ou (Compose) via `docker…
fn handle(state, service_id, tail) -> RpResponse
fn parse_compose_log_ts(line) -> Option<chrono::DateTime<Utc>> — Extracts the RFC3339 timestamp from a `docker compose logs --timestamps` line.
fn compose_logs(project_name, content, tail, env_vars) -> RpResponse — Logs de um serviço Compose via `docker compose logs --timestamps`, com o timestamp de cada linha…

### logs_history.rs — `Command::LogsHistory`: o log de runtime **persistido** do serviço (sobrevive à troca de container…
fn handle(state, service_id, before, limit, containers) -> RpResponse

### mod.rs — Handlers de observability: o `dispatch` recebe os `Command` da seção e chama o handler certo.
fn dispatch(state, cmd) -> RpResponse

### ping.rs — `Command::Ping`: responde `Pong` com o uptime.
fn handle(state) -> RpResponse

### update_status.rs — `Command::UpdateStatus`: o passo da atualização em curso, ou o resultado da última.
fn handle(state) -> RpResponse
fn rollback(state) -> RpResponse — `Command::UpdateRollback`: o helper restaura os binários do último backup.

## rustploy-daemon/crates/daemon/src/api/handlers/projects/

### environments.rs — `Command::EnvironmentCreate`, `EnvironmentList`, `EnvironmentCompare`, `EnvironmentPromote` e…
fn create(state, project_id, name) -> RpResponse
fn list(state, project_id) -> RpResponse
fn compare(state, project_id) -> RpResponse
fn promote(state, from_service_id, to_service_id) -> RpResponse — Promove a release no ar de um serviço para o irmão no outro ambiente: deploy da mesma imagem, sem…
fn destroy(state, project_id, confirm_name, delete_volumes) -> RpResponse — Destrói um ambiente: os serviços (parados e apagados, volumes próprios só com `delete_volumes`), os…
fn removal_order(services) -> Vec<String> — A ordem de apagar os serviços de um projeto: primeiro os que dependem (ou usam por vínculo), depois…

### mod.rs — Handlers de projects: o `dispatch` recebe os `Command` da seção e chama o handler certo.
fn dispatch(state, cmd) -> RpResponse

### project_create.rs — `Command::ProjectCreate`: cria um projeto.
fn handle(state, name, description) -> RpResponse

### project_delete.rs — `Command::ProjectDelete`: apaga um projeto; recusa se ainda tiver serviços ou jobs.
fn handle(state, id) -> RpResponse

### project_env_set.rs — `Command::ProjectEnvSet`: substitui as env vars (e comentários) de nível de projeto.
fn handle(state, project_id, env_vars, env_comments) -> RpResponse

### project_list.rs — `Command::ProjectList`: todos os projetos.
fn handle(state) -> RpResponse

### project_services_reorder.rs — `Command::ProjectServicesReorder`: ordem de exibição dos serviços de um projeto.
fn handle(state, project_id, service_ids) -> RpResponse

### project_update.rs — `Command::ProjectUpdate`: renomeia/redescreve um projeto.
fn handle(state, id, name, description) -> RpResponse

## rustploy-daemon/crates/daemon/src/api/handlers/registry/

### commands.rs — Sub-aba Runtime > Registry: navegação (repositórios/tags), delete e GC do registry OCI embutido…
fn status(state) -> RpResponse
fn repo_list(state) -> RpResponse
fn tag_list(state, repo) -> RpResponse
fn tag_delete(state, repo, tag) -> RpResponse
fn repo_delete(state, repo) -> RpResponse
fn gc(state) -> RpResponse
fn retention_set(state, config) -> RpResponse
fn generate_secret() -> String — Gera 32 bytes aleatórios via `/dev/urandom` (mesmo padrão de…
fn token_create(state, name, scope) -> RpResponse
fn token_list(state) -> RpResponse
fn token_revoke(state, name) -> RpResponse

### mod.rs — Handlers de registry: o `dispatch` recebe os `Command` da seção e chama o handler certo.
fn dispatch(state, cmd) -> RpResponse

## rustploy-daemon/crates/daemon/src/api/handlers/remote_network/

### integration_tests.rs — Dois daemons de verdade em `127.0.0.1` (sem Docker): o caso de aceitação do plano — a chave de…
fn daemon(token) -> (AppState, u16)
fn access_key(port, token) -> String
fn call(state, command) -> Response
testes: cadastra_le_e_copia_a_chave_entre_dois_daemons_sem_revelar, exportar_para_ca_leva_os_secrets_do_servico_remoto, importa_variaveis_e_secrets_de_projeto_e_de_servico

### mod.rs — Handlers da rede de servidores (`RemoteServer*`, `RemoteRpc`, `RemoteSecretCopy`, `RemoteLink*` e…
fn dispatch(state, cmd) -> RpResponse
fn keep_remote_links_if_omitted(state, raw, cmd) — `ServiceUpdate` de um cliente que não conhece `remote_links` (o app desktop ou a webui de antes da…

### remote_link.rs — `RemoteLinkPlan`, `RemoteLinkSet` e `RemoteLinkDelete`: o remote link de um serviço local.
fn local_service(state, service_id) -> Result<Service, Response>
fn plan(state, service_id, remote_server_id, remote_project_id, remote_service_id, endpoint, env_prefix, env_names, secret_name) -> Response
fn set(state, service_id, link, allow_plain) -> Response
fn delete(state, service_id, remote_server_id, remote_service_id) -> Response

### remote_rpc.rs — `Command::RemoteRpc`: um `Command` da lista permitida executado num servidor remoto, com o token…
fn handle(state, remote_server_id, command) -> Response

### remote_secret_copy.rs — `Command::RemoteSecretCopy`: o único comando de alto nível que a GUI, a webui e o agente usam para…
fn handle(state, source, destination, name, destination_name, generate_if_missing, kind, on_exists) -> Response
fn service_secrets(state, remote_server_id, remote_service_id, project_id, on_exists) -> Response — `Command::RemoteServiceSecretsCopy`: o "Exportar para cá" leva os secrets do serviço remoto.
fn env_import_plan(state, source, destination) -> Response — `Command::RemoteEnvImportPlan`: a prévia do "Importar de outro servidor".
fn env_import(state, source, destination, variables, secrets, on_exists) -> Response — `Command::RemoteEnvImport`: traz as variáveis e os secrets escolhidos.

### remote_server.rs — `RemoteServerList`, `RemoteServerSave`, `RemoteServerDelete` e `RemoteServerTest`.
fn list(state) -> Response
fn save(state, id, name, access_key, scheme) -> Response
fn delete(state, id) -> Response
fn test(state, id) -> Response

### secret_sealed.rs — Os comandos internos da cópia de secret entre servidores: `SecretsPublicKey`, `SecretSealedExport`…
fn public_key(state) -> Response
fn export(state, project_id, service_id, name, recipient_public_key) -> Response
fn set(state, project_id, service_id, name, envelope, on_exists) -> Response

## rustploy-daemon/crates/daemon/src/api/handlers/runtime/

### mod.rs — Handlers de runtime: o `dispatch` recebe os `Command` da seção e chama o handler certo.
fn dispatch(state, cmd) -> RpResponse

### runtime_cleanup.rs — `Command::RuntimeCleanupConfig*` e `RuntimeCleanupRunNow`: config e disparo manual da limpeza…
fn get_config(state) -> RpResponse
fn set_config(state, config) -> RpResponse
fn run_now(state) -> RpResponse — Dispara a limpeza fora do horário agendado (botão "Executar agora"), com os recursos marcados…
fn warm_targets(state) -> RpResponse — `Command::WarmAfterCleanupTargets`: quem a limpeza aquece em seguida.
fn warm_choice_set(state, id, warm) -> RpResponse — `Command::WarmAfterCleanupChoiceSet`: grava a escolha de um serviço ou job.
fn service_warm_status_list(state) -> RpResponse — `Command::ServiceWarmStatusList`: o status de aquecimento de cada serviço com build (Git ou zip)…
fn service_warm(state, service_id, force) -> RpResponse — `Command::ServiceWarm`: aquece um serviço sem fazer deploy dele…

### runtime_inventory.rs — Docker-wide inventory for the Runtime tab: every image/volume/network on the host (not just…
struct ServiceIndex { by_safe_name, by_registry_image, by_network, by_service_id, by_compose_project, by_named_volume, by_external_volume, mounts_by_volume, with_backup } — Best-effort project/service ownership lookup, built once per request from the current DB state.
struct OrphanIndex { by_service_id, by_compose_project } — Serviços que **sumiram do estado por um commit externo** (marca `state_git_removed`), para apontar…
impl OrphanIndex
  fn build(state) -> Self
  fn lookup(labels) -> Option<String>
impl ServiceIndex
  fn build(state) -> Self
  fn volume_owner(name, labels) -> Option<String> — O serviço dono de um volume: pela etiqueta `rustploy.service_id`, pela stack Compose ou pelo nome…
  fn image_owner(tags) -> (Option<String>, Option<String>) — Resolves an image's owner from its tags: exact match for registry images, `rp_<safe_name>:...`…
  fn network_project(name) -> Option<String> — Resolves a network's owning project from the stored network name.
fn list_images(state) -> RpResponse — Lists every image on the host via `docker system df`, the one Docker Engine endpoint that always…
fn list_volumes(state) -> RpResponse — Lists every volume on the host via `docker system df`, which (unlike the plain volume-list…
fn compute_df_inventory(state) — Runs `docker system df` once and turns it into both the image and volume inventories (ownership…
fn list_networks(state) -> RpResponse — Lists every network on the host.
fn compute_networks(state) -> Result<Vec<RuntimeNetworkInfo>, String> — The cache miss-path of [`list_networks`]: lists networks and cross-references container attachments…
fn list_containers(state) -> RpResponse — Lists every container on the host (running + stopped) for the Runtime tab's Containers sub-tab.
fn stop_all_managed(state) -> RpResponse — Stops every rustploy-managed service, regardless of what the DB's status column currently claims…
fn list_volume_info(state) -> RpResponse — `Command::VolumeList`: a tela **Volumes**.
(1 testes)

### runtime_prune.rs — `Command::Prune*`: limpeza manual de containers, volumes, imagens, build cache e redes; a lógica…
fn respond(result) -> RpResponse
fn prune_containers(state) -> RpResponse
fn prune_volumes(state, all) -> RpResponse
fn prune_images(state, all) -> RpResponse
fn prune_build_cache(state) -> RpResponse
fn prune_networks(state) -> RpResponse

### runtime_remove.rs — Remoção INDIVIDUAL de um recurso Docker (o par por-item dos `runtime_prune`): um container, imagem…
fn owning_service(labels, services) -> Option<&'a crate::domain::Service> — O serviço do estado a que um container pertence: pelo label `rustploy.service_id` (serviços…
fn stop_container(state, id) -> RpResponse — Para um container.
fn remove_container(state, id) -> RpResponse — `docker rm <id>` (sem `-f`): remove um container PARADO.
fn remove_image(state, id) -> RpResponse — `docker rmi <id>` (sem `-f`): remove uma imagem sem uso.
fn remove_image_by_name(state, name) -> Result<(), bollard::errors::Error>
fn remove_image_tag_by_tag(state, id) -> Result<(), bollard::errors::Error>
fn needs_untag(e) -> bool — A recusa por ID de imagem com várias tags: o Podman diz "more than one tag", o Docker "referenced…
fn remove_volume(state, name) -> RpResponse — `docker volume rm <name>` (sem `-f`): remove um volume sem uso.
fn remove_network(state, id) -> RpResponse — `docker network rm <id>`: remove uma rede sem uso.
(1 testes)

## rustploy-daemon/crates/daemon/src/api/handlers/secrets/

### env_key_rename.rs — `Command::EnvKeyRename`: renomeia a chave de uma env (projeto ou serviço) mantendo o valor.
fn handle(state, project_id, service_id, job_id, from, to) -> Response

### env_value_set.rs — `Command::EnvValueSet`: troca só o valor de uma env (projeto ou serviço), na mesma posição.
fn handle(state, project_id, service_id, job_id, key, value) -> Response

### infra_audit.rs — `Command::InfraAudit`: o que está em claro no estado de infra (sem os valores).
fn handle(state) -> Response

### infra_download.rs — `Command::InfraDownload`: a infra como os arquivos que o `state_git` grava no repositório.
fn handle(state) -> Response

### mod.rs — Handlers de secrets: o `dispatch` recebe os `Command` da seção e chama o handler certo.
fn dispatch(state, cmd) -> RpResponse

### secret_delete.rs — `Command::SecretDelete`: apaga um secret (do projeto, ou de um serviço).
fn handle(state, project_id, service_id, job_id, name) -> Response

### secret_generate.rs — `Command::SecretGenerate`: sorteia e grava um secret cifrado sem que o valor saia do daemon.
fn handle(state, project_id, service_id, job_id, name, kind, length, on_exists) -> Response

### secret_list.rs — `Command::SecretList`: nomes (nunca valores) dos secrets de um projeto, ou de um serviço.
fn handle(state, project_id, service_id, job_id) -> Response

### secret_move.rs — `Command::SecretMove`: mover entre env e secret, ou entre escopos (R5 do plano).
fn handle(state, project_id, service_id, job_id, name, op) -> Response

### secret_rename.rs — `Command::SecretRename`: renomeia um secret e reaponta as envs que o referenciam.
fn handle(state, project_id, service_id, job_id, from, to) -> Response

### secret_reveal.rs — `Command::SecretReveal`: o valor de um secret ("ver valor").
fn handle(state, project_id, service_id, job_id, name) -> Response

### secret_set.rs — `Command::SecretSet`: cria/sobrescreve um secret cifrado (do projeto, ou de um serviço).
fn handle(state, project_id, service_id, job_id, name, value) -> Response

## rustploy-daemon/crates/daemon/src/api/handlers/services/

### get_webhook_url.rs — `Command::GetWebhookUrl`: URL de webhook de deploy de um serviço; `build_url` monta…
fn handle(state, service_id) -> RpResponse
fn build_url(state, service_id, token) -> String — `{public_base_url}/webhook/{service_id}/{token}` — servido pelo listener da API (mesma porta)…

### mod.rs — Handlers de services: o `dispatch` recebe os `Command` da seção e chama o handler certo.
fn dispatch(state, cmd) -> RpResponse
fn prepare_links(state, spec, self_id) -> Result<(), RpResponse> — Antes de gravar um spec: valida os vínculos e concede ao projeto o acesso aos bancos compartilhados…

### regenerate_webhook_token.rs — `Command::RegenerateWebhookToken`: gera um token novo de webhook para o serviço e devolve a URL…
fn handle(state, service_id) -> RpResponse

### service_archive_upload.rs — Upload de `.zip` para serviço com fonte Archive: valida o tamanho e extrai com proteção contra path…
fn handle(state, service_id, bytes, original_filename) -> RpResponse
fn archive_extract_dir(db_path, service_id, archive_id) -> PathBuf
fn extract_zip(bytes, dest) -> Result<()>
fn safe_zip_path(name) -> Option<PathBuf>
const MAX_ZIP_BYTES

### service_connection_info.rs — `Command::ServiceConnectionInfo`: host e connection string internos de um serviço (ver…
fn handle(state, service_id) -> RpResponse

### service_get.rs — `Command::ServiceGet`: um serviço pelo id.
fn handle(state, id) -> RpResponse

### service_list.rs — `Command::ServiceList`: serviços de um projeto.
fn handle(state, project_id) -> RpResponse

### service_reload.rs — `Command::ServiceReload`: reinicia o container live de um serviço (stop gracioso + start) sem…
fn handle(state, service_id) -> RpResponse

### wizard.rs — Wizard "Novo serviço" server-side: catálogos (`WizardCatalog`) e criação (`WizardCreate`).
fn catalog(search) -> RpResponse — Catálogos de bancos/brokers/storages/templates prontos como JSON para o contexto do cliente…
fn create(state, req) -> RpResponse — Monta o `ServiceSpec` a partir dos campos coletados pelo wizard e cria o serviço — reaproveitando o…
fn secure_credentials(state, svc) — Move as envs de credencial (`Plain` não vazias) do serviço recém-criado para secrets do serviço.
(3 testes)

## rustploy-daemon/crates/daemon/src/api/handlers/settings/

### env_backup.rs — `Command::EnvBackupList`/`EnvBackupRestore`: lista e restaura snapshots de env vars…
fn list(state) -> RpResponse
fn restore(state, snapshot) -> RpResponse

### get_daemon_settings.rs — `Command::GetDaemonSettings`: e-mail ACME, domínio do registry e a URL pública derivada de `[api]`.
fn handle(state) -> RpResponse

### mod.rs — Handlers de settings: o `dispatch` recebe os `Command` da seção e chama o handler certo.
fn dispatch(state, cmd) -> RpResponse

### set_daemon_settings.rs — `Command::SetDaemonSettings`: grava e-mail ACME e domínio do registry, ligando/desligando ACME e a…
fn handle(state, acme_email, registry_domain) -> RpResponse
fn provision_existing_domains(state) — Emite certificados para todos os services já em execução com tls_enabled.
fn save_optional(state, key, value) -> Result<(), RpResponse>

## rustploy-daemon/crates/daemon/src/api/http/

### dashboard.rs — O painel "Em execução" (`dashboard` no snapshot): só os projetos que têm serviço rodando e, dentro…
struct DashboardProject { project_id, project_name, services }
struct DashboardService { service_id, name, status, kind, kind_label, branch, repo_url, image, engine, port, domains, webhook, pre_deploy_checks, warm }
struct DashboardCheck { job_id, name }
fn classify(svc) -> (&'static str, String) — Tipo do serviço e o rótulo curto do cartão.
fn is_running(status) -> bool
fn build(projects, services, jobs, webhook_urls, warm) -> Vec<DashboardProject> — A montagem, sem tocar em banco nem em Docker.
fn load(state) -> Vec<DashboardProject> — O painel completo, lendo o que precisa do banco.
const DATABASE_KINDS, BROKER_KINDS, STORAGE_KINDS
(7 testes)

### mcp_route_tests.rs — O `/mcp` pela porta HTTPS do ingress, com TLS e API de verdade (sem Docker).
struct Server { ingress, https_port, http_port, client }
fn free_port() -> u16
fn server(change) -> Server — Ingress com certificado autoassinado para `DOMAIN` e a API montada a partir de `[api]`.
impl Server
  fn list_tools(token) -> (u16, String)
  fn get(path) -> u16
const DOMAIN, TOKEN
testes: mcp_responde_na_https_com_o_token_da_api, so_o_mcp_sai_pela_https, na_porta_http_o_mcp_so_redireciona, sem_as_condicoes_o_mcp_nao_e_publicado, servico_no_mesmo_dominio_vem_antes_e_a_api_assume_quando_ele_sai, chave_de_visitante_tem_os_mesmos_limites, a_api_recebe_o_endereco_do_cliente

### mod.rs — HTTP/JSON + SSE control API — the daemon's remote administrative channel.
type ApiBody = BoxBody<Bytes, Infallible> — Unified response body: both the buffered (`Full`) replies and the streaming (`StreamBody`) SSE body…
fn build_auth(cfg) -> Arc<Auth> — Quem pode chamar a API, a partir de `[api]`.
fn mcp_route(state, cfg, auth) -> Option<ApiRoute> — O `/mcp` para o ingress publicar na porta HTTPS (`None` = não publicar; ver…
fn run(state, cfg, auth, tls) — Starts the API listener.
fn serve_conn(io, state, auth, peer) — Serves one HTTP/1.1 connection over `io` (plain TCP or a TLS stream).
fn handle(req, state, auth, peer) -> Result<Response<ApiBody>, Infallible> — Roteia uma requisição HTTP da API: rotas públicas (webhook, callback OAuth) antes do gate do token…
fn login(req, expected, peer, scheme) -> Response<ApiBody> — `POST /api/login`: troca o token de conexão pelo token da API (ver `agent::login`).
fn mcp(req, state, caller) -> Response<ApiBody> — `POST /mcp`: o servidor MCP do agente (ver `agent::mcp`).
fn json_value(status, body) -> Response<ApiBody>
fn query_flag(query, key) -> bool
fn service_data_transfer(req, state, service_id, export, query) -> Response<ApiBody> — Exporta (GET, em stream) ou importa (POST, o corpo vai para um arquivo temporário, sem ficar…
fn service_archive_upload(req, state, service_id) -> Response<ApiBody>
fn legacy_product_key(body) -> Option<String> — Cliente antigo (GUI/webui anteriores ao rename `db_kind` → `product`) gravando um serviço de…
fn omitted_spec_fields(current, payload) -> Vec<String> — Campos do `spec` atual que o payload de um `ServiceUpdate` simplesmente não traz.
fn partial_update_refusal(body, state) -> Option<String> — Recusa um `ServiceUpdate` que omite campos preenchidos do serviço (ver [`omitted_spec_fields`]).
fn rpc(req, state, caller) -> Response<ApiBody> — `POST /api/rpc`: decode a `Command`, run it through `dispatch`, encode the `Response` back as JSON.
fn events(state, patch, runtime_names) -> Response<ApiBody> — `GET /api/events`: SSE stream.
fn legacy_frames(rx) -> tokio::sync::mpsc::Receiver<Bytes> — Repassa os quadros com as chaves antigas, para o cliente que não pediu os nomes novos.
fn service_logs(state, service_id) -> Response<ApiBody> — `GET /api/services/{id}/logs`: SSE dedicado aos logs de container de UM serviço.
fn deployment_build_logs(state, deployment_id) -> Response<ApiBody> — `GET /api/deployments/{id}/build-logs`: SSE dedicado à saída de `docker build` de UM deployment.
fn job_run_logs(state, job_run_id) -> Response<ApiBody> — `GET /api/jobs/runs/{id}/logs`: SSE dedicado à saída de UMA execução de job one-shot.
const SEEN_LINES_MAX — Teto do conjunto de linhas já entregues por um stream de logs (a deduplicação da recuperação).
type SeenLines = std::collections::HashSet<(chrono::DateTime<chrono…
fn mark_seen(seen, ts, line) -> bool — Marca uma linha como entregue.
fn recover_lines(db_lines, since, seen) -> Vec<crate::protocol::BuildLogLine> — As linhas do banco que o consumidor perdeu quando o canal descartou eventos (`RecvError::Lagged`)…
const SSE_KEEPALIVE — Intervalo do comentário de "sinal de vida" nos SSE.
fn sse_response(rx) -> Response<ApiBody> — Response body comum dos endpoints SSE (`events`/`service_logs`/`deployment_build_logs`/`job_run_logs…
fn snapshot(state) -> String — O snapshot completo do painel (o `Command::Snapshot`, que os clientes pedem depois de uma mutação…
fn sse_frame(event, data) -> Bytes — Formats one SSE record.
fn send_log_batch(tx, batch) -> Result<(), ()> — Envia um lote coalescido de eventos de log como uma única frame SSE `bus_batch` (ver o produtor em…
struct Auth { token, master, visitor_level } — Checks the `Authorization: Bearer <token>` header against `expected`.
impl Auth
  fn caller(req) -> Result<Caller, String> — Quem chama.
fn visitor_forbidden(o_que, nivel) -> Response<ApiBody> — `403` para a chave de visitante, dizendo o que fazer.
fn auth_check(req, expected) -> Result<(), String>
fn boxed(resp) -> Response<ApiBody> — As rotas públicas (`public_routes`) devolvem `Full<Bytes>`; o listener unificado fala `ApiBody`.
fn text(status, body) -> Response<ApiBody>
fn json_ok(bytes) -> Response<ApiBody>
const GZIP_MIN — Corpo mínimo (bytes) para valer a pena comprimir: abaixo disto o overhead do cabeçalho gzip + o…
fn accepts_gzip(req) -> bool — O cliente aceita gzip? (`Accept-Encoding` contém "gzip").
fn json_response(bytes, accept_gzip) -> Response<ApiBody> — Resposta JSON, comprimida com gzip quando o cliente aceita e o corpo passa de [`GZIP_MIN`].
fn gzip(data) -> std::io::Result<Vec<u8>> — Comprime `data` em gzip (flate2, mesmo crate do tar do build Docker).
fn constant_time_eq(a, b) -> bool — Short-circuits on length mismatch but is otherwise constant-time over the compared bytes.
(21 testes)

### public_routes.rs — Rotas HTTP **públicas** (sem Bearer): o webhook de deploy e o callback OAuth do Gitea.
fn webhook(req, state) -> Response<Full<Bytes>> — `POST /webhook/{service_id}/{token}` — valida o token e dispara um deploy, a menos que o serviço…
fn json_body(content_type, body) -> Bytes — Devolve o corpo como JSON: `application/json` (e qualquer outro tipo) passa como veio; com…
fn extract_push_branch(body) -> Option<String> — Extrai o nome curto da branch de um payload de push GitHub/Gitea/Gogs (`{"ref": "refs/heads/main"…
const MAX_COMMITS_CONFIAVEIS — A partir de quantos commits no payload a lista de arquivos pode estar truncada: o GitHub manda no…
fn extract_changed_files(body) -> Option<Vec<String>> — Arquivos alterados por um push (GitHub/Gitea/Gogs/GitLab: `commits[].added|modified|removed`), sem…
fn skip_by_watch_paths(watch_paths, body) -> bool — `true` quando o deploy deve ser **ignorado**: há `watch_paths`, sabemos os arquivos do push e…
fn path_matches(pattern, file) -> bool — Uma entrada de `watch_paths` casa um arquivo (caminho relativo à raiz do repositório) quando é o…
fn glob_match(pat, txt) -> bool — Glob mínimo: `*` = qualquer coisa menos `/`, `**` = qualquer coisa.
fn constant_time_eq(a, b) -> bool
fn resp(status, body) -> Response<Full<Bytes>>
fn html(status, title, body) -> Response<Full<Bytes>>
fn oauth_callback(req, state) -> Response<Full<Bytes>> — `GET /oauth/{gitea,github}/callback` — completes an OAuth2 authorization-code flow: validates the…
fn callback_redirect_uri(state, kind) -> Option<String> — Builds `{public_base_url}/oauth/{gitea,github}/callback` — a base sai de `[api]` (domínio/porta do…
fn url_decode_pairs(query) -> Vec<(String, String)> — Tiny `application/x-www-form-urlencoded` query parser (percent-decoding).
fn percent_decode(s) -> String
(13 testes)

### snapshot.rs — O snapshot do painel (o `kind:"snapshot"` do SSE `/api/events` e o `Command::Snapshot`): calculado…
const TICK — De quanto em quanto tempo o laço recalcula o snapshot.
struct Snapshot { sections, full } — Um snapshot calculado: as seções na ordem fixa em que o JSON as escreve.
impl Snapshot
  fn get(name) -> Option<&Arc<str>>
  fn full_json() -> &str — O snapshot inteiro, como o SSE sempre mandou.
  fn patch_json(prev) -> Option<String> — Só o que mudou desde `prev`: `{"kind":"snapshot_patch", <seções novas ou trocadas>…
fn push_field(out, key, raw_json)
struct SnapshotHub { tx, computed_at, computing, producer_started } — O produtor único do snapshot.
impl SnapshotHub
  fn new() -> Arc<Self>
  fn refresh(state) -> Arc<Snapshot> — Calcula agora, publica para todos os assinantes se algo mudou e devolve o atual.
  fn subscribe(state) — Para uma conexão SSE nova: o receptor do `watch` e o snapshot a mandar primeiro (o publicado, se…
  fn ensure_producer(state)
fn put(out, key, value) — Serializa `value` direto para texto — sem passar por uma árvore `serde_json::Value`, que para…
fn build_sections(state) -> Vec<(&'static str, String)> — As seções do snapshot, cada uma já em JSON, reusando `dispatch` para cada pedaço — o mesmo pacote…
(3 testes)

## rustploy-daemon/crates/daemon/src/api/web_ui/

### headless_tests.rs — Testes da web UI num Chrome sem cabeça (exigem `google-chrome` instalado): login, telas, janelas e…
type ApiBody = BoxBody<Bytes, std::convert::Infallible>
fn spawn_static_server() -> std::net::SocketAddr — Sobe um servidor HTTP mínimo (mesmo padrão de accept-loop de `http/mod.rs::listen`) que só chama…
const USER_DATA_DIR_COUNTER — `cargo test` roda os 3 testes deste módulo em threads concorrentes; sem um `user_data_dir` próprio…
fn launch() -> (Browser, tokio::task::JoinHandle<()>)
const ERROR_COLLECTOR_JS — Injeta um coletor de erros ANTES de qualquer script da página rodar…
fn open_page(browser, addr) -> chromiumoxide::Page — Abre uma aba em branco, registra o coletor de erros e SÓ ENTÃO navega pra `index.html` — nessa…
fn wait_alpine_ready(page) — Espera até `Alpine.store('app')` existir — só depois do evento `load` (ver o comentário no fim de…
const SNAPSHOT_JS — Snapshot mínimo — mesmo formato que `http/mod.rs::snapshot()` monta e `app.js::applySnapshot`…
fn seed_connected(page) — Semeia a sessão (bypassa login/SSE, mesma ideia de `boot()` + `define_data` em…
fn eval_str(page, js) -> String — Avalia `js` (uma expressão, possivelmente uma Promise) e devolve o resultado como `String` — os…
fn visible(page, selector) -> bool — `true` se o elemento existir e estiver de fato visível (`x-show` escreve `display:none` inline…
fn errors(page) -> Vec<String>
testes: login_with_access_key, all_main_screens_render, project_detail_renders, long_project_description_truncates_with_popover, project_title_and_env_secret_reference, job_env_editable_row, deploy_plan_modal_lists_order_and_buttons, deploy_plan_skips_the_checked_services, settings_opens_empty_and_git_sync_picks_repo_and_branch, update_shows_the_new_version_by_itself, dependency_map_draws_projects_and_explains_the_selection, dependency_tree_and_graph_show_each_service, deploy_engine_details_button_opens_and_closes, services_reorder_modal_moves_and_cancels, service_detail_and_general_tab_render, rename_service_in_title, service_description_autosaves_in_the_header, service_card_description_opens_popover, toasts_appear_stack_and_expire, shared_server_databases_tab, project_side_shared_database, migrate_old_database_tab, job_card_shows_actions_and_warm_status, settings_menu_becomes_tabs_when_narrow, infra_download_zip, service_logs_start_from_history_and_load_older, service_log_executions_list_open_and_delete, running_screen_lists_running_services, update_badge_lights_up_from_the_snapshot, opening_settings_loads_the_git_provider_list, git_sync_screens_render_from_the_snapshot, backups_tab_loads_and_saves_the_s3_destination, bell_dot_only_marks_as_read_and_card_opens_the_screen, notifications_screen_offers_handled_only_for_the_open_due_date, email_tab_loads_and_saves_without_exposing_the_password, data_tab_shows_s3_backups_and_sends_the_commands, data_tab_backup_policy_form_roundtrips, recovery_kit_generate_sends_the_fields_and_recover_loads_the_file, recover_tab_sends_the_fields_and_forgets_the_secrets, tcp_ports_editor_lists_adds_deletes_and_suggests, links_section_lists_options_saves_and_confirms, infra_screen_lists_previews_and_grants, job_screen_and_service_jobs_tab, plaintext_finding_opens_the_editing_tab, unreachable_repository_is_announced, phone_layout_fits_the_screen_and_uses_a_drawer, service_screen_returns_to_its_own_project, opening_an_image_service_is_quiet_when_tags_fail, claude_connector_panel_follows_what_the_daemon_publishes

### mod.rs — Servidor de estáticos da web UI/PWA (`crates/daemon/webui/`) — alternativa ao client iced…
type ApiBody = BoxBody<Bytes, std::convert::Infallible>
struct Asset { route, content_type, etag, no_cache, gz } — Um arquivo do app shell, já processado (minificado + gzipado) em tempo de build — ver `Asset`…
fn serve(path) -> Option<Response<ApiBody>> — Serve `path` se casar com algum asset embutido do app shell; `None` se a rota não pertencer à web…
const ASSETS
(1 testes)
