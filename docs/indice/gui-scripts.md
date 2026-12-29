# Índice: rustploy-gui: demais scripts Luau (estado, rede, formatação, janelas)

> Gerado por `make index`; não editar à mão. Sem números de linha:
> `grep -n "nome" <dir><arquivo>` dá a linha. Cada item: `nome(params) — doc`.
> Luau: `function x(a)` = global (handler que o `.gv` chama pelo nome), `local x(a)` = privada, `function M.x(a)` = exportada pelo módulo.

## rustploy-gui/views/scripts/

### app.luau — o script da janela principal (main_window.screen.gv), o único script de tela do app: as janelas…
function on_back() — Ganchos que o motor chama pelo nome global (não por comando de ViewModel).
function on_broadcast(event, payload) — Mensagens das outras janelas (glacier `broadcast`).

### ctx.d.luau — GERADO POR `glacier check --tipos` — não edite à mão: a próxima geração apaga.
types: Database, Domain, PortSuggestionRow, Provider, TcpPort, ComponentsAcceptLinksToggleVm, ComponentsAddEnvFormVm, ComponentsAddSecretFormVm, ComponentsDotenvEditorVm, ComponentsEnvRowVm, ComponentsExportActionsVm, ComponentsFilterFlagVm, ComponentsInfraMovePickerVm, ComponentsJobCardVm, ComponentsJobDescriptionVm, ComponentsJobEnvPanelVm, ComponentsJobFormVm, ComponentsListFilterVm, ComponentsManualCommandVm, ComponentsMoveTargetPickerVm, ComponentsNewJobEnvAddVm, ComponentsNewJobEnvRowVm, ComponentsProjectDescriptionVm, ComponentsPruneBarVm, ComponentsRegistryTokenStepsVm, ComponentsRemoteEnvImportVm, ComponentsRunningCardVm, ComponentsSecretNameVm, ComponentsServiceCardVm, ComponentsServiceDescriptionVm, ComponentsTableLinkVm, ComponentsTemplateSearchVm, ComponentsWarmToggleVm, ComponentsWebhookUrlVm, HomeAdoptVolumeVm, HomeDependenciesVm, HomeDeployEngineExecutandoVm, HomeDeployEngineFilaVm, HomeDeployEngineHistoricoVm, HomeDeployEngineVm, HomeDesktopStartMenuVm, HomeDesktopVm, HomeDesktopWidgetsVm, HomeInfraVm, HomeIngressVm, HomeMonitoringVm, HomeNotificationsNotificationsInboxVm, HomeNotificationsReminderFormVm, HomeNotificationsRemindersVm, HomeNotificationsVm, HomeRouteEditorVm, HomeRouteRuleVm, HomeRunningVm, HomeRuntimeContainersVm, HomeRuntimeImagesVm, HomeRuntimeNetworksVm, HomeRuntimeRegistryVm, HomeRuntimeRetentionFormVm, HomeRuntimeVm, HomeRuntimeVolumesVm, HomeSchedulesVm, HomeSettingsBackupsVm, HomeSettingsEmailRecipientsVm, HomeSettingsEmailTemplatesVm, HomeSettingsEmailVm, HomeSettingsGitVm, HomeSettingsGitsyncFormVm, HomeSettingsGitsyncVm, HomeSettingsLanguageVm, HomeSettingsMaintenanceVm, HomeSettingsRecoverFormVm, HomeSettingsRecoverVm, HomeSettingsRecoveryFileFormVm, HomeSettingsRecoverykeyVm, HomeSettingsServersVm, HomeSettingsUpdatesVm, HomeSettingsVm, HomeSettingsWebFormVm, HomeSettingsWebVm, HomeVolumesVm, LogWindowLogBodyVm, LoginVm, MainWindowBodyVm, MiniAppWindowVm, NewJobWindowNewJobWizardVm, NewServiceAppFormVm, NewServiceDatabaseFormVm, NewServiceImportFormVm, NewServiceTemplateFormVm, NewServiceTemplateVarVm, NewServiceVm, ServiceAccessVm, ServiceAdvancedVm, ServiceBackupPolicyVm, ServiceConnectionVm, ServiceDadosVm, ServiceDatabasesVm, ServiceDeploymentsVm, ServiceDomainsVm, ServiceEditSharedDatabaseVm, ServiceEnvironmentVm, ServiceExportDataVm, ServiceExportWindowExportBodyVm, ServiceGeneralVm, ServiceHealthcheckVm, ServiceInfraGrantVm, ServiceJobsVm, ServiceLinksVm, ServiceLogsVm, ServiceMigrarVm, ServiceNewSharedDatabaseVm, ServicePickAndAddVm, ServiceRemoteLinksVm, ServiceRuntimeVm, ServiceVm, ServiceVolumeAttachVm, ShellDeploymentsVm, ShellDestroyEnvironmentVm, ShellEnvironmentCompareVm, ShellExplorerExplorerGrantVm, ShellExplorerExplorerJobVm, ShellExplorerExplorerPropertiesVm, ShellExplorerExplorerRemotePropertiesVm, ShellExplorerExplorerRemoteServiceVm, ShellExplorerVm, ShellProjectDatabasesVm, ShellProjectEnvVm, ShellProjectSecretsVm

