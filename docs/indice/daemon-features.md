# Índice: daemon: bancos, IaC, observabilidade, backup, templates e wizard

> Gerado por `make index`; não editar à mão. Sem números de linha:
> `grep -n "nome" <dir><arquivo>` dá a linha. Cada item: `nome(params) — doc`.
> Rust: métodos indentados sob `impl Tipo`; `struct`/`enum` listam campos/variantes;
> `impl A, B for T` = impls de traits comuns (métodos omitidos).

## rustploy-daemon/crates/daemon/src/features/

### dependency_graph.rs — Monta o mapa de dependências (`Command::DependencyGraph`): só lê o estado, e nenhum valor de…
fn build(db, secrets) -> Result<DependencyGraph>
fn declared_edges(services) -> BTreeSet<DependencyEdge> — O que está escrito no próprio serviço: vínculos e `depends_on`, entre serviços que existem.
fn edge(from, to, kind) -> DependencyEdge
(2 testes)

### environments.rs — **Ambientes** (homologação, preview…): criar a partir de um projeto, comparar com a origem e…
fn new_secret_copy(secret) -> SecretInfra
struct CopyNotes { archives } — O que a cópia deixou de fora, para a pessoa saber (vai para o log e a resposta da tela).
fn build_environment(origin, environment_name, taken_compose_project) -> (ProjectInfra, CopyNotes) — Monta o projeto-ambiente a partir do de origem (pura, sem disco nem banco: testável).
fn archive_dir(db_path, service_id, archive_id) -> std::path::PathBuf — A pasta do zip extraído de um serviço (a mesma de `service_archive_upload::archive_extract_dir` e…
fn copy_dir(source, target) -> std::io::Result<()>
fn create(db, db_path, project_id, name) -> Result<Project> — Cria o ambiente `name` a partir do projeto `project_id`.
fn list(db, origin_project_id) -> Vec<EnvironmentSummary> — Os ambientes de um projeto de origem.
fn compare(db, environment_project_id) -> Result<EnvironmentComparison> — Compara um ambiente com a origem, serviço a serviço.
fn spec_with_names(spec, state) -> crate::domain::ServiceSpec — O spec com os ids de `depends_on`, vínculos e pré-deploy trocados pelos nomes (do serviço ou do…
fn running_without_release(db, service_id) -> bool — O serviço está no ar sem release: há um deploy `Live` (de antes das releases existirem) e um…
fn live_deployment_id(db, service_id) -> Option<String>
fn ensure_baseline_release(db, docker, service_id) -> Result<Option<crate::domain::Release>> — A release no ar do serviço; se ele está no ar desde antes das releases (deploy Live sem release)…
fn placeholder_spec() -> crate::domain::ServiceSpec — Um spec qualquer, só para comparar as variáveis do projeto pelo mesmo `diff_releases` quando a…
fn are_siblings(db, first_service_id, second_service_id) -> bool — Os dois serviços são irmãos (um é a cópia do outro num ambiente)?
(1 testes)

### infra.rs — Seção **Infra**.
fn is_item(svc) -> bool
struct ProjectView { resource_vars, project_env } — O que o projeto tem do item e que chega aos serviços dele: as variáveis dos recursos (nome e se são…
fn project_view(db, project_id, item) -> Result<ProjectView>
fn points_to(secrets, project_id, service_id, value, alias) -> bool — Se o valor de uma variável aponta para o item: texto que cita o endereço dele na rede, ou um secret…
fn uses(secrets, svc, item, view) -> bool — Se `svc` usa o item de fato: um vínculo ou uma dependência apontando para ele, um recurso dele…
fn running_in(db, secrets, all, project_id, item) -> Result<Vec<String>> — Serviços no ar do projeto `project_id` que usam o item (ver [`uses`]), fora o próprio item.
fn ensure_not_in_use(db, secrets, item, project_id) -> Result<()> — Recusa excluir o que `project_id` usa do item enquanto houver serviço dele no ar.
fn ensure_item_unused(db, secrets, item) -> Result<()> — O mesmo para o item inteiro: nenhum projeto com acesso pode ter serviço no ar.
fn list(db, secrets) -> Result<Vec<InfraItem>>
fn adopt_plan(db, service_id) -> Result<InfraAdoptPlan>
fn host_only(db, project_id, adopting) -> bool — O projeto não tem nada além de itens de infra e do serviço em adoção?
fn adopt(db, service_id) -> Result<()> — Liga a marca.
fn release(db, service_id) -> Result<()> — Desfaz a adoção: o item volta a ser um serviço (compartilhado) do projeto.
fn mark(db, service_id, infra, hide_host) -> Result<()>
fn delivered(db, secrets, project_id) -> Vec<(String, String, String)> — As variáveis que a Infra entrega a um projeto: `(nome, valor, origem)`.
fn delivered_names(db, project_id) -> Vec<InfraDeliveredEnv>
(6 testes)

### infra_resources.rs — Recursos dentro de um item de infra além de database: vhost (RabbitMQ) e bucket (S3).
fn default_env_var(svc) -> Option<&'static str>
fn admin_env(db, secrets, svc) -> Result<HashMap<String, String>>
fn s3_keys(svc, env) -> Result<(String, String)>
fn env_of(db, secrets, svc, project_id, m) -> Result<Vec<(String, String)>> — As variáveis que um recurso entrega ao projeto.
fn validate_bucket(name) -> Result<()> — Nome de bucket: as regras do S3 (minúsculas, dígitos e hífen, 3 a 63).
fn vhost_script(name) -> String — Script `sh` do vhost.
fn create(db, secrets, docker, svc, container, kind, name, password) -> Result<()> — Cria o vhost (com usuário próprio) ou o bucket dentro do container da instância.
(1 testes)

### mod.rs — Um diretório por assunto de produto; a camada `api` só adapta pedidos para estas funcionalidades.

### wizard.rs — Lógica do wizard "Novo serviço" (Application / Database / Broker / Storage / Compose /Template)…
enum DbKind { MongoDb, Postgres, MariaDb, MySql, Redis }
impl DbKind
  fn label() -> &'static str
  fn default_image() -> &'static str
  fn default_port() -> u16
  fn kind_id() -> &'static str
  fn from_str(s) -> Option<Self>
  fn default_user() -> &'static str
  fn has_db_name() -> bool
  fn has_user() -> bool
  fn has_root_password() -> bool
  fn has_replica_sets() -> bool
enum BrokerKind { Kafka, RabbitMq, Nats }
impl BrokerKind
  fn label() -> &'static str
  fn default_image() -> &'static str
  fn default_port() -> u16
  fn kind_id() -> &'static str
  fn from_str(s) -> Option<Self>
  fn has_user() -> bool
  fn default_user() -> &'static str
fn generate_password(n) -> Result<String, String> — Senha aleatória alfanumérica (URL-safe) de `n` caracteres, vinda de `/dev/urandom`.
const PASSWORD_LEN — Tamanho das senhas geradas pelo wizard.
fn completar_senhas(f, precisa, precisa_root) -> Result<(), String> — Banco/broker novo nasce com senha forte mesmo que a pessoa não digite nada: campo vazio = "gere…
fn db_rows_json() -> String — Passo "escolha o banco": inclui os flags de formulário (has_*) e o user default para o cliente…
fn broker_rows_json() -> String — Passo "escolha o broker".
fn templates_catalog_json(search) -> String — Templates filtrados por `search`, com as variáveis editáveis embutidas em cada linha (`vars…
fn template_logo(t) -> (String, &'static str)
fn template_slug(t) -> String
struct DbFormInput { db_name, user, password, root_password, image, use_replica_sets } — Campos do formulário de banco/broker.
fn base_spec(name, project_id, source, port, env_vars, product) -> ServiceSpec
fn app_spec(name, project_id) -> ServiceSpec
fn compose_spec(name, project_id) -> ServiceSpec
fn db_spec(db, name, project_id, f) -> ServiceSpec
fn db_env_vars(db, f) -> Vec<EnvVar>
fn db_compose(db, svc, img, f) -> String
fn broker_spec(broker, name, project_id, f) -> ServiceSpec
fn broker_env_vars(broker, f) -> Vec<EnvVar>
fn broker_compose(broker, svc, img, _f) -> String
enum StorageKind { RustFs, MinIo } — Servidores de objetos S3: RustFS e MinIO.
impl StorageKind
  fn label() -> &'static str
  fn default_image() -> &'static str
  fn default_port() -> u16 — Porta da API S3 (a que as apps usam).
  fn console_port() -> u16 — Porta do console web.
  fn kind_id() -> &'static str
  fn from_str(s) -> Option<Self>
  fn default_user() -> &'static str — O usuário (access key) padrão, quando a pessoa não digita um.
  fn credential_keys() -> (&'static str, &'static str) — Nomes das duas envs de credencial: `(access key, secret key)`.
fn storage_rows_json() -> String — Passo "escolha o storage".
fn storage_spec(kind, name, project_id, f) -> ServiceSpec
fn storage_compose(kind, svc, img) -> String
fn template_spec(t, name, project_id, values) -> ServiceSpec
fn db_form(req) -> DbFormInput
fn effective_name(req) -> String — Nome efetivo: `app_name` tem precedência sobre `name` (ambos trimados).
fn build_spec(req) -> Result<ServiceSpec, String> — Monta o `ServiceSpec` a partir da requisição do wizard.
fn build_spec_inner(req) -> Result<ServiceSpec, String>
(6 testes)

## rustploy-daemon/crates/daemon/src/features/backup/

### mod.rs — Backup periódico das env vars de projetos e serviços em snapshots JSON, com listagem, restauração e…
struct EnvSnapshot { created_at, projects, services } — Conteúdo de um snapshot: todos os projectos e serviços com as suas env vars.
struct ProjectEnvEntry { id, name, env_vars, env_comments }
struct ServiceEnvEntry { id, name, project_id, env_vars }
fn backup_loop(db, backup_dir, interval_secs)
fn write_snapshot(db, backup_dir) -> anyhow::Result<()>
fn collect_snapshot(db) -> anyhow::Result<EnvSnapshot>
fn list_snapshots(backup_dir) -> anyhow::Result<Vec<String>>
fn restore_snapshot(db, backup_dir, snapshot) -> anyhow::Result<usize>
fn cleanup_old(backup_dir) -> anyhow::Result<()>
const _

## rustploy-daemon/crates/daemon/src/features/data_backup/

### destination.rs — O destino S3 dos backups.
struct Stored { endpoint, region, bucket, prefix, path_style, access_key, secret_key } — Como o destino é gravado.
fn yes() -> bool
fn load(db) -> Option<Stored>
fn view(db, secrets) -> BackupDestinationView — O destino gravado, sem a chave secreta.
fn normalize(d) -> BackupDestination — Apara o que a pessoa digitou (espaços, `/` sobrando no endpoint e no prefixo).
fn to_config(db_secret, d) -> Result<S3Config> — Une o rascunho da tela com o gravado: `secret_key: None` usa a chave que já está no servidor.
fn saved_secret(db, secrets) -> Result<Option<String>> — A chave secreta gravada, já decifrada.
fn save(db, secrets, dest) -> Result<BackupDestinationView> — Grava o destino.
fn clear(db) -> Result<()>
fn resolve(db, secrets, draft) -> Result<(S3Config, String)> — O destino pronto para usar: o cliente S3 e o prefixo.
fn test(db, secrets, draft) -> Result<()> — **Testar conexão**: grava, lê e apaga um objeto pequeno.
(4 testes)

### mod.rs — Backup dos **dados** dos serviços (volumes e bancos) para um S3.

### policy.rs — A política de backup automático de cada serviço e a conta de "está na hora?"…
fn get(db, service_id) -> Option<BackupInfra> — A política gravada do serviço e desde quando vale.
fn enabled(db) -> Vec<(String, BackupInfra)> — Todos os serviços com política **ligada**.
fn set(db, service_id, policy, destination_ok, recovery_ok) -> Result<()> — Grava (ou, com `None`, apaga) a política.
fn next_run(b, last_start) -> DateTime<Utc> — O próximo disparo: um período depois da última vez que rodou (ou, se nunca rodou, depois de…
fn is_due(b, last_start, now) -> bool — Está na hora? Perder vários horários (daemon desligado) dispara **uma** vez só.
(4 testes)

### recover.rs — **Recuperar este servidor** (`docs/arquivo/plano-backup-de-dados-para-s3.md`, Fase 4): num servidor…
const IDLE_TTL — Parado em "pronto" por mais que isto, a chave sai da memória.
fn cell() -> &'static Mutex<ServerRecoverInfo>
fn status() -> ServerRecoverInfo
fn update(f)
fn set_step(service_id, step, error)
fn is_database(svc) -> bool
const STARTING — `true` durante a restauração da infra do [`start`] (a fase ainda é "idle" nessa janela).
const INFRA_PENDING — A infra deste servidor veio de uma recuperação cujos **dados ainda não foram tocados** (liga ao fim…
struct StartingGuard — Liga [`STARTING`] e desliga em qualquer saída de `start` (erro, `?` ou sucesso).
impl StartingGuard
  fn new() -> Self
fn in_progress() -> bool — Há uma recuperação em curso (restaurando a infra, esperando a confirmação ou restaurando dados)?
fn start(ctx, state_git, remote, provider_id, branch, recovery_key) -> Result<ServerRecoverInfo> — Restaura a infra e monta o resumo.
fn restore_infra(ctx, state_git, remote, provider_id, branch) -> Result<()>
fn summarize(ctx, public) -> ServerRecoverInfo — O que foi achado: projetos, serviços e o backup mais recente de cada um.
fn run(ctx) -> Result<()> — Dispara a restauração dos dados e o religamento, em segundo plano.
fn run_inner(ctx) -> Result<()>
struct RecoveryBringer { inner, ctx, restored } — Sobe cada serviço como o autostart, mas restaurando os dados no momento certo.
impl RecoveryBringer
  fn find_latest(svc) -> Result<Option<String>, String> — O backup mais recente do serviço.
  fn restore(svc, key, database) -> Result<(), String>
  fn already(id) -> bool
  fn mark(id)
impl Bringer for RecoveryBringer: bring_up, report
impl RecoveryBringer
  fn bring_up_steps(svc) -> Result<(), String> — Os passos de [`Bringer::bring_up`]: achar o backup, restaurar (volume antes, banco depois) e subir.
fn cancel(ctx) -> ServerRecoverInfo — Desiste: a chave sai da memória.
const INFO
impl Drop for StartingGuard
(1 testes)

### recovery_kit.rs — Arquivo de recuperação (`.rpkit`): a chave privada de recuperação junto com o que a tela Recuperar…
const MAGIC — A assinatura dos 8 primeiros bytes.
const VERSION — A versão que esta build escreve (e a única que lê).
const MAX_FIELD — Teto de um campo: nada aqui passa de alguns KB; um tamanho absurdo é corrupção.
const HEADER_LEN — Assinatura + versão + contagem.
const FIELD_HEADER_LEN — Etiqueta + tamanho.
struct RecoveryKit { infra_remote, infra_branch, infra_token, private_key, public_key, server, created_at } — O conteúdo de um arquivo de recuperação.
fn crc32(bytes) -> u32 — CRC-32 (IEEE 802.3, o do zip e do PNG), bit a bit: sem tabela e sem crate.
fn u16_at(bytes, at) -> Option<u16> — `u16` little-endian em `bytes[at..at+2]`.
fn u32_at(bytes, at) -> Option<u32> — `u32` little-endian em `bytes[at..at+4]`.
impl RecoveryKit
  fn encode() -> Result<Vec<u8>> — Os bytes do arquivo.
  fn decode(bytes) -> Result<Self> — Lê e confere um arquivo.
const TAG_INFRA_REMOTE, TAG_INFRA_BRANCH, TAG_INFRA_TOKEN, TAG_PRIVATE_KEY, TAG_PUBLIC_KEY, TAG_SERVER, TAG_CREATED_AT
(9 testes)

### scheduler.rs — O agendador dos backups automáticos (`docs/arquivo/plano-backup-de-dados-para-s3.md`, Fase 3): a…
fn scheduler_loop(ctx)
const TICK_SECS

### service_backup.rs — Backup dos dados de **um serviço** para o S3 e a restauração a partir dele…
const STALE_RUNNING_HOURS — Uma operação "em andamento" há mais que isto é lixo de um daemon que caiu no meio: a tela a mostra…
fn service_prefix(dest_prefix, project_id, service_id) -> String — A "pasta" do serviço no bucket, sempre terminada em `/`.
fn new_key(prefix) -> String
fn key_belongs(prefix, key) -> bool — A chave pertence mesmo a este serviço? Barra `..` e chaves de outro serviço: restaurar/apagar só…
fn to_prune(keys, keep) -> Vec<String> — Quais chaves saem para sobrar só as `keep` mais novas.
fn run_key(service_id) -> String
fn last_run(ctx, service_id) -> Option<BackupRun>
fn save_run(ctx, service_id, run)
fn last_start_key(service_id) -> String
fn last_start(ctx, service_id) -> Option<chrono::DateTime<Utc>> — Quando o último backup deste serviço **começou** (manual ou agendado): é daqui que o agendador…
fn mark_start(ctx, service_id)
fn note_attempt(ctx, service_id, error) — Um disparo do agendador que nem chegou a começar (sem destino, serviço ocupado…): conta como…
fn running(op) -> BackupRun
fn finish(run, result) -> BackupRun
struct Ready { cfg, prefix }
fn ready(ctx, service_id) -> Result<Ready> — O que tem de estar de pé antes de qualquer operação: serviço, destino S3 e chave de recuperação.
fn list(ctx, service_id) -> ServiceBackups
fn start_backup(ctx, service_id, stop, keep) -> Result<()> — Confere tudo o que dá para conferir na hora e dispara o backup em segundo plano.
fn run_backup(ctx, service_id, r, stop, keep) -> Result<(String, u64)>
fn start_restore(ctx, service_id, key) -> Result<()>
fn run_restore(ctx, service_id, r, key) -> Result<Vec<String>>
fn latest(ctx, service_id) -> Result<Option<BackupEntry>> — O backup mais recente do serviço no S3, se houver.
const HEAD_BYTES — Os primeiros bytes lidos de um backup para conferir a chave: cabe com folga o cabeçalho age (poucos…
fn opens_with_current_keys(ctx, service_id, key) -> Result<bool> — **Este servidor consegue abrir o backup `key`?** (com a identidade dele ou, durante uma…
fn fetch(ctx, service_id, key, dest) -> Result<()> — Baixa um backup do serviço para `dest` (confere que a chave é da pasta do serviço).
fn policy_set(ctx, service_id, policy) -> Result<ServiceBackups> — `Command::ServiceBackupPolicySet`: grava a política e devolve a listagem já com ela.
fn delete(ctx, service_id, key) -> Result<()>
(4 testes)

## rustploy-daemon/crates/daemon/src/features/databases/

### context.rs — O que a migração de banco precisa do resto do daemon.
struct MigrationContext { db, docker, secrets, deploy }

### env_switch.rs — Troca de uma env var de conexão (`DATABASE_URL`…) num projeto, com o valor antigo guardado para…
fn is_defined(db, project_id, key) -> Result<bool> — A chave já está definida no projeto ou em algum serviço dele?
fn switch(db, project_id, key, value) -> Result<Vec<EnvChange>> — Grava `value` (Plain) em todo lugar onde `key` existe; se em nenhum, no projeto.
fn remove_if_value(db, project_id, key, value) -> Result<usize> — Tira `key` do projeto e dos serviços **só onde o valor ainda é `value`** (Plain).
fn restore(db, project_id, changes) -> Result<()> — Desfaz [`switch`]: devolve o valor antigo (ou remove a chave criada).
(1 testes)

### managed_view.rs — Visão de um banco gerenciado: monta a connection URL como o projeto consumidor a enxerga.
fn host_for(svc, project_id) -> String — Como o projeto consumidor enxerga o servidor: o alias global (outro projeto) ou a chave do YAML (o…
fn to_view(svc, engine, r) -> ManagedDatabase

### migration.rs — Assistente de migração: banco antigo (serviço Compose do projeto) → database gerenciado de um…
fn new_record(req, project_id, env_var) -> Record
fn valid_source_db(name) -> bool — Nome de database de **origem**: vai para scripts shell/SQL, então só o conjunto seguro (o de…
fn step(state, rec, i, st, detail)
fn log(state, rec, text)
fn pipe_script(e) -> &'static str — Script `bash` do pipe dump|restore.
fn counts_plan(e, db) -> (String, String) — `(sh, stdin)` que imprime `tabela|contagem` do database `db` (um por linha, ordenado), pelo cliente…
struct Side { host, port, user, pass }
fn source_side(e, svc, host, env) -> Result<Side> — Credenciais de administração do banco **antigo**, das env vars resolvidas.
fn dest_image(server) -> Result<String> — Imagem (e tag) do servidor de destino: a mesma traz as ferramentas na versão certa.
fn image_version(image) -> Option<(u32, u32)> — Versão maior/menor de uma tag de imagem (`postgres:18` → (18, 0)); `None` se não der para ler…
fn source_image(svc) -> Option<String>
fn dependents(state, source, host, env_var) -> Result<Vec<Service>> — Serviços do projeto que usam o banco antigo: os rodando que referenciam a env var da conexão ou o…
fn docker_run_pipe(engine, image, network, origem, origem_db, destino, destino_db) -> Result<String>
fn run(state, rec) — Roda a migração inteira.
fn run_inner(state, rec, cur) -> Result<()>
fn undo(state, rec, source_stopped) -> Result<()> — Volta tudo: env var antiga, banco antigo de pé (se foi parado) e serviços parados de novo no ar.
const STEPS
(3 testes)

### mod.rs — Bancos de dados gerenciados: assistente de migração, acesso compartilhado e troca de variável de…

### shared_db.rs — Provisionamento de database + usuário dentro de um servidor de banco compartilhado, por motor, via…
enum Engine { Postgres, MySql, MariaDb, Mongo }
impl Engine
  fn from_kind(kind) -> Option<Self>
  fn default_env_var() -> &'static str — Nome da env var padrão da connection string no projeto consumidor.
  fn kind_id() -> &'static str — `product` que `crate::platform::connection` entende.
  fn admin_sh_pub() -> &'static str
  fn admin_sh() -> &'static str — Script `sh` que abre o cliente de administração (lê o SQL/JS do stdin).
fn validate_name(name) -> Result<()> — Nome de database/usuário: `[a-z][a-z0-9_]*`, até 32 chars (limite do usuário no MySQL).
fn generate_password() -> Result<String> — Senha aleatória alfanumérica (segura em SQL, JS e URL sem escapes).
fn create_script(e, name, pass, conn_limit, stmt_timeout_ms) -> String — Script de criação: database, usuário com acesso só a ele e limites.
fn alter_script(e, name, conn_limit, stmt_timeout_ms) -> Option<String> — Script de edição dos limites de um database que já existe (não toca nos dados).
fn drop_script(e, name) -> String — Script de remoção (**apaga os dados**).
fn wait_ready(e, container, tries) -> Result<()> — Espera o administrador do servidor responder.
fn exec(e, container, script) -> Result<String> — Roda `script` no cliente de administração dentro de `container`.
fn exec_sh(e, container, sh, script) -> Result<String> — Como [`exec`], com o comando `sh -c` escolhido por quem chama.
(4 testes)

## rustploy-daemon/crates/daemon/src/features/iac/

### context.rs — O que o manifesto e o pacote de serviço (export/import) precisam do resto do daemon.
struct IacContext { db, secrets, api, services, deploy }
impl IacContext
  fn public_base_url() -> String — URL pública do daemon, sem barra final (base do webhook de cada serviço).

### manifest.rs — Infra-as-Code: structs do manifesto declarativo (`rustploy.yml`).
struct ServiceManifest { name, description, source, port, host_port, tcp_ports, domain, tls, domains, env, env_comments, volumes, healthcheck, replicas, resources, command, args, product, shared }
struct SourceManifest { registry, git, compose, compose_ingress } — Origem do serviço: exatamente uma das três chaves deve estar presente.
struct GitManifest { url, branch, root_path, dockerfile, context, build_stage, submodules, watch_paths, username, credentials, provider }
struct HealthcheckManifest { kind, path, status, interval, timeout, retries, start_period }
struct ResourcesManifest { cpu_shares, mem }
impl ServiceManifest
  fn to_spec(project_id, provider_ids) -> ServiceSpec
  fn from_spec(svc, providers) -> Self
impl SourceManifest
  fn to_source(provider_ids) -> ServiceSource
  fn from_source(src, providers) -> Self
impl HealthcheckManifest
  fn to_healthcheck() -> Healthcheck
  fn from_healthcheck(hc) -> Option<Self>
impl ResourcesManifest
  fn to_limits() -> ResourceLimits
  fn from_limits(limits) -> Option<Self>
fn env_map_to_vars(map) -> Vec<EnvVar>
fn env_vars_to_map(vars) -> BTreeMap<String, String>
fn parse_volume(s) -> Option<VolumeMount> — `host:container` ou `host:container:ro`.
fn format_volume(v) -> String
fn parse_mem(s) -> Option<u64> — Aceita `1024`, `256k`, `256m`, `2g` (case-insensitive).
fn humanize_mem(bytes) -> String
fn default_hc_type() -> String
fn one() -> u32
fn is_one(n) -> bool
fn is_false(b) -> bool
fn is_zero_u64(n) -> bool
const API_VERSION, SECRET_PREFIX
(2 testes)

### mod.rs — Infraestrutura como código: manifesto de projeto/servidor e pacote de serviço (export/import).

### service_bundle.rs — Pacote de serviço: UM serviço (mais as variáveis do projeto que o usuário escolheu levar) num…
const BUNDLE_KIND — Valor de `kind` num pacote de serviço (o IaC do servidor não tem `kind`).
struct BundleOrigin { server, project, exported_at, daemon } — De onde o pacote saiu.
struct ServiceBundle { api_version, kind, origin, service, project_env } — O arquivo.
impl ServiceBundle
  fn from_service(svc, providers, project_env, include_values, origin) -> Result<Self, String> — Monta o pacote a partir de um serviço do banco.
  fn validate() -> Result<(), String> — Confere um pacote JÁ desserializado (o parse do YAML é de quem chama).
  fn project_env_vars() -> Vec<EnvVar> — Variáveis do projeto do pacote, já como `EnvVar` (para gravar no destino).
fn redact_values(map) — Todo valor `Plain` vira `${CHAVE}`; `secret:` passa intacto.
fn referenced_names(text, out) — Nomes de variáveis citados em `text` como `${NOME}`, `${NOME:-padrão}` ou `$NOME` (sintaxe de…
fn suggested_project_vars(spec, project_keys) -> BTreeSet<String> — Quais variáveis DO PROJETO este serviço provavelmente usa: as citadas como `${VAR}`/`$VAR` nos…
(6 testes)

### service_export.rs — `Command::ServiceExportPlan` e `Command::ServiceExport`: o lado de cá de copiar um serviço para…
fn load(state, service_id) -> Result<(Service, Project), RpResponse> — Carrega o serviço e o projeto dele, ou já a resposta de erro.
fn plan_var(key, value, suggested) -> PlanVar
fn plan(state, service_id) -> RpResponse — O que dá para levar: as variáveis do serviço (todas vão) e as do projeto (o usuário marca; as…
fn export(state, service_id, include_values, project_env_keys) -> RpResponse — Gera o pacote.

### service_import.rs — `Command::ServiceImport`: cria UM serviço novo a partir de um…
const MAX_YAML_BYTES — Um pacote maior que isto não é um pacote de serviço.
type Fail = (&'static str, String) — Erro de pedido: `(code, mensagem)` já no formato de `Response::err`.
fn warn_item(code, message) -> ImportWarning
struct Analysis { report, project, spec, project_env_writes, secrets_to_set } — Tudo o que a análise concluiu — o relatório e o necessário para aplicar.
fn is_placeholder(key, value) -> bool — `${CHAVE}` sob a PRÓPRIA chave é o marcador de "valor não exportado".
fn resolve_placeholders(map, provided) -> Vec<String> — Resolve os marcadores de `map` com `provided`; devolve as chaves sem valor.
fn secret_names(map) -> BTreeSet<String>
fn rename_compose_alias(content, old, new) -> String — Em um serviço Compose de banco/broker o nome do serviço interno é `rp_<nome>` (é o DNS da…
fn analyze(state, req) -> Result<Analysis, Fail>
fn apply(state, req, a) -> RpResponse — Grava o que a análise decidiu.
fn write_all(state, req, a) -> Result<(), RpResponse>
fn handle(state, req) -> RpResponse
const SECRET_PREFIX
(12 testes)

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

## rustploy-daemon/crates/daemon/src/features/notifications/

### calendar.rs — O lembrete como arquivo de calendário (`.ics`).
fn to_ics(reminder, now) -> String — Um evento com os mesmos avisos e a mesma repetição.
fn month_day(day) -> String — O dia 31 num mês curto: o calendário pularia o mês; o Rustploy usa o último dia.
fn offset_text(at) -> String
fn escape(text) -> String
fn fold_line(out, line) — Linhas de até 75 bytes: o resto continua na seguinte, com um espaço na frente (RFC 5545).
(1 testes)

### certificates.rs — Aviso de certificado TLS que não se renovou.
fn severity(not_before, not_after, renewal_failed, now) -> Option<NotificationSeverity> — `None`: está tudo bem, ou ainda há folga para as próximas tentativas.
fn hosts(routes) -> HashSet<String> — Os nomes que podem ter certificado.
fn report(ctx, certificates, failures, now) -> Result<()> — `certificates`: `(domínio, início, fim)` dos que estão em uso.
const DAY
(2 testes)

### context.rs — O que as notificações precisam do resto do daemon.
struct NotificationsContext { db, secrets, server_name }
impl NotificationsContext
  fn server_name(api_domain) -> String — O domínio da API ou, sem ele, o nome da máquina.
  fn language() -> NotificationLanguage — O idioma dos textos que o daemon escreve.
  fn smtp_server(email) -> Result<SmtpServer> — O servidor de e-mail gravado, com a senha aberta.

### delivery.rs — O carteiro: envia os e-mails da fila, um por destinatário, para um endereço errado não derrubar os…
fn retry_delay(attempts) -> Option<Duration> — Quanto esperar depois da tentativa de número `attempts` (a primeira é 1).
fn tick(ctx, now) -> Result<()> — Envia o que está na hora.
fn gave_up(ctx, delivery, reason, language, now) -> Result<()>
(1 testes)

### email_check.rs — O teste automático do e-mail: descobre hoje que a senha mudou, e não em novembro, quando o aviso…
const STATE_KEY — Chave de runtime (SQLite) em `daemon_settings`.
struct CheckState { last, counted_from, retry_at, alerted }
impl CheckState
  fn next_at(email) -> Option<DateTime<Utc>> — `None`: teste desligado ou ainda sem ponto de partida.
fn state(db) -> Result<CheckState>
fn save_state(db, state) -> Result<()>
fn restart(ctx, now) -> Result<()> — A configuração mudou: esquece o resultado anterior e conta a partir de agora.
fn record_manual(ctx, result, now) -> Result<()> — "Testar agora" na configuração gravada: vira o último resultado.
fn outcome(result, now) -> EmailCheckResult
fn tick(ctx, now) -> Result<()> — Roda o teste se chegou a hora.
fn alert(ctx, error, language, now) -> Result<()>
const SOURCE_ID

### email_settings.rs — O servidor de e-mail e os destinatários.
fn view(ctx) -> Result<EmailSettingsView>
fn to_infra(ctx, settings) -> Result<EmailInfra> — Une o que veio da tela ao gravado: senha ausente ou vazia mantém a gravada; sem usuário, sem senha.
fn save(ctx, settings, now) -> Result<EmailSettingsView>
fn clear(ctx, now) -> Result<EmailSettingsView>
fn test(ctx, draft, recipient_id, now) -> Result<()> — **Enviar teste**: com destinatário, manda um e-mail; sem, só conecta e faz login.
fn saved(ctx) -> Result<EmailInfra>
fn probe(ctx, email, recipient_id) -> Result<(), smtp::SmtpError> — O teste em si, usado pelo botão e pelo teste automático.
fn save_recipient(ctx, recipient) -> Result<EmailRecipient> — Cria (id vazio) ou altera um destinatário.
fn delete_recipient(ctx, id) -> Result<()> — Apaga o destinatário.

### mod.rs — Notificações: lembretes com data, avisos do próprio servidor e o e-mail que os leva.

### reminders.rs — Cadastro dos lembretes: criar, editar, apagar, "Resolvido" e a prévia.
fn list(ctx, now) -> Vec<ReminderView>
fn normalize(input) -> ReminderInput
fn find_template(infra, id, language) -> Option<NotificationTemplate>
fn template_of(infra, input, language) -> NotificationTemplate — O modelo do lembrete; um que sumiu por um commit externo cai no padrão, e o aviso sai mesmo assim.
fn check(ctx, input) -> Result<()> — Confere o cadastro inteiro, inclusive o que ele aponta.
fn check_future(reminder, now) -> Result<()> — Um cadastro cujos avisos já passaram todos nunca avisaria: melhor dizer agora.
fn create(ctx, input, now) -> Result<ReminderView>
fn update(ctx, id, input, now) -> Result<ReminderView>
fn calendar(ctx, id, now) -> Result<(String, String)> — O lembrete como `.ics`: o nome do arquivo e o conteúdo.
fn find_mut(infra, id) -> Result<&'a mut Reminder>
fn delete(ctx, id, now) -> Result<()>
fn mark_handled(ctx, id, due_at, now) -> Result<ReminderView> — "Resolvido": encerra o vencimento `due_at`.
fn preview(ctx, input, draft, now) -> Result<ReminderPreview> — As datas e o e-mail do **próximo aviso**, sem gravar.

### scheduler.rs — O laço das notificações: a cada 30 segundos vê os lembretes, o teste do e-mail e a fila.
const HISTORY_DAYS — Quanto tempo uma notificação já lida fica no histórico.
fn run(ctx)
fn mail_loop(ctx)
fn ticker() -> tokio::time::Interval
fn tick(ctx, now) -> Result<()> — Gera os avisos devidos.
fn fire(ctx, infra, reminder, alert, now) -> Result<()>
fn emails(ctx, infra, reminder, alert, now) -> Vec<NewDelivery> — Um e-mail por destinatário, já montado.
const TICK_SECS

### template.rs — Monta o e-mail a partir de um modelo com `{{variavel}}`.
fn default_template(language) -> NotificationTemplate — O modelo que vem no binário.
fn pieces(text) -> Vec<Result<&str, &str>> — Percorre o texto e entrega cada pedaço: `Ok(literal)` ou `Err(nome da variável)`.
fn used_variables(template) -> Vec<&str> — As variáveis usadas no assunto e no corpo.
fn validate(template) -> Result<(), String> — Confere o modelo antes de gravar.
fn missing_variables(template, reminder) -> Vec<String> — As variáveis do modelo que o lembrete não preenche.
fn fill(text, values) -> String
fn days_left_text(due, now, language) -> String — "faltam 30 dias", "faltam 2 horas", "vence hoje", "venceu há 2 dias".
fn days_left(due, now) -> i64
fn date_text(due, language) -> String
fn capitalized(text) -> String
fn escape(text) -> String
fn render(template, reminder, due, now, server_name, language) -> NewDelivery — O e-mail de um aviso, exatamente como será enviado (`recipient` fica para quem chama).
fn test_message(server_name, language) -> NewDelivery — O e-mail de teste de Settings → E-mail.
struct Message { title, deadline, body, link, open_link, footer } — A moldura comum às duas versões.
impl Message<'_>
  fn text() -> String
  fn html() -> String — Estilo embutido em cada elemento: programas de e-mail descartam `<style>`.
(4 testes)

### templates.rs — Cadastro dos modelos de e-mail.
fn list(ctx) -> Vec<NotificationTemplate>
fn save(ctx, template) -> Result<NotificationTemplate> — Cria (id vazio) ou altera um modelo.
fn delete(ctx, id) -> Result<()>

### tests.rs — O caminho inteiro sem rede de verdade e sem esperar 11 meses: o "agora" é passado a cada passo e o…
fn context() -> NotificationsContext
fn utc(text) -> DateTime<Utc>
fn vps(recipients) -> ReminderInput
fn configure_email(ctx, port) — Grava direto na infra: o cadastro recusa usuário e senha sem TLS, e o servidor de mentira não tem…
fn recipient(ctx, address) -> String
fn all(ctx) -> Vec<Notification>
testes: servidor_sem_cadastro_nao_ganha_nada, aviso_sai_uma_vez_e_some_quando_lido, ja_renovei_cancela_o_email_que_esperava_e_vale_o_proximo_ano, servidor_de_email_fora_do_ar_chega_um_e_so_um, recusa_definitiva_para_na_hora_avisa_no_app_e_da_para_reenviar, teste_automatico_avisa_da_senha_uma_vez_e_some_quando_volta, teste_automatico_sem_resposta_tenta_de_novo_antes_de_avisar, certificado_avisa_uma_vez_e_some_ao_renovar, cadastro_recusa_o_que_falharia_no_dia, editar_a_data_recomeca_e_editar_o_texto_nao, senha_cifrada_mantida_e_nunca_devolvida, historico_lido_e_podado_e_o_nao_lido_fica

## rustploy-daemon/crates/daemon/src/features/observability/

### container_logs.rs — Streaming dos logs dos containers gerenciados para o event bus, reconectando e encerrando streams…
fn stream_loop(docker, db, bus)
fn stream_container(docker, container_id, service_id, bus) — Transmite os logs de um container para o event bus até o stream acabar, ou até ficar parado por…
fn register_exec(docker, service_id, container_id) — Anota no armazenamento a que deploy e a que imagem pertence a execução (um `inspect_container`…
fn last_persisted(service_id, container_id) -> Option<DateTime<Utc>> — Último instante já gravado desse container (se o armazenamento está ligado).
struct Stamper { prev, repeats } — Dá a cada linha de um stream um instante **único e determinístico**.
impl Stamper
  fn stamp(real) -> DateTime<Utc>
fn split_timestamp(raw) -> (DateTime<Utc>, &str) — Separa o prefixo de instante que o Docker põe com `timestamps: true` (`2026-…Z texto`).
fn publish_log(bus, stamper, service_id, container_id, is_stderr, bytes) — Uma saída do Docker pode trazer várias linhas: cada uma é gravada e publicada separadamente.
fn capture_final(docker, service_id, container_id) — Lê o que um container ainda tem e o grava, **antes** de ele ser removido (troca no deploy, rollback…
const STREAM_IDLE_TIMEOUT
(2 testes)

### context.rs — O que o watchdog precisa do resto do daemon.
struct WatchdogContext { db, docker, bus, deploy_queue }

### metrics.rs — Coleta periódica de métricas de CPU/memória/disco do host e por container, publicadas no event bus.
fn collect_loop(docker, db, bus, interval_secs)
fn collect_system_metrics(sys, disks) -> SystemMetricsPoint
fn collect_container_metrics(docker, container_id, service_id, _prev_cpu) -> anyhow::Result<ContainerMetricsPoint>

### mod.rs — Observabilidade: watchdog dos serviços, métricas do host e transmissão de logs de container.

### watchdog.rs — Watchdog dos serviços no ar: checa se o container roda e passa no healthcheck, reinicia com limite…
struct ServiceState { last_check, consecutive_failures, restart_attempts }
fn watchdog_loop(state) — Laço do watchdog: a cada tick, para cada serviço no ar, confere se o container roda e passa no…
fn try_restart(state, svc, container_id, svc_state) — Tenta religar o container de um serviço caído, até `MAX_RESTART_ATTEMPTS`; se o container foi…
fn is_not_found_error(e) -> bool
fn trigger_redeploy(state, svc)
fn run_healthcheck(hc, container_id, docker, port, timeout) -> bool
fn get_container_ip(docker, container_id) -> Option<String>
fn container_is_running(docker, container_id) -> bool
fn mark_service(db, bus, service_id, status, container_id)
const BASE_TICK, MAX_RESTART_ATTEMPTS, RESTART_WAIT

## rustploy-daemon/crates/daemon/src/features/remote_network/

### allowlist.rs — O que pode atravessar um `RemoteRpc`.
fn check(command) -> Result<(), &'static str> — `Ok` se `command` pode rodar num servidor remoto; senão, por quê.
(3 testes)

### client.rs — O cliente daemon → daemon: `POST /api/rpc` de outro rustploy, com o token dele.
const MAX_RESPONSE_BYTES — Maior corpo de resposta aceito do remoto (um `ProjectList` grande cabe com folga).
enum RemoteCallError { Unreachable, Unauthorized, Rejected, Protocol } — Por que uma chamada ao remoto falhou — cada caso tem uma correção diferente na tela.
impl RemoteCallError
  fn code() -> &'static str
  fn message() -> String
struct RemoteClient { base_url, token, http } — Um remoto pronto para chamar.
impl RemoteClient
  fn new(base_url, token) -> Result<Self, String> — `base_url` = `https://host:porta` (sem barra final).
  fn rpc(command) -> Result<Response, RemoteCallError> — Manda um `Command` e lê a `Response`.
fn first_line(text, max) -> String — A primeira linha de um texto, cortada em `max` caracteres.
fn short_error(e) -> String — O erro do reqwest sem a URL inteira (que não tem segredo, mas polui) e curto.
const CONNECT_TIMEOUT, CALL_TIMEOUT
impl std::fmt::Debug for RemoteClient

### env_import.rs — "Importar de outro servidor" (`RemoteEnvImportPlan` / `RemoteEnvImport`): as variáveis e os secrets…
struct Source { project_id, service_id, variables, secrets } — O que a origem tem: as variáveis e, por secret, de que escopo dela ele sai.
fn remote_id(location) -> Result<String, RemoteError>
fn check_destination(location) -> Result<(), RemoteError>
fn secret_names(ctx, server, project_id, service_id) -> Result<BTreeSet<String>, RemoteError>
fn read_source(ctx, location) -> Result<Source, RemoteError>
fn read_destination(ctx, location) — As variáveis e os nomes de secret que o destino (daqui) já tem, no escopo exato dele.
fn here(existing, var) -> RemoteEnvHere
fn plan(ctx, source, destination) -> Result<RemoteEnvImportPlan, RemoteError>
fn item(kind, name, outcome, error) -> RemoteEnvImportItem
fn import(ctx, source, destination, variables, secrets, on_exists)

### links.rs — Remote links: os endereços que um serviço remoto oferece, a prévia do que o link entrega e as…
fn server_host(server) -> String — O host do endereço do servidor (`rustploy-2.exemplo.com:9797` → `rustploy-2.exemplo.com`).
fn endpoint_options(server, service) -> Vec<RemoteEndpoint> — Os endereços que o serviço remoto oferece, na ordem de preferência: domínio HTTPS, domínio HTTP (em…
fn env_preview(link) -> Vec<RemoteLinkEnvPreview> — As variáveis que o link entrega, com o valor quando não é secret.
type SecretEnv = (String, String) — `(nome da variável, nome do secret local)` da chave de um link.
fn materialize(link) — As variáveis em claro de um link e, à parte, `(nome da variável, nome do secret local)` da chave…
fn validate(link, allow_plain) -> Result<(), RemoteError> — Confere um link antes de gravar.
fn remote_call(server, client, command) -> Result<Response, RemoteError>
fn plan(ctx, local_service, remote_server_id, remote_project_id, remote_service_id, endpoint, env_prefix, env_names, secret_name) -> Result<RemoteLinkPlan, RemoteError> — A prévia de `RemoteLinkSet` (sem gravar).
fn with_link(spec, link) -> crate::domain::ServiceSpec — O spec com o link gravado (troca o que já existia para o mesmo serviço remoto).
(4 testes)

### mod.rs — **Rede de servidores**: este daemon conhece outros rustploy (cadastro cifrado em `remotes.yml`)…
struct RemoteNetworkContext { db, secrets, own_address } — O que a rede de servidores precisa do resto do daemon.
struct RemoteError { code, message } — Um erro com o código da API (`Response::Err`) e a mensagem para a tela.
impl RemoteError
  fn new(code, message) -> Self
  fn new_owned(code, message) -> Self
  fn into_response() -> Response

### registry.rs — O cadastro dos servidores remotos (`remotes.yml`): salvar, testar, remover e abrir um cliente.
struct RemoteAccess { address, token } — O token de conexão do remoto já decodificado (a borda `api` decodifica `base64(host:porta::token)`).
fn list(ctx) -> Vec<RemoteServer> — Os servidores cadastrados, sem credencial, na ordem de cadastro.
fn client_for(ctx, remote_server_id) — Um servidor cadastrado e um cliente pronto para ele.
struct Probe { status, daemon_version, secrets_public_key, error } — O que uma verificação descobriu.
fn probe(client) -> Probe — Fala com o remoto: `DaemonStatus` confere alcance e token; `SecretsPublicKey` confere se ele…
fn apply_probe(server, probe)
fn default_name(address) -> String — O nome padrão: o host do endereço (`rustploy-2.exemplo.com:9797` → `rustploy-2.exemplo.com`).
fn valid_name(name) -> Result<String, RemoteError>
fn save(ctx, id, name, access, scheme) -> Result<RemoteServer, RemoteError> — Cadastra ou atualiza.
fn delete(ctx, remote_server_id) -> Result<(), RemoteError> — Remove o cadastro (o remoto não é tocado).
fn test(ctx, remote_server_id) -> Result<RemoteServer, RemoteError> — Verifica de novo e grava o resultado.
(1 testes)

### secret_transfer.rs — `RemoteSecretCopy`: um secret de um servidor para outro **sem o valor passar por cliente nenhum**.
enum Side { Local, Remote } — Uma ponta da cópia: este daemon ou um remoto cadastrado.
impl Side
  fn open(ctx, location) -> Result<Self, RemoteError>
  fn label() -> String
  fn call(command) -> Result<Response, RemoteError>
fn scope_of(location) -> Scope<'_>
fn service_of(location) -> Option<String>
struct Stamp { length, fingerprint } — Metadados de um valor numa ponta: tamanho e impressão digital.
fn copy(ctx, source, destination, name, destination_name, generate_if_missing, kind, on_exists)

### service_secrets.rs — `RemoteServiceSecretsCopy`: o "Exportar para cá" leva junto os secrets que o serviço remoto usa.
fn referenced_secrets(service) -> Vec<String> — Os nomes de secret que o serviço usa: env `secret:NOME` e a chave dos remote links dele.
fn remote_call(ctx, remote_server_id, command) -> Result<Response, RemoteError>
fn copy(ctx, remote_server_id, remote_service_id, project_id, on_exists)

## rustploy-daemon/crates/daemon/src/features/service_data/

### compose_volumes.rs — O que um arquivo Compose diz sobre volumes: quais a stack monta, onde, e quais são **externos**…
struct ComposeVolumeUse { volume_name, container_path, compose_service, external } — Um volume nomeado que a stack monta.
fn declared_volumes(doc, compose_project) -> BTreeMap<String, (String, bool)> — Uma declaração do topo `volumes:`: o nome real e se é externo.
fn compose_volume_uses(content, compose_project) -> Vec<ComposeVolumeUse> — Os volumes nomeados que a stack monta.
fn external_volume_names(content, compose_project) -> Vec<String> — Os nomes dos volumes **externos** que a stack usa (montados ou só declarados).
fn key_for(volume_name) -> String — A chave do volume no arquivo, derivada do nome real: só letras, dígitos, `_` e `-`.
fn insert_external_volume(content, volume_name) -> Result<(String, String), String> — Insere a declaração `external` de um volume que já existe no texto do Compose, sem reformatar o…
(2 testes)

### database.rs — Dump lógico de banco (Postgres, MySQL/MariaDB, MongoDB), feito **dentro do container do próprio…
struct DbTarget { engine, container, db } — Um banco que sabemos despejar e restaurar.
fn engine_of(svc) -> Option<Engine> — O motor do serviço, se for um que despejamos (e não um servidor compartilhado).
fn db_name_script(e) -> &'static str — Script `sh` que imprime o nome do database (lido das env vars do container).
fn dump_script(e) -> &'static str — `sh -c` que escreve o dump no stdout.
fn restore_script(e) -> &'static str — `sh -c` que lê o dump do stdin e o aplica, substituindo o conteúdo do database.
fn target(docker, svc) -> Result<DbTarget> — Motor do container do serviço, ou a causa de não dar (serviço parado…).
fn dump_to(t, out) -> Result<()> — Despeja o database em `out`.
fn restore_from(t, from) -> Result<()> — Restaura o dump `from` no database.
fn counts(t) -> Result<Option<String>> — `tabela|contagem` por linha; `None` para MongoDB (a instância inteira, sem conferência).
fn version_of(svc) -> Option<String> — Imagem do servidor (`postgres:18`), se o compose a declara.
fn compatible(dest_engine, dest_image, src_engine, src_image) -> Result<()> — O destino aceita um dump vindo de `origem`? Motor igual e versão igual ou mais nova.
fn diff_counts(before, after) -> Vec<String> — Diferenças entre as contagens `tabela|n` gravadas e as de agora (vazio = igual).
(4 testes)

### hot_postgres.rs — Cópia **no ar** do volume de um Postgres compartilhado (`pg_basebackup`).
struct HotCopy { container, volume, data_dir }
fn relative_data_dir(pgdata, mount) -> Option<String> — `PGDATA` relativo ao ponto de montagem do volume; `None` se não estiver dentro dele.
fn plan(docker, svc, volume) -> Option<HotCopy> — O servidor é um Postgres compartilhado no ar cujo `PGDATA` está no volume `volume`?
fn script(data_dir) -> String — Script (como usuário `postgres`): copia para uma pasta temporária e devolve o tar no stdout.
fn copy_to(h, out) -> Result<()>
(2 testes)

### mod.rs — Exportar e importar os **dados** de um serviço (volumes).
const HELPER_IMAGE — Imagem descartável que monta o volume só para ler/gravar o tar.
fn is_running(status) -> bool
fn plan(state, service_id) -> RpResponse — `Command::ServiceDataPlan`: o que um export levaria.

### pack.rs — O pacote `.rpdata`: um tar aberto com `manifest.json` **primeiro**, depois `parts/<arquivo>`, um…
struct ManifestPart { name, file, size, sha256, kind, engine, version, counts }
fn kind_volume() -> String
struct Manifest { format, rustploy_version, service_name, created_at, parts }
struct StagedPart { name, path, kind, engine, version, counts } — Uma parte já tirada do volume, esperando entrar no pacote.
impl StagedPart
  fn volume(name, path) -> Self
fn hash_file(path) -> Result<(String, u64)> — SHA-256 e tamanho de um arquivo, lendo em blocos.
fn write_pack(service_name, staged, out) -> Result<Manifest> — Monta o pacote em `out`.
fn read_manifest(pack) -> Result<Manifest> — Lê só o manifesto (primeira entrada), sem extrair nada.
fn extract_verified(pack, dest) -> Result<Manifest> — Extrai as partes do pacote para `dest` (arquivos `dest/<file>`), conferindo SHA-256 e tamanho de…
const FORMAT, MANIFEST, MAX_MANIFEST
(4 testes)

### parts.rs — Quais volumes pertencem a um serviço.
enum Source { Database, Named, Bind }
struct Part { name, source }
const BIND_DENYLIST — Caminhos do servidor que nunca entram, mesmo se o serviço os montar: o estado do próprio Rustploy e…
fn bind_allowed(path) -> bool — `path` pode virar parte de um pacote? Só absoluto, nunca `/`, `..`, nem dentro/acima da denylist.
fn logical_name(compose_project, volume) -> String — Nome lógico de um volume da stack: tira o prefixo `<projeto>_`.
fn bind_name(container_path) -> String — Nome lógico de um bind: `bind:<destino no container>`.
fn synthesize(svc, name) -> Option<Part> — Uma parte de **volume** que o pacote traz e o serviço ainda não tem (servidor recém-recuperado: o…
fn resolve(docker, svc) -> Result<Vec<Part>> — As partes do serviço, em ordem estável (por nome lógico).
fn named_volumes(svc) -> Result<Vec<String>> — Os **volumes nomeados** do serviço (os da stack Compose e os que o spec monta por nome), sem pastas…
fn borrowed_volumes(svc) -> Vec<String> — Os volumes **emprestados** de uma stack Compose: os declarados com `external: true` (já existiam; a…
const SERVICE_LABEL — Etiqueta que o Rustploy põe nos volumes que ele mesmo cria: o **ID do serviço** dono do volume.
fn list_project_volumes(project, service_id) -> Result<Vec<String>> — Os volumes da stack, **só por etiqueta** (nunca por semelhança de nome): os que o Compose etiquetou…
fn mounted_by_stack(project) -> Result<Vec<String>> — Volumes nomeados montados pelos containers da stack (parados também: `ps -a`).
fn engine_lines(args) -> Result<Vec<String>> — Roda o CLI do motor e devolve as linhas não vazias da saída.
fn volume_ls(filter) -> Result<Vec<String>>
fn create_stack_volume(service_id, project, logical) — Cria o volume `<projeto>_<nome>` de uma stack Compose com o **ID do serviço** ([`SERVICE_LABEL`]) e…
(5 testes)

### stream.rs — Roda um comando do motor ligando o stdin/stdout a **arquivos por cópia explícita** (pipes), em vez…
fn run(cmd, stdin_from, stdout_to) -> Result<()> — Executa `cmd`.

### transfer.rs — Mover os bytes: tirar o tar de cada volume (exportar) e devolvê-los (importar), com rede de…
struct Busy(String) — Trava de "exportando/importando": solta ao sair de escopo.
impl Busy
  fn take(service_id) -> Result<Self>
struct Workdir(PathBuf) — Pasta de trabalho (apagada ao final) dentro da pasta de dados do daemon.
impl Workdir
  fn create(state) -> Result<Self>
  fn path() -> &Path
fn mount_arg(source, ro) -> String
fn read_part(source, out) -> Result<()> — Lê a parte para `out`: tar do volume ou dump do banco.
fn write_part(source, from) -> Result<()> — Substitui o conteúdo da parte pelo arquivo `from`.
fn tar_out(source, out) -> Result<()> — Grava em `out` o tar do conteúdo do volume.
fn tar_in(source, from) -> Result<()> — Esvazia o volume e extrai o tar `from` nele.
fn stop_service(state, service_id) -> Result<()>
fn start_service(state, service_id) — Religa (um deploy novo, como o "Iniciar" de sempre).
fn load(state, service_id) -> Result<crate::domain::Service>
struct Exported { _workdir, file, filename }
fn export(state, service_id, stop, encrypt) -> Result<Exported> — Gera o pacote do serviço.
fn stage_all(svc, found, hot, dir) -> Result<Vec<StagedPart>>
struct ImportReport { parts, applied, service_was_running, checks }
fn match_parts(manifest, found, dest_image) — Partes do pacote × partes do serviço: devolve a lista a substituir, ou a causa da recusa.
fn import(state, service_id, pack_file, confirm) -> Result<ImportReport> — Importa o pacote em `pack_file`.
fn import_with(state, service_id, pack_file, confirm, precreate) -> Result<ImportReport> — Como [`import`].
fn apply(plan, incoming, work) — Substitui as partes uma a uma.
const BUSY
impl Drop for Busy
impl Drop for Workdir
(4 testes)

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
fn adopt_repo_id(state, stored, saved) — Referencia por ID o repositório que acabou de ser escolhido: serviço novo, ou URL trocada.

### update.rs — `Command::ServiceUpdate`: grava um ServiceSpec novo (porta externa, TLS dos domínios, firewall) sem…
fn handle(state, id, spec) -> RpResponse
fn keep_renamed_repo(state, stored, incoming) — Formulário aberto antes de um rename: a URL que chega é o nome antigo do mesmo repositório.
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

## rustploy-daemon/crates/daemon/src/features/state_git/

### git.rs — Invólucro fino do binário `git` do sistema (decisão da R9.0: nada de `git2`/`reqwest`).
struct Auth { username, token } — Credencial HTTPS (usuário + token) para falar com o remoto.
struct CommitInfo { sha, at, subject }
fn available() -> bool — O `git` existe e responde? Resultado guardado: o snapshot pergunta isto a cada atualização, e…
fn redact(text, auth) -> String — Troca o token (e a sua forma em base64, que é o que vai no cabeçalho) por `***`.
fn command(dir, auth) -> Command
fn run(dir, args, auth) -> Result<String> — Roda `git <args>` em `dir` e devolve o stdout.
fn validate_remote(url) -> Result<()> — Remoto aceito: `https://` sem credencial embutida, ou `file://`/caminho absoluto (cópia local e…
fn strip_userinfo(url) -> String — Para mensagens de erro: nunca ecoa `usuario:senha@`.
fn ensure_repo(dir, branch, remote) -> Result<()> — Garante o repositório em `dir`: `git init`, branch certa, `.gitignore` e o remote `origin`.
fn head(dir) -> Result<Option<CommitInfo>> — O último commit, ou `None` se o repositório ainda não tem nenhum.
fn commit_all(dir, message) -> Result<Option<CommitInfo>> — `git add -A` e, se houver diferença, um commit.
fn push(dir, branch, auth) -> Result<()> — `git push origin <branch>`.
fn run_bytes(dir, args) -> Result<Vec<u8>> — Como [`run`], mas devolve os **bytes** do stdout (conteúdo de arquivo: não pode passar por UTF-8…
fn fetch(dir, branch, auth) -> Result<bool> — `git fetch` da branch para `refs/remotes/origin/<branch>`.
fn remote_head(dir, branch) -> Option<String> — O commit em `refs/remotes/origin/<branch>`, se existir.
fn ahead_behind(dir, branch) -> Result<(usize, usize)> — `(à frente, atrás)`: commits locais que o remoto não tem, e commits do remoto que o local não tem.
fn shares_history(dir, branch) -> bool — O histórico local e o de `refs/remotes/origin/<branch>` têm um ancestral comum? `false` também…
fn is_clean(dir) -> Result<bool> — Não há nada por commitar nem arquivo novo/alterado/apagado (fora o que o `.gitignore` esconde)?
fn files_at(dir, rev, keep) — Os arquivos do commit `rev`, **sem fazer checkout**: `caminho → bytes`.
fn backup_branch(dir, name, rev) -> Result<()> — `git branch <nome> <rev>`: guarda um commit (ex.: o histórico local que vai ser descartado).
fn push_backup_ref(dir, sha, name, auth) -> Result<()> — Copia `sha` para a branch `refs/heads/<name>` **do remoto** (um backup ao lado do que vai ser…
fn push_force_with_lease(dir, branch, expected, auth) -> Result<()> — `push --force-with-lease`: sobrescreve a branch do remoto **só se ela ainda estiver em `expected`**…
fn reset_hard(dir, rev) -> Result<()> — Move a branch e a árvore de trabalho para `rev` (o estado já foi gravado, byte a byte igual).
const GITIGNORE
(7 testes)

### mod.rs — Sincronização do estado de infra com um repositório git (Fase 6 do plano…
const DEFAULT_FETCH_EVERY — Padrão do `fetch` nos testes (em produção vem de `[state_git] fetch_interval_secs`).
enum Mode { Off, Commit, Sync }
impl Mode
  fn as_str() -> &'static str
  fn parse(s) -> Option<Self>
struct Settings { mode, remote, branch, provider_id }
enum StateGitError { Plaintext, Invalid, Other }
enum Applied { Yes, Later, No } — O que aconteceu ao tentar aplicar um commit vindo de fora.
enum Reconciled { Push, Done }
struct RetryLater — O pull precisa esperar: há mudança local ainda não commitada.
struct GitStuck(String) — O estado foi aplicado, mas o `git reset` que alinha o repositório falhou.
struct Runtime { paused, incoming_error, last_fetch_at, ahead, behind, last_commit, last_push_ok, last_push_at, last_error, blocked, needs_push }
struct StateGit { db, secrets, rt, wake, cycle_lock, debounce, fetch_every, after_restore, hold_restore }
fn fingerprint(project, scope, what) -> String
fn blocking(state, allow) -> Vec<Finding> — Achados que **impedem** o commit: as certezas sempre, e as suspeitas que o usuário não liberou.
fn validate_incoming(root, new, allow, secrets, require_clean) -> anyhow::Result<()> — Valida uma árvore vinda de fora ANTES de aplicar qualquer coisa (R6, itens 1 e 2): sem valor em…
fn decifra_provider(secrets, name, v) -> anyhow::Result<()>
struct RemovedItem { id, kind, name, project, compose_project }
struct StateDiff { removed, spec_changed }
fn diff_states(old, new) -> StateDiff — O que um `pull` mudou de relevante para quem opera: o que sumiu e o que precisa de redeploy.
fn has_user_data(state) -> bool — Há algo que a pessoa cadastrou aqui? Só um servidor sem nada pode ser coberto pelo repositório.
fn subject(paths, state) -> String — Assunto do commit a partir dos arquivos alterados (nomes legíveis, não ids).
impl StateGit
  fn new(db, secrets) -> Arc<Self>
  fn with_debounce(db, secrets, debounce) -> Arc<Self>
  fn with_intervals(db, secrets, debounce, fetch_every) -> Arc<Self>
  fn set_hold_restore(hold) — Define o que fazer depois de uma restauração (uma vez só, no bootstrap).
  fn set_after_restore(f)
  fn settings() -> anyhow::Result<Settings>
  fn allow_set() -> anyhow::Result<BTreeSet<String>>
  fn allowed() -> BTreeSet<String> — As suspeitas que o usuário liberou (fingerprints), para marcar a lista do `InfraAudit`.
  fn fingerprint(project, scope, what) -> String
  fn set_allowed(project, scope, what, allowed) -> Result<(), StateGitError> — Libera (ou desfaz) uma **suspeita** da auditoria.
  fn status() -> anyhow::Result<StateGitStatus>
  fn configure(mode, remote, branch, provider_id) -> Result<StateGitStatus, StateGitError> — Liga/desliga/configura.
  fn refuse_unrelated_history(remote, branch, provider_id) -> Result<(), StateGitError> — Recusa ligar o `sync` num servidor que **já tem estado** apontando para um repositório que **já tem…
  fn restore_if_virgin() -> anyhow::Result<()> — **Restauração num servidor limpo (Fase 8).** Só age quando o servidor é virgem: nenhum projeto e…
  fn sync_now() -> Result<StateGitStatus, StateGitError> — "Sincronizar agora": commit pendente e, em `sync`, push.
  fn cycle(force_push) — Um ciclo: audita, commita (se houver diff) e, em `sync`, envia.
  fn commit_local(s) -> anyhow::Result<bool> — Commit do que há de local: dentro do lock de escrita, para o `git` só ver o diretório entre…
  fn cycle_inner(force_push) -> anyhow::Result<()>
  fn reconcile(s) -> anyhow::Result<Reconciled> — `fetch` + comparação dos históricos.
  fn apply_incoming(sha, force) -> Applied — Aplica o que chegou por fora: lê a árvore do commit **sem checkout**, valida tudo e grava como uma…
  fn record_marks(sha, old, new) -> anyhow::Result<()> — Registra o que o `pull` deixou para decisão humana: o que **sumiu** (nunca apagamos container nem…
  fn resume() -> Result<StateGitStatus, StateGitError> — Retomar depois de resolver o histórico no repositório: tira a pausa e reavalia.
  fn resolve(choice) -> Result<StateGitStatus, StateGitError> — Resolve um histórico divergido **sem terminal**, descartando um dos lados — com cópia de segurança…
  fn dismiss_removal(id) -> Result<(), StateGitError> — Esquece uma marca de "removido no git" (a pessoa decidiu manter o que ainda roda, ou já limpou).
  fn auth_for(s) -> anyhow::Result<Option<Auth>> — Resolve a credencial do remoto: `https://` usa o token do provider; `file://` não usa nada.
  fn push(s)
  fn spawn() — O worker: acorda a cada mudança do estado (com debounce), a cada "sincronizar agora" e…
const KEY_MODE, KEY_REMOTE, KEY_BRANCH, KEY_PROVIDER, KEY_ALLOW, DEFAULT_BRANCH, DEBOUNCE
(29 testes)

## rustploy-daemon/crates/daemon/src/features/templates/

### mod.rs — Catálogo de templates de aplicações (formato Dokploy), lido dos blueprints em…
struct Template { id, name, description, logo, default_port, compose, variables, env, domains, mounts }
struct Var { key, raw }
struct Kv { key, raw }
struct Domain { service_name, port, host, path }
struct Mount { file_path, content }
fn all() -> &'static [Template]
fn find(id) -> Option<&'static Template>
fn filtered(search) -> Vec<&'static Template> — Templates cujo nome/descrição/id batem com o termo de busca, ordenados por nome.
fn editable_vars(t) -> Vec<&'static Var> — Variáveis que o usuário edita no wizard: as que são um domínio (`${domain}`).
struct Rendered { compose, env, domain, port, mounts }
fn render(t, user) -> Rendered — Resolve as variáveis (usando `user` para as editáveis) e devolve o compose + env + domínio prontos.
fn resolve_vars(t, user, rng) -> BTreeMap<String, String> — Resolve o mapa `variable -> valor`, semeando com os valores do usuário.
fn try_resolve(raw, resolved, rng) -> Option<String> — Tenta resolver um valor bruto; devolve `None` se depender de uma referência ainda não resolvida…
fn single_token(s) -> Option<&str> — `${x}` (e só isso, sem texto ao redor) → `Some("x")`.
fn all_refs_available(s, resolved) -> bool — Toda referência `${k}` de `s` a uma variável (não-gerador) já está resolvida? Geradores que apontam…
enum Unknown { Drop, Keep } — O que fazer com um `${...}` que não é variável resolvida nem gerador.
fn substitute(s, resolved, rng) -> String — Substitui todos os `${...}` de `s`: variável resolvida → valor; gerador → valor gerado…
fn substitute_mode(s, resolved, rng, unknown) -> String
fn tokens(s) -> impl Iterator<Item = &str> — Itera os miolos de todos os `${...}` em `s`.
enum Gen { Domain, Password, Base64, Jwt, Hash, Email, Username, Uuid, Timestamp, Timestamps, Timezone, JwtSigned }
fn parse_gen(inner) -> Option<Gen<'_>> — Interpreta um miolo de token (`"password:32"`, `"domain"`, …) como gerador.
impl Gen<'_>
  fn refs_available(resolved) -> bool — As variáveis referenciadas pelo gerador já estão resolvidas? Só `${jwt:<segredo>:<payload>}`…
  fn generate(rng, resolved) -> String
fn jwt_hs256(secret, payload_json) -> String — JWS compacto `header.payload.assinatura` em HS256.
struct Rng { state }
impl Rng
  fn new() -> Self
  fn next_u64() -> u64
  fn bytes(n) -> Vec<u8>
  fn hex(n) -> String
  fn uuid_v4() -> String — UUID v4 (bits de versão/variante fixados) — `POOLER_TENANT_ID` e afins.
  fn password(n) -> String
fn base64(data) -> String — Base64 padrão (com padding), sem dependência externa.
fn base64_url(data) -> String — Base64url **sem** padding (RFC 4648 §5) — o alfabeto que o JWS exige.
fn base64_with(data, table, pad) -> String
impl std::fmt::Debug for Template
(6 testes)

## rustploy-daemon/crates/daemon/src/features/update/

### apply.rs — `ApplyUpdate`: baixa o pacote assinado e o entrega ao helper root `rustployd-update`.
const HELPER_SOCKET — Onde o helper escuta (`rustployd-update.socket`).
const UPDATES_DIR — Único diretório de onde o helper aceita um `.deb`; o daemon escreve aqui.
const OUTCOME_FILE — Resultado da última instalação, gravado pelo helper (legível por todos).
const DOWNLOAD_HOSTS — Os arquivos de uma release do GitHub saem de github.com e redirecionam para…
const SNAPSHOTS_KEPT — Quantos snapshots do banco ficam (os mais recentes).
const STALE_IN_PROGRESS_SECS — Um "instalando" mais velho que isto é resto de um helper que morreu, não uma instalação viva.
struct HelperPaths { socket, updates_dir, outcome_file }
struct ApplyState { stage, target_version, message, started_unix, finished_at }
impl ApplyState
  fn idle() -> Self
struct UpdateApplier { paths, allow_agent_apply, state }
struct ApplyPlan { release, repo, db, snapshots_dir, current_version } — Tudo de que a tarefa de fundo precisa (ela sobrevive ao handler que a disparou).
fn now_unix() -> u64
impl UpdateApplier
  fn new(config) -> Self
  fn with_paths(config, paths) -> Self
  fn allow_agent_apply() -> bool — `[update] allow_agent_apply`: se o agente MCP pode pedir `ApplyUpdate`/`UpdateRollback`.
  fn is_helper_available() -> bool — O helper existe nesta máquina? (Sem systemd ou instalação por `cargo`, o socket não existe.)
  fn try_begin(target_version) -> Result<(), String> — Marca o início de uma tentativa.
  fn set(stage, message)
  fn status(running_version) -> UpdateProgress — O que a UI mostra: o passo em memória e, depois do reinício (ou quando o helper já terminou), o que…
  fn run(plan) — Roda a atualização inteira em segundo plano; qualquer erro vira `Failed` com a causa.
  fn run_steps(plan) -> Result<(), String>
  fn rollback() -> Result<(), String> — `UpdateRollback`: pede ao helper que restaure os binários do último backup.
const APP_INSTALL_TIMEOUT — Quanto o `ApplyAppUpdate` espera o helper terminar o `dpkg -i` do app.
impl UpdateApplier
  fn apply_app(release, repo) -> Result<(String, String), String> — `ApplyAppUpdate`: atualiza o **app desktop** (`rustploy-gui`) desta máquina pelo helper root do…
  fn app_outcome_file() -> PathBuf — O `last.json` do app: o helper guarda o estado dele num subdiretório (`app/`) do seu.
fn installed_package_version(package) -> Option<String> — A versão instalada de um pacote (`dpkg-query`), ou `None` se ele não está instalado.
fn from_outcome(outcome, target_version, running_version, from_this_attempt)
fn package_matches_running(package_version, running_version) -> bool — `0.1.10-1` (versão do pacote) casa com `0.1.10` (versão do crate em execução).
fn prepare_updates_dir(directory) -> std::io::Result<()> — Cria o diretório e tira o que sobrou de tentativas anteriores (pacote velho não pode ser confundido…
fn snapshot_database(db, directory, tag) -> Result<PathBuf, String> — Cópia consistente do banco **em uso** (`VACUUM INTO`), antes de a versão nova poder migrar o…
fn snapshot_infra(db, dir) -> Result<(), String> — Grava o estado de infra atual em `dir`, no mesmo layout de `<db_path>/infra/`.
fn create_private_dir(dir) -> std::io::Result<()>
fn unique_path(path) -> PathBuf
fn prune_snapshots(directory) — Remove os snapshots mais antigos.
fn helper_io_error(error) -> String — Um helper que cai no meio (ou fecha antes de ler) aparece como conexão resetada/quebrada: para quem…
struct HelperReply { ok, error }
fn helper_call(socket, request, timeout) -> Result<HelperReply, String> — Uma linha JSON para o helper e uma de volta (ver `src/bin/rustployd-update/protocol.rs`).
const MAX_DEB_BYTES, MAX_SIGNATURE_BYTES, DOWNLOAD_TIMEOUT, HELPER_ACCEPT_TIMEOUT
impl Default for HelperPaths
(15 testes)

### checker.rs — `UpdateChecker`: compara a versão do daemon com a última release, com cache.
const FORCE_MIN_SPACING — Uma consulta *forçada* ("Verificar agora") ainda respeita este intervalo mínimo: um botão clicado…
const PERIODIC_FIRST_DELAY — A primeira consulta automática espera o daemon terminar de subir (e não disputa a rede com a…
struct Cached { fetched_at, info, release }
struct UpdateChecker { enabled, repo, ttl, force_spacing, check_interval, cached }
impl UpdateChecker
  fn new(config) -> Self
  fn with_timings(config, ttl, force_spacing) -> Self
  fn cached_release() -> Option<LatestRelease> — A última release vista por [`check`](Self::check), com os arquivos dela.
  fn cached_info() -> Option<UpdateInfo> — O último resultado, sem ir ao GitHub: o snapshot de 2 s das UIs lê daqui.
  fn periodic_loop() — Consulta o GitHub a cada `check_interval_hours` (`[update]`).
  fn repo() -> &str — O repositório consultado (`dono/nome`); `ApplyUpdate` só baixa de URLs dele.
  fn check(force) -> Result<UpdateInfo> — Consulta o GitHub de verdade (a menos que o cache sirva).
  fn check_with(force, current_version, fetch) -> Result<UpdateInfo>
fn build_info(current_version, release, repo) -> Result<UpdateInfo> — Compara o que roda com o daemon que a release **traz** (a versão do pacote…
(12 testes)

### github_release.rs — A última release estável de um repositório do GitHub (`GET /repos/{repo}/releases/latest`).
const MAX_BODY_BYTES — O JSON de uma release cabe em poucos KB; o teto só protege de uma resposta absurda.
struct LatestRelease { tag, url, published_at, assets }
struct ReleasePayload { tag_name, html_url, published_at, assets }
struct AssetPayload { name, browser_download_url }
fn is_valid_repo(repo) -> bool — `dono/nome`, só com os caracteres que o GitHub aceita.
fn fetch_latest_owned(repo) -> Result<LatestRelease> — Versão que recebe a `String` por valor, para o `future` não emprestar nada do chamador.
fn fetch_latest(repo) -> Result<LatestRelease>
fn parse_response(status, rate_limit_remaining, body) -> Result<LatestRelease>
const REQUEST_TIMEOUT
(7 testes)

### mod.rs — Verificação de versão: pergunta ao GitHub qual é a última release e compara com a do daemon.
