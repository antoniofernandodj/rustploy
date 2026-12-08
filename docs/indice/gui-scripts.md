# Índice: rustploy-gui: demais scripts Luau (estado, rede, formatação, janelas)

> Gerado por `make index`; não editar à mão. Sem números de linha:
> `grep -n "nome" <dir><arquivo>` dá a linha. Cada item: `nome(params) — doc`.
> Luau: `function x(a)` = global (handler que o `.gv` chama pelo nome), `local x(a)` = privada, `function M.x(a)` = exportada pelo módulo.

## rustploy-gui/views/scripts/

### access_key.luau — o token de conexão: endereço do daemon + token da API numa string só, para o login ter um campo.
local base64_encode(input) — base64 padrão com padding (`=`).
local base64_decode(input) — Aceita os dois alfabetos (`+`/`/` e `-`/`_`), com ou sem `=` no fim.
local trim(text)
function M.address_of(url) — - `host:porta` de uma URL salva (`https://h:9797` → `h:9797`).
function M.encode(url, token) — - Monta o token de conexão de um par salvo `{url, token}`.
function M.hint(url, key) — - Dica `host:porta · cnVzdH…TjQ=` de a qual servidor um token se refere.

### app.luau — ponto de entrada do `<script>` de app.gv.

### ctx.d.luau — GERADO POR `glacier check --tipos` — não edite à mão: a próxima geração apaga.

### download.luau — salvar um arquivo "para baixar" (chave de recuperação, token do registry): vai direto para a pasta…

### format.luau — fachada: reexporta os builders de views/scripts/fmt_*.luau sob um único módulo, para os handlers…

### glacier.d.luau — Definições dos globais que o motor glacier-ui injeta no interpretador Luau em runtime (não existem…
types: FetchResult, StreamHandle, Viewport, FetchProgress, AbortController, HttpResponse, HttpRequest, HttpError, HttpOptions, HttpRequestSpec, HttpClient, Timer, ZipEntry, StreamOptions, DateDelta, AppUpdateInfo, AppUpdatePlan