### glacier.d.luau — Tipos dos globais que o motor glacier-ui injeta em runtime.
types: FetchResult, StreamHandle, StreamOptions, Viewport, Breakpoint, Media, FetchProgress, AbortController, HttpResponse, HttpRequest, HttpError, HttpOptions, HttpRequestSpec, HttpClient, ConsoleConfig, ZipEntry, FileFilter, FileDialogOptions, Timer, DateParts, DateDelta, ViewModel, ViewModelDecl, Store, TestComponent, TestViewModel, RenderNode, RenderQuery, AppUpdateInfo, AppUpdatePlan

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
function M.test(api, form) — Grava, lê e apaga um objeto pequeno no S3, com o que está na tela.
function M.clear(api)
types: Form

### dependency_layout.luau — onde fica cada projeto no mapa de dependências, e por onde passam as linhas.
function M.links(edges) — - As ligações entre projetos diferentes, uma por par e sentido.
local levels(ids, links) — A coluna de cada projeto.
local sort_columns(columns, links) — Cada projeto perto dos de que depende: menos linhas se cruzam.
function M.layout(graph)
local curve(layout, link) — Os quatro pontos da curva, do cartão que depende ao cartão usado.
local at(points, t)
function M.line_path(layout, link) — - O traço de uma ligação (`d` de um `path`): contínuo quando há uso, - tracejado quando há só…
function M.arrow_path(layout, link) — - A ponta da seta, encostada no projeto usado.
types: Link, Point, Layout

### deploy_queue_api.luau — a conversa com a API da fila de deploys: devolve (resposta, nil) ou (nil, erro), sem store, toast…

### desktop_notifications.luau — As notificações do sininho.
local key(prefix)
local records()
local save(saved)
local server_inbox()
function M.refresh() — - Publica só as **não lidas**, locais e do daemon, da mais nova para a mais - antiga: ao abrir a…
local show(title, body)
function M.mark_all_read() — - Marca todas como lidas, as locais e as do daemon.
function M.mark_read(id) — - Marca como lida e devolve o destino, se ela tiver um.
local server_body(notification)
function M.track_server(inbox) — - As não lidas do daemon, a cada snapshot.
function M.track_git_problem(problem) — - O problema do git, a cada snapshot ("" = nenhum).
function M.track_repo_problems(notices) — - Repositórios que o próximo deploy não vai conseguir clonar.
function M.track_update(version) — - Uma versão nova do Rustploy: um aviso por versão.
types: Destination, Notification, RepoNotice

