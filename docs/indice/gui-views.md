# Índice: rustploy-gui: telas e componentes .gv, estilos

> Gerado por `make index`; não editar à mão. Sem números de linha:
> `grep -n "nome" <dir><arquivo>` dá a linha. Cada item: `nome(params) — doc`.
> `.gv`: `<app>`/`<screen>`/`<component>`, `props`, `imports` (`link(rel = import)`), `usa` (componentes instanciados), `script`, `telas` (as `screen(name = …)` do app), `views` (valores de `@view ==`), `abas` (valores de `@tab`/`@*_tab`), `handlers` (`on_*` e `action`, funções Luau) e `motor` (ações do glacier: `window.close`…).
> Luau: `function x(a)` = global (handler que o `.gv` chama pelo nome), `local x(a)` = privada, `function M.x(a)` = exportada pelo módulo.

## rustploy-gui/views/

### app.gv — Raiz do app: a janela (tamanho, decorações), tema, fontes, bandeja e as telas, uma por arquivo…
<app>
telas: app, log, new_job, new_service, new_project, new_registry_token, service_export, services_reorder
motor: notifications.toggle, tray.open, tray.quit

### home.component.gv — Telas globais da sidebar, cada uma numa seção por valor de view: Monitoring, Ingress, Deploy…
<component>
imports: HomeDeployEngine, HomeDocker, HomeInfra, HomeIngress, HomeMonitoring, HomeRunning, HomeSchedules, HomeSettings, HomeVolumes
views: running, monitoring, ingress, deploy_engine, docker, volumes, infra, settings, schedules, support

### log_window.screen.gv — Janela de LOGS AO VIVO (runtime OU build): motor Glacier próprio e ISOLADO do app principal, aberta…
<screen>
script: scripts/log_window.luau
handlers: copy_ctx, log_window_load_older
motor: textarea_end, textarea_top, window.close, window.drag, window.maximize, window.minimize, window.resize

### login.component.gv — Tela de login: um campo, o token de conexão (base64 de host:porta::token), com um select dos…
<component>
props: seed
imports: ManualCommand
usa: ManualCommand
handlers: forget, language_select_english, language_select_portuguese, submit, type_token, update_app_apply, update_app_cancel

### main_window.screen.gv — Janela principal: titlebar própria, bordas de resize e o login ou o shell, com o script…
<screen "Rustploy">
imports: Login, Shell
usa: Login
script: scripts/app.luau
motor: window.close, window.drag, window.maximize, window.minimize, window.resize

### new_job_window.screen.gv — Janela "Novo job": motor Glacier próprio, aberto por open_window a partir do app principal…
<screen "t(">
imports: JobForm, PickerRow
usa: JobForm, PickerRow
script: scripts/new_job_window.luau
handlers: cancel, new_job_back, new_job_pick_no_service, new_job_pick_project, new_job_pick_service
motor: window.close, window.drag, window.minimize

### new_project_form.screen.gv — Janela "Novo projeto": motor Glacier próprio, aberto por open_window a partir do app principal…
<screen "t(">
imports: NewProjectFields
script: scripts/new_project_window.luau
motor: window.close, window.drag, window.minimize

### new_registry_token_window.screen.gv — Janela "Novo token do registry": motor Glacier próprio, aberto por open_window a partir do app…
<screen "t(">
imports: RegistryTokenSteps
script: scripts/new_registry_token_window.luau
motor: window.close, window.drag, window.minimize

### new_service.component.gv — Wizard "Novo serviço" (view=new_service): tipo → formulário por tipo, espelhando o fluxo do antigo…
<component>
imports: AppForm, DatabaseForm, ImportForm, PickerRow, TemplateForm, TemplateRow, TemplateSearch
usa: AppForm, DatabaseForm, PickerRow, TemplateForm, TemplateRow
handlers: new_service_back, new_service_broker, new_service_cancel, new_service_database, new_service_kind, new_service_pick_template, new_service_storage

### new_service_window.screen.gv — Janela do wizard "Novo serviço": motor Glacier próprio, aberto por open_window…
<screen "t(">
imports: NewServiceWizard, PickerRow, TemplateRow
script: scripts/new_service_window.luau
motor: window.close, window.drag, window.minimize

