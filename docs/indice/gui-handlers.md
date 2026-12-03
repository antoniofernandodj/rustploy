# Índice: rustploy-gui: handlers Luau (as ações que os .gvb disparam)

> Gerado por `make index`; não editar à mão. Sem números de linha:
> `grep -n "nome" <dir><arquivo>` dá a linha. Cada item: `nome(params) — doc`.
> Luau: `function x(a)` = global (handler que o `.gv` chama pelo nome), `local x(a)` = privada, `function M.x(a)` = exportada pelo módulo.

## rustploy-gui/views/scripts/handlers/

### bundle.luau — copiar um serviço para outro servidor (lado do app principal): o botão "Exportar serviço" da tela do…
function open_export_window(requested_service_id) — `id` vem do card de serviço (`open_export_window:@id`); sem ele, é o serviço aberto na tela do servi…

### bundle_import.luau — passo "Importar" do wizard "Novo serviço": recria aqui um serviço exportado de outro servidor.
local choice_label(status_entry, choice)
local options_for(status_entry)
local nonempty(values)
local build_import_request(dry_run)
local load_providers(api)
local render_providers()
local show_report(report)
local analyze_core() — Pré-visualização (nada é gravado).
function import_analyze()
function import_pick_file() — "Escolher arquivo…": lê o .yml e já analisa.
function import_clear() — "Trocar pacote": volta ao início, sem lixo do pacote anterior.
function import_choice(key) — Passa para a próxima escolha da variável do projeto (ciclo).
function import_use_provider(provider_id)
function import_create() — Analisa de novo com o que foi digitado e só cria se estiver limpo.