### git_provider.luau — conectar uma conta Git (Gitea ou GitHub) ao servidor: monta o comando a partir do formulário e fala…
function M.label(kind) — O nome do provedor para o usuário.
function M.create_command(form)
function M.connect(api, form) — Cria a conta e, no OAuth, pede a URL de autorização (o Luau não abre o navegador: a tela abre a…
types: Form, Result

### healthcheck.luau — o healthcheck de um serviço: do spec para os campos do formulário (texto) e dos campos de volta…
function M.form(healthcheck) — Os campos do formulário a partir do `spec.healthcheck`.
function M.apply(spec, form) — Grava os campos no `spec.healthcheck`; um número ilegível mantém o gravado.
types: Form

### infra_store.luau — o Model da tela Infra (home/infra.component.gv): bancos, brokers e armazenamentos que o servidor…
function M.set_items(list) — A lista achatada do último InfraList (quem a busca é presentation/infra_view).
function M.is_loaded() — - Se já chegou alguma lista (antes disso, um item ausente não é um item - removido).
function M.items()
function M.products()
local projects()
local services()
function M.project_name(project_id)
function M.item_by_id(service_id)
function M.in_use(item) — Os serviços no ar que usam o item, em qualquer projeto.
function M.is_infra(service_id) — Se o serviço é da infra, pelo que já está na memória (sem esperar o daemon).
function M.adopt(api, service_id)
function M.release(api, service_id)
function M.remove(api, resource_id)
function M.find_resource(resource_id) — O item que tem este recurso (banco/bucket), com o recurso.

### inherited_env.luau — o que um serviço ou um job herda além das próprias variáveis, como seções do `.env` (o mesmo que o…
function M.of_project(project_id) — - As variáveis do projeto `project_id`.
function M.of_job(project_id, trigger_service_id) — - O que um job herda: as do serviço que o dispara (se houver) e as do - projeto.
types: Section

### job_draft_env.luau — As variáveis do job NOVO: o job ainda não existe, então ficam nesta lista e vão no próprio…
local publish()
function M.reset()
function M.delete(position)
function M.at(position)
function M.set_key(position, key) — - Muda a linha sem republicar a lista (o campo é de quem está digitando).
function M.set_value(position, value)
function M.vars() — - Como o JobCreate quer; chave vazia sai.

### jobs_api.luau — a conversa com a API dos jobs: devolve (resposta, nil) ou (nil, erro), sem store, toast nem diálogo.

### managed_database.luau — os databases gerenciados que um projeto usa: monta os comandos de criar e atualizar e fala com a…
local options(form)
local send(api, command) — Devolve o erro (ou nil se deu certo).
function M.update(api, id, form)
function M.delete(api, id)
types: Form

### migration.luau — iniciar a migração de um banco para um servidor compartilhado.
function M.complete(database, destination)

### project_name.luau — o nome de um projeto.
function M.reserved(name) — - O nome do sistema que `name` repete, se for o caso.
function M.is_reserved(name)
function M.problem(name) — - O que impede o nome; nil quando serve (vazio fica a cargo de quem chama).

### recovery_kit.luau — lê o arquivo de recuperação (`.rpkit`) que o daemon gera junto com a chave (Settings → Chave de…
function M.crc32(bytes) — - CRC-32 (IEEE), bit a bit — o mesmo do daemon.
local u16_at(bytes, at) — - `u16` little-endian que começa no byte `at` (1-based); `nil` se faltar.
local u32_at(bytes, at) — - `u32` little-endian que começa no byte `at` (1-based); `nil` se faltar.
function M.decode(bytes) — - Lê e confere o arquivo.
types: Kit

### registry_api.luau — a conversa com a API do registry embutido: devolve (resposta, nil) ou (nil, erro), sem store, toast…
function M.gc(api)
function M.token_list(api)

### remote_env_import.luau — "Importar de outro servidor" (docs/plano-importar-env-e-secrets-entre-servidores.md): as contas…
local here_label(here)
function M.variable_rows(plan)
function M.secret_rows(plan)
function M.chosen_keys(variables)
function M.chosen_secrets(secrets)
types: VariableRow, SecretRow

### remote_network.luau — o Model da rede entre servidores (docs/plano-rede-entre-servidores.md): os servidores rustploy…
function M.is_fetched()
function M.servers()
function M.contents()
function M.server(id)
function M.refresh_servers(signal) — - Busca a lista de servidores (Command::RemoteServerList).
local replace_server(server)
function M.test(id) — - Testa de novo a conexão e grava o estado (Command::RemoteServerTest).
function M.delete(id)
function M.load(server_id) — - Os projetos e serviços do servidor remoto: um ProjectList e um - ServiceList por projeto, pelo…
function M.is_loaded(server_id)
function M.reset() — Para os testes: começa do zero.
types: Contents

### routes_store.luau — o Model das rotas próprias (tela Ingress): as rotas do último RouteList, as linhas de caminho do…
local trim(text)
local blank_rule(path_prefix)
local services_of(snap)
local service_name(snap, service_id)
function M.project_options(snap)
function M.service_options(snap, project_id)
local target_label(snap, route)
function M.load(api, snap) — Busca as rotas, guarda por id e devolve as linhas da tabela.
function M.publish_list(target, api, snap) — Busca as rotas e publica a lista (e a contagem) no store que lhe passam.
function M.route(route_id)
function M.publish_rules(target) — Publica as linhas de caminho no store que lhe passam.
function M.open_form(snap, route) — O formulário do editor (nova rota ou a partir de `route`) e as linhas de caminho correspondentes.
function M.reset_rule_services() — Trocar de projeto zera o serviço de cada linha (os serviços são do projeto).
function M.rule_add()
function M.rule_remove(index_text) — Remove a linha `index_text` (sempre sobra ao menos uma); devolve se removeu.
function M.rule_at(index_text)
function M.build_route(form) — Monta a rota a gravar a partir do formulário (o estado do VM do editor).
function M.save(api, route) — Devolve o erro (ou nil se gravou).
function M.delete(api, route_id) — Devolve o erro (ou nil se apagou).
types: RuleRow, Option, Form

### runtime_api.luau — a conversa com a API do runtime (containers, imagens, volumes e redes do host): limpeza em lote e…
function M.prune_networks(api)

### runtime_cleanup.luau — a configuração da limpeza automática do Docker: da `RuntimeCleanupConfig` do daemon para os campos…
function M.form(config)
local recurrence(form)
local retention_hours(value) — Horas de retenção do formulário → inteiro >= 0; vazio ou inválido volta ao padrão (168 = uma…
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

### service_graph.luau — as dependências serviço por serviço: a árvore e o grafo da tela Dependências.
function M.build(graph) — - Os serviços com alguma ligação e as ligações entre eles, uma por par e - sentido.
function M.only_project(model, project_id) — - Só o que toca o projeto: os serviços dele e os vizinhos diretos.
local targets_of(model)
local levels_of(order, targets) — Quantas ligações há até o fim da cadeia mais comprida.
local reach_of(targets, start)
function M.tree(model, project_id, toggled) — - As linhas visíveis da árvore, na ordem.
local groups_of(model) — Os grupos de serviços ligados entre si, do maior para o menor.
local crossings(segments, column)
local copy_layers(layers)
local mean(list, values)
function M.layout(model) — - O grafo: o canto de cima à esquerda de cada serviço e as curvas de cada - ligação.
local at(curve, t)
function M.line_path(link) — - O traço de uma ligação (`d` de um `path`): contínuo quando há uso, - tracejado quando há só…
function M.arrow_path(link) — - A ponta da seta, encostada no serviço usado.
types: Point, Curve, Node, Link, Model, Row, DrawnLink, Layout

### service_runtime.luau — o que a aba Avançado edita no serviço: réplicas, comando de execução, autostart e auto-deploy pelo…
function M.form(spec)
function M.apply(spec, form)
types: Form

### service_spec.luau — o spec de um serviço: o que fala com a API (ServiceGet → muta → ServiceUpdate) e o que transforma…
function M.from_prop(raw) — O `spec` que chega numa prop `type = object` de ViewModel.
function M.remove_domain(spec, domain)
function M.parse_port(text) — Porta válida (1..65535) ou nil.
function M.host_port_problem(text) — O que há de errado com o texto de uma porta do formulário (vazio vale).
function M.container_port_problem(text)
function M.remove_tcp_port(spec, host_port)

### service_volume.luau — montar um volume num serviço: valida o que se digitou e fala com a API.

### shared_access.luau — dar a um projeto acesso a um item da Infra: o que ele já tem lá, se o nome do recurso serve e o…
function M.has_access(item, project_id) — - Se o projeto já alcança a instância.
function M.suggested_name(resource_kind, project_name) — - Um nome válido tirado do nome do projeto: `Loja Nova` vira `loja_nova` (ou - `loja-nova` num…
function M.name_problem(resource_kind, name) — - Por que o nome não serve (nil = serve).
types: Form

## rustploy-gui/views/scripts/infra/

### download.luau — salvar um arquivo "para baixar" (chave de recuperação, token do registry): vai direto para a pasta…
function M.save_dotenv(owner, dotenv) — - Pergunta onde salvar o `.env` de `owner` (serviço, job ou projeto) e grava.

### revision.luau — Manda os campos do cabeçalho voltarem ao valor do servidor.
function M.bump()

### screen_stores.luau — o estado que stream e handlers gravam e as telas leem, agrupado por quem lê (`app_store` do…
function M.publish_state_git(values) — O que `presentation/state_git.context` devolve, espalhado pelos dois stores.
function M.of(...) — A lista de stores de um ViewModel: `store = Stores.of(Stores.a, Stores.b)`.

### state.luau — estado mutável compartilhado entre todos os handlers/*.luau (mesmo interpretador, mesma tabela…
local new_session()
types: DeployTrack, Session, State

## rustploy-gui/views/scripts/infra/net/

### api.luau — cliente HTTP/JSON da API do daemon.
function M.auth_headers(token) — - Só o header `Authorization` (tabela vazia quando não há token).
function M.failure_text(http_response) — - O texto de uma falha de transporte/HTTP: a mensagem do motor quando a - requisição nem chegou a…
local decode_body(body) — - Decodifica o corpo; `ok=false` quando não é JSON.
function M.probe(base_url) — - Sonda `GET /api/version` (leitura pura: o cliente repete 1× sozinho numa - falha de rede).
function M.new(base_url, token)
types: Client

### legacy.luau — um daemon de antes do nome "Runtime" fala `Docker*` / `docker_*`.
function M.old_command(command) — - O mesmo comando com o nome antigo; nil quando ele não mudou de nome.
function M.response(response) — - A resposta de um daemon antigo com o nome atual.
function M.frame(frame) — - Um quadro do SSE (snapshot, patch ou evento) com os nomes atuais.

## rustploy-gui/views/scripts/presentation/

### dashboard.luau — builders de lista do dashboard (deployments/projects/ services/docker/ingress/monitoring/deploy…
local grid_cols()
local description_first_line(description) — Primeira linha não vazia da descrição, cortada para caber no card.
local description_whole(description) — Descrição inteira, aparada: é o que o popover do cartão de serviço mostra.
function M.job_grid(rows_json, show_owner) — Cards de job em fileiras de N colunas.
function M.runtime_rows(service_pairs, term) — Linhas Docker (containers gerenciados) derivadas dos serviços, ordenadas.
function M.runtime_containers(containers, term) — Containers do host (RuntimeContainerInfo): todos, rodando + parados.
function M.ingress(service_pairs) — Ingress: uma linha por rota de domínio (não filtrado pela busca).
local deploy_step_index(state)
local deploy_stepper(info)
local iso_to_epoch_seconds(iso_timestamp)
function M.deploy_engine_detail(info)
function M.deploy_engine_detail_steps(info)
local item_label(info, budget) — A fila do Deploy Engine tem deploys, execuções de job e aquecimentos de job.

### explorer_search.luau — a busca por nome do menu Iniciar e do filtro do Explorador.
function M.fold(text) — - O texto em minúsculas e sem acentos.
function M.rank(name, folded_term) — - 1 se `name` começa com o termo, 2 se só o contém, nil se não o tem.
function M.find(list, term) — - Os nós de `list` (e de dentro deles) cujo nome casa com `term`.

### explorer_selection.luau — as regras da seleção do Explorador: o que um clique (com Ctrl ou Shift) escolhe, que grupo os itens…
local position_of(list, wanted)
local set_of(list)
function M.group(items)
local all_services(items) — - Se a ação é dos serviços: os de um projeto e os da Infra, juntos ou não.
local is_job(item)
local is_copyable(item)
local is_pinnable(item)
local only_jobs(items)
function M.actions(items) — - As ações que valem para o grupo inteiro, na ordem do menu.
function M.is_group_action(action) — - Se `action` é uma das ações de grupo.
function M.blocked_reason(action, items) — - Por que a ação não vale para estes itens (nil = vale): nada escolhido, um - grupo misto demais ou…
function M.main_action(items) — - A ação do botão azul da barra para o grupo: "" quando nenhuma vale.
types: Item, Group, Action, Gesture, Block

### explorer_tree.luau — a árvore do Explorador (docs/plano-explorador.md): projetos como pastas, serviços e jobs como…
local safe(id) — O caminho usa "/" entre os ids, e o conjunto de abertos separa caminhos por vírgula, ponto e…
local lower(text)
local by_name(left, right)
local add(parent, child)
local folder(child, icon)
local file(child, icon) — O nome com o ícone na frente e o ponto de estado atrás: é o que o `treeview` desenha (ele só mostra…
local service_icon(spec)
local service_type(spec)
local service_detail(spec)
local fill_service(child, record)
local fill_job(child, summary)
local infra_projects(item) — Os projetos com quem cada item da Infra divide acesso: os da lista de acesso e os donos de um…
local link_detail(resources) — O que o atalho diz na pasta: os recursos do projeto, senão de onde ele vem.
function M.remote_status(server)
local network_root(network) — A pasta Rede: um servidor remoto por subpasta e, depois de aberto, os projetos e serviços dele.
function M.build(input) — - Monta a árvore.
function M.folder_of(index, path) — - A pasta que a lista da direita mostra para o nó escolhido: ele mesmo se é - pasta, senão a pasta…
function M.tone(item) — O tom do estado, que pinta o ponto e o selo: um dos modificadores…
local svg_name(item, opened)
local hue(item) — A cor do ícone: azul no projeto, verde no que vem da Infra, cinza no resto.
local caption(item) — A legenda curta sob o nome, na vista de ícones: `serviço · rodando`.
function M.has_content(item) — - Se a pasta tem serviço ou job dentro: o daemon recusa excluir um projeto - assim.
function M.rows_of(list) — - As linhas de uma lista de nós (a pasta aberta, ou as raízes).
function M.rows(folder_node) — - As linhas da lista da direita: os filhos da pasta, na ordem da árvore.
function M.crumb(index, path) — - O caminho legível no topo: `loja › homologação › api`.
function M.address(index, path) — - O endereço de um caminho: `rp://loja/worker`, `rp://Infra/Bancos`.
local child_named(list, name)
function M.resolve(roots, address) — - O caminho de um endereço digitado, sem distinguir maiúsculas e com o - `rp://` opcional.
function M.find(index, kind, ref) — - O nó de um objeto do daemon (`kind` + `ref`), onde quer que esteja.
function M.icon(item) — - O ícone monocromático de um nó (as abas e a barra de endereço).
function M.ancestors(path) — - Os caminhos de todos os ancestrais de um nó, para abrir a árvore até ele.
types: Kind, Node, Index, RemoteContents, NetworkInput, Input, TreeRow, FolderRow

### format.luau — fachada: reexporta os builders de views/scripts/fmt_*.luau sob um único módulo, para os handlers…

### git.luau — builders dos provedores/repositórios/branches Git conectados (Gitea/GitHub) — Settings → Git e o…
local kind_label(kind) — Rótulo amigável do tipo de provedor a partir do enum do wire (GitProviderKind).
function M.git_providers(providers)
function M.git_repos(repositories)
function M.git_branches(branches, chosen) — - As branches da lista.
function M.is_repo_chosen(typed, chosen) — - O texto do campo com filtro ainda é o do repositório escolhido? Se não, a - pessoa digitou e não…
types: GitProviderRow, GitRepoRow, GitBranchRow

### grid_layout.luau — onde cada item fica numa grade de células (a pasta do Explorador e a área de trabalho).
local fit(block, columns) — A largura que um item ocupa de fato: um maior que a grade fica com ela inteira.
local valid(cell) — Uma célula gravada à mão ou por uma versão antiga pode não ser célula.
local next_cell(at, block, columns)
local is_free(block, at, placed)
function M.drop_move(blocks, move) — - O que a `surface` avisou: o item solto e, num arrasto em grupo, os demais - de `keys`, todos…
function M.read(saved, legacy_columns) — - As posições que se leem do `storage`: só as células válidas.
types: Block, Cell, Positions, Move

### infra_view.luau — o que a tela Infra lê dos stores, derivado do Model (domain/infra_store): cartões por categoria…
local projects()
local cards(category) — Uma grade de cards por categoria, com o MESMO card de serviço do projeto.
local publish_access() — Aba "Acessos" do item aberto na tela de serviço.
function M.publish()
function M.load()

### jobs.luau — formata Job/JobSummary/JobRun (tarefas one-shot via docker-compose) pra exibição: tela global…
function M.recurrence_label(recurrence) — Resumo textual de uma `Recurrence?` (serde externally-tagged: `nil` = só manual…
function M.run_status(run) — `run == nil` (nunca rodou) / `run.success == nil` (rodando agora) /`true`/`false` (ok/falhou).
function M.warm_reason(reason) — O motivo de "frio" vem do daemon em português, com partes variáveis (a imagem, a data da limpeza).
function M.service_warm_status(warm) — Aquecimento de um serviço com build (`ServiceWarmStatus`); `nil` = sem build, sem selo.
function M.warm_status(warm) — Rótulo/cor do aquecimento de um job.
function M.description_line(description) — Primeira linha não vazia da descrição, para as listas.
function M.detail(summaries_json, job_id) — A linha do job aberto na tela do job: lista de um item (ou vazia, se sumiu).
function M.pre_deploy_queue(spec, jobs) — Fila de checks de pré-deploy do serviço (aba Advanced), na ORDEM configurada, com o nome resolvido…
function M.pre_deploy_available(spec, jobs) — Jobs do projeto que AINDA NÃO estão na fila — opções do `<select>` de "adicionar à fila" (evita…
function M.runs(runs) — Histórico de execuções (`Command::JobRunHistory`) — usado pra listar runs e abrir "Ver logs"…

### notifications.luau — os textos das notificações e dos lembretes: datas, prazos, antecedências e a situação dos e-mails.
function M.moment(timestamp) — - "26/12/2027 09:00", na hora desta máquina.
function M.timestamp(day, clock) — - Uma data e uma hora desta máquina como o daemon espera, com o fuso junto -…
function M.time_left(timestamp) — - Quanto falta para `timestamp`, em dias de calendário.
function M.advance_caption(advance) — - "1 mês antes", "7 dias antes", "na hora".
function M.advance_rows(advances)
function M.moments(timestamps) — - As datas dos avisos, separadas por "·".
function M.repeats(every_months) — - "todo ano", "a cada 3 meses", ou vazio para o que não repete.
function M.delivery(delivery) — - A situação de um e-mail: "Eu: enviado", "Eu: falhou: senha recusada".
function M.open_dues(views) — - O vencimento em aberto de cada lembrete, em instante UTC.
function M.reminder_row(view)
types: AdvanceRow, NoticeRow, ReminderRow

### registry.luau — formata repositórios/tags do registry OCI embutido pra exibição na sub-aba Runtime > Registry.
function M.repos(repositories, term) — Lista de repositórios (filtrada pela busca global, como runtime_images etc.).
function M.tags(tags)
function M.tokens(tokens) — Tokens de acesso (Basic auth) — sem filtro de busca (lista tipicamente pequena, buscada uma vez ao…
types: RegistryTagRow

### registry_view.luau — a lista de tokens do registry no store `registry` (`registry_tokens`, `registry_tokens_count`).
function M.refresh_tokens()

### remote_network.luau — os textos da rede entre servidores (docs/plano-rede-entre-servidores.md): a linha de um servidor na…
function M.server_row(server)
function M.endpoint_label(endpoint) — - `https://api.exemplo.com` ou `http://10.0.0.5:8080`: a porta padrão do - esquema não aparece.
function M.endpoint_kind_label(endpoint) — - O tipo do endereço, para a escolha no formulário.
function M.env_names(link) — - O nome de cada variável que o remote link entrega: o prefixo e o sufixo, - ou o nome trocado em…
types: ServerRow, LinkRow

### repo_refs.luau — a situação do repositório Git de cada serviço e job (`repo_refs` do snapshot).
function M.by_id(repo_refs)
local broken_reason(repo_ref)
function M.view(repo_ref)
function M.notices(repo_refs)
types: RepoRef, ById, View, Notice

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
types: DotenvSection

### service_overview.luau — o cabeçalho e a aba "Geral" do serviço aberto no Explorador: de onde ele vem, como roda, o que…
local row(label, value)
local last_deployment(input) — O último deployment do serviço (a lista do snapshot vem do mais novo para o mais velho, mas não…
local source_kind(spec)
local subtitle(input)
local percent(used, total)
function M.build(input) — - Os campos do store `service_overview`.
types: Overview, Input

### state_git.luau — a sincronização do estado com o git (Fases 6 e 7 de docs/arquivo/plano-backup-estado-em-git.md)…
local short(sha)
local time_label(iso_timestamp)
function M.alert_message(status) — Texto do aviso do topo, ou "" quando está tudo bem (nada a mostrar).
function M.pending_ids(status) — Conjunto de ids de serviço com "mudança pendente de deploy".
function M.removed_rows(status) — Linhas da lista "Removidos no git" (JSON): quem sumiu e quando.
local audit_tab(kind, what) — A aba em que cada tipo de achado se edita, por dono: variável, texto do compose, e o resto (secret…
function M.container_owner(container) — Dono de um container na lista Runtime: o órfão ("removido no git") é dito como tal; senão…
types: AuditTarget

### time.luau — timestamps e durações.
function M.time_hms(iso_timestamp) — HH:MM:SS local de um timestamp do daemon.
function M.server_clock(server_time, iso_timestamp) — "HH:MM:SS" do relógio do servidor, no fuso **dele**: é o trecho de hora do RFC 3339 que o daemon…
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
function M.fields(value) — - Os campos de um dado que veio de fora (broadcast, storage); vazio quando - não é uma tabela.
function M.text_field(value, name) — - O campo `name` de um dado de fora como texto ("" se faltar).
function M.parse_secret_ref(text)
function M.valid_env_key(key) — Nome de env var aceito: começa com letra ou `_`; o resto são letras, dígitos, `_`, `.` e `-`.
function M.confirm_env_key(key, existing_json) — Valida a chave nova antes de gravar: nome inválido avisa e aborta; chave que já existe pede…
function M.parse_dotenv(text) — Parseia um blob .env em (vars, comments, errors).
function M.dotenv_errors_message(errors) — Resumo de `errors` para um toast: as 3 primeiras e "+N".
function M.oauth_redirect_uri(base, provider_segment) — URI de callback OAuth que o usuário registra no app do provedor.
function M.looks_like_git_url(url) — Heurística: a URL denota um repo Git (clonar+buildar) e não uma imagem.
function M.normalize_url(raw) — Normaliza a entrada de URL do login para uma base HTTP(S) sem barra final.
function M.decode_list(value) — Um campo JSON de store pode ser a TABELA (gravada como tabela ou semeada com `json.array({})`) ou o…
function M.is_true(value) — Um booleano de store chega como o `boolean` (um checkbox/toggle que o motor grava direto, ou…
function M.is_false(value) — O par de `is_true`.
function M.list_is_empty(value) — `true` se o campo JSON de store é uma lista vazia (ou não é uma lista legível).
function M.seed(store, fields) — Grava o padrão de cada campo do store na chave crua: um widget ligado por nome (`::value`…

### hour_minute.luau — "HH:MM" ↔ hora e minuto, saturando na faixa válida.
function M.hour_minute_join(hour, minute) — (hour, minute) -> "HH:MM".
function M.hour_minute_split(hour_minute_text) — "HH:MM" -> hour, minute (números).

## rustploy-gui/views/scripts/types/

### kinds.luau — os valores fixos que as telas e os scripts dividem.
types: EnvScope, Frequency, GitSyncMode, SourceKind

### protocol.luau — GERADO pelo daemon (src/protocol/luau_types.rs) a partir do esquema de `Command`, `Response` e…
types: ActiveDeployInfo, AdvanceUnit, ArchiveSource, BackupDestination, BackupDestinationView, BackupEntry, BackupPolicy, BackupRun, BuildLogLine, Command, ComposeSource, ContainerMetricsPoint, DaemonStatus, DashboardCheck, DashboardProject, DashboardService, DataPart, DeliveryStatus, DependencyEdge, DependencyGraph, DependencyKind, DependencyProject, DependencyService, DeployBatchItem, DeployBatchStatus, DeployEngineSummary, DeployState, Deployment, DeploymentSummary, DomainRoute, EmailCheck, EmailCheckResult, EmailRecipient, EmailSecurity, EmailSettings, EmailSettingsView, EnvComment, EnvVar, EnvVarValue, EnvironmentComparison, EnvironmentOf, EnvironmentServicePair, EnvironmentSummary, Event, GitAccount, GitAuthMode, GitBranch, GitProvider, GitProviderKind, GitRepo, GitRepoPin, GitRepoPinResult, GitRepoRef, GitRepoRefHealth, GitRepoRefStatus, GitSource, Healthcheck, HealthcheckKind, ImportWarning, InfraAdoptPlan, InfraCategory, InfraDeliveredEnv, InfraFile, InfraItem, InfraResource, InfraResourceKind, IngressDomainRoute, IngressPortRoute, IngressSnapshot, Job, JobGitSource, JobRun, JobSummary, JobWarmStatus, LinkResource, LogEntry, LogExecution, LogHistoryEntry, LogStream, ManagedContainer, ManagedDatabase, ManagedDatabaseCreateReq, ManagedDatabaseUpdateReq, Migration, MigrationStartReq, MigrationStep, Notification, NotificationDelivery, NotificationLanguage, NotificationSeverity, NotificationSource, NotificationTemplate, PathRule, PlaintextFinding, PlanVar, PortSuggestion, Project, ProjectEnvChoice, ProjectEnvState, ProjectEnvStatus, QueueItemKind, RecoverService, Recurrence, RegistryRepoInfo, RegistryRetentionConfig, RegistryStatusInfo, RegistryTagInfo, RegistryTokenInfo, Release, ReleaseChange, ReleaseDiff, ReleaseImageStatus, Reminder, ReminderAdvance, ReminderInput, ReminderPreview, ReminderView, RemoteEndpoint, RemoteEndpointKind, RemoteEnvHere, RemoteEnvImportItem, RemoteEnvImportOutcome, RemoteEnvImportPlan, RemoteEnvImportSecret, RemoteEnvImportVariable, RemoteLink, RemoteLinkEnvPreview, RemoteLinkPlan, RemoteSecretCopyResult, RemoteSecretLocation, RemoteServer, RemoteServerScheme, RemoteServerStatus, RemoteServiceSecretCopy, ResourceLimits, Response, Route, RouteAction, RouteBasicAuth, RuntimeCleanupConfig, RuntimeCleanupLastRun, RuntimeCleanupResourceResult, RuntimeContainerInfo, RuntimeImageInfo, RuntimeNetworkInfo, RuntimeVolumeInfo, SecretKind, SecretMoveOp, SecretOnExists, ServerRecoverInfo, Service, ServiceBackups, ServiceDataPlan, ServiceExportPlan, ServiceImportReport, ServiceImportReq, ServiceLink, ServiceSource, ServiceSpec, ServiceStatus, ServiceWarmStatus, SharedAccess, SharedServerConfig, StateGitCommit, StateGitRejected, StateGitRemoved, StateGitResolveChoice, StateGitStatus, StateTransition, SystemMetricsPoint, TcpPortRoute, UpdateInfo, UpdateProgress, UpdateStage, VolumeInfo, VolumeMount, VolumeMountUse, WarmAfterCleanupTarget, WarmAfterCleanupTargets, WarmTargetKind, WizardCreateReq, ResponseFields

### rows.luau — as linhas de lista que mais de uma tela mostra: opções de select e o histórico de execuções.
types: Option, NamedOption, ValueOption, LogExecutionRow

### snapshot.luau — o snapshot do painel (`Command::Snapshot` e o SSE), com os tipos gerados do daemon…
types: SnapshotProject, SnapshotServiceRecord, SnapshotService, NotificationInbox, Snapshot