### service.component.gv — Detalhe de um serviço: cabeçalho com ações (deploy, stop, reload) e as abas General (fonte)…
<component>
imports: ServiceAccessTab, ServiceAdvancedTab, ServiceConnectionTab, ServiceDadosTab, ServiceDatabasesTab, ServiceDeploymentsTab, ServiceDescription, ServiceDomainsTab, ServiceEnvironmentTab, ServiceGeneralTab, ServiceHealthcheckTab, ServiceJobsTab, ServiceLogsTab, ServiceMigrarTab, ServiceTitle, TabButton
usa: ServiceAccessTab, ServiceAdvancedTab, ServiceConnectionTab, ServiceDadosTab, ServiceDatabasesTab, ServiceDeploymentsTab, ServiceDescription, ServiceDomainsTab, ServiceEnvironmentTab, ServiceGeneralTab, ServiceHealthcheckTab, ServiceJobsTab, ServiceLogsTab, ServiceMigrarTab, ServiceTitle, TabButton, rp-badge
abas: general, connection, environment, domains, migrar, dados, databases, access, deployments, jobs, healthcheck, logs, advanced
handlers: nav_infra, open_export_window, open_logs_window, open_project, service_deploy, service_rebuild, service_reload, service_stop, service_warm, tab

### service_export_window.screen.gv — Janela "Exportar serviço": motor Glacier próprio, aberto por open_window a partir do app principal…
<screen "t(">
imports: ExportActions
script: scripts/service_export_window.luau
handlers: export_all, export_none, export_suggested, export_toggle
motor: window.close, window.drag, window.minimize

### services_reorder_window.screen.gv — Janela "Reordenar serviços": motor Glacier próprio, aberto por open_window a partir do app…
<screen "t(">
script: scripts/services_reorder_window.luau
handlers: cancel, services_reorder_apply, services_reorder_drag
motor: window.close, window.drag, window.minimize

### shell.component.gv — Casca do app conectado: sidebar, topbar e as views de projeto (Deployments, Projects, serviços de…
<component>
imports: DeploymentsView, HomeViews, JobView, LoadingRow, NavItem, PickerRow, ProjectCard, ProjectServicesView, ProjectsView, RunningCard, ServiceCard, ServiceDetail, StatCard, StateCell, TabButton, TableLink, TemplateRow, TopSearch, rp-badge
usa: NavItem
views: job
handlers: disconnect, nav_deploy_engine, nav_deployments, nav_docker, nav_infra, nav_ingress, nav_monitoring, nav_projects, nav_running, nav_schedules, nav_settings, nav_support, nav_volumes, state_git_open, stop_all
motor: app:drawer::toggle:menu

## rustploy-gui/views/components/

### accept_links_toggle.component.gv — A trava do banco compartilhado: aceita vínculos novos de outros projetos?
<component>
props: owner, server, caption
handlers: flip

### add_env_form.component.gv — "Nova variável" do projeto, do serviço ou do job.
<component>
props: scope, owner
handlers: submit, use_secret

### add_secret_form.component.gv — "Novo secret" do projeto, do serviço ou do job.
<component>
props: scope, owner
handlers: submit

### badge.component.gv — Variante "badge" da célula de estado (mesmo ponto + rótulo, mas com o espaçamento/estilo de crachá…
<component>
props: color, label

### dotenv_editor.component.gv — O editor .env em texto (projeto, serviço e job).
<component>
props: scope, owner, server, revision
handlers: cancel, save

### env_row.component.gv — Uma variável de ambiente editável no lugar (projeto, serviço ou job): chave e valor sem borda…
<component>
props: scope, row
handlers: save, undo

### env_row.vm.luau — uma variável de ambiente editável no lugar (projeto, serviço ou job).
local decode(value)
local form(vm)
local changes(vm) — O que mudou em relação ao gravado: a chave nova (ou nil) e o valor novo.
local write(scope, key, rename_to, new_value) — Quem grava: o job tem o seu (job_env_core), projeto e serviço dividem um.
local load(vm)
comandos: undo, save

### export_actions.component.gv — Opção de valores, botões e a pré-visualização da janela "Exportar serviço".
<component>
handlers: copy_text, save, show

### filter_flag.component.gv — Um filtro de lista (checkbox).
<component>
props: flag, caption
handlers: flip

### infra_move_picker.component.gv — "Mover um serviço para a Infra".
<component>
props: session
handlers: pick

### job_card.component.gv — Card de job (Sidebar → Jobs e aba Jobs do projeto), com a cara do card de serviço.
<component>
props: filler, id, name, description, description_whole, description_truncated, description_popover_key, owner, recurrence, has_recurrence, next_run_at, enabled, running, last_run_id, last_run_label, last_run_kind, warm_label, warm_kind, warm_reason, is_warm
usa: rp-badge
handlers: job_delete, job_open, job_rebuild, job_run_cancel, job_run_now, job_toggle, job_warm, open_job_logs_window

