# Índice: rustploy-gui: telas e componentes .gv, estilos

> Gerado por `make index`; não editar à mão. Sem números de linha:
> `grep -n "nome" <dir><arquivo>` dá a linha. Cada item: `nome(params) — doc`.
> `.gv`: `<app>`/`<screen>`/`<component>`, `props`, `imports` (`link(rel = import)`), `usa` (componentes instanciados), `script`, `telas` (as `screen(name = …)` do app), `views` (valores de `@view ==`), `abas` (valores de `@tab`/`@*_tab`), `handlers` (`on_*` e `action`, funções Luau) e `motor` (ações do glacier: `window.close`…).
> Luau: `function x(a)` = global (handler que o `.gv` chama pelo nome), `local x(a)` = privada, `function M.x(a)` = exportada pelo módulo.

## rustploy-gui/views/

### app.gv — Raiz do app: a janela (tamanho, decorações), tema, fontes, bandeja e as telas, uma por arquivo…
<app>
telas: app, log, new_job, new_service, new_registry_token, service_export, mini_explorer, mini_environment_compare, mini_running, mini_deployments, mini_deploy_engine, mini_monitoring, mini_schedules, mini_ingress, mini_runtime, mini_volumes, mini_dependencies, mini_infra, mini_settings, mini_notifications, mini_support, mini_widgets
motor: notifications.toggle, tray.open, tray.quit

## rustploy-gui/views/components/accept_links_toggle/

### accept_links_toggle.component.gv — A trava do banco compartilhado: aceita vínculos novos de outros projetos?
<component>
props: owner, server, caption
handlers: flip

### accept_links_toggle.vm.luau
function H.accept_links(accept) — A trava do banco compartilhado: aceita vínculos novos de outros projetos?
comandos: flip

## rustploy-gui/views/components/add_env_form/

### add_env_form.component.gv — "Nova variável" do projeto, do serviço ou do job.
<component>
props: scope, owner
handlers: submit, use_secret

### add_env_form.vm.luau
comandos: use_secret, submit

## rustploy-gui/views/components/add_secret_form/

### add_secret_form.component.gv — "Novo secret" do projeto, do serviço ou do job.
<component>
props: scope, owner
handlers: submit

### add_secret_form.vm.luau
comandos: submit

## rustploy-gui/views/components/deploy_plan/

### deploy_plan.component.gv — O plano de um deploy, com a caixa "Pular" ao lado de cada serviço…
<component>

## rustploy-gui/views/components/dotenv_editor/

### dotenv_editor.component.gv — O editor .env em texto (projeto, serviço e job).
<component>
props: scope, owner, server, revision
handlers: cancel, save

### dotenv_editor.vm.luau
comandos: save, cancel

## rustploy-gui/views/components/env_row/

### env_row.component.gv — Uma variável de ambiente editável no lugar (projeto, serviço ou job): chave e valor sem borda…
<component>
props: scope, row
handlers: save, undo

### env_row.vm.luau — uma variável de ambiente editável no lugar (projeto, serviço ou job).
local decode(value)
local form(vm)
local load(vm)
comandos: undo, save

## rustploy-gui/views/components/export_actions/

### export_actions.component.gv — Opção de valores, botões e a pré-visualização da janela "Exportar serviço".
<component>
props: rows, service_id
handlers: copy_text, save, show

### export_actions.vm.luau
function H.client()
function H.generate(include_values, props)
function H.save(include_values, props)
comandos: save, show, copy_text

## rustploy-gui/views/components/filter_flag/

### filter_flag.component.gv — Um filtro de lista (checkbox).
<component>
props: flag, caption
handlers: flip

### filter_flag.vm.luau
comandos: flip

## rustploy-gui/views/components/infra_move_picker/

### infra_move_picker.component.gv — "Mover um serviço para a Infra".
<component>
props: session
handlers: pick

### infra_move_picker.vm.luau — escolher um serviço existente para mover para a Infra: mostra o plano (o que muda, o que fica, o…
comandos: pick

## rustploy-gui/views/components/job_card/

### job_card.component.gv — Card de job (mini-app Jobs e aba Jobs do serviço), com a cara do card de serviço.
<component>
props: filler, id, name, description, description_whole, description_truncated, description_popover_key, owner, recurrence, has_recurrence, next_run_at, enabled, running, last_run_id, last_run_label, last_run_color, warm_label, warm_color, warm_reason, is_warm, has_repo_problem, repo_label, repo_color, repo_reason
imports: rp-badge
usa: rp-badge
handlers: cancel_run, delete, open_job, open_logs, rebuild, run_now, toggle, warm

### job_card.vm.luau — os botões do cartão de job; sem estado, o `job_id` vem de cada clique.
local jobs()
comandos: open_job, run_now, cancel_run, toggle, warm, rebuild, open_logs, delete

## rustploy-gui/views/components/job_config/

### job_config.component.gv — Campos de configuração do job (fonte do compose, main service e recorrência).
<component>
props: part
imports: TabButton
usa: TabButton
handlers: pick_kind, pick_provider, pick_repo, pick_source

## rustploy-gui/views/components/job_description/

### job_description.component.gv — Descrição do job.
<component>
props: owner, server, revision
handlers: change

### job_description.vm.luau
function H.description_change(value)
comandos: change

## rustploy-gui/views/components/job_env_panel/

### job_env_panel.component.gv — Painel das envs e dos secrets de UM job, com os mesmos botões da aba Environment do serviço.
<component>
imports: AddEnvForm, AddSecretForm, DotenvEditor, EnvRow, SecretName
usa: AddEnvForm, AddSecretForm, DotenvEditor, EnvRow, SecretName
handlers: copy_secret, delete_env, delete_secret, env_to_project, env_to_secret, hide_secret, reorder, reveal_secret, save_dotenv, secret_to_env, secret_to_project, toggle_text

### job_env_panel.vm.luau — os botões do painel de envs e secrets de um job; a lógica e o estado do job aberto moram em…
local core()
comandos: toggle_text, save_dotenv, reorder, delete_env, env_to_secret, env_to_project, secret_to_env, secret_to_project, delete_secret, reveal_secret, hide_secret, copy_secret

## rustploy-gui/views/components/job_form/

### job_form.component.gv — O formulário de um job: a janela "Novo job" (`mode = "new"`) e a aba Geral da tela do job (`mode =…
<component>
props: mode, job_id, session, project_id, trigger_service_id, api_url, api_token
imports: JobConfig, NewJobEnvAdd, NewJobEnvRow
usa: JobConfig, NewJobEnvRow
handlers: create, delete_env, save

### job_form.vm.luau
function H.create(form)
function H.save(config)
function H.provider_rows(value)
function H.load(form, job) — Preenche o formulário com um job existente.
function H.source_picked(form, kind)
function H.provider_picked(form, provider_id)
function H.repo_picked(form, full_name)
function H.collect(form) — O que o formulário diz, validado; `nil` deixa o motivo em `form.failure`.
types: JobConfig
comandos: pick_source, pick_provider, pick_repo, pick_kind, delete_env, create, save

## rustploy-gui/views/components/list_filter/

### list_filter.component.gv — O filtro de uma lista (Em execução, Deployments, Runtime, Infra).
<component>
handlers: type_query

### list_filter.vm.luau — guarda o termo e refaz as listas da janela com ele.
comandos: type_query

## rustploy-gui/views/components/manual_command/

### manual_command.component.gv — O comando de atualização manual: campo só de leitura com o Copiar colado.
<component>
props: value
handlers: copy_value

### manual_command.vm.luau
local copy()
comandos: copy_value

## rustploy-gui/views/components/move_target_picker/

### move_target_picker.component.gv — Seletor do serviço de destino.
<component>
props: owner
handlers: pick

### move_target_picker.vm.luau
comandos: pick

## rustploy-gui/views/components/new_job_env_add/

### new_job_env_add.component.gv — "Adicionar variável" da janela Novo job.
<component>
handlers: add, use_secret

### new_job_env_add.vm.luau
comandos: use_secret, add

## rustploy-gui/views/components/new_job_env_row/

### new_job_env_row.component.gv — Uma variável do job novo, editável no lugar.
<component>
props: var_number, secret, from_secret, stamp
handlers: type_key, type_value

### new_job_env_row.vm.luau
comandos: type_key, type_value

## rustploy-gui/views/components/project_description/

### project_description.component.gv — Descrição do projeto, no cabeçalho.
<component>
props: owner, server, revision
handlers: change

### project_description.vm.luau
comandos: change

## rustploy-gui/views/components/prune_bar/

### prune_bar.component.gv — "Limpar tudo, não só dangling" + o botão de limpeza.
<component>
props: kind, caption
handlers: clean

### prune_bar.vm.luau — a barra "Limpar sem uso" das abas Imagens e Volumes (só os dangling/anônimos, ou todos os sem uso).
comandos: clean

## rustploy-gui/views/components/registry_token_steps/

### registry_token_steps.component.gv — Os dois passos da janela "Novo token do registry": pedir e revelar.
<component>
handlers: copy_login, submit
motor: window.close

### registry_token_steps.vm.luau — a janela "Novo token do registry": cria o token, mostra o comando de login e grava o arquivo com o…
local trim(text)
comandos: submit, copy_login

## rustploy-gui/views/components/remote_env_import/

### remote_env_import.component.gv — "Importar de outro servidor": o assistente, em quatro passos (De onde → Para onde → O quê →…
<component>
props: session
handlers: back, choose_all, choose_none, close_wizard, import, load_plan, pick_destination_project, pick_server, pick_source_project, retry_load, to_destination, toggle_secret, toggle_variable

### remote_env_import.vm.luau — o assistente "Importar de outro servidor" (docs/plano-importar-env-e-secrets-entre-servidores.md).
local read_seed()
local contains(list, value)
local whole_option()
local service_or_nil(id)
local local_projects() — Projeto e serviços daqui, do snapshot (o hospedeiro da Infra já não vem).
local local_services(project_id)
local reset(vm)
local refresh_screens(vm) — A tela de onde o assistente foi aberto volta a ler o que mudou.
local start(vm)
comandos: open_wizard, retry_load, close_wizard, to_destination, pick_server, pick_source_project, pick_destination_project, load_plan, toggle_variable, toggle_secret, choose_all, choose_none, back, import

## rustploy-gui/views/components/running_card/

### running_card.component.gv — Card de serviço do painel "Em execução": o resumo especializado por tipo (branch para Git, motor…
<component>
props: filler, id, name, port, status_label, status_color, kind_label, branch, detail, domains, cpu, mem, checks, has_webhook, webhook, webhook_shown, reveal_label, has_warm, warm_label, warm_color
imports: rp-badge
usa: rp-badge
handlers: copy_webhook, open_service, running_deploy, running_toggle_reveal, service_stop_id