### connection.luau — ciclo de vida da sessão: init (semeia o contexto), login/logout, configurações do daemon buscadas um…
local publish_saved_servers() — Publica `{label, value}` para o `<select>` de servidores salvos: o rótulo é o `host:porta` (para ver…
local publish_access_key_target() — A linha "conecta em host:porta" sob o campo, e o item do select que corresponde ao token digitado/co…
local remember_server(url, token) — Salva/atualiza um par e o move pro topo da lista — o mais usado por último fica em primeiro, e é tam…
function access_key_input(value) — Campo do token de conexão: dispara a cada tecla/colagem.
function choose_saved_server(value) — `<select>` de servidores salvos: o valor escolhido é o token de conexão.
function forget_server() — Botão "Esquecer": remove da lista o servidor do token atual e limpa o campo.
function init() — ── init: semeia o contexto para a UI pintar antes de qualquer dado ─────────
local load_settings() — Configurações do daemon + provedores Git, buscados uma vez na conexão (não entram no snapshot para n…
local resolve_base(address) — O esquema de um `host:porta`: o token de conexão não o carrega.
function connect() — on_submit/on_click do formulário de login: decodifica o token de conexão (base64 de `host:porta::tok…
function disconnect() — Logout: nada da sessão anterior pode sobreviver em RAM — nem no `ctx` (o espelho do contexto do moto…

### data_backup.luau — Settings → Backups: o destino S3 dos backups de dados dos serviços (docs/arquivo/plano-backup-de-dad…
local secret_or_nil()
local draft() — O que a tela digitou, no formato do `BackupDestination` do protocolo.
local apply_view(view) — Espalha o que o daemon devolveu (sem a chave secreta) no formulário.
function M.load() — Lê o destino gravado (ao abrir Settings).
function backup_destination_load()
function backup_destination_save()
function backup_destination_test() — Grava, lê e apaga um objeto pequeno no S3, com o que está na tela (não precisa salvar antes).
function backup_destination_clear()

### deploy_queue.luau — gerência da fila global de deploys (um por vez) na tela Deploy Engine: cancelar/promover um item enf…
function queue_cancel(deployment_id) — Cancela um deploy que ainda está esperando na fila (não começou).
function queue_promote(deployment_id) — Move um deploy enfileirado para o topo da fila ("furar fila").
function queue_reorder(order_json) — Reordena a fila (arraste): `v` é um JSON array de deployment_ids na nova ordem (mesma forma que o en…
function queue_toggle_pause() — Pausa/retoma a fila.
function deploy_engine_open_detail(service_id)
function deploy_engine_close_detail()

### docker.luau — limpeza de recursos Docker sem uso (imagens, volumes, redes).
local prune(command, label)
function docker_prune_containers()
function docker_prune_images()
function docker_prune_volumes()
function docker_prune_networks()
local remove_one(command, doing)
function docker_remove_container(container_id) — Cada par confirm→do_* espelha o padrão de delete_deployment: o `confirm` suspende e, se o usuário co…
function docker_stop_container(container_id) — Para um container ÓRFÃO ("removido no git"): o daemon recusa o que ainda pertence a um serviço do es…
function docker_remove_image(image_id)
function docker_remove_volume(name)
function docker_only_used(key, value) — "Somente em uso" (on_toggle="docker_only_used:<chave>"): grava a chave e remonta as listas — o filtr…
function docker_remove_network(network_id)

### env_rows.luau — a linha de variável editável no lugar, na aba Variáveis do projeto (shell/project_env.component.gv),…
local owner_id(scope) — Projeto (e serviço) a que a lista do escopo pertence: o rascunho de uma variável de um serviço não p…
local draft_id(scope, key)
local is_secret_row(row)
local saved_state(row) — O que está gravado, na forma do rascunho.
local raw_rows(scope) — As linhas cruas do escopo (as de format.env_json_with_comments), decodificadas.
function M.row(scope, key) — A linha crua da variável `key` (nil se ela não existe mais).
function M.row_state(scope, row) — O que a linha mostra: o rascunho, se houver, senão o que está gravado.
function M.changes(row, state) — O que mudou em relação ao gravado: a chave nova (ou nil) e o EnvVarValue novo (ou nil).
function M.publish(scope, rows_json) — Republica a lista do escopo no ctx: as linhas cruas + as chaves de cada campo + `dirty`.
function M.set_secret_options(scope, options) — Os secrets que uma variável do escopo pode usar ({name, label}); republica a lista.
function M.set_draft(scope, row, field, value) — Um campo da linha mudou (tecla, checkbox ou select): grava no rascunho e republica.
function M.reset(scope, key) — Desfaz o rascunho da linha (✕, ou depois de gravar).
types: Draft

### environments.luau — aba Ambientes do projeto (shell/project_environments.component.gv).
local open_project_record()
local release_label(number)
local note_label(note) — O que a tela diz quando um par não tem botão (ou o que o botão vai fazer).
local change_rows(changes)
function M.load()
function environment_create()
function environment_open(project_id)
function environment_open_origin()
function environment_refresh()
local promote(index_text, direction)
function environment_promote_to_origin(index_text)
function environment_bring_from_origin(index_text)
local open_destroy(project_id, name)
function environment_destroy_here()
function environment_destroy_ask(project_id)
function environment_destroy_cancel()
function environment_destroy_confirm()

### history.luau — a pilha do "voltar" (Backspace, Alt+← e o botão "voltar" do mouse; o motor chama `on_back()`, em nav…
local snapshot()
local same(a, b)
function History.push() — - Empilha o estado atual.
function History.register(view, restore) — - Reabre a visão `view` pelo caminho do clique (ver o cabeçalho).
function History.back() — - Volta uma visão.
function History.drop(key, id) — - Esquece os retratos que apontam para `id` em `key` (o item foi removido).
function History.clear()
function History.size()

### job_env.luau — tela "Variáveis e secrets do job" (shell/job_env.component.gv).
local close_job_actions()
local show(job_id)
function job_env_open(job_id) — "🔑 Variáveis e secrets" no painel "Ações do job".
function job_env_back() — "‹ Voltar": a mesma ação do Backspace.

### jobs.luau — ações da tela global "Schedules" (sidebar) e da aba "Jobs" do projeto: rodar agora, aquecer, pausar/…
local close_job_actions() — Fecha o painel "Ações do job" (`JobActions`) de todas as linhas: cada painel guarda o aberto/fechado…
function job_run_now(job_id) — Bloqueia o botão IMEDIATAMENTE ao clicar (antes de qualquer resposta do backend chegar) e trava doub…
function job_run_cancel(job_run_id) — Cancela um job_run em execução (ver docs/arquivo/plano-cancelamento-de-jobs.md): mata o processo `do…
function job_toggle(job_id) — Pausa/ativa um job: `JobUpdate` substitui o registro inteiro, então reenviamos os campos como estão …
function open_new_job_window() — Abre a janela de cadastro de job (motor Glacier próprio, isolado).
function open_edit_job_window(job_id) — Abre a MESMA janela em modo edição: pula os passos 1/2 (projeto/serviço gatilho não são editáveis vi…
function open_job_logs_window(job_run_id) — Logs da última execução de um job — mesma janela genérica de logs (log_window.gv/.luau) usada por ru…
function job_delete(job_id)
function job_rebuild(job_id) — Reconstrói o job do zero (`JobWarm` com `force`): rebaixa as imagens e refaz o build sem cache, mesm…
function job_warm(job_id) — Aquece o job (baixa as imagens que faltam e popula o cache de build) sem executá-lo.

### language.luau — idioma da interface: restaura o escolhido da última vez, troca ao vivo e lembra.
local language_apply(locale) — Aplica a locale na tela e marca qual dos dois botões está ativo.
function M.restore() — Chamado uma vez na subida da janela principal.
function language_select_english()
function language_select_portuguese()

### nav.luau — navegação da sidebar/tabs e busca do topbar.
local goto_view(view)
function nav_deployments()
function nav_deploy_engine()
function nav_running()
function nav_monitoring()
function nav_schedules()
function nav_ingress()
function nav_volumes()
function nav_docker()
function nav_projects()
function nav_settings()
function state_git_open() — Botão "Abrir" do aviso do topo da sincronização com o git.
function nav_support()
function on_back() — Voltar uma visão: Backspace, Alt+← e o botão "voltar" do mouse (o motor chama `on_back` quando a pil…
function nav(view) — Genérico p/ NavItem que usa action="nav" com value=target (se algum usar).
function project_tab(tab_name) — Abas (TabButton dispara `project_tab:services`, `docker_tab:images`, …).
function docker_tab(tab_name)
function ingress_tab(tab_name) — Abas da tela Ingress: domains, ports, custom.
function deploy_engine_tab(tab_name)
function deploy_tab(tab_name)
function tab(tab_name) — Abas do service detail e do healthcheck kind.
function select_provider_tab(tab_name)
function field(key, value) — Setter genérico de campo (on_change="field:<chave>").
function search_changed(search_text)

### project_databases.luau — aba "Bancos compartilhados" do projeto (shell/project_databases.component.gv): os databases gerencia…
local reset_edit()
local reset_form()
function M.seed() — Semeia as chaves que a aba lê (antes do primeiro load).
function M.load() — Recarrega a lista do projeto aberto e os servidores que ele pode usar.
local row_by_id(database_id)
function project_database_show(database_id)
function project_database_edit(database_id)
function project_database_edit_cancel()
function project_database_edit_save() — Limite/timeout vazio = sem limite (a chave some do JSON e o daemon lê None).
function project_database_use()
function project_database_delete(database_id)

### projects.luau — grade de projetos: criar/editar/remover projeto, variáveis de ambiente de projeto, ações de serviço …
function open_project(project_id) — Abrir a lista de serviços de um projeto (grade read-only via snapshot).
function open_new_project_window() — Abre a janela de cadastro de projeto (motor Glacier próprio, isolado).
function open_services_reorder_window() — Abre a janela "Reordenar serviços" do projeto aberto, semeada com os serviços na ordem atual (a do s…
function on_broadcast(event, payload) — Recebe mensagens de OUTRAS janelas (glacier broadcast).
function create_project() — NOTA: create_project (formulário inline, removido da UI em favor da janela acima) é mantido por ser …
function delete_project(project_id)
local project_edit_save()
local project_edit_schedule()
function project_title_change(value) — on_change do nome (título do cabeçalho).
function project_description_change(value) — on_change da descrição (subtítulo do cabeçalho).
local with_project_env(mutate)
function project_env_show_validation_errors(_erros_json) — on_validation_error do form(name = project_env_add) — a chave é `rules="required"`; o motor publica …
function project_env_add()
function project_env_delete(key)
function project_env_reorder(reorder_json)
function project_env_text_toggle()
function project_env_export()
function project_env_text_cancel()
function project_env_import()
function copy_webhook(url) — Painel "Em execução": copia a URL COMPLETA do webhook (o card mostra o token mascarado até o usuário…
function running_toggle_reveal(service_id) — Alterna entre token mascarado e visível no card; reconstrói a lista na hora (sem rede) a partir do ú…
function service_stop_id(service_id)
function stop_delete_service(service_id)
function stop_all()

### recover.luau — Settings → Recuperar: recuperar este servidor a partir do git + chave de recuperação + backups no S3…
function M.step_label(step) — - O rótulo de uma etapa.
function M.service_row(service) — - A linha de um serviço na tela, a partir do que o daemon devolveu.
local apply(info)
function M.load() — - Lê em que ponto a recuperação está e, enquanto roda, repolla.
function recover_refresh()
function M.fill_from_kit(kit) — - Preenche os quatro campos a partir de um kit já lido.
function recover_load_kit() — - "Carregar arquivo de recuperação": lê o `.rpkit` gerado junto com a chave - e preenche repositório…
function recover_start() — - Passo 1: traz a infra do git, recifra os segredos e lista o que foi achado.
function recover_run() — - Passo 2: restaura os dados e sobe os serviços na ordem das dependências (em - segundo plano).
function recover_cancel()

### recovery_key.luau — Settings → Chave de recuperação (docs/arquivo/plano-chave-de-recuperacao.md).
local set_defaults()
local refresh_flags() — - Deriva do estado (`configured`, `generated`) as flags e o rótulo que a tela - usa.
function M.load() — - Lê se há chave configurada e qual é a pública.
local save_file_now()
function recovery_key_open() — - Abre a aba (usada pelos avisos de "sem chave" em Backups e Sincronização).
function recovery_key_provider_pick(provider_id) — - O `<select>` da conta Git só escreve na chave via `on_change`.
function M.missing_field() — - O que falta para gerar o arquivo, ou `nil` se está tudo lá.
function recovery_key_generate() — - Gera a chave e já baixa o arquivo de recuperação em Downloads.
function recovery_key_save_again() — - "Baixar de novo" (a pessoa moveu/apagou o arquivo antes de guardar).
function recovery_key_copy()
function recovery_key_dismiss() — - "Guardei em lugar seguro": esquece a privada.

### registry.luau — sub-aba Docker > Registry: navega repo→tags (fetch sob demanda, tags não vêm no snapshot periódico),…
function registry_open_repo(name) — Abre a visão de tags de um repositório: fetch on-demand (tags não vêm no snapshot periódico, só a li…
function registry_close_repo()
function registry_remove_tag(tag_name)
function registry_remove_repo(name)
function registry_gc()
function registry_retention_save() — Salva a política de retenção de tags (ligar/desligar e quantas manter).
function registry_refresh_tokens() — ── Tokens de acesso (Basic auth) ──────────────────────────────────────── Lista não vem no snapshot …
function registry_open_token_window() — Abre a janela separada de criação (segredo só aparece lá, uma vez — ver new_registry_token_window.gv…
function registry_remove_token(name)

### routes.luau — rotas próprias na tela Ingress (home/ingress.component.gv): lista, editor num painel e apagar.
local service_name(service_id)
local project_options()
local service_options(project_id)
local publish_rules() — Um campo de linha do `each` lê o valor de uma chave do ctx (não do item): cada linha ganha as suas (…
local target_label(route)
function M.load()
local open_editor(route)
function route_new()
function route_edit(route_id)
function route_editor_close()
function route_form_project_change(value)
function route_form_mode_forward()
function route_form_mode_redirect()
function route_rule_add()
function route_rule_remove(index_text)
local rule_at(index_text)
function route_rule_path(index_text, value) — Durante a digitação só o estado local muda: republicar a lista a cada tecla recriaria os inputs e ti…
function route_rule_service(index_text, value)
function route_rule_port(index_text, value)
function route_rule_strip(index_text, value)
function route_save()
function route_delete(route_id)

### secret_rows.luau — o NOME do secret editável no lugar, nas listas de secrets do projeto (shell/project_secrets.componen…
local draft_id(scope, name)
function M.bind(scope, rows_json) — Recebe o JSON de `format.secret_rows` e devolve o mesmo com `bind_name` em cada linha, depois de gra…
local bind_key_of(list_key, name) — A chave do ctx do campo do secret `name` na lista publicada em `ctx[list_key]`.

### secrets.luau — aba "Secrets" do projeto: criar/sobrescrever e apagar valores cifrados, e o atalho "usar secret" da …
local known_names() — Nomes atualmente conhecidos (do snapshot já renderizado), para saber se um SecretSet cria ou substit…
function secret_add_show_validation_errors(_erros_json) — on_validation_error do form(name = secret_add) — NOME e valor são `rules="required"` no form(...); o…
function secret_add()
function secret_delete(name)
function secret_use(name) — Chip "usar secret" (aba Variáveis): arma o form de adicionar var em modo secret com o nome escolhido…
function project_env_secret_toggle()
function project_env_new_use_secret(value) — Checkbox "usar secret" do form de adicionar (projeto e serviço): liga/desliga o modo e limpa o valor…
function env_new_use_secret(value)
function move_target_pick(service_id)
local target_service() — Devolve o serviço de destino escolhido, ou avisa e devolve nil.
function project_env_to_secret(key)
function project_secret_to_env(name)
function project_secret_to_service(name)
function project_env_to_service(key)
function project_secret_name_change(name, value)
local env_row_save(scope, key)
function project_env_row_key(key, value)
function project_env_row_value(key, value)
function project_env_row_use_secret(key, value)
function project_env_row_secret(key, value)
function project_env_row_save(key)
function project_env_row_reset(key)
function service_env_row_key(key, value)
function service_env_row_value(key, value)
function service_env_row_use_secret(key, value)
function service_env_row_secret(key, value)
function service_env_row_save(key)
function service_env_row_reset(key)
function secret_reveal(name)
function secret_hide(name)

### service_backup.luau — aba Dados → "Backup no S3": os backups dos dados do serviço no S3 (docs/arquivo/plano-backup-de-dado…
function M.reset()
function M.run_label(run) — - Uma linha para a última operação: "backup · concluído 11/11 10:00:05 (3 - MB)" / "· falhou: …".
function M.form_from_policy(policy) — - O formulário (valores em texto, como moram no `ctx`) a partir da política - do daemon.
function M.policy_from_values(form) — - O `BackupPolicy` do protocolo (horário em UTC) a partir dos valores do - formulário.
local fill_form(policy)
local policy_from_form()
local apply(list, fill)
function M.load(fill) — - Lê os backups e a última operação; enquanto roda (e a aba segue aberta) - repolla.
function service_backup_refresh()
function service_backup_now()
function service_backup_policy_save()
function service_backup_restore(key)
function service_backup_delete(key)

### service_description.luau — campo "Descrição" do cabeçalho do serviço (service.component.gv): grava só a descrição com ServiceDe…
function M.load(service_id, description) — Chamado pelo fetch_service_detail.
local service_description_write()
function service_description_change(value) — on_change da descrição do cabeçalho.
function service_description_flush() — A gravação em si, para os testes (`glacier test` não dispara os `after`).

### services.luau — detalhe do serviço (service.component.gv): fetch completo, mutações de spec/env, ciclo de vida (depl…
local pre_deploy_checks_ids(spec) — Fila efetiva de pré-deploy check: `pre_deploy_job_ids` quando não vazia, senão cai no `pre_deploy_jo…
function copy_container_name(name) — Copiar nome/id do container do card (valor de item do ForEach: o `clipboard:` da markup não o alcanç…
function copy_container_id(container_id)
function copy_ctx(key) — Botões "Copiar" da markup: copia o valor da chave de contexto e avisa por toast (o `clipboard:` embu…
function open_service(service_id) — Abrir o detalhe de um serviço: navega e dispara o fetch (spec + logs + deployments + provedores Git)…
function M.fetch_service_detail(service_id) — One-shot: monta TODAS as chaves svc_*/f_* do painel de detalhe (equivalente a net/services.rs::fetch…
local with_spec(mutate) — Busca o spec fresco, aplica `mutate(spec)`, envia ServiceUpdate e refaz o fetch do detalhe.
function M.load_shared_state(spec, service_id) — Preenche service_can_share / service_shared e, se compartilhado, a aba Databases: os databases dele …
local shared_database_row(shared_database_id) — A linha (servidor ou consumidor) com esse id, das duas listas da aba.
function shared_database_edit_reset()
function shared_database_edit(shared_database_id) — Abre o formulário de edição com os valores atuais (nas duas pontas).
function shared_database_edit_cancel()
function shared_database_edit_save() — Grava: env var (renomeia sem perder o valor) e limites.
function shared_enable()
function shared_disable()
function shared_database_show(shared_database_id)
function shared_database_create()
function shared_database_delete(shared_database_id)
function migration_refresh()
function migration_start()
function migration_rollback()
function migration_discard()
function service_rename_show_validation_errors(_erros_json) — on_validation_error do form(name = service_rename): o motor já acendeu o :invalid e publicou {error_…
function service_title_change(value) — on_change do título do cabeçalho (input disfarçado de título).
function save_service_name() — (legado: o botão "Renomear" da aba General foi substituído pelo título editável acima; mantido por r…
local materialize_domains(spec) — Move o domínio legado (domain/tls_enabled) para a lista `domains`.
function domain_add()
function domain_delete(domain)
local materialize_tcp_ports(spec) — Mesmo idioma de `materialize_domains`: move o `host_port` legado para a lista.
local parse_port(text) — Porta válida (1..65535) ou nil.
function tcp_port_add()
function tcp_port_tls_toggle(host_port) — Liga/desliga o HTTPS de uma porta (docs/plano-porta-tcp-com-https.md).
function tcp_port_delete(host_port)
function tcp_port_suggest() — "Sugerir portas": pergunta ao daemon quais portas o container provavelmente tem (o que ele escuta, o…
function tcp_port_pick(port) — Clicar numa sugestão preenche a porta do container (e o rótulo, se a porta tem nome).
function compose_save()
function compose_cancel()
function healthcheck_save()
function advanced_save()
local link_form_reset() — Esvazia o formulário de vínculo (adicionar e editar).
local link_form_hints() — Recalcula a dica (o nome padrão) e o aviso de cada variável do formulário, a partir do serviço escol…
function M.refresh_links(spec, service_id)
local with_other_spec(other_id, mutate) — Grava o spec de OUTRO serviço (o consumidor), do mesmo jeito que o with_spec grava o deste: lê, muda…
function link_target_pick(target_id) — Escolheu o serviço em "Vincular a": guarda o tipo dele (bucket/database) para mostrar só o campo de …
function link_form_field(key, value) — Um campo do formulário de vínculo que muda a dica ou o aviso (prefixo, nome, "Entregar"): grava e re…
function link_edit(target_id) — "Editar": carrega o vínculo no formulário; salvar substitui o vínculo inteiro.
function link_edit_cancel()
function link_add() — "Este serviço usa ...": acrescenta o vínculo.
function link_delete(target_id)
function consumer_add() — "Quem usa este serviço": a mesma edição, feita do lado de quem é usado (grava no serviço consumidor)…
function consumer_delete(consumer_id)
function accept_links_toggle(_scope, value) — A trava do banco compartilhado: aceita vínculos novos de outros projetos?
function dependency_add() — Adiciona o serviço escolhido às dependências.
function dependency_delete(dependency_id)
local materialize_pre_deploy(spec) — Move o `pre_deploy_job_id` legado pra `pre_deploy_job_ids` — mesmo idioma de `materialize_domains`.
function pre_deploy_check_add() — Adiciona o job escolhido (ctx.service_form_pre_deploy_check_add_job_id) ao FIM da fila — a ordem de …
function pre_deploy_check_delete(job_id)
function pre_deploy_check_reorder(reorder_json) — Reordena a fila (arraste): `v` é um JSON array de job_ids na nova ordem (mesmo formato de `env_reord…
local split_registry_image(image) — Separa `host/repo:tag` em (repo, tag).
function registry_picker_image() — Imagem montada a partir da seleção; sempre pelo loopback do registry embutido (o mesmo endereço que …
local registry_picker_refresh_image()
local registry_picker_fetch_tags(repo)
function registry_picker_load(image) — Chamada quando o serviço abre: preenche repo/tag a partir da imagem atual.
function registry_picker_repo_pick(repo)
function registry_picker_tag_pick(tag)
function general_save()
function archive_upload_cancel()
function archive_upload()
function M.data_reset()
function M.data_parts_text(parts) — - Texto das partes do plano: uma por linha, `BD`/`VOL` na frente.
function M.data_load() — - Abre a aba: pede o plano (só metadados) e mostra o que um export levaria.
function data_export()
function data_pick_file()
function data_preview() — - 1º passo: o daemon confere o pacote e diz o que seria substituído (nada - muda).
function data_confirm() — - 2º passo: confirmado, envia de novo e aplica.
function env_show_validation_errors(_erros_json) — on_validation_error do form(name = env_add) — a chave é `rules="required"`; o motor publica {error_e…
function env_add()
function service_secret_add_show_validation_errors(_erros_json) — on_validation_error do form(name = service_secret_add) — nome e valor são `rules="required"`.
function service_secret_add() — Cria (ou sobrescreve) um secret do SERVIÇO aberto.
function service_secret_delete(name)
function env_to_secret(key) — "→ secret" numa variável em claro: o valor passa a ser guardado cifrado e a variável vira uma referê…
function service_secret_reveal(name) — 👁 num secret do serviço: pede o valor ao daemon (SecretReveal, que grava auditoria: quem, qual, quan…
function service_secret_hide(name)
function secret_copy(ref) — Copia o valor já revelado (a chave é "escopo:nome", a mesma da linha).
function service_secret_name_change(name, value) — O nome de um secret do SERVIÇO aberto, editado no lugar (handlers/secret_rows.luau): renomeia meio s…
local service_move(op, name, done_message) — Move genérico (SecretMove) de uma coisa do SERVIÇO aberto; `done_message` é o aviso de sucesso.
function service_secret_to_env(name) — 🔓 num secret do serviço (ou numa variável que aponta para um): volta a ser uma variável em claro do …
function service_secret_to_project(name) — ↑ secret do serviço → secret do projeto (todos os serviços do projeto passam a enxergá-lo).
function env_to_project(key) — ↑ variável em claro do serviço → variável do projeto (todos os serviços herdam).
function env_delete(key)
function env_import()
function env_export()
function env_text_toggle()
function env_text_cancel()
function env_reorder(reorder_json) — Reordena env (arraste): `value` é um JSON array de keys na nova ordem.
function deployment_logs(deployment_id) — Abre os build logs de um deployment numa JANELA à parte (mesma janela genérica dos runtime logs — ve…
function delete_deployment(deployment_id)
function M.publish_volumes(service_record)
function service_volume_attach()
function service_volume_detach(index_text)
function release_compare(release_id) — "Comparar": o que um "voltar para esta" mudaria (do declarado agora para a release), num painel na p…
function release_diff_close()
function release_rollback(release_id) — "Voltar para esta": sobrescreve a configuração do serviço com a da release e faz o deploy com a imag…
function M.set_webhook_url(url) — A URL do webhook é longa (base + service_id + token de 48 hex).
function regenerate_webhook() — Regenerar invalida o token antigo NA HORA: qualquer webhook já cadastrado no GitHub/Gitea/Docker Hub…
local service_lifecycle(command, message)
local deploy_single(requested_service_id) — Deploy de um serviço (a partir de um card / detalhe).
local plan_order_text(items) — Texto da ordem do plano: "1.
local run_batch(command) — Executa um comando em lote (DeployWithDependencies/ProjectDeploy) e avisa quantos serviços entraram …
local start_deploy(requested_service_id)
function project_deploy() — Botão "Deploy" do projeto: mostra a ordem de tudo e pede aceitar/rejeitar.
function running_deploy(service_id) — Atalho "Deploy" do painel "Em execução": dispara o deploy sem abrir o serviço.
function service_deploy()
function service_card_deploy(service_id) — Botão ▶ do cartão do serviço na lista do projeto: o mesmo deploy da tela do serviço, sem abri-la.
function service_rebuild()
function service_reload()
function service_stop()
function service_warm() — Aquece o serviço (constrói a imagem para popular o cache de build) sem fazer deploy: o container no …
function gitea_provider_pick(provider_id)
function gitea_repo_pick(full_name)
local render_log_executions()
function M.reset_log_executions()
function M.load_log_executions() — Lê `LogsExecutions` e separa a execução "atual" (a que a janela ao vivo mostra) das passadas.
function log_exec_toggle(key)
function log_exec_toggle_all()
function log_exec_open(key) — Janela só de uma execução passada: histórico daquela execução (com data e hora), sem ao vivo.
local delete_log_executions(keys, message)
function log_exec_delete(key)
function log_exec_delete_selected()
function open_logs_window() — Abre os "Logs de execução" — só a execução ATUAL (ou a mais recente, com o serviço parado) — numa JA…

### settings.luau — Settings (Web Server) e Settings → Git (provedores Gitea: conectar via OAuth/PAT, atualizar lista, r…
function settings_save()
function git_provider_kind(selected_kind) — Alterna o tipo de provedor (gitea | github) e recomputa a redirect URI, que tem path por provedor (/…
local git_provider_refresh_list()
function git_provider_refresh()
function git_provider_connect()
local git_provider_users(provider_id) — Quem (serviço ou job) ainda clona com esta conta, como "projeto/nome" — do snapshot.
function git_provider_delete(provider_id)
function infra_download()
local docker_cleanup_unpack_recurrence(recurrence) — Recorrência (Option<Recurrence>, externally-tagged) → (kind, hours, hour, minute, weekday) — mesmo f…
local docker_cleanup_apply_config(config) — As flags vão como bool (Frente 1 da glacier-ui): o template testa `if = @x`, e quem lê no Luau passa…
local warm_targets_publish() — Republica no ctx tudo que lê `State.warm_targets`: a lista da Manutenção e o toggle da aba Advanced …
local warm_targets_apply(response)
function M.warm_targets_load()
local warm_target_choice_set(id, warm) — Grava a escolha de um item.
function warm_target_toggle(id, value) — Checkbox de um item na Manutenção: fica pendente até o "Salvar".
function service_warm_after_cleanup_toggle(value) — Toggle da aba Advanced do serviço: grava na hora (não é campo do spec).
function M.docker_cleanup_load() — Carregado uma vez na conexão (handlers/connection.luau::load_settings) — não faz parte do snapshot d…
local docker_cleanup_build_recurrence()
local docker_cleanup_retention_hours(value) — Horas de retenção do formulário → inteiro >= 0; vazio ou inválido volta ao padrão (168 = uma semana)…
function docker_cleanup_save()
function docker_cleanup_run_now() — Botão "Executar agora": roda os recursos marcados fora do horário agendado, independente do interrup…
function M.update_check(force) — Pergunta ao daemon se há release mais nova (Command::CheckUpdate: só leitura, com cache de horas no …
function update_check_now()
function M.update_app_check() — Pergunta ao GitHub se há versão nova do app.
local update_app_poll(is_zip) — Acompanha a instalação que o Rust faz numa thread (`app_update.install_start`): atualiza a barra e a…
function update_app_cancel() — Cancela o download em andamento (depois dele, a senha e a instalação não se cancelam).
function update_app_apply() — Baixa o pacote, pede a senha (pkexec) e instala; ao fim reabre o app.
local update_progress_text(update_progress) — Texto do que o daemon sabe sobre a atualização em curso ou a última tentativa (Command::UpdateStatus…
function M.update_load_progress()
function update_apply() — Atualiza o daemon pelo app (Command::ApplyUpdate).
function update_rollback() — Volta os binários para os do backup da última atualização (Command::UpdateRollback).
function settings_tab_pick(id) — Item do menu vertical de Settings (home/settings.component.gv): abre a seção.

### state_git.luau — Settings → Sync: a sincronização do estado de infra com um repositório git (Fases 6 e 7 de docs/arqu…
function state_git_provider_pick(provider_id) — O <select> da conta Git só escreve na chave via on_change.
function state_git_save() — Liga/desliga/configura.
function state_git_clear() — Limpa a configuração do sync: modo `off` e sem repositório, branch nem conta.
function state_git_sync_now() — "Sincronizar agora": commit pendente, fetch, aplicação do que veio de fora e push.
function state_git_resume() — Depois de resolver à mão (por SSH): o daemon RELÊ a pasta e valida antes de voltar a andar.
local resolve(choice, question)
function state_git_resolve_remote()
function state_git_resolve_local()
function state_git_dismiss_removal(removal_id) — Esquece a marca "removido no git" (a pessoa decidiu manter o que ainda roda, ou já limpou).
local set_allowed(index, allowed)
function state_git_allow_finding(index) — Marca uma SUSPEITA da auditoria como "não é segredo" (certezas não podem).
function state_git_block_again(index)

### stream.luau — consumidor do SSE de /api/events: aplica o snapshot periódico (2s) e os eventos vivos do bus (métric…
local rebuild_lists() — Reconstrói as listas filtradas pela busca a partir do último snapshot — sem rede, para a busca filtr…
local update_open_project() — Cabeçalho + grade de serviços do projeto aberto (view=project_services).
local refresh_jobs_summary_local() — Recomputa SÓ `ctx.jobs_summary`/`ctx.jobs_count` (tela global "Schedules") a partir do último snapsh…
local refresh_deploy_engine_detail(active)
function M.apply_update_info(update_info) — Preenche a aba Atualizações e o selo do Settings com um UpdateInfo.
local apply_status_section(daemon_status) — Status do daemon (versão, uptime, contagem de serviços).
local apply_engine_section(engine) — Deploy Engine: contadores, fila e o cronômetro do deploy em voo.
local only_light_sections(changed)
local refresh_now() — Refresh imediato após uma mutação: pega o snapshot completo num único RPC (o mesmo builder do SSE) e…
function deployments_clear_finished() — Limpeza em massa da tela Deployments: apaga (DeployDelete) todo deployment em estado terminal Stoppe…
local apply_bus_event(bus_event) — Eventos vivos do bus: métricas e transições de deploy.
function M.open_stream()

### volumes.luau — tela Volumes (home/volumes.component.gv): cada volume com quem monta (serviço e caminho; "emprestado…
local format_bytes(bytes)
local mounts_label(volume)
local status_label(volume)
local application_service_options()
function M.publish()
function M.load()
function M.unused_options() — Volumes que dá para escolher no "usar volume existente": nomeados, sem quem monte (os órfãos primeir…
function M.borrowed_by(service_id) — Os volumes emprestados (externos) que um serviço Compose monta, pelo último VolumeList (recarregado …
function volumes_refresh()
function volumes_toggle(key, value)
function volumes_adopt(volume_name)
function volumes_adopt_cancel()
function volumes_adopt_confirm()
function volumes_remove(volume_name)
function compose_volume_pick()
function compose_volume_cancel()
function compose_volume_insert()

### wizard.luau — wizard "Novo serviço".
local new_service_is_broker(kind_id)
local new_service_is_storage(kind_id)
function open_new_service_window(start) — Botão "+ Novo serviço" (cabeçalho do projeto): abre o wizard numa JANELA à parte (motor Glacier próp…
function new_service_cancel() — "Cancelar": fecha a janela do wizard.
function new_service_back() — "‹ Voltar": num passo interno volta à escolha de tipo; no passo inicial (pick_type) fecha a janela.
function new_service_kind(kind_choice)
function new_service_database(database_kind) — Banco escolhido: pré-preenche o formulário (senhas geradas no cliente).
function new_service_storage(storage_kind) — Storage escolhido (RustFS/MinIO): também compartilha o passo db_form.
function new_service_broker(broker_kind) — Broker escolhido: compartilha o passo db_form (mesmas chaves ns_db_*).
function new_service_pick_template(template_id) — Template escolhido: carrega nome/slug + variáveis editáveis (do catálogo).
function new_service_template_search(search_text) — Busca do catálogo de templates (filtra o cache no cliente).
function new_service_create()