### job_config.component.gv — Campos de configuração do job (fonte do compose, main service e recorrência).
<component>
props: part
imports: TabButton
usa: TabButton
handlers: pick_kind, pick_provider, pick_repo, pick_source

### job_description.component.gv — Descrição do job.
<component>
props: owner, server, revision
handlers: change

### job_env_panel.component.gv — Painel das envs e dos secrets de UM job, com os mesmos botões da aba Environment do serviço.
<component>
imports: AddEnvForm, AddSecretForm, DotenvEditor, EnvRow, SecretName
usa: AddEnvForm, AddSecretForm, DotenvEditor, EnvRow, SecretName
handlers: job_env_delete, job_env_reorder, job_env_text_toggle, job_env_to_project, job_env_to_secret, job_secret_copy, job_secret_delete, job_secret_hide, job_secret_reveal, job_secret_to_env, job_secret_to_project

### job_form.component.gv — O formulário de um job: a janela "Novo job" (`mode = "new"`) e a aba Geral da tela do job (`mode =…
<component>
props: mode, job_id, session
imports: JobConfig, NewJobEnvAdd, NewJobEnvRow
usa: JobConfig, NewJobEnvRow
handlers: create, new_job_back, new_job_env_delete, save

### job_title.component.gv — Título editável do job.
<component>
props: owner, server, revision
handlers: change

### loading_row.component.gv — Linha "Carregando dados…" com spinner.
<component>
props: note

### manual_command.component.gv — O comando de atualização manual: campo só de leitura com o Copiar colado.
<component>
props: value
handlers: copy_ctx

### move_target_picker.component.gv — Seletor do serviço de destino.
<component>
props: owner
handlers: pick

### nav_item.component.gv — Item de navegação da sidebar: ícone (sempre visível) + rótulo (some abaixo de 900px de largura…
<component>
props: label, icon, target, action, badge, extra

### new_job_env_add.component.gv — "Adicionar variável" da janela Novo job.
<component>
handlers: add, use_secret

### new_job_env_row.component.gv — Uma variável do job novo, editável no lugar.
<component>
props: var_number, secret, from_secret, stamp
handlers: type_key, type_value

### new_project_fields.component.gv — Campos da janela "Novo projeto".
<component>
handlers: cancel, submit

### picker_row.component.gv — Linha de escolha do wizard "Novo serviço": título + subtítulo à esquerda e um botão de ação à…
<component>
props: title, subtitle, button_label, action

### project_card.component.gv — Card de projeto da grade de Projetos: nome, contagem de serviços, a descrição (cortada, com popover…
<component>
props: id, name, service_count, running_count, description, description_short, description_truncated, description_popover_key, can_delete, filler, environment_label
handlers: delete_project, open_project

### project_description.component.gv — Descrição do projeto, no cabeçalho.
<component>
props: owner, server, revision
handlers: change

### project_title.component.gv — Nome do projeto, no cabeçalho.
<component>
props: owner, server, revision
handlers: change

### prune_bar.component.gv — "Limpar tudo, não só dangling" + o botão de limpeza.
<component>
props: kind, caption
handlers: clean

### registry_token_steps.component.gv — Os dois passos da janela "Novo token do registry": pedir e revelar.
<component>
handlers: copy_login, submit
motor: window.close

### running_card.component.gv — Card de serviço do painel "Em execução": o resumo especializado por tipo (branch para Git, motor…
<component>
props: filler, id, name, port, status_label, status_color, kind_label, branch, detail, domains, cpu, mem, checks, has_webhook, webhook, webhook_shown, reveal_label, has_warm, warm_label, warm_color
usa: rp-badge
handlers: copy_webhook, open_service, running_deploy, running_toggle_reveal, service_stop_id

### secret_name.component.gv — O nome de um secret, editável no lugar (renomeia sozinho; ver handlers/secret_rows.luau).
<component>
props: scope, secret, revision
handlers: change

### service_card.component.gv — Card de serviço da aba "Serviços" de um projeto — o análogo do ProjectCard.
<component>
props: id, name, description, description_whole, description_truncated, description_popover_key, port, status_color, status_label, has_warm, has_pending, warm_label, warm_color, warm_reason, cpu, mem, filler, can_delete, container_name, container_id, container_name_full, container_id_full, container_extra
usa: rp-badge
handlers: copy_container_id, copy_container_name, open_export_window, open_service, service_card_deploy, service_stop_id, stop_delete_service