### running_card.vm.luau — os botões da tela; a lógica está nos handlers.
local projects()
local detail()
function H.copy_webhook(url) — Painel "Em execução": copia a URL COMPLETA do webhook (o card mostra o token mascarado até o…
function H.running_toggle_reveal(service_id) — Alterna entre token mascarado e visível no card; reconstrói a lista na hora (sem rede) a partir do…
function H.running_deploy(service_id) — Atalho "Deploy" do painel "Em execução": dispara o deploy sem abrir o serviço.
comandos: open_service, running_deploy, copy_webhook, running_toggle_reveal, service_stop_id

## rustploy-gui/views/components/secret_name/

### secret_name.component.gv — O nome de um secret, editável no lugar (renomeia sozinho; ver handlers/projects/secret_rows.luau).
<component>
props: scope, secret, revision
handlers: change

### secret_name.vm.luau
function H.secret_name_change(name, value)
function H.service_secret_name_change(name, value) — O nome de um secret do SERVIÇO aberto, editado no lugar (handlers/projects/secret_rows.luau)…
comandos: change

## rustploy-gui/views/components/service_card/

### service_card.component.gv — Card de serviço da aba "Serviços" de um projeto — o análogo do ProjectCard.
<component>
props: id, name, description, description_whole, description_truncated, description_popover_key, port, status_color, status_label, has_warm, has_pending, warm_label, warm_color, warm_reason, cpu, mem, filler, can_delete, container_name, container_id, container_name_full, container_id_full, container_extra
imports: rp-badge
usa: rp-badge
handlers: copy_container_id, copy_container_name, open_export_window, open_service, service_card_deploy, service_stop_id, stop_delete_service

### service_card.vm.luau — os botões da tela; a lógica está nos handlers.
local projects()
local bundle()
local detail()
function H.copy_container_name(name)
function H.copy_container_id(container_id)
function H.service_card_deploy(service_id) — Botão ▶ do cartão do serviço na lista do projeto: o mesmo deploy da tela do serviço, sem abri-la.
comandos: open_export_window, copy_container_name, copy_container_id, open_service, service_card_deploy, service_stop_id, stop_delete_service

## rustploy-gui/views/components/service_description/

### service_description.component.gv — Descrição no cabeçalho do serviço.
<component>
props: owner, server, revision
handlers: change

### service_description.vm.luau
function H.change(value)
comandos: change

## rustploy-gui/views/components/table_link/

### table_link.component.gv — Hiperlink de célula de tabela: o nome de um serviço ou de um projeto que abre a tela dele (os…
<component>
props: kind, id, label, is_warm
handlers: open_project, open_service

### table_link.vm.luau — os botões da tela; a lógica está nos handlers.
local projects()
local detail()
comandos: open_service, open_project

## rustploy-gui/views/components/template_row/

### template_row.component.gv — Linha do catálogo de templates de aplicação: logo à esquerda (vetor ou raster conforme logo_kind)…
<component>
props: name, description, logo, logo_kind, action

## rustploy-gui/views/components/template_search/

### template_search.component.gv — Busca do catálogo de templates.
<component>
handlers: type_term

### template_search.vm.luau
function H.search_term() — Busca do catálogo de templates (filtra o cache no cliente).
function H.search(search_text)
comandos: type_term

## rustploy-gui/views/components/warm_toggle/

### warm_toggle.component.gv — "Reaquecer após a limpeza": grava na hora (não é campo do spec).
<component>
props: owner, server, caption, locked
handlers: flip

### warm_toggle.vm.luau
function H.set_service_warm(value) — Toggle da aba Advanced do serviço: grava na hora (não é campo do spec).
comandos: flip

## rustploy-gui/views/components/webhook_url/

### webhook_url.component.gv — A URL do webhook num campo só de leitura, com o Copiar colado.
<component>
props: url
handlers: copy_url

### webhook_url.vm.luau
comandos: copy_url

## rustploy-gui/views/home/adopt_volume/

### adopt_volume.component.gv — Adotar um volume sem dono: o serviço (Application) e o caminho no container.
<component>
props: session
handlers: mount, volumes_adopt_cancel

### adopt_volume.vm.luau
function H.volumes_adopt_cancel()
function H.adopt(service_id, typed_target)
comandos: volumes_adopt_cancel, mount

## rustploy-gui/views/home/dependencies/

### dependencies.component.gv — Dependências, em três exibições: plana (um cartão por projeto, os usados à esquerda de quem os…
<component>
props: rev, title, detail, icon, from, to, reason
usa: ProjectCard, Relation
handlers: clear_selection, filter_project, open_selected, pick_branch, pick_card, pick_project, refresh, show, toggle_branch

### dependencies.vm.luau — quem depende de quem, em três exibições: a plana (um cartão por projeto…
local reason(kind)
local services_label(project)
local icon(project)
local join(paths)
local draw_flat(vm, current) — A plana: um cartão por projeto.
local node_icon(node)
local reasons(kinds)
local node_detail(node)
local draw_tree(vm, model) — A árvore: as pastas dos projetos e, em cada uma, do serviço que ninguém usa até o mais usado.
function H.draw(vm) — - Refaz a exibição aberta, com o escolhido em destaque.
function H.load(vm)
comandos: refresh, pick_project, show, filter_project, pick_card, pick_branch, toggle_branch, clear_selection, open_selected

## rustploy-gui/views/home/deploy_engine/

### deploy_engine.component.gv — Seção `deploy_engine` (view = deploy_engine) das telas globais; importada por home.component.gv.
<component>
imports: EngineExecutandoTab, EngineFilaTab, EngineHistoricoTab, StatCard, TabButton
usa: EngineExecutandoTab, EngineFilaTab, EngineHistoricoTab, StatCard, TabButton
abas: fila, executando, historico
handlers: deploy_engine_tab

### deploy_engine.vm.luau — os botões da tela; a lógica está nos handlers.
function H.deploy_engine_tab(tab_name)
comandos: deploy_engine_tab

## rustploy-gui/views/home/deploy_engine/executando/

### executando.component.gv — Aba "Executando" do Deploy Engine; importada por deploy_engine.component.gv.
<component>
imports: LoadingRow, StateCell, TableLink
usa: StateCell, TableLink
handlers: deploy_engine_close_detail, deploy_engine_open_detail, queue_cancel

### executando.vm.luau — deploys em execução: cancelar e abrir/fechar o painel de detalhe de um serviço.
local stream()
comandos: queue_cancel, deploy_engine_open_detail, deploy_engine_close_detail

## rustploy-gui/views/home/deploy_engine/fila/

### fila.component.gv — Aba "Fila" do Deploy Engine; importada por deploy_engine.component.gv.
<component>
imports: TableLink
usa: TableLink
handlers: queue_cancel, queue_promote, queue_reorder, queue_toggle_pause

### fila.vm.luau — a fila global de deploys (um por vez): cancelar, furar fila, reordenar por arraste e pausar/retomar.
local api_and_refresh()
comandos: queue_cancel, queue_promote, queue_reorder, queue_toggle_pause

## rustploy-gui/views/home/deploy_engine/historico/

### historico.component.gv — Aba "Histórico" do Deploy Engine; importada por deploy_engine.component.gv.
<component>
imports: StateCell, TableLink
usa: StateCell, TableLink

### historico.vm.luau — a tela só lê o que o app publica no(s) store(s).

## rustploy-gui/views/home/desktop/

### desktop.component.gv — Desktop com atalhos para os aplicativos nativos e widgets do host.
<component>
imports: DesktopContext, ShortcutContext, StartMenu
usa: DesktopContext, ShortcutContext, StartMenu
handlers: close_mini_app, close_start_menu, mark_all_notifications_read, mark_notification_read, move_item, noop, open_app, open_git_settings, open_notification, open_shortcut, open_start_menu, toggle_mini_app

### desktop.vm.luau — Lançadores da área de trabalho.
local title_of(view) — O título da janela que cada notificação abre.
comandos: noop, open_shortcut, remove_shortcut, move_shortcut, set_shortcut_sort, move_item, toggle_mini_app, close_mini_app, open_notification, mark_notification_read, mark_all_notifications_read, open_app, open_start_menu, close_start_menu, open_git_settings

### widgets.component.gv
<component>
handlers: set_widget

### widgets.vm.luau
comandos: set_widget

## rustploy-gui/views/home/desktop/desktop_context/

### desktop_context.component.gv — O menu de botão direito na área de trabalho.
<component>
handlers: set_shortcut_sort

## rustploy-gui/views/home/desktop/shortcut_context/

### shortcut_context.component.gv — O menu de botão direito de um atalho da área de trabalho.
<component>
props: kind, target_id
handlers: move_shortcut, open_shortcut, remove_shortcut

## rustploy-gui/views/home/desktop/start_menu/

### start_menu.component.gv — O menu Iniciar: a busca, os aplicativos e o Desconectar.
<component>
handlers: disconnect, open_app, pick, submit, type_search

### start_menu.vm.luau — os botões do menu; a lógica está em handlers/shell/start_menu.luau.
comandos: type_search, submit, pick, open_app, disconnect

## rustploy-gui/views/home/infra/

### infra.component.gv — Tela Infra (handlers/platform/infra.luau): bancos, brokers e armazenamentos que o servidor oferece…
<component>
imports: InfraMovePicker, ListFilter, ServiceCard
usa: InfraMovePicker, ServiceCard
handlers: infra_adopt, infra_plan_cancel, infra_refresh, open_infra_wizard_window

### infra.vm.luau — a tela Infra: recarregar, abrir o assistente e o painel de "mover para a Infra" (plano → confirmar).
local store()
function H.open_infra_wizard_window() — "+ Novo item" da tela Infra: o mesmo wizard, só com banco, broker e armazenamento, terminando em…
comandos: open_infra_wizard_window, infra_refresh, infra_plan_cancel, infra_adopt

## rustploy-gui/views/home/ingress/

### ingress.component.gv — Seção `ingress` (view = ingress) das telas globais; importada por home.component.gv.
<component>
imports: LoadingRow, RouteEditor, StatCard, TabButton, TableLink
usa: RouteEditor, StatCard, TabButton, TableLink
abas: custom, domains, ports
handlers: ingress_tab, route_delete, route_edit, route_new

### ingress.vm.luau — a tela Ingress: abas e a lista de rotas próprias (abrir o editor, apagar).
local store()
local state()
local load_routes() — Recarrega a lista de rotas (depois de apagar).
local open_editor(vm, route)
function H.ingress_tab(tab_name) — Abas da tela Ingress: domains, ports, custom.
comandos: ingress_tab, route_new, route_edit, route_delete

## rustploy-gui/views/home/monitoring/

### monitoring.component.gv — Seção `monitoring` (view = monitoring) das telas globais; importada por home.component.gv.
<component>
imports: LoadingRow, StatCard, TableLink
usa: StatCard, TableLink

### monitoring.vm.luau — a tela só lê o que o app publica no(s) store(s).

## rustploy-gui/views/home/notifications/

### notifications.component.gv — Notificações: a caixa de entrada do daemon e os lembretes com data.
<component>
imports: NotificationsInbox, ReminderForm, Reminders, TabButton
usa: ReminderForm, TabButton
abas: inbox, reminders
handlers: pick_tab

### notifications.vm.luau — as abas da tela Notificações.
comandos: pick_tab

## rustploy-gui/views/home/notifications/notifications_inbox/

### notifications_inbox.component.gv — A caixa de entrada: o que o daemon avisou, lido e não lido, com a situação de cada e-mail.
<component>
handlers: copy_link, filter_unread, load_more, mark_all_read, mark_handled, mark_read, send_again

### notifications_inbox.vm.luau — os botões da caixa de entrada; a lógica está em handlers/notifications/notifications.luau.
comandos: filter_unread, load_more, mark_read, mark_all_read, mark_handled, send_again, copy_link

## rustploy-gui/views/home/notifications/reminder_form/

### reminder_form.component.gv — O formulário de um lembrete (`reminder_id = "new"` cria): vencimento, repetição, antecedências…
<component>
props: reminder_id
handlers: add_advance, add_advance_day, add_variable, cancel, due_in, pick_clock, pick_day, pick_template, remove_advance, remove_variable, save, show_email, toggle_recipient, toggle_recurring

### reminder_form.vm.luau — cria ou edita um lembrete.
function H.advances(vm)
function H.recipients(vm)
function H.variables(vm)
function H.input(vm)
function H.preview(vm) — - Confere com o daemon quando os avisos saem e como fica o e-mail.
function H.set_advances(vm, advances)
function H.add_advance(vm, amount, unit)
function H.load_reminder(vm, id) — - O que a tela já tem gravado, no caso de editar.
function H.fill(vm, reminder)
function H.load_email(vm, chosen) — - Os destinatários e os modelos cadastrados em Settings → E-mail.
comandos: pick_day, pick_clock, due_in, toggle_recurring, add_advance, add_advance_day, remove_advance, toggle_recipient, pick_template, add_variable, remove_variable, show_email, cancel, save

## rustploy-gui/views/home/notifications/reminders/

### reminders.component.gv — Os lembretes cadastrados: o vencimento, o próximo aviso e "Resolvido".
<component>
handlers: edit, mark_handled, remove, save_calendar

### reminders.vm.luau — os botões da lista de lembretes; a lógica está em handlers/notifications/notifications.luau.
comandos: edit, mark_handled, save_calendar, remove

## rustploy-gui/views/home/route_editor/

### route_editor.component.gv — Editor de uma rota própria.
<component>
props: session
imports: RouteRule
usa: RouteRule
handlers: add_rule, close, forward, pick_project, redirect, save

### route_editor.vm.luau — o editor de uma rota (painel da tela Ingress): projeto, domínio, TLS, caminhos ou redirect e senha.
local store()
comandos: pick_project, forward, redirect, add_rule, close, save

## rustploy-gui/views/home/route_rule/

### route_rule.component.gv — Uma regra de caminho da rota.
<component>
props: rule_number, stamp, removable
handlers: pick_service, remove, toggle_strip, type_path, type_port

### route_rule.vm.luau — uma linha de caminho do editor de rotas (caminho → serviço:porta).
local store()
comandos: type_path, pick_service, type_port, toggle_strip, remove

## rustploy-gui/views/home/running/

### running.component.gv — Seção `running` (view = running) das telas globais; importada por home.component.gv.
<component>
imports: ListFilter, RunningCard, StatCard
usa: RunningCard, StatCard
handlers: open_project, stop_all

### running.vm.luau — os botões da tela; a lógica está nos handlers.
local projects()
comandos: open_project, stop_all

## rustploy-gui/views/home/runtime/

### runtime.component.gv — Seção `runtime` (view = runtime) das telas globais; importada por home.component.gv.
<component>
imports: ListFilter, RuntimeContainersTab, RuntimeImagesTab, RuntimeNetworksTab, RuntimeRegistryTab, RuntimeVolumesTab, StatCard, TabButton
usa: RuntimeContainersTab, RuntimeImagesTab, RuntimeNetworksTab, RuntimeRegistryTab, RuntimeVolumesTab, StatCard, TabButton
abas: containers, images, volumes, networks, registry
handlers: runtime_tab

### runtime.vm.luau — as abas da tela Runtime.
comandos: runtime_tab

## rustploy-gui/views/home/runtime/containers/

### containers.component.gv — Containers — um por serviço gerido pelo Rustploy (ligação com projeto/serviço é direta, já que o…
<component>
props: rev
imports: LoadingRow, StateCell
usa: StateCell
handlers: runtime_prune_containers, runtime_remove_container, runtime_stop_container

### containers.vm.luau — Runtime > Containers: limpar os parados, parar e remover um container.
local api()
local runtime_api()
local removed(response, problem) — Remoção individual: refresca na hora para a linha sumir sem esperar o snapshot de 2s.
local pruned(response, problem)
local rows() — A lista vem do snapshot: o `rev` (a revisão dele) reinicia o estado e o `init` a refaz.
comandos: runtime_prune_containers, runtime_remove_container, runtime_stop_container

## rustploy-gui/views/home/runtime/images/

### images.component.gv — Images — projeto/serviço é melhor esforço (inferido pela tag; imagens manuais/de terceiros ficam…
<component>
props: rev
imports: FilterFlag, LoadingRow, PruneBar, StateCell
usa: FilterFlag, PruneBar, StateCell
handlers: clean_build_cache, runtime_remove_image

### images.vm.luau — Runtime > Imagens: remover uma imagem (a limpeza em lote é do prune_bar).
local api()
local runtime_api()
local removed(response, problem) — Remoção individual: refresca na hora para a linha sumir sem esperar o snapshot de 2s.
local clean_build_cache() — O cache de build inteiro que nenhum build em andamento usa: imagens e containers ficam.
local rows() — A lista vem do snapshot: o `rev` (a revisão dele) reinicia o estado e o `init` a refaz.
comandos: clean_build_cache, runtime_remove_image

## rustploy-gui/views/home/runtime/networks/

### networks.component.gv — Networks — projeto reconhecido pela convenção rp_net_&lt;id curto&gt;.
<component>
props: rev
imports: FilterFlag, LoadingRow, StateCell
usa: FilterFlag, StateCell
handlers: runtime_prune_networks, runtime_remove_network

### networks.vm.luau — Runtime > Networks: limpar as redes sem uso e remover uma rede.
local api()
local runtime_api()
local removed(response, problem) — Remoção individual: refresca na hora para a linha sumir sem esperar o snapshot de 2s.
local rows() — A lista vem do snapshot: o `rev` (a revisão dele) reinicia o estado e o `init` a refaz.
comandos: runtime_prune_networks, runtime_remove_network

## rustploy-gui/views/home/runtime/registry/

### registry.component.gv — Registry — repositórios/tags do registry OCI embutido (Fase 1: só push/pull via docker CLI; sem…
<component>
imports: LoadingRow, RetentionForm
usa: RetentionForm
handlers: registry_close_repo, registry_gc, registry_open_repo, registry_open_token_window, registry_remove_repo, registry_remove_tag, registry_remove_token
motor: tags.reload

### registry.vm.luau — Runtime > Registry: navega repositório → tags (buscadas sob demanda, não vêm no snapshot), remove…
local api()
local registry_api()
local stream()
local format()
comandos: registry_open_repo, registry_close_repo, registry_remove_tag, registry_remove_repo, registry_gc, registry_open_token_window, registry_remove_token

## rustploy-gui/views/home/runtime/retention_form/

### retention_form.component.gv — Retenção de tags do registry: ligar e quantas tags manter.
<component>
props: saved_enabled, saved_keep_last
handlers: save

### retention_form.vm.luau — política de retenção de tags do registry (ligar/desligar e quantas manter).
comandos: save

## rustploy-gui/views/home/runtime/volumes/

### volumes.component.gv — Volumes do motor, com o dono (serviço e projeto, pela etiqueta ou pela stack Compose) ou, se o…
<component>
props: rev
imports: FilterFlag, LoadingRow, PruneBar, StateCell
usa: FilterFlag, PruneBar, StateCell
handlers: runtime_remove_volume

### volumes.vm.luau — Runtime > Volumes: remover um volume (a limpeza em lote é do prune_bar).
local api()
local runtime_api()
local removed(response, problem) — Remoção individual: refresca na hora para a linha sumir sem esperar o snapshot de 2s.
local rows() — A lista vem do snapshot: o `rev` (a revisão dele) reinicia o estado e o `init` a refaz.
comandos: runtime_remove_volume

## rustploy-gui/views/home/schedules/

### schedules.component.gv — Seção `schedules` (view = schedules) das telas globais; importada por home.component.gv.
<component>
imports: JobCard, StatCard
usa: JobCard, StatCard
handlers: new_job

### schedules.vm.luau — a tela global de Jobs: abre a janela "Novo job".
comandos: new_job

## rustploy-gui/views/home/settings/

### settings.component.gv — Seção `settings` (view = settings) das telas globais; importada por home.component.gv.
<component>
imports: SettingsBackupsTab, SettingsEmailTab, SettingsGitSyncTab, SettingsGitTab, SettingsLanguageTab, SettingsMaintenanceTab, SettingsRecoverTab, SettingsRecoveryKeyTab, SettingsServersTab, SettingsUpdatesTab, SettingsWebTab
usa: SettingsGitTab, SettingsMaintenanceTab, SettingsRecoverTab
abas: web, git, maintenance, gitsync, email, backups, recoverykey, recover, servers, updates, language
handlers: settings_tab_pick

### settings.vm.luau — os botões da tela; a lógica está nos handlers.
function H.settings_tab_pick(id) — Item do menu vertical de Settings (home/settings.component.gv): abre a seção.
comandos: settings_tab_pick

## rustploy-gui/views/home/settings/backups/

### backups.component.gv — Settings → Backups: o destino S3 dos backups de dados dos serviços (plano em…
<component>
handlers: clear, recovery_key_open, save, test_connection

### backups.vm.luau — Settings → Backups: o formulário do destino S3.
local api()
local form(vm)
local failed(vm, problem)
local recovery_key()
comandos: recovery_key_open, save, test_connection, clear

## rustploy-gui/views/home/settings/email/

### email.component.gv — Settings → E-mail: o servidor que envia os avisos, o teste automático, os destinatários e os…
<component>
imports: EmailRecipients, EmailTemplates
usa: EmailRecipients
handlers: check_now, clear, pick_security, save, try_connection

### email.vm.luau — Settings → E-mail: o servidor SMTP e o teste automático.
function H.settings(vm)
function H.check_result(vm, view)
function H.apply(vm, view)
function H.load(vm)
function H.fail(vm, problem)
comandos: pick_security, save, try_connection, check_now, clear

## rustploy-gui/views/home/settings/email_recipients/

### email_recipients.component.gv — Quem recebe os e-mails.
<component>
props: server_ready
handlers: add, remove, send_test
motor: recipients.reload

### email_recipients.vm.luau — cadastro dos destinatários dos e-mails.
comandos: add, send_test, remove

## rustploy-gui/views/home/settings/email_templates/

### email_templates.component.gv — Os modelos de e-mail, com a prévia montada pelo daemon.
<component>
handlers: cancel, create, edit, preview, remove, save
motor: templates.reload

### email_templates.vm.luau — os modelos de e-mail: assunto e corpo em texto com `{{variavel}}`.
function H.draft(vm)
comandos: create, edit, cancel, preview, save, remove

## rustploy-gui/views/home/settings/git/

### git.component.gv — Git: contas conectadas + formulário de conexão
<component>
props: providers, providers_count, public_base
handlers: connect, copy_redirect, git_provider_delete, pick_kind, refresh
motor: open

### git.vm.luau — Settings → Git: o formulário de conexão de uma conta Gitea ou GitHub.
local settings()
local api()
function H.git_provider_users(provider_id) — Quem (serviço ou job) ainda clona com esta conta, como "projeto/nome" — do snapshot.
function H.git_provider_delete(provider_id)
comandos: git_provider_delete, pick_kind, connect, refresh, copy_redirect

## rustploy-gui/views/home/settings/gitsync/

### gitsync.component.gv — Settings → Sincronização: o estado de infra (projetos, serviços, jobs, secrets cifrados) versionado…
<component>
imports: GitSyncForm
usa: GitSyncForm
handlers: infra_download, recovery_key_open, state_git_allow_finding, state_git_block_again, state_git_dismiss_removal, state_git_open_finding, state_git_resolve_local, state_git_resolve_remote, state_git_resume

### gitsync.vm.luau — os botões da tela; a lógica está nos handlers.
local recovery_key()
function H.state_git_resume() — Depois de resolver à mão (por SSH): o daemon RELÊ a pasta e valida antes de voltar a andar.
function H.state_git_resolve_remote()
function H.state_git_resolve_local()
function H.state_git_dismiss_removal(removal_id) — Esquece a marca "removido no git" (a pessoa decidiu manter o que ainda roda, ou já limpou).
function H.set_allowed(index, allowed)
function H.state_git_allow_finding(index) — Marca uma SUSPEITA da auditoria como "não é segredo" (certezas não podem).
function H.state_git_block_again(index)
function H.state_git_open_finding(index) — Abre no Explorador a aba em que o achado se edita.
function H.infra_download(vm)
comandos: recovery_key_open, infra_download, state_git_resume, state_git_resolve_remote, state_git_resolve_local, state_git_dismiss_removal, state_git_allow_finding, state_git_open_finding, state_git_block_again

## rustploy-gui/views/home/settings/gitsync_form/

### gitsync_form.component.gv — Configuração do Git Sync: modo, repositório, conta e branch.
<component>
props: saved_mode, saved_remote, saved_branch, saved_provider_id
handlers: pick_account, pick_repo, save, state_git_clear, state_git_sync_now

### gitsync_form.vm.luau
function H.save(form)
function H.state_git_clear() — Limpa a configuração do sync: modo `off` e sem repositório, branch nem conta.
function H.state_git_sync_now() — "Sincronizar agora": commit pendente, fetch, aplicação do que veio de fora e push.
function H.load_repos(vm) — Os repositórios da conta escolhida.
function H.pick_repo(vm, full_name)
comandos: state_git_clear, state_git_sync_now, pick_account, pick_repo, save

## rustploy-gui/views/home/settings/language/

### language.component.gv — Idioma: escolha do idioma da interface (antes ficava na barra do topo e no login).
<component>
handlers: language_select_english, language_select_portuguese

### language.vm.luau — os botões da tela; a lógica está nos handlers.
local language()
comandos: language_select_english, language_select_portuguese

## rustploy-gui/views/home/settings/maintenance/

### maintenance.component.gv — Manutenção: limpeza automática de recursos do runtime sem uso (ver…
<component>
props: saved
handlers: run_now, save, warm_target_toggle

### maintenance.vm.luau — Settings → Manutenção: o formulário da limpeza automática do Docker.
local saved(vm) — `type = object`: chega o `RuntimeCleanup.form(config)` gravado, ou "" antes de o store ter o valor.
local form(vm)
function H.warm_target_toggle(id, value) — Checkbox de um item na Manutenção: fica pendente até o "Salvar".
function H.runtime_cleanup_save(config) — Grava a config (já no formato do protocolo, vinda do ViewModel).
function H.runtime_cleanup_run_now() — Botão "Executar agora" (a confirmação é do ViewModel): roda os recursos marcados fora do horário…
comandos: warm_target_toggle, save, run_now

## rustploy-gui/views/home/settings/recover/

### recover.component.gv — Settings → Recuperar: recuperar este servidor (git + chave de recuperação + backups no S3), Fase 4…
<component>
props: rev
imports: RecoverForm
usa: RecoverForm
handlers: recover_cancel, recover_run

### recover.vm.luau — os botões da tela; a lógica está nos handlers.
function H.recover_run() — - Passo 2: restaura os dados e sobe os serviços na ordem das dependências (em - segundo plano).
function H.recover_cancel()
comandos: recover_run, recover_cancel

## rustploy-gui/views/home/settings/recover_form/

### recover_form.component.gv — Dados para recuperar o servidor.
<component>
props: server_message
handlers: load_kit, start

### recover_form.vm.luau
function H.load_kit(vm) — - "Carregar arquivo de recuperação": lê o `.rpkit` gerado junto com a chave - e preenche…
function H.start(form)
comandos: load_kit, start

## rustploy-gui/views/home/settings/recovery_file_form/

### recovery_file_form.component.gv — O que vai no arquivo de recuperação junto com a chave (parte do que o Git Sync usa).
<component>
props: saved_remote, saved_branch, saved_provider_id
handlers: generate

### recovery_file_form.vm.luau
function H.missing_field(remote_text, provider_id) — - O que falta para gerar o arquivo, ou `nil` se está tudo lá.
function H.generate(form)
comandos: generate

## rustploy-gui/views/home/settings/recoverykey/

### recoverykey.component.gv — Settings → Chave de recuperação (plano em docs/arquivo/plano-chave-de-recuperacao.md).
<component>
imports: RecoveryFileForm
usa: RecoveryFileForm
handlers: recovery_key_copy, recovery_key_dismiss, recovery_key_save_again

### recoverykey.vm.luau — os botões da tela; a lógica está nos handlers.
function H.recovery_key_save_again() — - "Baixar de novo" (a pessoa moveu/apagou o arquivo antes de guardar).
function H.recovery_key_copy()
function H.recovery_key_dismiss() — - "Guardei em lugar seguro": esquece a privada.
comandos: recovery_key_save_again, recovery_key_copy, recovery_key_dismiss

## rustploy-gui/views/home/settings/servers/

### servers.component.gv — Servidores: os outros servidores rustploy que este controla (docs/plano-rede-entre-servidores.md).
<component>
handlers: remove, rename_cancel, rename_save, rename_start, save, test

### servers.vm.luau — o formulário de cadastro e os botões de cada servidor; a lógica está em…
local network()
comandos: save, test, rename_start, rename_cancel, rename_save, remove

## rustploy-gui/views/home/settings/updates/

### updates.component.gv — Atualizações: pergunta ao daemon se há release mais nova (Command::CheckUpdate).
<component>
handlers: copy_value, update_app_apply, update_app_cancel, update_apply, update_check_now, update_rollback

### updates.vm.luau — os botões da tela; a lógica está nos handlers.
local settings()
local copy()
function H.update_check_now()
function H.update_apply() — Atualiza o daemon pelo app (Command::ApplyUpdate).
function H.update_rollback() — Volta os binários para os do backup da última atualização (Command::UpdateRollback).
comandos: copy_value, update_check_now, update_app_cancel, update_app_apply, update_apply, update_rollback

## rustploy-gui/views/home/settings/web/

### web.component.gv — Web Server (default)
<component>
imports: WebServerForm
usa: WebServerForm
handlers: copy_access_key, copy_api_token, copy_value

### web.vm.luau — os botões da tela; a lógica está nos handlers.
local copy()
comandos: copy_value, copy_access_key, copy_api_token

## rustploy-gui/views/home/settings/web_form/

### web_form.component.gv — E-mail do Let's Encrypt e domínio público do registry.
<component>
props: saved_email, saved_registry_domain
handlers: save

### web_form.vm.luau
comandos: save

## rustploy-gui/views/home/volumes/

### volumes.component.gv — Tela Volumes (handlers/services/volumes.luau): os volumes que guardam dados, com quem monta cada um…
<component>
imports: AdoptVolumeForm, FilterFlag, StatCard
usa: AdoptVolumeForm, FilterFlag, StatCard
handlers: volumes_adopt, volumes_refresh, volumes_remove

### volumes.vm.luau — os botões da tela; a lógica está nos handlers.
local volumes()
function H.application_service_options()
function H.volumes_refresh()
function H.volumes_adopt(vm, volume_name)
comandos: volumes_refresh, volumes_adopt, volumes_remove

## rustploy-gui/views/log_window/

### log_window.screen.gv — Janela de LOGS AO VIVO (runtime OU build): motor Glacier próprio e ISOLADO do app principal, aberta…
<screen>
imports: LogBody

## rustploy-gui/views/log_window/log_body/

### log_body.component.gv — Corpo da janela de logs (tudo dentro da `screen`): a `screen` não leva ViewModel, e o título, a…
<component>
handlers: copy_all, load_older
motor: textarea_end, textarea_top, window.close, window.drag, window.maximize, window.minimize, window.resize

### log_body.vm.luau — o corpo da janela de logs: título, contagem, "Carregar anteriores", ir ao topo/fim, copiar e o…
local log_window()
local mini_apps()
function on_broadcast(event, payload) — O ✕ da pill na barra de tarefas.
function on_destroy() — Roda em todo fechamento: a pill sai da barra de tarefas.
comandos: load_older, copy_all

## rustploy-gui/views/login/

### login.component.gv — Tela de login: um campo, o token de conexão (base64 de host:porta::token), com um select dos…
<component>
imports: ManualCommand
usa: ManualCommand
handlers: forget, language_select_english, language_select_portuguese, submit, toggle_show_token, type_token, update_app_apply, update_app_cancel

### login.vm.luau
local language()
local settings()
local target_of(token) — "conecta em host:porta" (o texto do teste connection.test.luau o lê) e o par host/porta separados…
local target_parts(token)
local refresh(vm) — Tudo o que o campo mostra deriva do token digitado e da lista salva.
comandos: language_select_english, language_select_portuguese, update_app_cancel, update_app_apply, type_token, forget, toggle_show_token, submit

## rustploy-gui/views/main_window/

### main_window.screen.gv — Janela principal: titlebar própria, bordas de resize e o login ou o shell, com o script…
<screen "Rustploy">
imports: DeployPlan, MainBody
script: ../scripts/app.luau
motor: window.close, window.drag, window.maximize, window.minimize, window.resize

## rustploy-gui/views/main_window/body/

### body.component.gv — O corpo da janela principal: o login ou a área de trabalho, pela tela do store `navigation`.
<component>
imports: Login
handlers: load_shell

## rustploy-gui/views/mini_app_window/

### mini_app_window.vm.luau — Inicializa uma janela de aplicativo com sessão própria e tela selecionada.
function on_broadcast(event, payload)
function on_destroy() — Roda em todo fechamento (✕, pill, Alt+F4): a pill sai da barra de tarefas.
function on_back() — Backspace, Alt+← e o botão "voltar" do mouse.
comandos: close_mini_app

## rustploy-gui/views/mini_app_window/apps/

### dependencies.component.gv — Janela individual do mini-app dependencies.
<component>
imports: DependenciesView, WindowFrame
usa: DependenciesView, WindowFrame
handlers: close_mini_app
motor: window.drag, window.maximize, window.minimize

### deploy_engine.component.gv — Janela individual do mini-app deploy_engine.
<component>
imports: DeployEngineView, DeployPlan, WindowFrame
usa: WindowFrame
handlers: close_mini_app
motor: window.drag, window.maximize, window.minimize

### deployments.component.gv — Janela individual do mini-app deployments.
<component>
imports: DeployPlan, DeploymentsView, WindowFrame
usa: WindowFrame
handlers: close_mini_app
motor: window.drag, window.maximize, window.minimize

### environment_compare.component.gv — Janela individual do mini-app Comparar ambiente.
<component>
imports: EnvironmentCompare, WindowFrame
usa: WindowFrame
handlers: close_mini_app
motor: window.drag, window.maximize, window.minimize

### explorer.component.gv — Janela individual do mini-app explorer.
<component>
imports: DeployPlan, ExplorerView, WindowFrame
usa: ExplorerView, WindowFrame
handlers: close_mini_app
motor: window.drag, window.maximize, window.minimize

### infra.component.gv — Janela individual do mini-app infra.
<component>
imports: DeployPlan, InfraView, WindowFrame
usa: WindowFrame
handlers: close_mini_app
motor: window.drag, window.maximize, window.minimize

### ingress.component.gv — Janela individual do mini-app ingress.
<component>
imports: IngressView, WindowFrame
usa: WindowFrame
handlers: close_mini_app
motor: window.drag, window.maximize, window.minimize

### monitoring.component.gv — Janela individual do mini-app monitoring.
<component>
imports: MonitoringView, WindowFrame
usa: WindowFrame
handlers: close_mini_app
motor: window.drag, window.maximize, window.minimize

### notifications.component.gv — Janela individual do mini-app notifications.
<component>
imports: NotificationsView, WindowFrame
usa: WindowFrame
handlers: close_mini_app
motor: window.drag, window.maximize, window.minimize

### running.component.gv — Janela individual do mini-app running.
<component>
imports: DeployPlan, RunningView, WindowFrame
usa: WindowFrame
handlers: close_mini_app
motor: window.drag, window.maximize, window.minimize

### runtime.component.gv — Janela individual do mini-app runtime.
<component>
imports: RuntimeView, WindowFrame
usa: WindowFrame
handlers: close_mini_app
motor: window.drag, window.maximize, window.minimize

### schedules.component.gv — Janela individual do mini-app schedules.
<component>
imports: SchedulesView, WindowFrame
usa: WindowFrame
handlers: close_mini_app
motor: window.drag, window.maximize, window.minimize

### settings.component.gv — Janela individual do mini-app settings.
<component>
imports: SettingsView, WindowFrame
usa: WindowFrame
handlers: close_mini_app
motor: window.drag, window.maximize, window.minimize

### support.component.gv — Janela do mini-app de suporte.
<component>
imports: WindowFrame
usa: WindowFrame
handlers: close_mini_app
motor: window.drag, window.maximize, window.minimize

### volumes.component.gv — Janela individual do mini-app volumes.
<component>
imports: VolumesView, WindowFrame
usa: WindowFrame
handlers: close_mini_app
motor: window.drag, window.maximize, window.minimize

### widgets.component.gv
<component>
imports: WidgetsView, WindowFrame
usa: WindowFrame
handlers: close_mini_app
motor: window.drag, window.maximize, window.minimize

## rustploy-gui/views/mini_app_window/screens/

### dependencies.screen.gv — Tela filha dependencies; carrega os recursos globais do app e o mini-app correto.
<screen "Rustploy">
imports: MiniApp

### deploy_engine.screen.gv — Tela filha deploy_engine; carrega os recursos globais do app e o mini-app correto.
<screen "Rustploy">
imports: MiniApp

### deployments.screen.gv — Tela filha deployments; carrega os recursos globais do app e o mini-app correto.
<screen "Rustploy">
imports: MiniApp

### environment_compare.screen.gv — Tela filha environment_compare; carrega os recursos globais do app e o mini-app correto.
<screen "Rustploy">
imports: MiniApp

### explorer.screen.gv — Tela filha explorer; carrega os recursos globais do app e o mini-app correto.
<screen "Rustploy">
imports: MiniApp

### infra.screen.gv — Tela filha infra; carrega os recursos globais do app e o mini-app correto.
<screen "Rustploy">
imports: MiniApp

### ingress.screen.gv — Tela filha ingress; carrega os recursos globais do app e o mini-app correto.
<screen "Rustploy">
imports: MiniApp

### monitoring.screen.gv — Tela filha monitoring; carrega os recursos globais do app e o mini-app correto.
<screen "Rustploy">
imports: MiniApp

### notifications.screen.gv — Tela filha notifications; carrega os recursos globais do app e o mini-app correto.
<screen "Rustploy">
imports: MiniApp

### running.screen.gv — Tela filha running; carrega os recursos globais do app e o mini-app correto.
<screen "Rustploy">
imports: MiniApp

### runtime.screen.gv — Tela filha runtime; carrega os recursos globais do app e o mini-app correto.
<screen "Rustploy">
imports: MiniApp

### schedules.screen.gv — Tela filha schedules; carrega os recursos globais do app e o mini-app correto.
<screen "Rustploy">
imports: MiniApp

### settings.screen.gv — Tela filha settings; carrega os recursos globais do app e o mini-app correto.
<screen "Rustploy">
imports: MiniApp

### support.screen.gv — Tela filha Suporte.
<screen "Rustploy">
imports: MiniApp

### volumes.screen.gv — Tela filha volumes; carrega os recursos globais do app e o mini-app correto.
<screen "Rustploy">
imports: MiniApp

### widgets.screen.gv
<screen "Widgets da área de trabalho">
imports: MiniApp

## rustploy-gui/views/new_job_window/

### new_job_window.screen.gv — Janela "Novo job": motor Glacier próprio, aberto por open_window a partir do app principal…
<screen "t(">
imports: NewJobWizard, WindowFrame
usa: WindowFrame
motor: window.close, window.drag, window.minimize

## rustploy-gui/views/new_job_window/new_job_wizard/

### new_job_wizard.component.gv — O assistente do "Novo job": escolher o projeto, o serviço gatilho e preencher o formulário.
<component>
imports: JobForm, PickerRow
usa: JobForm, PickerRow
handlers: back, pick_no_service, pick_project, pick_service
motor: window.close

### new_job_wizard.vm.luau — os passos do "Novo job": projeto, serviço gatilho e formulário.
local decode(list) — Uma lista do store (o JSON semeado, ou a tabela do padrão), já decodificada.
comandos: pick_project, pick_service, pick_no_service, back

## rustploy-gui/views/new_registry_token_window/

### new_registry_token_window.screen.gv — Janela "Novo token do registry": motor Glacier próprio, aberto por open_window a partir do app…
<screen "t(">
imports: RegistryTokenSteps, WindowFrame
usa: WindowFrame
motor: window.close, window.drag, window.minimize

## rustploy-gui/views/new_service/

### new_service.component.gv — Wizard "Novo serviço" (view=new_service): tipo → formulário por tipo, espelhando o fluxo do antigo…
<component>
imports: AppForm, DatabaseForm, ImportForm, PickerRow, TemplateForm, TemplateRow, TemplateSearch
usa: AppForm, DatabaseForm, PickerRow, TemplateForm, TemplateRow
handlers: new_service_back, new_service_broker, new_service_cancel, new_service_database, new_service_kind, new_service_pick_template, new_service_storage

### new_service.vm.luau — os botões da tela; a lógica está nos handlers.
function H.new_service_cancel() — "Cancelar": fecha a janela do wizard.
function H.new_service_back() — "‹ Voltar": num passo interno volta à escolha de tipo; no passo inicial (pick_type) fecha a janela.
function H.new_service_kind(kind_choice)
function H.new_service_database(database_kind) — Banco escolhido: pré-preenche o formulário (senhas geradas no cliente).
function H.new_service_storage(storage_kind) — Storage escolhido (RustFS/MinIO): também compartilha o passo db_form.
function H.new_service_broker(broker_kind) — Broker escolhido: compartilha o passo db_form (mesmas chaves ns_db_*).
function H.new_service_pick_template(template_id) — Template escolhido: carrega nome/slug + variáveis editáveis (do catálogo).
local start() — A janela abre com a conexão (store `api`/`credential`), o projeto-alvo e o catálogo (store…
comandos: new_service_cancel, new_service_back, new_service_kind, new_service_database, new_service_storage, new_service_broker, new_service_pick_template

## rustploy-gui/views/new_service/app_form/

### app_form.component.gv — Nova aplicação ou stack Compose: só o nome; a origem se configura depois.
<component>
props: kind
handlers: create_application

### app_form.vm.luau
comandos: create_application

## rustploy-gui/views/new_service/database_form/

### database_form.component.gv — Novo banco, broker ou storage do tipo escolhido no passo anterior.
<component>
props: session, default_db_name, default_user
handlers: create

### database_form.vm.luau
comandos: create

## rustploy-gui/views/new_service/import_form/

### import_form.component.gv — Passo "Importar" do assistente: o que se digita é do ViewModel; o relatório da análise é do…
<component>
handlers: analyze, choose, clear, create, pick_file, use_provider

### import_form.vm.luau
function H.nonempty(values)
function H.load_providers(api)
function H.render_providers(form)
function H.analyze_core(form) — Pré-visualização (nada é gravado).
function H.analyze(form)
function H.pick_file(form) — "Escolher arquivo…": lê o .yml e já analisa.
function H.clear(form) — "Trocar pacote": volta ao início, sem lixo do pacote anterior.
function H.choose(form, key) — Passa para a próxima escolha da variável do projeto (ciclo).
function H.use_provider(form, provider_id)
function H.create(form) — Analisa de novo com o que foi digitado e só cria se estiver limpo.
function H.use_preset(form) — O pacote que veio com a janela (Exportar para cá): analisa uma vez e esquece, para "Trocar pacote"…
comandos: analyze, pick_file, clear, create, choose, use_provider

## rustploy-gui/views/new_service/template_form/

### template_form.component.gv — Configuração de um template: o nome é do ViewModel; cada variável tem o ViewModel dela.
<component>
props: session
imports: TemplateVar
usa: TemplateVar
handlers: submit

### template_form.vm.luau
comandos: submit

## rustploy-gui/views/new_service/template_var/

### template_var.component.gv — Uma variável de template.
<component>
props: var_number, var_label, var_hint, stamp
handlers: type_value

### template_var.vm.luau
local typed_values() — O que se digitou em cada variável do template (o `create` do assistente lê na ordem declarada): um…
comandos: type_value

## rustploy-gui/views/new_service_window/

### new_service_window.screen.gv — Janela do wizard "Novo serviço": motor Glacier próprio, aberto por open_window…
<screen "t(">
imports: NewServiceWizard, PickerRow, TemplateRow, WindowFrame
usa: WindowFrame
motor: window.close, window.drag, window.minimize

## rustploy-gui/views/service/

### service.vm.luau — os botões da tela; a lógica está nos handlers.
local projects()
local bundle()
local spec_of(vm) — O spec chega como prop (JSON, do store `shell`).
local nav()
function H.service_lifecycle(command, message)
function H.service_deploy()
function H.service_rebuild()
function H.service_reload()
function H.service_stop()
function H.service_warm() — Aquece o serviço (constrói a imagem para popular o cache de build) sem fazer deploy: o container no…
comandos: tab, open_export_window, open_logs_window, service_deploy, service_rebuild, service_reload, service_stop, copy_container, service_warm, open_project

## rustploy-gui/views/service/access/

### access.component.gv — Aba "Acessos" de um item da Infra (handlers/platform/infra.luau): quais projetos o alcançam, o que…
<component>
imports: InfraGrantForm
usa: InfraGrantForm
handlers: infra_release, infra_remove, infra_revoke

### access.vm.luau — acessos do item da Infra aberto: tirá-lo da Infra, apagar um banco/bucket e revogar o acesso de um…
local store()
local api()
local report(problem, success_message) — `problem` é o erro da ação (nil = deu certo).
comandos: infra_release, infra_remove, infra_revoke

## rustploy-gui/views/service/advanced/

### advanced.component.gv — Aba Avançado do serviço: autostart, auto-deploy pelo registry, dependências (ordem de subida) e…
<component>
props: spec, service_id
imports: AcceptLinksToggle, AdvancedRuntimeForm, LinkPanel, PickAndAdd, RemoteLinkPanel
usa: AcceptLinksToggle, AdvancedRuntimeForm, LinkPanel, PickAndAdd, RemoteLinkPanel
handlers: consumer_delete, dependency_delete

### advanced.vm.luau — os botões da tela; a lógica está nos handlers.
function H.consumer_delete(consumer_id)
function H.dependency_delete(dependency_id)
local spec_of(vm)
comandos: consumer_delete, dependency_delete

## rustploy-gui/views/service/backup_policy/

### backup_policy.component.gv — Política de backup no S3: liga, frequência, horário (UTC), cópias e parar o serviço.
<component>
props: session, saved_enabled, saved_kind, saved_hours, saved_time, saved_weekday, saved_keep, saved_stop
handlers: save

### backup_policy.vm.luau
function H.save_policy(values)
comandos: save

## rustploy-gui/views/service/connection/

### connection.component.gv — Connection (valores copiáveis)
<component>
props: spec, service_id, api_url
imports: rp-badge
usa: rp-badge
handlers: copy_value, shared_disable, shared_enable

### connection.vm.luau — os botões da tela; a lógica está nos handlers.
local spec_of(vm) — O spec chega como prop (JSON, do store `shell`).
local primary_route(spec) — Rota primária: a primeira de `domains`, senão o `domain` legado.
local merged_env(spec) — Env do projeto + do serviço (o serviço primeiro: o primeiro match por chave vale).
local external_url(vm)
local fallback_url(vm) — A URL calculada do spec, para quando o daemon não responde.
local internal_url(vm) — A URL interna vem pronta do daemon (host real, usuário/senha/database).
function H.shared_enable()
function H.shared_disable()
comandos: copy_value, shared_enable, shared_disable

## rustploy-gui/views/service/dados/

### dados.component.gv — Dados do serviço: exportar/importar os volumes (ou o dump do banco)
<component>
imports: BackupPolicyForm, ExportData, VolumeAttachForm
usa: BackupPolicyForm, ExportData, VolumeAttachForm
handlers: data_confirm, data_pick_file, data_preview, service_backup_delete, service_backup_now, service_backup_refresh, service_backup_restore, service_volume_detach

### dados.vm.luau — os botões da tela; a lógica está nos handlers.
local mounted_volumes()
function H.service_backup_refresh()
function H.service_backup_now()
function H.service_backup_restore(key)
function H.service_backup_delete(key)
function H.data_pick_file()
function H.data_preview() — - 1º passo: o daemon confere o pacote e diz o que seria substituído (nada - muda).
function H.data_confirm() — - 2º passo: confirmado, envia de novo e aplica.
comandos: data_pick_file, data_preview, data_confirm, service_volume_detach, service_backup_refresh, service_backup_now, service_backup_restore, service_backup_delete

## rustploy-gui/views/service/databases/

### databases.component.gv — Databases (só no servidor compartilhado): os databases dele, para quais projetos, com Editar.
<component>
imports: EditSharedDatabaseForm, NewSharedDatabaseForm
usa: EditSharedDatabaseForm, NewSharedDatabaseForm
handlers: copy_value, shared_database_delete, shared_database_edit, shared_database_show

### databases.vm.luau — os botões da tela; a lógica está nos handlers.
local copy()
function H.shared_database_row(shared_database_id)
function H.shared_database_show(shared_database_id)
function H.shared_database_delete(shared_database_id)
comandos: copy_value, shared_database_edit, shared_database_show, shared_database_delete

## rustploy-gui/views/service/deployments/

### deployments.component.gv — Deployments
<component>
imports: StateCell, WebhookUrl
usa: StateCell, WebhookUrl
handlers: delete_deployment, deployment_logs, regenerate_webhook, release_compare, release_diff_close, release_rollback

### deployments.vm.luau — os botões da tela; a lógica está nos handlers.
local releases()
function H.deployment_logs(deployment_id) — Abre os build logs de um deployment numa JANELA à parte (mesma janela genérica dos runtime logs…
function H.delete_deployment(deployment_id)
function H.regenerate_webhook() — Regenerar invalida o token antigo NA HORA: qualquer webhook já cadastrado no GitHub/Gitea/Docker…
comandos: deployment_logs, delete_deployment, release_compare, release_diff_close, release_rollback, regenerate_webhook

## rustploy-gui/views/service/domains/

### domains.component.gv — Domains (editável): lista de rotas HTTP (domínio → porta de container, TLS por rota), mais o form…
<component>
props: service_id, domains, domains_count, tcp_ports, tcp_ports_count, suggestions, suggestions_count, action_message
handlers: add_domain, add_tcp_port, pick_port, remove_domain, remove_tcp_port, suggest_ports, toggle_tcp_tls

### domains.vm.luau — aba Domains: o que está sendo digitado nos dois formulários (domínio e porta TCP) e os comandos da…
local services() — Os handlers do serviço (salvar com toast e refazer o detalhe), pedidos só dentro dos comandos: o…
function H.suggest_ports() — Sugestões de porta do container, para a aba Domains.
comandos: add_domain, remove_domain, add_tcp_port, toggle_tcp_tls, remove_tcp_port, suggest_ports, pick_port

## rustploy-gui/views/service/edit_shared_database/

### edit_shared_database.component.gv — Edição de um database compartilhado: variável, limites e como entregar.
<component>
props: session, saved_env, saved_limit, saved_timeout
handlers: save, shared_database_edit_cancel

### edit_shared_database.vm.luau
function H.shared_database_edit_cancel()
function H.update_shared_database(form)
comandos: shared_database_edit_cancel, save

## rustploy-gui/views/service/environment/

### environment.component.gv — Environment
<component>
props: spec
imports: AddEnvForm, AddSecretForm, DotenvEditor, EnvRow, SecretName
usa: AddEnvForm, AddSecretForm, DotenvEditor, EnvRow, SecretName
handlers: env_delete, env_export, env_reorder, env_text_toggle, env_to_project, env_to_secret, save_dotenv, secret_copy, service_secret_delete, service_secret_hide, service_secret_reveal, service_secret_to_env, service_secret_to_project

### environment.vm.luau — os botões da tela; a lógica está nos handlers.
local environment()
function H.service_secret_delete(name)
function H.env_to_secret(key) — "→ secret" numa variável em claro: o valor passa a ser guardado cifrado e a variável vira uma…
function H.service_secret_reveal(name) — 👁 num secret do serviço: pede o valor ao daemon (SecretReveal, que grava auditoria: quem, qual…
function H.service_secret_hide(name)
function H.service_secret_to_env(name) — 🔓 num secret do serviço (ou numa variável que aponta para um): volta a ser uma variável em claro do…
function H.service_secret_to_project(name) — ↑ secret do serviço → secret do projeto (todos os serviços do projeto passam a enxergá-lo).
function H.env_to_project(key) — ↑ variável em claro do serviço → variável do projeto (todos os serviços herdam).
function H.env_delete(key)
function H.env_export()
function H.env_text_toggle()
function H.env_reorder(reorder_json) — Reordena env (arraste): `value` é um JSON array de keys na nova ordem.
local spec_of(vm)
comandos: service_secret_delete, env_to_secret, service_secret_reveal, service_secret_hide, secret_copy, service_secret_to_env, service_secret_to_project, env_to_project, env_delete, env_export, save_dotenv, env_text_toggle, env_reorder

## rustploy-gui/views/service/export_data/

### export_data.component.gv — Exportar os dados do serviço, cifrados ou não.
<component>
props: session, encrypt_default
handlers: export

### export_data.vm.luau
function H.export_data(encrypt)
comandos: export

## rustploy-gui/views/service/general/

### general.component.gv — General (source / build, editável)
<component>
props: session
imports: GeneralCompose, GeneralGit, GeneralGitea, GeneralRegistry, GeneralZip, LoadingRow, TabButton
usa: LoadingRow, TabButton
abas: git, zip, registry, gitea
handlers: save, select_provider_tab

### general.vm.luau
function H.gitea_account_picked(vm, provider_id)
function H.registry_repo_picked(repo)
function H.registry_tag_picked(repo, tag)
function H.save_general(form)
function H.archive_upload_cancel()
function H.upload_zip(vm, archive_path)
function H.save_compose(loaded_id, content)
function H.compose_volume_pick()
function H.compose_volume_cancel()
function H.insert_into_compose(content, choice) — Devolve o YAML com o volume declarado, ou nil se nada mudou.
function H.select_provider_tab(tab_name)
comandos: select_provider_tab, compose_volume_pick, compose_volume_cancel, archive_upload_cancel, save_compose, revert_compose, insert_volume, pick_account, pick_image_repo, pick_image_tag, pick_repo, save, upload_zip

## rustploy-gui/views/service/general_compose/

### general_compose.component.gv — Editor do YAML de um serviço Compose (bancos/brokers); o corpo do `if @service_source_kind ==…
<component>
handlers: compose_volume_cancel, compose_volume_pick, insert_volume, revert_compose, save_compose

## rustploy-gui/views/service/general_git/

### general_git.component.gv — Sub-aba Git do provider: URL/imagem crua; corpo do `if @provider_tab == "git"` de…
<component>
handlers: save

## rustploy-gui/views/service/general_gitea/

### general_gitea.component.gv — Sub-aba conta conectada (Gitea/GitHub): picker conta/repo/branch; corpo do `if @provider_tab ==…
<component>
handlers: pick_account, pick_repo, save

## rustploy-gui/views/service/general_registry/

### general_registry.component.gv — Sub-aba Registry do provider: escolhe repositório e tag do registry embutido; corpo do `if…
<component>
handlers: pick_image_repo, pick_image_tag, save

## rustploy-gui/views/service/general_zip/

### general_zip.component.gv — Sub-aba Zip do provider: upload local com Dockerfile na raiz; corpo do `if @provider_tab == "zip"`…
<component>
handlers: archive_upload_cancel, save, upload_zip

## rustploy-gui/views/service/healthcheck/

### healthcheck.component.gv — Healthcheck (editável)
<component>
props: service_id, saved
handlers: save

### healthcheck.vm.luau — aba Healthcheck: os campos em edição.
local services()
local saved(vm) — `type = object`: chega o `Healthcheck.form(…)` que a tela do serviço grava, ou "" antes de o store…
comandos: save

## rustploy-gui/views/service/infra_grant/

### infra_grant.component.gv — Dar a um projeto acesso a um item da Infra (banco, vhost, bucket ou a instância).
<component>
props: service_id
handlers: grant

### infra_grant.vm.luau — dar a um projeto acesso ao item da Infra aberto (instância inteira, ou um banco/bucket com nome).
comandos: grant

## rustploy-gui/views/service/jobs/

### jobs.component.gv — Aba "Jobs" do serviço: a fila de pré-deploy, na ordem em que roda, e os jobs que têm este serviço…
<component>
imports: JobCard, PickAndAdd
usa: JobCard, PickAndAdd
handlers: new_job, open_job, pre_deploy_check_delete, pre_deploy_check_reorder

### jobs.vm.luau — a aba Jobs do serviço: "Novo job" já com o serviço e abrir um job.
function H.pre_deploy_check_delete(job_id)
function H.pre_deploy_check_reorder(reorder_json) — Reordena a fila (arraste): `v` é um JSON array de job_ids na nova ordem (mesmo formato de…
comandos: pre_deploy_check_delete, pre_deploy_check_reorder, new_job, open_job

## rustploy-gui/views/service/links/

### links.component.gv — Vínculos: os serviços que este USA (docs/plano-recursos-e-vinculos.md).
<component>
props: session, spec, service_id
handlers: add, cancel, edit, link_delete, pick_target

### links.vm.luau
local spec_of(vm) — O spec chega como prop (JSON, do store `shell`): decodifica uma vez por cálculo.
local origins_of(spec)
function H.build(form) — O vínculo que o formulário descreve; `nil` sem serviço escolhido.
function H.add_link(link) — "Este serviço usa ...": acrescenta (ou substitui) o vínculo montado pelo formulário.
function H.link_delete(target_id)
comandos: link_delete, pick_target, edit, cancel, add

## rustploy-gui/views/service/logs/

### logs.component.gv — Aba Logs do detalhe do serviço (importada por service.component.gv).
<component>
props: service_id, service_name, api_url, api_token
handlers: log_exec_delete, log_exec_delete_selected, log_exec_open, log_exec_toggle, log_exec_toggle_all, open_logs_window

### logs.vm.luau — a aba Logs: a lista "Execuções anteriores" e a seleção são do ViewModel.
local target(vm)
local render(vm)
local reload(vm)
local delete(vm, keys, message)
comandos: log_exec_toggle, log_exec_toggle_all, log_exec_open, log_exec_delete, log_exec_delete_selected, open_logs_window

## rustploy-gui/views/service/migrar/

### migrar.component.gv — Migrar este banco para um servidor compartilhado
<component>
props: service_id, default_database
handlers: migration_discard, migration_refresh, migration_rollback, start

### migrar.vm.luau
function H.migration_refresh()
function H.migration_rollback()
function H.migration_discard()
comandos: migration_refresh, migration_rollback, migration_discard, start

## rustploy-gui/views/service/new_shared_database/

### new_shared_database.component.gv — Novo database num servidor compartilhado, para um projeto consumidor.
<component>
props: service_id
handlers: create

### new_shared_database.vm.luau
function H.create_shared_database(form)
comandos: create

## rustploy-gui/views/service/pick_and_add/

### pick_and_add.component.gv — Escolher um item e adicioná-lo: dependência, consumidor ou job de pré-deploy.
<component>
props: kind, service_id, count, choices, label
handlers: submit_consumer, submit_dependency, submit_pre_deploy

### pick_and_add.vm.luau
function H.add_consumer(picked) — "Quem usa este serviço": a mesma edição, feita do lado de quem é usado (grava no serviço…
function H.add_dependency(picked) — Adiciona o serviço escolhido às dependências.
function H.add_pre_deploy_check(picked) — Adiciona o job escolhido ao FIM da fila — a ordem de adição É a ordem de execução; reordene…
function H.add_picked(kind, picked) — - O botão "adicionar" de `service/pick_and_add.component.gv`.
comandos: submit_dependency, submit_consumer, submit_pre_deploy

## rustploy-gui/views/service/remote_links/

### remote_links.component.gv — Remote links: os serviços de OUTROS servidores rustploy que este usa…
<component>
props: session, spec
handlers: pick_project, pick_server, pick_service, preview, refresh_servers, remove, save

### remote_links.vm.luau — o estado do formulário "Conectar serviço remoto"; a lógica está em…
local remote_links()
local links_of(vm) — O spec chega como prop (JSON, do store `shell`).
comandos: pick_server, pick_project, pick_service, refresh_servers, preview, save, remove

## rustploy-gui/views/service/runtime/

### runtime.component.gv — O formulário de execução da aba Avançado: réplicas, comando de execução, autostart e auto-deploy…
<component>
props: service_id, saved, source_kind, run_args, warm_present, warm_checked, warm_locked, warm_locked_reason, action_message
imports: WarmToggle
usa: WarmToggle
handlers: save

### runtime.vm.luau — o formulário de execução da aba Avançado (réplicas, comando, autostart, auto-deploy).
local services()
local saved(vm) — `type = object`: chega o `ServiceRuntime.form(spec)` que a tela do serviço grava, ou "" antes de o…
comandos: save

## rustploy-gui/views/service/volume_attach/

### volume_attach.component.gv — O formulário "montar volume" da aba Data: um volume existente (ou um nome novo), o caminho no…
<component>
props: service_id
handlers: attach

### volume_attach.vm.luau — o formulário "montar volume" da aba Data: o volume existente (ou um nome novo), o caminho no…
comandos: attach

## rustploy-gui/views/service_export_window/

### service_export_window.screen.gv — Janela "Exportar serviço": motor Glacier próprio, aberto por open_window a partir do app principal…
<screen "t(">
imports: ExportBody, WindowFrame
usa: WindowFrame
motor: window.close, window.drag, window.minimize

## rustploy-gui/views/service_export_window/export_body/

### export_body.component.gv
<component>
imports: ExportActions
usa: ExportActions
handlers: export_all, export_none, export_suggested, export_toggle

### export_body.vm.luau — a janela "Exportar serviço": o usuário marca quais variáveis do PROJETO levar (o rustploy não sabe…
local decoded(raw)
local service_names(vm)
local suggested(env_var)
comandos: export_toggle, export_suggested, export_all, export_none

## rustploy-gui/views/shell/deployments/

### deployments.component.gv — Lista de deployments (view = deployments); importada por shell.component.gv.
<component>
imports: ListFilter, LoadingRow, StatCard, StateCell, TableLink
usa: StatCard, StateCell, TableLink
handlers: deployments_clear_finished

### deployments.vm.luau — os botões da tela; a lógica está nos handlers.
local stream()
comandos: deployments_clear_finished

## rustploy-gui/views/shell/destroy_environment/

### destroy_environment.component.gv — O corpo de "Destruir ambiente": o nome digitado é a confirmação, com a escolha de apagar os dados.
<component>
props: session, name_hint
handlers: confirm_destroy, environment_destroy_cancel

### destroy_environment.vm.luau
function H.environment_destroy_cancel()
function H.destroy(typed_text, delete_volumes)
comandos: environment_destroy_cancel, confirm_destroy

## rustploy-gui/views/shell/environment_compare/

### environment_compare.component.gv — A comparação de um ambiente com a origem, com Promover e Trazer por serviço.
<component>
imports: DestroyEnvironmentForm
usa: DestroyEnvironmentForm
handlers: environment_bring_from_origin, environment_destroy_here, environment_open_origin, environment_promote_to_origin, environment_refresh

### environment_compare.vm.luau — os botões da tela; a lógica está nos handlers.
function H.environment_open_origin()
function H.environment_refresh()
function H.environment_promote_to_origin(index_text)
function H.environment_bring_from_origin(index_text)
function H.environment_destroy_here()
comandos: environment_open_origin, environment_refresh, environment_promote_to_origin, environment_bring_from_origin, environment_destroy_here

## rustploy-gui/views/shell/explorer/

### explorer.component.gv — O Explorador: a árvore à esquerda e, à direita, as abas com a pasta, o serviço ou o job aberto.
<component>
props: service_spec, api_url
imports: DestroyEnvironmentForm, ExplorerBar, ExplorerDialog, ExplorerFolder, ExplorerGrant, ExplorerJob, ExplorerMenubar, ExplorerNewProject, ExplorerProperties, ExplorerRemoteProperties, ExplorerRemoteService, ExplorerService, ExplorerTabs, ExplorerTree, RemoteEnvImport
usa: DestroyEnvironmentForm, ExplorerBar, ExplorerDialog, ExplorerGrant, ExplorerService, RemoteEnvImport

### explorer.vm.luau — os cliques e os atalhos do Explorador; a lógica está em handlers/shell/explorer.luau.
local explorer()
local edit()
local grant()
local actions()
local key(action) — Os atalhos de teclado atravessam um campo com o foco (Ctrl+C num texto é copiar o texto): só valem…
comandos: menu, key, start_filter, type_filter, stop_filter, new_tab, type_name, type_project_name, create_project, commit_rename, back, forward, up, edit_address, go_to_address, new_window, toggle_toolbar, toggle_status, select, press, select_row, select_items, move_item, drop_infra, name_click, tile, toggle, set_mode, type_address, switch_tab, close_tab

## rustploy-gui/views/shell/explorer/explorer_bar/

### explorer_bar.component.gv — A barra de ferramentas: voltar, avançar, nível acima, o endereço e os botões de ação da pasta…
<component>
handlers: back, edit_address, forward, go_to_address, menu, start_filter, stop_filter, type_address, type_filter, up

## rustploy-gui/views/shell/explorer/explorer_dialog/

### explorer_dialog.component.gv — A casca de todo diálogo do Explorador: o fundo que prende o clique, o cartão, o título, o subtítulo…
<component>
props: title, subtitle, problem, is_wide
handlers: press

## rustploy-gui/views/shell/explorer/explorer_drag/

### explorer_drag.component.gv — O arrasto com significado do Explorador, na árvore e na pasta: um item da Infra se leva a um…
<component>
props: kind, id, name, whole
handlers: drop_infra

## rustploy-gui/views/shell/explorer/explorer_folder/

### explorer_folder.component.gv — A pasta aberta: o título, a ordem, a vista e os itens em grade ou tabela.
<component>
imports: ExplorerDrag, ExplorerFolderMenu, ExplorerMenu
usa: ExplorerDrag, ExplorerFolderMenu, ExplorerMenu
handlers: commit_rename, drop_infra, move_item, name_click, press, select_items, set_mode, tile, type_name

## rustploy-gui/views/shell/explorer/explorer_folder_menu/

### explorer_folder_menu.component.gv — O menu de botão direito na parte vazia: da pasta aberta ou, com `tree = true`, da árvore.
<component>
props: tree
handlers: menu

## rustploy-gui/views/shell/explorer/explorer_grant/

### explorer_grant.component.gv — O corpo do diálogo "Dar acesso", aberto ao soltar um item da Infra num projeto.
<component>
props: session
handlers: cancel, open_existing, submit

### explorer_grant.vm.luau — os campos do diálogo "Dar acesso"; a lógica está em handlers/shell/explorer_grant.luau.
local grant()
comandos: submit, open_existing, cancel

## rustploy-gui/views/shell/explorer/explorer_job/

### explorer_job.component.gv — O job aberto no Explorador: o cabeçalho, as ações e as abas.
<component>
imports: ItemTab, JobDescription, JobEnvPanel, JobForm, rp-badge
usa: ItemTab, JobDescription, JobForm, rp-badge
abas: general, env, runs, advanced
handlers: cancel_run, delete, open_logs, rebuild, run_now, tab, toggle, warm

### explorer_job.vm.luau — a tela de um job: trocar de aba e as ações do cabeçalho.
local jobs()
function H.tab(tab_name)
comandos: tab, run_now, cancel_run, toggle, warm, rebuild, delete, open_logs

## rustploy-gui/views/shell/explorer/explorer_menu/

### explorer_menu.component.gv — O menu de botão direito de um item (na árvore e na pasta): o conteúdo escrito dentro da tag fica na…
<component>
props: kind, id, has_content, in_environment, has_access, has_resource, grouped, whole
handlers: menu

## rustploy-gui/views/shell/explorer/explorer_menubar/

### explorer_menubar.component.gv — A barra de menus do Explorador: Arquivo, Editar e Exibir, e os atalhos de teclado das mesmas ações.
<component>
handlers: close_tab, edit_address, forward, key, menu, new_tab, new_window, set_mode, start_filter, toggle_status, toggle_toolbar, up

## rustploy-gui/views/shell/explorer/explorer_new_project/

### explorer_new_project.component.gv — O corpo do diálogo "Novo projeto" (ou "Novo ambiente"): só o nome; Enter cria.
<component>
handlers: create_project, key, type_project_name

## rustploy-gui/views/shell/explorer/explorer_properties/

### explorer_properties.component.gv — O corpo do diálogo Propriedades de um projeto ou ambiente: o resumo e a descrição, as variáveis, os…
<component>
imports: ProjectDatabasesTab, ProjectDescription, ProjectEnvTab, ProjectSecretsTab, TabButton
usa: ProjectDatabasesTab, ProjectDescription, TabButton
abas: general, env, secrets, databases
handlers: close, enter, tab

### explorer_properties.vm.luau — as abas e o fechar do diálogo; a lógica está em handlers/shell/explorer_properties.luau.
local properties()
comandos: tab, enter, close

## rustploy-gui/views/shell/explorer/explorer_remote_properties/

### explorer_remote_properties.component.gv — O corpo do diálogo Propriedades de um projeto ou serviço de OUTRO servidor: o resumo e, só para…
<component>
imports: TabButton
usa: TabButton
abas: general, env, secrets
handlers: choose_all, choose_none, close, import_selected, tab, toggle_secret, toggle_variable

### explorer_remote_properties.vm.luau — as abas, as caixas de marcar e os botões do diálogo Propriedades de um projeto ou serviço de outro…
local remote()
comandos: tab, toggle_variable, toggle_secret, choose_all, choose_none, import_selected, close

## rustploy-gui/views/shell/explorer/explorer_remote_service/

### explorer_remote_service.component.gv — O serviço de outro servidor rustploy, aberto na pasta Rede: só mostra o que o ServiceList remoto…
<component>
handlers: connect_local, deploy_there, export_here, pick_project, pick_service

### explorer_remote_service.vm.luau — os botões do serviço remoto; a lógica está em handlers/network/network.luau.
local network()
local remote_service()
comandos: deploy_there, export_here, connect_local, pick_project, pick_service

## rustploy-gui/views/shell/explorer/explorer_service/

### explorer_service.component.gv — O serviço aberto no Explorador: o cabeçalho, as ações e as abas.
<component>
props: spec, api_url
imports: ItemTab, Overview, ServiceAccessTab, ServiceAdvancedTab, ServiceConnectionTab, ServiceDadosTab, ServiceDatabasesTab, ServiceDeploymentsTab, ServiceDomainsTab, ServiceEnvironmentTab, ServiceGeneralTab, ServiceHealthcheckTab, ServiceJobsTab, ServiceLogsTab, ServiceMigrarTab, rp-badge
usa: ItemTab, Overview, ServiceAccessTab, ServiceAdvancedTab, ServiceConnectionTab, ServiceDadosTab, ServiceDatabasesTab, ServiceDeploymentsTab, ServiceDomainsTab, ServiceEnvironmentTab, ServiceGeneralTab, ServiceHealthcheckTab, ServiceJobsTab, ServiceLogsTab, ServiceMigrarTab, rp-badge
abas: overview, general, connection, environment, domains, migrar, dados, databases, access, deployments, jobs, healthcheck, logs, advanced
handlers: open_export_window, service_deploy, service_rebuild, service_reload, service_stop, service_warm, tab

### explorer_service_general.component.gv — A aba Geral: o motivo da última falha, a origem, a execução e o consumo.
<component>
imports: ServiceDescription
usa: ServiceDescription
handlers: copy_container, tab

### explorer_service_tab.component.gv — Um botão da faixa de abas de um serviço ou job.
<component>
props: label, current, target, action

## rustploy-gui/views/shell/explorer/explorer_tabs/

### explorer_tabs.component.gv — As abas do Explorador e o botão de abrir mais uma.
<component>
handlers: close_tab, new_tab, switch_tab

## rustploy-gui/views/shell/explorer/explorer_tree/

### explorer_tree.component.gv — A árvore do Explorador: Projetos, Infra e o sistema.
<component>
imports: ExplorerDrag, ExplorerFolderMenu, ExplorerMenu
usa: ExplorerDrag, ExplorerFolderMenu, ExplorerMenu
handlers: select, toggle

## rustploy-gui/views/shell/project_databases/

### project_databases.component.gv — Aba "Bancos compartilhados" do projeto: os databases gerenciados que o projeto usa (a env var é do…
<component>
props: project_id, databases, databases_count, servers_count
handlers: cancel_edit, copy_url, delete, edit, save_edit, show, use

### project_databases.vm.luau — aba "Bancos compartilhados" do projeto: o formulário de "usar um banco compartilhado", a edição de…
local api()
local reload()
local rows(vm)
local row_by_id(vm, id)
comandos: show, copy_url, edit, cancel_edit, save_edit, use, delete

## rustploy-gui/views/shell/project_env/

### project_env.component.gv — Aba Variáveis do projeto.
<component>
imports: AddEnvForm, DotenvEditor, EnvRow, MoveTargetPicker
usa: AddEnvForm, DotenvEditor, EnvRow, MoveTargetPicker
handlers: project_env_delete, project_env_export, project_env_reorder, project_env_text_toggle, project_env_to_secret, project_env_to_service, project_secret_to_env, save_dotenv

### project_env.vm.luau — os botões da tela; a lógica está nos handlers.
local secrets()
function H.project_env_to_secret(key)
function H.project_env_to_service(key)
function H.project_env_delete(key)
function H.project_env_reorder(reorder_json)
function H.project_env_text_toggle()
function H.save_dotenv()
function H.project_env_export()
comandos: project_env_delete, project_env_reorder, project_env_text_toggle, save_dotenv, project_env_export, project_env_to_secret, project_secret_to_env, project_env_to_service

## rustploy-gui/views/shell/project_secrets/

### project_secrets.component.gv — Aba Secrets do projeto; a condição de carregamento vai na chamada.
<component>
imports: AddSecretForm, MoveTargetPicker, SecretName
usa: AddSecretForm, MoveTargetPicker, SecretName
handlers: project_secret_to_env, project_secret_to_service, secret_copy, secret_delete, secret_hide, secret_reveal

### project_secrets.vm.luau — os botões da tela; a lógica está nos handlers.
local secrets()
local environment()
function H.secret_delete(name)
function H.project_secret_to_service(name)
function H.secret_reveal(name)
function H.secret_hide(name)
comandos: secret_copy, secret_delete, project_secret_to_env, project_secret_to_service, secret_reveal, secret_hide

## rustploy-gui/views/styles/

### app.gss — Rustploy — glacier-ui stylesheet.

### cards.gss — Os cartões de serviço e job.

### explorer.gss

### home.gss — As visões da casca.

### service.gss — As telas de um serviço.

### workspace.gss — Janelas de ferramenta com a cara do Explorador Settings, Runtime, Ingress e Gerenciador de tarefas.
