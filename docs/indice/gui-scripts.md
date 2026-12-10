# Índice: rustploy-gui: demais scripts Luau (estado, rede, formatação, janelas)

> Gerado por `make index`; não editar à mão. Sem números de linha:
> `grep -n "nome" <dir><arquivo>` dá a linha. Cada item: `nome(params) — doc`.
> Luau: `function x(a)` = global (handler que o `.gv` chama pelo nome), `local x(a)` = privada, `function M.x(a)` = exportada pelo módulo.

## rustploy-gui/views/scripts/

### app.luau — ponto de entrada do `<script>` de app.gv.

### ctx.d.luau — GERADO POR `glacier check --tipos` — não edite à mão: a próxima geração apaga.

### glacier.d.luau — Definições dos globais que o motor glacier-ui injeta no interpretador Luau em runtime (não existem…
types: FetchResult, StreamHandle, Viewport, FetchProgress, AbortController, HttpResponse, HttpRequest, HttpError, HttpOptions, HttpRequestSpec, HttpClient, Timer, ZipEntry, StreamOptions, DateDelta, AppUpdateInfo, AppUpdatePlan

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
function init()

### new_project_window.luau — script da JANELA de "Novo projeto", um motor Glacier próprio e ISOLADO do app principal (aberto via…
function init()
function cancel() — Botão "Cancelar": fecha ESTA janela (close_window fecha a janela dona deste motor com precisão, sem…

### new_registry_token_window.luau — script da JANELA "Novo token do registry", um motor Glacier próprio e ISOLADO do app principal…
function init()

### new_service_window.luau — script da JANELA do wizard "Novo serviço", um motor Glacier próprio e ISOLADO do app principal…
function init()

### service_export_window.luau — script da JANELA "Exportar serviço", um motor Glacier próprio e ISOLADO do app principal (aberto…
local render() — Reconstrói a lista exibida (☑/☐ por variável do projeto) a partir de `picked`.
local pick(rule)
function init()
function export_toggle(key)
function export_suggested()
function export_all()
function export_none()

### services_reorder_window.luau — script da JANELA "Reordenar serviços", um motor Glacier próprio e ISOLADO do app principal (aberto…
local client()
local render()
function init()
function services_reorder_drag(reorder_json) — Arraste: `reorder_json` é um JSON array de ids na nova ordem (o `reorder_key` do foreach é `id`).
function services_reorder_apply() — Botão "Reordenar": grava no daemon, avisa a janela principal e fecha.
function cancel() — Botão "Cancelar": fecha ESTA janela sem gravar.

## rustploy-gui/views/scripts/domain/

### access_key.luau — o token de conexão: endereço do daemon + token da API numa string só, para o login ter um campo.
local base64_encode(input) — base64 padrão com padding (`=`).
local base64_decode(input) — Aceita os dois alfabetos (`+`/`/` e `-`/`_`), com ou sem `=` no fim.
local trim(text)
function M.address_of(url) — - `host:porta` de uma URL salva (`https://h:9797` → `h:9797`).
function M.encode(url, token) — - Monta o token de conexão de um par salvo `{url, token}`.
function M.hint(url, key) — - Dica `host:porta · cnVzdH…TjQ=` de a qual servidor um token se refere.

### backup_destination.luau — o destino S3 dos backups de dados: o que se digita vira o `BackupDestination` do protocolo e as…
function M.draft(form) — O formato do `BackupDestination` do protocolo.
function M.get(api) — O destino gravado (sem a chave secreta) ou o erro.
function M.set(api, form)
function M.test(api, form) — Grava, lê e apaga um objeto pequeno no S3, com o que está na tela.
function M.clear(api)
types: Form

### deploy_queue_api.luau — a conversa com a API da fila de deploys: devolve (ok, resposta), sem ctx, toast nem diálogo.
function M.cancel(api, deployment_id) — O daemon remove da fila (ou interrompe, se já começou) e devolve o serviço ao repouso.
function M.promote(api, deployment_id)
function M.reorder(api, order) — `order` é a lista de deployment_ids na nova ordem.
function M.set_paused(api, paused)

### git_provider.luau — conectar uma conta Git (Gitea ou GitHub) ao servidor: monta o comando a partir do formulário e fala…
function M.label(kind) — O nome do provedor para o usuário.
function M.create_command(form) — O comando de criação ou, no lugar dele, o motivo de o formulário não servir.
function M.connect(api, form) — Cria a conta e, no OAuth, pede a URL de autorização (o Luau não abre o navegador: a tela abre a…
types: Form, Result

### healthcheck.luau — o healthcheck de um serviço: do spec para os campos do formulário (texto) e dos campos de volta…
function M.form(healthcheck) — Os campos do formulário a partir do `spec.healthcheck`.
function M.apply(spec, form) — Grava os campos no `spec.healthcheck`; um número ilegível mantém o gravado.
types: Form

### infra_store.luau — o Model da tela Infra (home/infra.component.gv): bancos, brokers e armazenamentos que o servidor…
function M.set_items(list) — A lista achatada do último InfraList (quem a busca é presentation/infra_view).
function M.items()
function M.products()
local projects()
function M.project_name(project_id)
function M.item_by_id(service_id)
function M.in_use(item) — Os serviços no ar que usam o item, em qualquer projeto.
function M.is_infra(service_id) — Se o serviço é da infra, pelo que já está na memória (sem esperar o daemon).
function M.plan(api, service_id) — Ações: devolvem (ok, resposta); quem chama avisa o usuário.
function M.adopt(api, service_id)
function M.release(api, service_id)
function M.grant(api, item, project_id, typed_name) — `item` é o item da Infra aberto; `typed_name` só vale para bucket/banco (a instância inteira não…
function M.remove(api, resource_id)
function M.revoke(api, service_id, project_id)
function M.find_resource(resource_id) — O item que tem este recurso (banco/bucket), com o recurso.

### job_draft_env.luau — As variáveis do job NOVO: o job ainda não existe, então ficam nesta lista e vão no próprio…
local publish()
function M.reset()
function M.delete(position)
function M.at(position)
function M.set_key(position, key) — - Muda a linha sem republicar a lista (o campo é de quem está digitando).
function M.set_value(position, value)
function M.vars() — - Como o JobCreate quer; chave vazia sai.

### jobs_api.luau — a conversa com a API dos jobs: devolve (ok, resposta), sem ctx, toast nem diálogo.
function M.run_now(api, job_id)
function M.cancel_run(api, job_run_id)
function M.set_enabled(api, job, enabled) — `JobUpdate` substitui o registro inteiro: reenvia o job como está, só com `enabled` trocado.
function M.delete(api, job_id)
function M.warm(api, job_id, force) — Devolve (ok, já_quente_ou_erro): `force` refaz o build sem cache.
function M.run_logs(api, job_run_id) — As linhas de log já gravadas de uma execução (vazio se a API recusar).

### managed_database.luau — os databases gerenciados que um projeto usa: monta os comandos de criar e atualizar e fala com a…
local options(form)
local send(api, command) — Devolve o erro (ou nil se deu certo).
function M.update(api, id, form)
function M.delete(api, id)
types: Form

### migration.luau — iniciar a migração de um banco para um servidor compartilhado.
function M.complete(database, destination)

### recovery_kit.luau — lê o arquivo de recuperação (`.rpkit`) que o daemon gera junto com a chave (Settings → Chave de…
function M.crc32(bytes) — - CRC-32 (IEEE), bit a bit — o mesmo do daemon.
local u16_at(bytes, at) — - `u16` little-endian que começa no byte `at` (1-based); `nil` se faltar.
local u32_at(bytes, at) — - `u32` little-endian que começa no byte `at` (1-based); `nil` se faltar.
function M.decode(bytes) — - Lê e confere o arquivo.
types: Kit

### registry_api.luau — a conversa com a API do registry embutido: devolve (ok, resposta), sem ctx, toast nem diálogo.
function M.tag_list(api, repo)
function M.tag_delete(api, repo, tag)
function M.repo_delete(api, repo)
function M.gc(api)
function M.retention_set(api, enabled, keep_last)
function M.token_list(api)
function M.token_revoke(api, name)
function M.token_create(api, name, scope)

### routes_store.luau — o Model das rotas próprias (tela Ingress): as rotas do último RouteList, as linhas de caminho do…
local trim(text)
local blank_rule(path_prefix)
local service_name(snap, service_id)
function M.project_options(snap)
function M.service_options(snap, project_id)
local target_label(snap, route)
function M.load(api, snap) — Busca as rotas, guarda por id e devolve as linhas da tabela.
function M.publish_list(target, api, snap) — Busca as rotas e publica a lista (e a contagem) no ctx que lhe passam.
function M.route(route_id)
function M.publish_rules(target) — Publica as linhas de caminho no ctx.
function M.open_form(snap, route) — O formulário do editor (nova rota ou a partir de `route`) e as linhas de caminho correspondentes.
function M.reset_rule_services() — Trocar de projeto zera o serviço de cada linha (os serviços são do projeto).
function M.rule_add()
function M.rule_remove(index_text) — Remove a linha `index_text` (sempre sobra ao menos uma); devolve se removeu.
function M.rule_at(index_text)
function M.set_rule(index_text, field_name, value)
local is_true(value)
function M.build_route(form) — Monta a rota a gravar a partir do formulário (o estado do VM do editor).
function M.save(api, route)
function M.delete(api, route_id)

### runtime_api.luau — a conversa com a API do runtime (containers, imagens, volumes e redes do host): limpeza em lote e…
function M.prune_containers(api)
function M.prune_images(api, all)
function M.prune_volumes(api, all)
function M.prune_networks(api)
function M.remove_container(api, id)
function M.stop_container(api, id) — Para um container ÓRFÃO ("removido no git"): o daemon recusa o que ainda pertence a um serviço do…
function M.remove_image(api, id)
function M.remove_volume(api, name)
function M.remove_network(api, id)

### runtime_cleanup.luau — a configuração da limpeza automática do Docker: da `RuntimeCleanupConfig` do daemon para os campos…
function M.form(config)
local recurrence(form)
local retention_hours(value) — Horas de retenção do formulário → inteiro >= 0; vazio ou inválido volta ao padrão (168 = uma…
function M.config(form, last_run_at) — A `RuntimeCleanupConfig` do protocolo.
function M.any_selected(form) — Algum recurso marcado para limpar (o "Executar agora" exige).
types: Form

### saved_servers.luau — Model dos servidores lembrados no login: a lista de `{url, token}` guardada no `storage` do glacier…
local stored()
local key_of(item) — - O token de conexão de um item salvo.
function M.latest_key() — - O mais usado por último (topo da lista): o que o login pré-preenche.
function M.options_json() — - `{label, value}` para o `<select>`: o rótulo é o `host:porta` (para ver - aonde vai conectar) e o…
function M.choice_for(access_key) — - O item do select que corresponde ao token digitado ("" se não é nenhum).
function M.scheme_for(address) — - O esquema (`https`/`http`) com que um `host:porta` já foi salvo, ou nil.
function M.remember(url, token) — - Salva/atualiza um par e o move para o topo.
function M.forget(access_key) — - Remove o servidor do token dado.
types: Saved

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
function M.remove_tcp_port(spec, host_port)

### service_volume.luau — montar um volume num serviço: valida o que se digitou e fala com a API.

## rustploy-gui/views/scripts/infra/

### download.luau — salvar um arquivo "para baixar" (chave de recuperação, token do registry): vai direto para a pasta…

### state.luau — estado mutável compartilhado entre todos os handlers/*.luau (mesmo interpretador, mesma tabela…
local new_session()
types: DeployTrack, Session, State

## rustploy-gui/views/scripts/infra/net/

### api.luau — cliente HTTP/JSON da API do daemon.
function M.auth_headers(token) — - Só o header `Authorization` (tabela vazia quando não há token).
function M.failure_text(http_response) — - O texto de uma falha de transporte/HTTP: a mensagem do motor quando a - requisição nem chegou a…
local decode_body(body) — - Decodifica o corpo; `ok=false` quando não é JSON.
function M:rpc(command) — - Executa um Command.
function M:rpc_checked(command) — - Como `rpc`, mas trata `Response::Err { code, message }` como falha.
function M.probe(base_url) — - Sonda `GET /api/version` (leitura pura: o cliente repete 1× sozinho numa - falha de rede).
function M.new(base_url, token)
types: Client

### legacy.luau — um daemon de antes do nome "Runtime" fala `Docker*` /`docker_*`.
function M.old_command(command) — - O mesmo comando com o nome antigo; nil quando ele não mudou de nome.
function M.response(response) — - A resposta de um daemon antigo com o nome atual.
function M.frame(frame) — - Um quadro do SSE (snapshot, patch ou evento) com os nomes atuais.

## rustploy-gui/views/scripts/presentation/

### dashboard.luau — builders de lista do dashboard (deployments/projects/ services/docker/ingress/monitoring/deploy…
local grid_metrics()
local grid_cols()
local description_first_line(description) — Primeira linha não vazia da descrição, cortada para caber no card.
local description_whole(description) — Descrição inteira, aparada: é o que o popover do cartão de serviço mostra.
function M.job_grid(rows_json, show_owner) — Cards de job em fileiras de N colunas.
local order_with_environments(projects) — Card de projeto, agregando contagem de serviços de `pairs_`.
local description_budget()
local project_card(project, service_pairs)
function M.runtime_rows(service_pairs, term) — Linhas Docker (containers gerenciados) derivadas dos serviços, ordenadas.
function M.runtime_containers(containers, term) — Containers do host (RuntimeContainerInfo): todos, rodando + parados.
function M.ingress(service_pairs) — Ingress: uma linha por rota de domínio (não filtrado pela busca).
local deploy_step_index(state)
local deploy_stepper(info)
local iso_to_epoch_seconds(iso_timestamp)
function M.deploy_engine_detail(info)
function M.deploy_engine_detail_steps(info)
local item_label(info, budget) — A fila do Deploy Engine tem deploys, execuções de job e aquecimentos de job.

### format.luau — fachada: reexporta os builders de views/scripts/fmt_*.luau sob um único módulo, para os handlers…

### git.luau — builders dos provedores/repositórios/branches Git conectados (Gitea/GitHub) — Settings → Git e o…
local kind_label(kind) — Rótulo amigável do tipo de provedor a partir do enum do wire (GitProviderKind).
function M.git_providers(providers)
function M.git_repos(repositories)
function M.git_branches(branches)

### infra_view.luau — o que a tela Infra lê no ctx, derivado do Model (domain/infra_store): cartões por categoria, linhas…
local projects()
local cards(category) — Uma grade de cards por categoria, com o MESMO card de serviço do projeto.
local publish_access() — Aba "Acessos" do item aberto na tela de serviço.
function M.publish()
function M.load()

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

### registry.luau — formata repositórios/tags do registry OCI embutido pra exibição na sub-aba Runtime > Registry.
function M.repos(repositories, term) — Lista de repositórios (filtrada pela busca global, como runtime_images etc.).
function M.tags(tags) — Tags de UM repositório (sem filtro de busca — lista pequena, buscada sob demanda ao abrir o…
function M.tokens(tokens) — Tokens de acesso (Basic auth) — sem filtro de busca (lista tipicamente pequena, buscada uma vez ao…

### registry_view.luau — a lista de tokens do registry no ctx (`registry_tokens`, `registry_tokens_count`).
function M.refresh_tokens()

### running.luau — painel "Em execução".
local in_rows(services) — Agrupa os cards em linhas de COLUMNS; a última é completada com espaçadores (`filler = true`) para…
function M.mask_webhook(url) — `https://host/webhook/<id>/<token>` → `https://host/webhook/<id>/••••••••`.
local detail_line(service) — Linha especializada por tipo: o que importa de cada um num relance.
local checks_text(checks)
local matches(term, texts)

### runtime_cleanup.luau — resumo textual da limpeza automática de Docker (Settings → Manutenção).
function M.resource_label(name)
function M.last_run_summary(last_run) — `lr`: `RuntimeCleanupLastRun?` (`{ at, results: { { resource, count, reclaimed_bytes, error } } }`).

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

## rustploy-gui/views/scripts/support/

### filters.luau — Filtros das listas (Runtime e Volumes).
function M.on(name)
function M.set(name, value)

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

### hour_minute.luau — "HH:MM" ↔ hora e minuto, saturando na faixa válida.
function M.hour_minute_join(hour, minute) — (hour, minute) -> "HH:MM".
function M.hour_minute_split(hour_minute_text) — "HH:MM" -> hour, minute (números).

### revision.luau — Manda os campos do cabeçalho voltarem ao valor do servidor.
function M.bump()