### service_description.component.gv — Descrição no cabeçalho do serviço.
<component>
props: owner, server, revision
handlers: change

### service_title.component.gv — Título editável do serviço.
<component>
props: owner, server, revision
handlers: change

### stat_card.component.gv — Tile de KPI do cabeçalho (STATUS/UPTIME/SERVICES/CPU/…).
<component>
props: label, value, accent

### state_cell.component.gv — Célula de estado das tabelas: o ponto colorido "●" + o rótulo, ambos na mesma cor.
<component>
props: kind, label

### tab_button.component.gv — Botão de aba genérico.
<component>
props: label, current, target, action

### table_link.component.gv — Hiperlink de célula de tabela: o nome de um serviço ou de um projeto que abre a tela dele (os…
<component>
props: kind, id, label
handlers: open_project, open_service

### template_row.component.gv — Linha do catálogo de templates de aplicação: logo à esquerda (vetor ou raster conforme logo_kind)…
<component>
props: name, description, logo, logo_kind, action

### template_search.component.gv — Busca do catálogo de templates.
<component>
handlers: type_term

### top_search.component.gv — A busca da barra superior (filtra as listas).
<component>
handlers: type_query

### warm_toggle.component.gv — "Reaquecer após a limpeza": grava na hora (não é campo do spec).
<component>
props: owner, server, caption, locked
handlers: flip

### webhook_url.component.gv — A URL do webhook num campo só de leitura, com o Copiar colado.
<component>
props: url
handlers: copy_url

## rustploy-gui/views/home/

### adopt_volume.component.gv — Adotar um volume sem dono: o serviço (Application) e o caminho no container.
<component>
props: session
handlers: mount, volumes_adopt_cancel

### deploy_engine.component.gv — Seção `deploy_engine` (view = deploy_engine) das telas globais; importada por home.component.gv.
<component>
imports: EngineExecutandoTab, EngineFilaTab, EngineHistoricoTab, StatCard, TabButton
usa: EngineExecutandoTab, EngineFilaTab, EngineHistoricoTab, StatCard, TabButton
abas: fila, executando, historico
handlers: deploy_engine_tab

### docker.component.gv — Seção `docker` (view = docker) das telas globais; importada por home.component.gv.
<component>
imports: DockerContainersTab, DockerImagesTab, DockerNetworksTab, DockerRegistryTab, DockerVolumesTab, StatCard, TabButton
usa: DockerContainersTab, DockerImagesTab, DockerNetworksTab, DockerRegistryTab, DockerVolumesTab, StatCard, TabButton
abas: containers, images, volumes, networks, registry
handlers: docker_tab

### infra.component.gv — Tela Infra (handlers/infra.luau): bancos, brokers e armazenamentos que o servidor oferece aos…
<component>
imports: InfraMovePicker, ServiceCard
usa: InfraMovePicker, ServiceCard
handlers: infra_adopt, infra_plan_cancel, infra_refresh, open_infra_wizard_window

### ingress.component.gv — Seção `ingress` (view = ingress) das telas globais; importada por home.component.gv.
<component>
imports: RouteEditor, StatCard, TabButton, TableLink
usa: RouteEditor, StatCard, TabButton, TableLink
abas: custom, domains, ports
handlers: ingress_tab, route_delete, route_edit, route_new

### monitoring.component.gv — Seção `monitoring` (view = monitoring) das telas globais; importada por home.component.gv.
<component>
imports: StatCard, TableLink
usa: StatCard, TableLink

### route_editor.component.gv — Editor de uma rota própria.
<component>
props: session
imports: RouteRule
usa: RouteRule
handlers: add_rule, close, forward, pick_project, redirect, save

### route_rule.component.gv — Uma regra de caminho da rota.
<component>
props: rule_number, stamp, removable
handlers: pick_service, remove, toggle_strip, type_path, type_port

### running.component.gv — Seção `running` (view = running) das telas globais; importada por home.component.gv.
<component>
imports: RunningCard, StatCard
usa: RunningCard, StatCard
handlers: open_project

### schedules.component.gv — Seção `schedules` (view = schedules) das telas globais; importada por home.component.gv.
<component>
imports: JobCard, StatCard
usa: JobCard, StatCard
handlers: open_new_job_window

### settings.component.gv — Seção `settings` (view = settings) das telas globais; importada por home.component.gv.
<component>
imports: SettingsBackupsTab, SettingsGitSyncTab, SettingsGitTab, SettingsLanguageTab, SettingsMaintenanceTab, SettingsRecoverTab, SettingsRecoveryKeyTab, SettingsUpdatesTab, SettingsWebTab
usa: SettingsGitTab, SettingsMaintenanceTab
abas: web, git, maintenance, gitsync, backups, recoverykey, recover, updates, language
handlers: settings_tab_pick