### helpers.luau — utilitários puros compartilhados pelos handlers_*.luau (sem estado, sem I/O).
function M.trim(value)
function M.parse_secret_ref(text)
function M.valid_env_key(key) — Nome de env var aceito: começa com letra ou `_`; o resto são letras, dígitos, `_`, `.` e `-`.
function M.confirm_env_key(key, existing_json) — Valida a chave nova antes de gravar: nome inválido avisa e aborta; chave que já existe pede…
function M.parse_dotenv(text) — Parseia um blob .env em (vars, comments, errors).
function M.dotenv_errors_message(errors) — Resumo de `errors` para um toast: as 3 primeiras e "+N".
function M.oauth_redirect_uri(base, provider_segment) — URI de callback OAuth que o usuário registra no app do provedor.
function M.looks_like_git_url(url) — Heurística: a URL denota um repo Git (clonar+buildar) e não uma imagem.
function M.normalize_url(raw) — Normaliza a entrada de URL do login para uma base HTTP(S) sem barra final.
function M.decode_list(value) — Uma chave JSON do `ctx` pode ser a TABELA (gravada como tabela ou semeada com `json.array({})`) ou…
function M.is_true(value) — Um booleano do `ctx` chega como o `boolean` (um checkbox/toggle que o motor grava direto, ou `ctx.x…
function M.is_false(value) — O par de `is_true`.
function M.list_is_empty(value) — `true` se a chave JSON do `ctx` é uma lista vazia (ou não é uma lista legível).

### job_config.luau — o formulário de configuração de um job (fonte, main service, recorrência), usado pela janela "Novo…
local client()
function M.setup(provider)
function M.reset() — Valores de um formulário vazio.
function M.load(job) — Preenche o formulário com um job existente.
function new_job_source(kind)
function new_job_git_provider_pick(provider_id)
function new_job_git_repo_pick(full_name)
function new_job_kind(kind_choice)
function M.collect() — O que o formulário diz, validado; `nil` deixa o motivo em `new_job_error`.

### job_env_actions.luau — as funções globais que os botões do painel das envs do job chamam…
function job_env_show_validation_errors(_erros_json)
function job_env_add()
function job_env_delete(key)
function job_env_text_toggle()
function job_env_text_cancel()
function job_env_import()
function job_env_reorder(reorder_json)
function job_env_new_use_secret(value) — Linha editável no lugar (o sufixo da ação é a chave gravada da variável).
function job_secret_name_change(name, value) — Substituídos pela linha editável (2026-11-16): function job_env_edit_key(key: string): ()…
function job_env_to_secret(key)
function job_secret_to_env(name)
function job_env_to_project(key)
function job_secret_to_project(name)
function job_secret_add_show_validation_errors(_erros_json)
function job_secret_add()
function job_secret_delete(name)
function job_secret_reveal(name)
function job_secret_hide(name)
function job_secret_copy(ref)

### job_env_core.luau — a lógica das envs e secrets de UM job, sem depender da janela principal (sem State/Stream/History)…
function Core.job() — O Job cru mais recente (envs atuais), para quem precisa reenviar o JobUpdate.
local changed()
function Core.reset_forms()
local secret_names(service_id) — Os nomes dos secrets de um escopo (do projeto, ou do serviço com `service_id`).
local secret_options(job, job_names) — Os secrets que uma variável do job pode usar, na ordem em que o daemon procura (env_resolve): os do…
function Core.load() — Relê o job (e os nomes dos secrets dele) e espalha no ctx.
function Core.show_validation_errors()
function Core.add()
function Core.new_use_secret(value) — Checkbox "usar secret" do form de adicionar: liga/desliga o modo e limpa o valor — num modo ele é o…
function Core.delete(key)
function Core.text_toggle()
function Core.text_cancel()
function Core.import()
function Core.reorder(reorder_json) — Reordena (arraste): `reorder_json` é um JSON array de keys na nova ordem (linhas `__c<idx>` são…
function Core.row_apply(key, rename_to, new_value) — Grava a variável do job editada no lugar (a linha é o ViewModel components/env_row.vm.luau, que já…
function Core.secret_name_change(name, value)
local job_move(op, name, done_message)
function Core.env_to_secret(key) — 🔒 numa variável em claro: o valor passa a ser guardado cifrado.
function Core.secret_to_env(name) — 🔓: volta a ser variável em claro (o valor deixa de ser cifrado).
function Core.env_to_project(key) — ↑ variável em claro do job → variável do projeto.
function Core.secret_to_project(name) — ↑ secret do job → secret do projeto.
function Core.secret_add_show_validation_errors()
function Core.secret_add()
function Core.secret_delete(name)
function Core.secret_reveal(name) — 👁: pede o valor ao daemon (SecretReveal grava auditoria: quem, qual, quando; nunca o valor).
function Core.secret_hide(name)
function Core.secret_copy(ref) — Copia o valor já revelado (a chave é "job:<id>:<nome>", a mesma da linha).

### log_window.luau — script da JANELA de logs (runtime OU build) de um serviço/deployment, um motor Glacier próprio e…
local with_date() — Set COMPLETO do textarea a partir do buf (usado no seed e no corte).
local set_full()
local push_batch(events) — Aplica um lote de eventos novos: appenda no fim (barato) ou, se estourou o teto, corta a cauda e…
local log_event_to_row(event) — Um evento do bus: os endpoints já filtram por id; pegamos o LogLine (runtime), BuildLog (build) ou…
function log_window_load_older() — Botão "Carregar anteriores": a página de log GUARDADO anterior ao que a janela já mostra…
function copy_ctx(key) — Botão "Copiar" da markup: copia a chave de contexto e avisa por toast.
function init()

### new_job_window.luau — script da JANELA "Novo job", um motor Glacier próprio e ISOLADO do app principal (aberto via…
local client()
local decode(json_text)
function init()
local draft_env_publish()
local draft_env_secret_options() — Os secrets que a variável pode usar, na ordem em que o daemon procura: serviço gatilho, projeto.
function draft_env_start()
function new_job_env_use_secret(value)
function new_job_env_add()
function new_job_env_delete(index)
function new_job_env_row_key(index, value)
function new_job_env_row_value(index, value)
local draft_env_vars() — As linhas como o JobCreate as quer (`{ key, value = { Plain } | { Secret } }`); chave vazia sai.
function field(key, value) — onChange dos inputs (mesma convenção `field:<chave>` do app principal).
function new_job_pick_project(project_id)
function new_job_pick_service(service_id)
function new_job_pick_no_service() — Job 100% autônomo: sem serviço gatilho, só as env vars do projeto.
function new_job_back()
function new_job_create()
function cancel()

### new_project_window.luau — script da JANELA de "Novo projeto", um motor Glacier próprio e ISOLADO do app principal (aberto via…
local client() — Reconstrói o cliente da API a partir da conexão semeada no contexto.
function init()
function new_project_show_validation_errors(_erros_json) — on_validation_error do form(...): as falhas já vêm prontas em JSON (`[{campo,msg}]`) e os…
function submit_project() — on_submit do form(...): só roda quando a validação (rules="required" no campo NOME) passou, então…
function cancel() — Botão "Cancelar": fecha ESTA janela (close_window fecha a janela dona deste motor com precisão, sem…

### new_registry_token_window.luau — script da JANELA "Novo token do registry", um motor Glacier próprio e ISOLADO do app principal…
local client()
function copy_ctx(key) — Botão "Copiar" da markup: copia a chave de contexto e avisa por toast.
function init()
function new_registry_token_show_validation_errors(_erros_json) — on_validation_error do form(...) — NOME é `rules="required"`; o motor já publicou…
function new_registry_token_create()

### new_service_window.luau — script da JANELA do wizard "Novo serviço", um motor Glacier próprio e ISOLADO do app principal…
function init()
function field(key, value) — Setter genérico de campo (on_change="field:<chave>" dos inputs do wizard).

### recovery_kit.luau — lê o arquivo de recuperação (`.rpkit`) que o daemon gera junto com a chave (Settings → Chave de…
function M.crc32(bytes) — - CRC-32 (IEEE), bit a bit — o mesmo do daemon.
local u16_at(bytes, at) — - `u16` little-endian que começa no byte `at` (1-based); `nil` se faltar.
local u32_at(bytes, at) — - `u32` little-endian que começa no byte `at` (1-based); `nil` se faltar.
function M.decode(bytes) — - Lê e confere o arquivo.
types: Kit

### service_export_window.luau — script da JANELA "Exportar serviço", um motor Glacier próprio e ISOLADO do app principal (aberto…
local client()
local render() — Reconstrói a lista exibida (☑/☐ por variável do projeto) a partir de `picked`.
local pick(rule)
function copy_ctx(key) — Botão "Copiar" da markup: copia a chave de contexto e avisa por toast.
function init()
function field(key, value)
function export_toggle(key)
function export_suggested()
function export_all()
function export_none()
local generate() — Pede o pacote ao daemon com as escolhas da tela.
function export_save()
function export_show() — Mostra o pacote como texto (com o botão Copiar) para quem não quer arquivo.

### services_reorder_window.luau — script da JANELA "Reordenar serviços", um motor Glacier próprio e ISOLADO do app principal (aberto…
local client()
local render()
function init()
function services_reorder_drag(reorder_json) — Arraste: `reorder_json` é um JSON array de ids na nova ordem (o `reorder_key` do foreach é `id`).
function services_reorder_apply() — Botão "Reordenar": grava no daemon, avisa a janela principal e fecha.
function cancel() — Botão "Cancelar": fecha ESTA janela sem gravar.

### state.luau — estado mutável compartilhado entre todos os handlers/*.luau (mesmo interpretador, mesma tabela…
types: DeployTrack, State

## rustploy-gui/views/scripts/format/

### dashboard.luau — builders de lista do dashboard (deployments/projects/ services/docker/ingress/monitoring/deploy…
local grid_metrics()
local grid_cols()
local description_first_line(description) — Primeira linha não vazia da descrição, cortada para caber no card.
local description_whole(description) — Descrição inteira, aparada: é o que o popover do cartão de serviço mostra.
function M.job_grid(rows_json, show_owner) — Cards de job em fileiras de N colunas.
local order_with_environments(projects) — Card de projeto, agregando contagem de serviços de `pairs_`.
local description_budget()
local project_card(project, service_pairs)
function M.docker_rows(service_pairs, term) — Linhas Docker (containers gerenciados) derivadas dos serviços, ordenadas.
function M.docker_containers(containers, term) — Containers do host (DockerContainerInfo): todos, rodando + parados.
function M.ingress(service_pairs) — Ingress: uma linha por rota de domínio (não filtrado pela busca).
local deploy_step_index(state)
local deploy_stepper(info)
local iso_to_epoch_seconds(iso_timestamp)
function M.deploy_engine_detail(info)
function M.deploy_engine_detail_steps(info)
local item_label(info, budget) — A fila do Deploy Engine tem deploys, execuções de job e aquecimentos de job.

### docker_cleanup.luau — resumo textual da limpeza automática de Docker (Settings → Manutenção).
function M.resource_label(name)
function M.last_run_summary(last_run) — `lr`: `DockerCleanupLastRun?` (`{ at, results: { { resource, count, reclaimed_bytes, error } } }`).

### git.luau — builders dos provedores/repositórios/branches Git conectados (Gitea/GitHub) — Settings → Git e o…
local kind_label(kind) — Rótulo amigável do tipo de provedor a partir do enum do wire (GitProviderKind).
function M.git_providers(providers)
function M.git_repos(repositories)
function M.git_branches(branches)

### jobs.luau — formata Job/JobSummary/JobRun (tarefas one-shot via docker-compose) pra exibição: tela global…
function M.recurrence_label(recurrence) — Resumo textual de uma `Recurrence?` (serde externally-tagged: `nil` = só manual…
function M.run_status(run) — Rótulo/cor (mesmo esquema de StateCell) da última execução de um job.
function M.warm_reason(reason) — O motivo de "frio" vem do daemon em português, com partes variáveis (a imagem, a data da limpeza).
function M.service_warm_status(warm) — Aquecimento de um serviço com build (`ServiceWarmStatus`); `nil` = sem build, sem selo.
function M.warm_status(warm) — Rótulo/cor (mesmo esquema de StateCell) do aquecimento de um job.
function M.description_line(description) — Primeira linha não vazia da descrição, para as listas.
function M.detail(summaries_json, job_id) — A linha do job aberto na tela do job: lista de um item (ou vazia, se sumiu).
function M.pre_deploy_queue(spec, jobs) — Fila de checks de pré-deploy do serviço (aba Advanced), na ORDEM configurada, com o nome resolvido…
function M.pre_deploy_available(spec, jobs) — Jobs do projeto que AINDA NÃO estão na fila — opções do `<select>` de "adicionar à fila" (evita…
function M.runs(runs) — Histórico de execuções (`Command::JobRunHistory`) — usado pra listar runs e abrir "Ver logs"…

### registry.luau — formata repositórios/tags do registry OCI embutido pra exibição na sub-aba Docker > Registry.
function M.repos(repositories, term) — Lista de repositórios (filtrada pela busca global, como docker_images etc.).
function M.tags(tags) — Tags de UM repositório (sem filtro de busca — lista pequena, buscada sob demanda ao abrir o…
function M.tokens(tokens) — Tokens de acesso (Basic auth) — sem filtro de busca (lista tipicamente pequena, buscada uma vez ao…

### running.luau — painel "Em execução".
local in_rows(services) — Agrupa os cards em linhas de COLUMNS; a última é completada com espaçadores (`filler = true`) para…
function M.mask_webhook(url) — `https://host/webhook/<id>/<token>` → `https://host/webhook/<id>/••••••••`.
local detail_line(service) — Linha especializada por tipo: o que importa de cada um num relance.
local checks_text(checks)
local matches(term, texts)

### service_detail.luau — builders da tela de detalhe de serviço (source, healthcheck, env vars, logs, deployments, domains…
function M.containers(containers) — Lista de containers do serviço (id + nome + estado) → linhas para a UI de detalhe.
function M.source_summary_parts(source) — ServiceSource → (kind, detail, build_engine) — source_summary().
function M.healthcheck_summary(healthcheck) — Resumo de uma linha do healthcheck.
local env_var_row(env_var) — Uma linha de var de ambiente (secret exibido por referência).
function M.dependency_rows(spec, services) — Dependências do serviço (`spec.depends_on`: ids de serviços do MESMO projeto) como linhas {id…
function M.link_env_prefix(name) — O prefixo padrão das variáveis de um vínculo: o mesmo cálculo do daemon…
local pair_by_id(pairs_list)
local display_name(pair, own_project_id) — Nome para mostrar: "db", ou "pg-central (projeto infra)" se for de outro projeto.
function M.resource_kind(product) — Que recurso um provedor oferece, pelo `product` (o mesmo de `domain::resource_kind`): "bucket"…
function M.link_target_kind(target_id, pairs_list) — O que o serviço escolhido em "Vincular a" oferece ("bucket", "database" ou ""): decide qual campo…
function M.link_suffixes(kind, has_resource) — Os sufixos que um vínculo entrega: HOST, PORT, URL e, com recurso, BUCKET ou DATABASE.
function M.shared_server_label(server_id, pairs_list) — Servidores de banco compartilhado (de qualquer projeto) para o <select> do lado de quem usa…
local log_rows(log_entries) — Linhas de log (LogEntry/BuildLogLine: {stream, line, timestamp}) coloridas, limpas de ANSI e…
function M.join_log_lines(log_entries, with_date) — Junta linhas de log num blob de texto ("HH:MM:SS line") p/ o TextArea/copiar.
local execution_outcome(outcome) — Cor do desfecho do deploy de uma execução (lista "Execuções anteriores").
function M.release_diff_groups(changes)
function M.tcp_ports_json(spec, api_url) — Portas TCP do host de um spec (aba Domains): uma linha por porta, com a porta do container efetiva…
function M.port_suggestions_json(suggestions) — Sugestões de porta do container (`ServicePortSuggestions`): o texto do botão traz a porta, o nome…
function M.domains_json(spec) — Rotas HTTP de um spec (aba Domains).
function M.safe_name(name) — normalize_name: minúsculas, não-alfanumérico → '_' (colapsado), trim '_'.
local internal_scheme(product)
function M.compose_host(content, ingress_service) — Chave do serviço que recebe o tráfego dentro de um compose: `ingress_service` se declarado, senão a…
local url_host(api_url) — Extrai só o host (sem esquema/porta) de uma api_url tipo "https://1.2.3.4:8443".
local env_plain(vars, key) — Valor Plain de uma env var pela chave (secrets/ausentes → nil).
local percent_encode(text) — Percent-encode de um componente de userinfo (user/password) — protege chars estruturais do URI…
local userinfo(user, password) — Monta a parte de userinfo `user:pass@` de uma URI RFC 3986. Casos: user+pass → "user:pass@"  |  só…
local external_scheme(database_kind) — Esquema de URI externo por banco (userinfo).

### state_git.luau — a sincronização do estado com o git (Fases 6 e 7 de docs/arquivo/plano-backup-estado-em-git.md)…
local short(sha)
local time_label(iso_timestamp)
function M.alert_message(status) — Texto do aviso do topo, ou "" quando está tudo bem (nada a mostrar).
function M.pending_ids(status) — Conjunto de ids de serviço com "mudança pendente de deploy".
function M.removed_rows(status) — Linhas da lista "Removidos no git" (JSON): quem sumiu e quando.
function M.audit_rows(findings) — Linhas da auditoria de valores em claro (JSON).
function M.container_owner(container) — Dono de um container na lista Runtime: o órfão ("removido no git") é dito como tal; senão…
function M.context(status, findings) — Todos os valores de ctx que a tela precisa, calculados do status.

### time.luau — timestamps e durações.
function M.time_hms(iso_timestamp) — HH:MM:SS local de um timestamp do daemon.
function M.date_day_month_hour_minute(iso_timestamp) — "dd/mm HH:MM" local.
function M.date_day_month_hour_minute_second(iso_timestamp) — "dd/mm HH:MM:SS" local.
function M.date_time_full(iso_timestamp) — "dd/mm/aaaa HH:MM:SS" local (log de uma execução antiga: a data importa).
function M.format_seconds(seconds) — Ns ou Mm Ns.
function M.format_uptime(seconds)
function M.format_bytes(bytes_value) — Tamanho de bytes legível ("—" para 0), igual a view::format_bytes.
function M.format_duration(deployment) — Duração de um deployment (finished_at ou agora) − started_at, em format_seconds.
function M.weekdays() — Os dias da semana para o combo (rótulo traduzido na hora de chamar, para acompanhar a troca de…
function M.hour_minute_join(hour, minute) — (hour, minute) -> "HH:MM".
function M.hour_minute_split(hour_minute_text) — "HH:MM" -> hour, minute (números).

### types.luau — tipos compartilhados entre os submódulos fmt_*.luau (as formas dos modelos que chegam via…
types: EnvValue, EnvVar, EnvComment, DomainRoute, TcpPortRoute, ServiceSpec, ManagedContainer, Service, MetricEntry, ServicePair, GridCard, MetricsMap

### util.luau — busca, codificação de array e mapas de estado (paleta = view.rs).
function M.matches(term, fields) — ── Busca ──────────────────────────────────────────────────────────────── Termo vazio sempre casa…
function M.ellipsis(text, max) — ── Texto ──────────────────────────────────────────────────────────────── Trunca `s` para no máximo…
function M.short_reason(message, max) — Motivo de falha vindo do daemon (`DeployStateChanged.message`, `ServiceStatus::Error(...)`)…
function M.column_budgets()
function M.strip_ansi(text) — Remove sequências de escape ANSI (cor/cursor/erase) das linhas de log.
function M.encode_array(items) — ── Codificação de arrays ──────────────────────────────────────────────── CUIDADO: uma tabela Luau…
function M.status_label_color(status) — ServiceStatus vem como string ("Running") ou tabela ({Error="..."}).
function M.status_kind(status)
function M.state_label_color(state) — DeployState vem como string ("Live", "Failed", "BuildingImage", ...).
function M.state_kind(state)
function M.deploy_state_terminal(state) — Estados em que o deployment não anda mais (domain::DeployState::is_terminal).
function M.in_use_kind(in_use)
function M.container_state(state) — Estado bruto de um container Docker ("running"/"exited"/… ) → (rótulo, kind).
function M.container_stopped(state) — `true` quando o container está PARADO (removível sem force).
function M.source_summary(source) — ServiceSource → texto de "imagem/origem" (source_summary().1).
function M.tcp_url(api_url, route) — tcp_url(): a URL https de uma porta TCP com HTTPS (TcpPortRoute.tls): https://<host do…
function M.tcp_routes(spec) — tcp_routes(): a lista `tcp_ports` nova, ou o legado `host_port` (uma porta para a `port` do…
function M.domain_routes(spec) — domain_routes(): a lista `domains` nova, ou o legado `domain`/`tls_enabled`.
function M.pre_deploy_checks(spec) — Fila efetiva de pré-deploy check: `pre_deploy_job_ids` quando não vazia, senão cai no…
function M.service_pair_list(services) — `services` do snapshot é uma lista de { project_name, service }.
types: ColBudgets

## rustploy-gui/views/scripts/models/

### backup_destination.luau — o destino S3 dos backups de dados: o que se digita vira o `BackupDestination` do protocolo e as…
function M.draft(form) — O formato do `BackupDestination` do protocolo.
function M.get(api) — O destino gravado (sem a chave secreta) ou o erro.
function M.set(api, form)
function M.test(api, form) — Grava, lê e apaga um objeto pequeno no S3, com o que está na tela.
function M.clear(api)
types: Form

### docker_cleanup.luau — a configuração da limpeza automática do Docker: da `DockerCleanupConfig` do daemon para os campos…
function M.form(config)
local recurrence(form)
local retention_hours(value) — Horas de retenção do formulário → inteiro >= 0; vazio ou inválido volta ao padrão (168 = uma…
function M.config(form, last_run_at) — A `DockerCleanupConfig` do protocolo.
function M.any_selected(form) — Algum recurso marcado para limpar (o "Executar agora" exige).
types: Form

### git_provider.luau — conectar uma conta Git (Gitea ou GitHub) ao servidor: monta o comando a partir do formulário e fala…
function M.label(kind) — O nome do provedor para o usuário.
function M.create_command(form) — O comando de criação ou, no lugar dele, o motivo de o formulário não servir.
function M.connect(api, form) — Cria a conta e, no OAuth, pede a URL de autorização (o Luau não abre o navegador: a tela abre a…
types: Form, Result

### healthcheck.luau — o healthcheck de um serviço: do spec para os campos do formulário (texto) e dos campos de volta…
function M.form(healthcheck) — Os campos do formulário a partir do `spec.healthcheck`.
function M.apply(spec, form) — Grava os campos no `spec.healthcheck`; um número ilegível mantém o gravado.
types: Form

### managed_database.luau — os databases gerenciados que um projeto usa: monta os comandos de criar e atualizar e fala com a…
local options(form)
local send(api, command) — Devolve o erro (ou nil se deu certo).
function M.update(api, id, form)
function M.delete(api, id)
types: Form

### migration.luau — iniciar a migração de um banco para um servidor compartilhado.
function M.complete(database, destination)

### service_runtime.luau — o que a aba Avançado edita no serviço: réplicas, comando de execução, autostart e auto-deploy pelo…
function M.form(spec)
function M.apply(spec, form)
types: Form

### service_spec.luau — o spec de um serviço: o que fala com a API (ServiceGet → muta → ServiceUpdate) e o que transforma…
function M.materialize_domains(spec) — Move o domínio legado (domain/tls_enabled) para a lista `domains`.
function M.put_domain(spec, route) — Acrescenta a rota; o mesmo domínio edita a que existe.
function M.remove_domain(spec, domain)
function M.materialize_tcp_ports(spec) — Mesmo idioma de `materialize_domains`: move o `host_port` legado para a lista.
function M.parse_port(text) — Porta válida (1..65535) ou nil.
function M.host_port_problem(text) — O que há de errado com o texto de uma porta do formulário (vazio vale).
function M.container_port_problem(text)
function M.put_tcp_port(spec, route) — Acrescenta a porta; a mesma porta do host (manual) edita a que existe.
function M.set_tcp_port_tls(spec, host_port, enabled)
function M.remove_tcp_port(spec, host_port)

### service_volume.luau — montar um volume num serviço: valida o que se digitou e fala com a API.

## rustploy-gui/views/scripts/net/

### api.luau — cliente HTTP/JSON da API do daemon.
function M.auth_headers(token) — - Só o header `Authorization` (tabela vazia quando não há token).
function M.failure_text(http_response) — - O texto de uma falha de transporte/HTTP: a mensagem do motor quando a - requisição nem chegou a…
local decode_body(body) — - Decodifica o corpo; `ok=false` quando não é JSON.
function M:rpc(command) — - Executa um Command.
function M:rpc_checked(command) — - Como `rpc`, mas trata `Response::Err { code, message }` como falha.
function M.probe(base_url) — - Sonda `GET /api/version` (leitura pura: o cliente repete 1× sozinho numa - falha de rede).
function M.new(base_url, token)
types: Client