### volumes.component.gv — Tela Volumes (handlers/volumes.luau): os volumes que guardam dados, com quem monta cada um (serviço…
<component>
imports: AdoptVolumeForm, FilterFlag, StatCard
usa: AdoptVolumeForm, FilterFlag, StatCard
handlers: volumes_adopt, volumes_refresh, volumes_remove

## rustploy-gui/views/home/deploy_engine/

### executando.component.gv — Aba "Executando" do Deploy Engine; importada por deploy_engine.component.gv.
<component>
imports: StateCell, TableLink
usa: StateCell, TableLink
handlers: deploy_engine_close_detail, deploy_engine_open_detail, queue_cancel

### fila.component.gv — Aba "Fila" do Deploy Engine; importada por deploy_engine.component.gv.
<component>
imports: TableLink
usa: TableLink
handlers: queue_cancel, queue_promote, queue_reorder, queue_toggle_pause

### historico.component.gv — Aba "Histórico" do Deploy Engine; importada por deploy_engine.component.gv.
<component>
imports: StateCell, TableLink
usa: StateCell, TableLink

## rustploy-gui/views/home/docker/

### containers.component.gv — Containers — um por serviço gerido pelo Rustploy (ligação com projeto/serviço é direta, já que o…
<component>
imports: StateCell
usa: StateCell
handlers: docker_prune_containers, docker_remove_container, docker_stop_container

### images.component.gv — Images — projeto/serviço é melhor esforço (inferido pela tag; imagens manuais/de terceiros ficam…
<component>
imports: FilterFlag, PruneBar, StateCell
usa: FilterFlag, PruneBar, StateCell
handlers: docker_remove_image

### networks.component.gv — Networks — projeto reconhecido pela convenção rp_net_&lt;id curto&gt;.
<component>
imports: FilterFlag, StateCell
usa: FilterFlag, StateCell
handlers: docker_prune_networks, docker_remove_network

### registry.component.gv — Registry — repositórios/tags do registry OCI embutido (Fase 1: só push/pull via docker CLI; sem…
<component>
imports: RetentionForm
usa: RetentionForm
handlers: registry_close_repo, registry_gc, registry_open_repo, registry_open_token_window, registry_remove_repo, registry_remove_tag, registry_remove_token

### retention_form.component.gv — Retenção de tags do registry: ligar e quantas tags manter.
<component>
props: saved_enabled, saved_keep_last
handlers: save

### volumes.component.gv — Volumes do motor, com o dono (serviço e projeto, pela etiqueta ou pela stack Compose) ou, se o…
<component>
imports: FilterFlag, PruneBar, StateCell
usa: FilterFlag, PruneBar, StateCell
handlers: docker_remove_volume

## rustploy-gui/views/home/settings/

### backups.component.gv — Settings → Backups: o destino S3 dos backups de dados dos serviços (plano em…
<component>
handlers: clear, recovery_key_open, save, test_connection

### backups.vm.luau — Settings → Backups: o formulário do destino S3.
local api()
local form(vm)
local apply_view(vm, view) — Espalha o que o daemon devolveu (sem a chave secreta) no formulário.
local failed(vm, problem)
comandos: save, test_connection, clear

### git.component.gv — Git: contas conectadas + formulário de conexão
<component>
props: providers, providers_count, public_base, modes
handlers: connect, copy_redirect, git_provider_delete, pick_kind, refresh
motor: open

### git.vm.luau — Settings → Git: o formulário de conexão de uma conta Gitea ou GitHub.
local settings()
local api()
comandos: pick_kind, connect, refresh, copy_redirect

### gitsync.component.gv — Settings → Sincronização: o estado de infra (projetos, serviços, jobs, secrets cifrados) versionado…
<component>
imports: GitSyncForm
usa: GitSyncForm
handlers: infra_download, recovery_key_open, state_git_allow_finding, state_git_block_again, state_git_dismiss_removal, state_git_resolve_local, state_git_resolve_remote, state_git_resume

### gitsync_form.component.gv — Configuração do Git Sync: modo, repositório, conta e branch.
<component>
props: saved_mode, saved_remote, saved_branch, saved_provider_id
handlers: save, state_git_clear, state_git_sync_now

### language.component.gv — Idioma: escolha do idioma da interface (antes ficava na barra do topo e no login).
<component>
handlers: language_select_english, language_select_portuguese

### maintenance.component.gv — Manutenção: limpeza automática de recursos do runtime sem uso (ver…
<component>
props: saved
handlers: run_now, save, warm_target_toggle

### maintenance.vm.luau — Settings → Manutenção: o formulário da limpeza automática do Docker.
local settings()
local saved(vm)
local form(vm)
comandos: save, run_now

### recover.component.gv — Settings → Recuperar: recuperar este servidor (git + chave de recuperação + backups no S3), Fase 4…
<component>
imports: RecoverForm
usa: RecoverForm
handlers: recover_cancel, recover_run

### recover_form.component.gv — Dados para recuperar o servidor.
<component>
handlers: load_kit, start

### recovery_file_form.component.gv — O que vai no arquivo de recuperação junto com a chave (parte do que o Git Sync usa).
<component>
props: saved_remote, saved_branch, saved_provider_id
handlers: generate

### recoverykey.component.gv — Settings → Chave de recuperação (plano em docs/arquivo/plano-chave-de-recuperacao.md).
<component>
imports: RecoveryFileForm
usa: RecoveryFileForm
handlers: recovery_key_copy, recovery_key_dismiss, recovery_key_save_again

### updates.component.gv — Atualizações: pergunta ao daemon se há release mais nova (Command::CheckUpdate).
<component>
handlers: copy_ctx, update_app_apply, update_app_cancel, update_apply, update_check_now, update_rollback

### web.component.gv — Web Server (default)
<component>
imports: WebServerForm
usa: WebServerForm
handlers: copy_ctx

### web_form.component.gv — E-mail do Let's Encrypt e domínio público do registry.
<component>
props: saved_email, saved_registry_domain
handlers: save

## rustploy-gui/views/new_service/

### app_form.component.gv — Nova aplicação ou stack Compose: só o nome; a origem se configura depois.
<component>
props: kind
handlers: create_application

### database_form.component.gv — Novo banco, broker ou storage do tipo escolhido no passo anterior.
<component>
props: session, default_db_name, default_user
handlers: create

### import_form.component.gv — Passo "Importar" do assistente: o que se digita é do ViewModel; o relatório da análise é do…
<component>
handlers: analyze, choose, clear, create, pick_file, use_provider

### template_form.component.gv — Configuração de um template: o nome é do ViewModel; cada variável tem o ViewModel dela.
<component>
props: session
imports: TemplateVar
usa: TemplateVar
handlers: submit

### template_var.component.gv — Uma variável de template.
<component>
props: var_number, var_label, var_hint, stamp
handlers: type_value

## rustploy-gui/views/service/

### access.component.gv — Aba "Acessos" de um item da Infra (handlers/infra.luau): quais projetos o alcançam, o que cada um…
<component>
imports: InfraGrantForm
usa: InfraGrantForm
handlers: infra_release, infra_remove, infra_revoke

### advanced.component.gv — Aba Avançado do serviço: autostart, auto-deploy pelo registry, dependências (ordem de subida) e…
<component>
imports: AcceptLinksToggle, AdvancedRuntimeForm, LinkPanel, PickAndAdd
usa: AcceptLinksToggle, AdvancedRuntimeForm, LinkPanel, PickAndAdd
handlers: consumer_delete, dependency_delete

### backup_policy.component.gv — Política de backup no S3: liga, frequência, horário (UTC), cópias e parar o serviço.
<component>
props: session, saved_enabled, saved_kind, saved_hours, saved_time, saved_weekday, saved_keep, saved_stop
handlers: save

### connection.component.gv — Connection (valores copiáveis)
<component>
usa: rp-badge
handlers: copy_ctx, shared_disable, shared_enable

### dados.component.gv — Dados do serviço: exportar/importar os volumes (ou o dump do banco)
<component>
imports: BackupPolicyForm, ExportData, VolumeAttachForm
usa: BackupPolicyForm, ExportData, VolumeAttachForm
handlers: data_confirm, data_pick_file, data_preview, service_backup_delete, service_backup_now, service_backup_refresh, service_backup_restore, service_volume_detach

### databases.component.gv — Databases (só no servidor compartilhado): os databases dele, para quais projetos, com Editar.
<component>
imports: EditSharedDatabaseForm, NewSharedDatabaseForm
usa: EditSharedDatabaseForm, NewSharedDatabaseForm
handlers: copy_ctx, shared_database_delete, shared_database_edit, shared_database_show

### deployments.component.gv — Deployments
<component>
imports: StateCell, WebhookUrl
usa: StateCell, WebhookUrl
handlers: delete_deployment, deployment_logs, regenerate_webhook, release_compare, release_diff_close, release_rollback

### domains.component.gv — Domains (editável): lista de rotas HTTP (domínio → porta de container, TLS por rota), mais o form…
<component>
props: service_id, domains, domains_count, tcp_ports, tcp_ports_count, suggestions, suggestions_count, action_message
handlers: add_domain, add_tcp_port, pick_port, remove_domain, remove_tcp_port, suggest_ports, toggle_tcp_tls

### domains.vm.luau — aba Domains: o que está sendo digitado nos dois formulários (domínio e porta TCP) e os comandos da…
local services() — Os handlers do serviço (salvar com toast e refazer o detalhe), pedidos só dentro dos comandos: o…
local find_row(list, field, value) — A linha de uma lista que chegou por prop, achada por um campo.
comandos: add_domain, remove_domain, add_tcp_port, toggle_tcp_tls, remove_tcp_port, suggest_ports, pick_port

### edit_shared_database.component.gv — Edição de um database compartilhado: variável, limites e como entregar.
<component>
props: session, saved_env, saved_limit, saved_timeout
handlers: save, shared_database_edit_cancel

### environment.component.gv — Environment
<component>
imports: AddEnvForm, AddSecretForm, DotenvEditor, EnvRow, SecretName
usa: AddEnvForm, AddSecretForm, DotenvEditor, EnvRow, SecretName
handlers: env_delete, env_export, env_reorder, env_text_toggle, env_to_project, env_to_secret, secret_copy, service_secret_delete, service_secret_hide, service_secret_reveal, service_secret_to_env, service_secret_to_project

### export_data.component.gv — Exportar os dados do serviço, cifrados ou não.
<component>
props: session, encrypt_default
handlers: export

### general.component.gv — General (source / build, editável)
<component>
props: session
imports: GeneralCompose, GeneralGit, GeneralGitea, GeneralRegistry, GeneralZip, LoadingRow, TabButton
usa: LoadingRow, TabButton
abas: git, zip, registry, gitea
handlers: save, select_provider_tab

### general_compose.component.gv — Editor do YAML de um serviço Compose (bancos/brokers); o corpo do `if @service_source_kind ==…
<component>
handlers: compose_volume_cancel, compose_volume_pick, insert_volume, revert_compose, save_compose

### general_git.component.gv — Sub-aba Git do provider: URL/imagem crua; corpo do `if @provider_tab == "git"` de…
<component>
handlers: save

### general_gitea.component.gv — Sub-aba conta conectada (Gitea/GitHub): picker conta/repo/branch; corpo do `if @provider_tab ==…
<component>
handlers: pick_account, pick_repo, save

### general_registry.component.gv — Sub-aba Registry do provider: escolhe repositório e tag do registry embutido; corpo do `if…
<component>
handlers: pick_image_repo, pick_image_tag, save

### general_zip.component.gv — Sub-aba Zip do provider: upload local com Dockerfile na raiz; corpo do `if @provider_tab == "zip"`…
<component>
handlers: archive_upload_cancel, save, upload_zip

### healthcheck.component.gv — Healthcheck (editável)
<component>
props: service_id, saved, kinds
handlers: save

### infra_grant.component.gv — Dar a um projeto acesso a um item da Infra (banco, vhost, bucket ou a instância).
<component>
props: service_id
handlers: grant

### jobs.component.gv — Aba "Jobs" do serviço: a fila de pré-deploy, na ordem em que roda, e os jobs que têm este serviço…
<component>
imports: JobCard, PickAndAdd
usa: JobCard, PickAndAdd
handlers: job_open, open_new_job_for_service, pre_deploy_check_delete, pre_deploy_check_reorder

### links.component.gv — Vínculos: os serviços que este USA (docs/plano-recursos-e-vinculos.md).
<component>
props: session
handlers: add, cancel, edit, link_delete, pick_target

### logs.component.gv — Aba Logs do detalhe do serviço (importada por service.component.gv).
<component>
handlers: log_exec_delete, log_exec_delete_selected, log_exec_open, log_exec_toggle, log_exec_toggle_all, open_logs_window

### migrar.component.gv — Migrar este banco para um servidor compartilhado
<component>
props: service_id, default_database
handlers: migration_discard, migration_refresh, migration_rollback, start

### new_shared_database.component.gv — Novo database num servidor compartilhado, para um projeto consumidor.
<component>
props: service_id
handlers: create

### pick_and_add.component.gv — Escolher um item e adicioná-lo: dependência, consumidor ou job de pré-deploy.
<component>
props: kind, service_id, count, label
handlers: submit_consumer, submit_dependency, submit_pre_deploy

### runtime.component.gv — O formulário de execução da aba Avançado: réplicas, comando de execução, autostart e auto-deploy…
<component>
props: service_id, saved, source_kind, run_args, warm_present, warm_checked, warm_locked, warm_locked_reason, action_message
imports: WarmToggle
usa: WarmToggle
handlers: save

### volume_attach.component.gv — O formulário "montar volume" da aba Data: um volume existente (ou um nome novo), o caminho no…
<component>
props: service_id
handlers: attach

## rustploy-gui/views/shell/

### deployments.component.gv — Lista de deployments (view = deployments); importada por shell.component.gv.
<component>
imports: StatCard, StateCell, TableLink
usa: StatCard, StateCell, TableLink
handlers: deployments_clear_finished

### destroy_environment.component.gv — Destruir ambiente: o nome digitado é a confirmação, com a escolha de apagar os dados.
<component>
props: session, name_hint
handlers: confirm_destroy, environment_destroy_cancel

### job.component.gv — Tela de um job (view = job), com a estrutura da tela de serviço.
<component>
imports: JobDescription, JobEnvPanel, JobForm, JobTitle, TabButton
usa: JobDescription, JobForm, JobTitle, TabButton, rp-badge
abas: general, env, runs, advanced
handlers: job_back, job_delete, job_rebuild, job_run_cancel, job_run_now, job_tab, job_toggle, job_warm, open_job_logs_window

### new_environment.component.gv — O nome do ambiente novo e o botão de criar.
<component>
handlers: create

### project_databases.component.gv — Aba "Bancos compartilhados" do projeto: os databases gerenciados que o projeto usa (a env var é do…
<component>
props: project_id, databases, databases_count, servers_count
handlers: cancel_edit, copy_url, delete, edit, save_edit, show, use

### project_databases.vm.luau — aba "Bancos compartilhados" do projeto: o formulário de "usar um banco compartilhado", a edição de…
local api()
local reload()
local rows(vm)
local row_by_id(vm, id)
local form(vm, prefix)
comandos: show, copy_url, edit, cancel_edit, save_edit, use, delete

### project_env.component.gv — Aba Variáveis do projeto.
<component>
imports: AddEnvForm, DotenvEditor, EnvRow, MoveTargetPicker
usa: AddEnvForm, DotenvEditor, EnvRow, MoveTargetPicker
handlers: project_env_delete, project_env_export, project_env_reorder, project_env_text_toggle, project_env_to_secret, project_env_to_service, project_secret_to_env

### project_environments.component.gv — Aba Ambientes do projeto (handlers/environments.luau).
<component>
imports: DestroyEnvironmentForm, NewEnvironmentForm
usa: DestroyEnvironmentForm, NewEnvironmentForm
handlers: environment_bring_from_origin, environment_destroy_ask, environment_destroy_here, environment_open, environment_open_origin, environment_promote_to_origin, environment_refresh

### project_jobs.component.gv — Aba Jobs do projeto.
<component>
imports: JobCard
usa: JobCard
handlers: open_new_job_window

### project_secrets.component.gv — Aba Secrets do projeto; a condição de carregamento vai na chamada.
<component>
imports: AddSecretForm, MoveTargetPicker, SecretName
usa: AddSecretForm, MoveTargetPicker, SecretName
handlers: project_secret_to_env, project_secret_to_service, secret_copy, secret_delete, secret_hide, secret_reveal

### project_services.component.gv — Projeto aberto (view = project_services): cabeçalho/edição, sub-abas e grade de serviços; cada…
<component>
imports: ProjectDatabasesTab, ProjectDescription, ProjectEnvTab, ProjectEnvironmentsTab, ProjectJobsTab, ProjectSecretsTab, ProjectTitle, ServiceCard, TabButton
usa: ProjectDatabasesTab, ProjectDescription, ProjectEnvTab, ProjectSecretsTab, ProjectTitle, ServiceCard, TabButton
abas: env, secrets, jobs, environments, databases, services
handlers: delete_project, nav_projects, open_new_service_window, open_services_reorder_window, project_deploy, project_tab

### projects.component.gv — Lista de projetos (view = projects); importada por shell.component.gv.
<component>
imports: ProjectCard, StatCard
usa: ProjectCard, StatCard
handlers: open_new_project_window

## rustploy-gui/views/styles/

### app.gss — Rustploy — glacier-ui stylesheet.
