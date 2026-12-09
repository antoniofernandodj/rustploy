# Índice: rustploy-gui: handlers Luau (as ações que os .gv disparam)

> Gerado por `make index`; não editar à mão. Sem números de linha:
> `grep -n "nome" <dir><arquivo>` dá a linha. Cada item: `nome(params) — doc`.
> Luau: `function x(a)` = global (handler que o `.gv` chama pelo nome), `local x(a)` = privada, `function M.x(a)` = exportada pelo módulo.

## rustploy-gui/views/scripts/handlers/jobs/

### dotenv_actions.luau — Salvar e cancelar o editor .env, por escopo.
local owner_of(scope)
function M.import(scope, text)
function M.cancel(scope)

### job_config.luau — o formulário de configuração de um job (fonte, main service, recorrência).
local no_api()
local client()
function M.setup(provider)
local as_list(value)
function M.load(form, job) — Preenche o formulário com um job existente.
function M.source_picked(form, kind)
function M.provider_picked(form, provider_id)
function M.repo_picked(form, full_name)
function M.collect(form) — O que o formulário diz, validado; `nil` deixa o motivo em `form.failure`.

### job_env_actions.luau — as funções globais que os botões do painel das envs do job chamam…
function job_env_delete(key)
function job_env_text_toggle()
function job_env_reorder(reorder_json)
function job_env_to_secret(key) — Linha editável no lugar (o sufixo da ação é a chave gravada da variável).
function job_secret_to_env(name)
function job_env_to_project(key)
function job_secret_to_project(name)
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
function Core.delete(key)
function Core.text_toggle()
function Core.cancel_text()
function Core.import_text(text)
function Core.reorder(reorder_json) — Reordena (arraste): `reorder_json` é um JSON array de keys na nova ordem (linhas `__c<idx>` são…
function Core.row_apply(key, rename_to, new_value) — Grava a variável do job editada no lugar (a linha é o ViewModel components/env_row.vm.luau, que já…
function Core.secret_name_change(name, value)
local job_move(op, name, done_message)
function Core.env_to_secret(key) — 🔒 numa variável em claro: o valor passa a ser guardado cifrado.
function Core.secret_to_env(name) — 🔓: volta a ser variável em claro (o valor deixa de ser cifrado).
function Core.env_to_project(key) — ↑ variável em claro do job → variável do projeto.
function Core.secret_to_project(name) — ↑ secret do job → secret do projeto.
function Core.add_secret(name, value)
function Core.secret_delete(name)
function Core.secret_reveal(name) — 👁: pede o valor ao daemon (SecretReveal grava auditoria: quem, qual, quando; nunca o valor).
function Core.secret_hide(name)
function Core.secret_copy(ref) — Copia o valor já revelado (a chave é "job:<id>:<nome>", a mesma da linha).

### job_screen.luau — a tela de um job (shell/job.component.gv): nome e descrição editados no lugar, abas Geral…
local load_runs(job_id)
local show(job_id, tab_name)
function M.open(job_id)
function job_open(job_id)
function M.save(config) — "Salvar" da aba Geral.
function job_tab(tab_name)
function M.back()
function job_back()
local write_name()
local write_description()
function job_name_change(value)
function job_description_change(value)
function M.name_change(value)
function M.description_change(value)
function job_name_flush() — As gravações em si, para os testes (`glacier test` não dispara os `after`).
function job_description_flush()

### jobs.luau — ações da tela global "Jobs" (sidebar) e da aba "Jobs" do projeto: rodar agora, aquecer…
function job_run_now(job_id) — Bloqueia o botão IMEDIATAMENTE ao clicar (antes de qualquer resposta do backend chegar) e trava…
function job_run_cancel(job_run_id) — Cancela um job_run em execução (ver docs/arquivo/plano-cancelamento-de-jobs.md): mata o processo…
function job_toggle(job_id) — Pausa/ativa um job: `JobUpdate` substitui o registro inteiro, então reenviamos os campos como estão…
local open_new_job(preset) — Abre a janela de cadastro de job (motor Glacier próprio, isolado).
function open_new_job_window()
function open_new_job_for_service() — "+ Novo job" da aba Jobs do serviço.
function open_job_logs_window(job_run_id) — Logs da última execução de um job — mesma janela genérica de logs (log_window.gv/.luau) usada por…
local pre_deploy_warning(job_id) — O daemon tira o job apagado da fila de pré-deploy dos serviços sem avisar: a confirmação nomeia…
function job_delete(job_id)
function job_rebuild(job_id) — Reconstrói o job do zero (`JobWarm` com `force`): rebaixa as imagens e refaz o build sem cache…
function job_warm(job_id) — Aquece o job (baixa as imagens que faltam e popula o cache de build) sem executá-lo.

### new_job.luau — "Criar job" da janela "Novo job".
function M.create(form)

## rustploy-gui/views/scripts/handlers/platform/

### deploy_queue.luau — gerência da fila global de deploys (um por vez) na tela Deploy Engine: cancelar/promover um item…
function queue_cancel(deployment_id) — Cancela um deploy que ainda está esperando na fila (não começou).
function queue_promote(deployment_id) — Move um deploy enfileirado para o topo da fila ("furar fila").
function queue_reorder(order_json) — Reordena a fila (arraste): `v` é um JSON array de deployment_ids na nova ordem (mesma forma que o…
function queue_toggle_pause() — Pausa/retoma a fila.
function deploy_engine_open_detail(service_id)
function deploy_engine_close_detail()

### infra.luau — tela Infra (home/infra.component.gv): bancos, brokers e armazenamentos que o servidor oferece aos…
local projects()
local project_name(project_id)
local item_by_id(service_id)
local in_use(item) — Os serviços no ar que usam o item, em qualquer projeto.
local cards(category) — Uma grade de cards por categoria, com o MESMO card de serviço do projeto.
local publish_access() — Aba "Acessos" do item aberto na tela de serviço.
function M.publish()
function M.is_infra(service_id) — Se o serviço é da infra, pelo que já está na memória (sem esperar o daemon).
function M.load()
local trimmed(value)
local fail(response)
local succeed(message)
function infra_refresh()
function M.plan(service_id)
function infra_plan_cancel()
function infra_adopt()
function infra_release(service_id)
function M.grant(project_id, typed_name)
function infra_remove(resource_id)
function infra_revoke(access)

### new_registry_token.luau — cria o token do registry, mostra o comando de login e grava o arquivo com o segredo.
local client()
function M.create(form, title, access_scope)

### registry.luau — sub-aba Runtime > Registry: navega repo→tags (fetch sob demanda, tags não vêm no snapshot…
function registry_open_repo(name) — Abre a visão de tags de um repositório: fetch on-demand (tags não vêm no snapshot periódico, só a…
function registry_close_repo()
function registry_remove_tag(tag_name)
function registry_remove_repo(name)
function registry_gc()
function M.save_retention(enabled, keep_text) — Salva a política de retenção de tags (ligar/desligar e quantas manter).
function registry_refresh_tokens() — ── Tokens de acesso (Basic auth) ──────────────────────────────────────── Lista não vem no snapshot…
function registry_open_token_window() — Abre a janela separada de criação (segredo só aparece lá, uma vez — ver…
function registry_remove_token(name)

### routes.luau — rotas próprias na tela Ingress (home/ingress.component.gv): lista, editor num painel e apagar.
local service_name(service_id)
local project_options()
local service_options(project_id)
function M.publish_rules() — Só em abrir, adicionar, remover e trocar de projeto: durante a digitação cada linha guarda o…
local target_label(route)
function M.load()
local open_editor(route)
function route_new()
function route_edit(route_id)
function M.project_changed(project_id)
function M.rule_add()
function M.rule_remove(index_text)
function M.rule_at(index_text)
function M.set_rule(index_text, field_name, value)
function M.save(form)
function route_delete(route_id)

### runtime.luau — limpeza de recursos Docker sem uso (imagens, volumes, redes).
local prune(command, label)
function runtime_prune_containers()
function M.prune_images(all)
function M.prune_volumes(all)
function runtime_prune_networks()
local remove_one(command, doing)
function runtime_remove_container(container_id) — Cada par confirm→do_* espelha o padrão de delete_deployment: o `confirm` suspende e, se o usuário…
function runtime_stop_container(container_id) — Para um container ÓRFÃO ("removido no git"): o daemon recusa o que ainda pertence a um serviço do…
function runtime_remove_image(image_id)
function runtime_remove_volume(name)
function runtime_remove_network(network_id)

## rustploy-gui/views/scripts/handlers/projects/

### env_row_save.luau — grava uma variável editada no lugar na aba Variáveis do projeto ou na Environment do serviço (a…

### env_rows.luau — a linha de variável editável no lugar, na aba Variáveis do projeto…
local is_secret_row(row)
function M.saved_state(row) — O que está gravado, na forma do rascunho (o formulário da linha).
local raw_rows(scope) — As linhas cruas do escopo (as de format.env_json_with_comments), decodificadas.
function M.row(scope, key) — A linha crua da variável `key` (nil se ela não existe mais).
function M.changes(row, state) — O que mudou em relação ao gravado: a chave nova (ou nil) e o EnvVarValue novo (ou nil).
function M.publish(scope, rows_json) — Publica a lista do escopo no ctx: as linhas cruas e a lista de secrets do select.
function M.set_secret_options(scope, options) — Os secrets que uma variável do escopo pode usar ({name, label}); republica a lista.
types: Draft

### environments.luau — aba Ambientes do projeto (shell/project_environments.component.gv).
local open_project_record()
local release_label(number)
local note_label(note) — O que a tela diz quando um par não tem botão (ou o que o botão vai fazer).
local change_rows(changes)
function M.load()
function M.create(typed_name)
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
function M.destroy(typed_text, delete_volumes)

### move_target.luau — O serviço de destino dos "↓ para o serviço" das abas do projeto.
function M.get()
function M.set(service_id)

### new_project.luau — cria o projeto pedido na janela "Novo projeto" (motor próprio).
function M.create(title, summary)

### project_databases.luau — aba "Bancos compartilhados" do projeto (shell/project_databases.component.gv): os databases…
function M.seed() — Semeia as chaves que a aba lê (antes do primeiro load).
function M.load() — Recarrega a lista do projeto aberto e os servidores que ele pode usar.

### projects.luau — grade de projetos: criar/editar/remover projeto, variáveis de ambiente de projeto, ações de serviço…
function open_project(project_id, tab_name) — Abrir a lista de serviços de um projeto (grade read-only via snapshot).
function open_new_project_window() — Abre a janela de cadastro de projeto (motor Glacier próprio, isolado).
function open_services_reorder_window() — Abre a janela "Reordenar serviços" do projeto aberto, semeada com os serviços na ordem atual (a do…
function on_broadcast(event, payload) — Recebe mensagens de OUTRAS janelas (glacier broadcast).
function create_project() — NOTA: create_project (formulário inline, removido da UI em favor da janela acima) é mantido por ser…
function delete_project(project_id)
local project_edit_save()
local project_edit_schedule()
function project_title_change(value) — on_change do nome (título do cabeçalho).
function project_description_change(value) — on_change da descrição (subtítulo do cabeçalho).
local with_project_env(mutate)
function project_env_delete(key)
function project_env_reorder(reorder_json)
function project_env_text_toggle()
function project_env_export()
local cancel_env_text()
local import_env_text(text)
function copy_webhook(url) — Painel "Em execução": copia a URL COMPLETA do webhook (o card mostra o token mascarado até o…
function running_toggle_reveal(service_id) — Alterna entre token mascarado e visível no card; reconstrói a lista na hora (sem rede) a partir do…
function service_stop_id(service_id)
function stop_delete_service(service_id)
function stop_all()

### secret_rows.luau — o NOME do secret editável no lugar, nas listas de secrets do projeto…
local draft_id(scope, name)
function M.draft(scope, name)

### secrets.luau — aba "Secrets" do projeto: criar/sobrescrever e apagar valores cifrados, e o atalho "usar secret" da…
local known_names() — Nomes atualmente conhecidos (do snapshot já renderizado), para saber se um SecretSet cria ou…
function M.add_secret(name, value)
function secret_delete(name)
local target_service() — Devolve o serviço de destino escolhido, ou avisa e devolve nil.
function project_env_to_secret(key)
function project_secret_to_env(name)
function project_secret_to_service(name)
function project_env_to_service(key)
function M.secret_name_change(name, value)
function secret_reveal(name)
function secret_hide(name)

## rustploy-gui/views/scripts/handlers/services/

### bundle.luau — copiar um serviço para outro servidor (lado do app principal): o botão "Exportar serviço" da tela…
function open_export_window(requested_service_id) — `id` vem do card de serviço (`open_export_window:@id`); sem ele, é o serviço aberto na tela do…

### bundle_import.luau — passo "Importar" do wizard "Novo serviço": recria aqui um serviço exportado de outro servidor.
local choice_label(status_entry, choice)
local options_for(status_entry)
local nonempty(values)
local build_import_request(form, dry_run)
local load_providers(api)
local render_providers()
local show_report(form, report)
local analyze_core(form) — Pré-visualização (nada é gravado).
function M.analyze(form)
function M.pick_file(form) — "Escolher arquivo…": lê o .yml e já analisa.
function M.clear(form) — "Trocar pacote": volta ao início, sem lixo do pacote anterior.
function M.choose(form, key) — Passa para a próxima escolha da variável do projeto (ciclo).
function M.use_provider(form, provider_id)
function M.create(form) — Analisa de novo com o que foi digitado e só cria se estiver limpo.

### link_form.luau — a lógica do formulário de vínculo (service/links.component.gv).
function M.remember(spec, typed_origins)
local target_name(target_id)
function M.hint(form, suffix) — O nome padrão da variável, a partir do prefixo ou do serviço escolhido.
function M.warning(form, suffix)
function M.pick(form, target_id) — Escolheu o serviço em "Vincular a": limpa o que estava digitado e guarda o tipo dele…
function M.edit(form, target_id) — "Editar": carrega o vínculo no formulário; salvar substitui o vínculo inteiro.
function M.build(form) — O vínculo que o formulário descreve; `nil` sem serviço escolhido.

### service_backup.luau — aba Dados → "Backup no S3": os backups dos dados do serviço no S3…
function M.reset()
function M.run_label(run) — - Uma linha para a última operação: "backup · concluído 11/11 10:00:05 (3 - MB)" / "· falhou: …".
function M.form_from_policy(policy) — - O formulário (como mora no `ctx`: flags bool, campos em texto) a partir da - política do daemon.
function M.policy_from_values(form) — - O `BackupPolicy` do protocolo (horário em UTC) a partir dos valores do - formulário.
local fill_form(policy)
local apply(list, fill)
function M.load(fill) — - Lê os backups e a última operação; enquanto roda (e a aba segue aberta) - repolla.
function service_backup_refresh()
function service_backup_now()
function M.save_policy(values)
function service_backup_restore(key)
function service_backup_delete(key)

### service_description.luau — campo "Descrição" do cabeçalho do serviço (service.component.gv): grava só a descrição com…
function M.load(service_id, description) — Chamado pelo fetch_service_detail.
local service_description_write()
function service_description_change(value) — on_change da descrição do cabeçalho.
function M.change(value)
function service_description_flush() — A gravação em si, para os testes (`glacier test` não dispara os `after`).

### service_export.luau — pede o pacote do serviço ao daemon e o grava.
local client()
function M.generate(include_values) — Pede o pacote ao daemon com as escolhas da tela.
function M.save(include_values)

### service_jobs.luau — o que a aba Jobs do serviço lista além da fila.
function M.update() — Aba Jobs do serviço aberto: os que o têm como gatilho e não estão na fila de pré-deploy (a fila é a…

### services.luau — detalhe do serviço (service.component.gv): a fachada.

### volumes.luau — tela Volumes (home/volumes.component.gv): cada volume com quem monta (serviço e caminho…
local format_bytes(bytes)
local mounts_label(volume)
local status_label(volume)
local application_service_options()
function M.publish()
function M.load()
function M.unused_options() — Volumes que dá para escolher no "usar volume existente": nomeados, sem quem monte (os órfãos…
function M.borrowed_by(service_id) — Os volumes emprestados (externos) que um serviço Compose monta, pelo último VolumeList (recarregado…
function volumes_refresh()
function volumes_adopt(volume_name)
function volumes_adopt_cancel()
function M.adopt(service_id, typed_target)
function volumes_remove(volume_name)
function compose_volume_pick()
function compose_volume_cancel()
function M.insert_into_compose(content, choice) — Devolve o YAML com o volume declarado, ou nil se nada mudou.

### wizard.luau — wizard "Novo serviço".
local new_service_is_broker(kind_id)
local new_service_is_storage(kind_id)
function open_new_service_window(start) — Botão "+ Novo serviço" (cabeçalho do projeto): abre o wizard numa JANELA à parte (motor Glacier…
function open_infra_wizard_window() — "+ Novo item" da tela Infra: o mesmo wizard, só com banco, broker e armazenamento, terminando em…
function M.open_wizard(project_id, start, infra)
function new_service_cancel() — "Cancelar": fecha a janela do wizard.
function new_service_back() — "‹ Voltar": num passo interno volta à escolha de tipo; no passo inicial (pick_type) fecha a janela.
function new_service_kind(kind_choice)
function new_service_database(database_kind) — Banco escolhido: pré-preenche o formulário (senhas geradas no cliente).
function new_service_storage(storage_kind) — Storage escolhido (RustFS/MinIO): também compartilha o passo db_form.
function new_service_broker(broker_kind) — Broker escolhido: compartilha o passo db_form (mesmas chaves ns_db_*).
function new_service_pick_template(template_id) — Template escolhido: carrega nome/slug + variáveis editáveis (do catálogo).
function M.search_term() — Busca do catálogo de templates (filtra o cache no cliente).
function M.search(search_text)
function M.create(form) — - Cria o serviço com o que o formulário do passo atual tem.

## rustploy-gui/views/scripts/handlers/services/detail/

### common.luau — o que mais de um módulo do detalhe usa.
local split_registry_image(image) — Separa `host/repo:tag` em (repo, tag).
local repo_full_name(clone_url) — "dono/nome" a partir da URL de clone (GitHub e Gitea).
local pre_deploy_checks_ids(spec) — Fila efetiva de pré-deploy check: `pre_deploy_job_ids` quando não vazia, senão cai no…

### copy.luau — copiar nome/id do container e valores de ctx.
function copy_container_name(name) — Copiar nome/id do container do card (valor de item do ForEach: o `clipboard:` da markup não o…
function copy_container_id(container_id)
function copy_ctx(key) — Botões "Copiar" da markup: copia o valor da chave de contexto e avisa por toast (o `clipboard:`…

### data.luau — dados do serviço (aba Dados).
function M.data_reset()
function M.data_parts_text(parts) — - Texto das partes do plano: uma por linha, `BD`/`VOL` na frente.
function M.data_load() — - Abre a aba: pede o plano (só metadados) e mostra o que um export levaria.
function M.export_data(encrypt)
function data_pick_file()
function data_preview() — - 1º passo: o daemon confere o pacote e diz o que seria substituído (nada - muda).
function data_confirm() — - 2º passo: confirmado, envia de novo e aplica.

### deployments.luau — deployments (build log + delete).
function deployment_logs(deployment_id) — Abre os build logs de um deployment numa JANELA à parte (mesma janela genérica dos runtime logs…
function delete_deployment(deployment_id)

### detail.luau — o fetch completo do painel de detalhe do serviço.
function open_service(service_id, tab_name) — Abrir o detalhe de um serviço: navega e dispara o fetch (spec + logs + deployments + provedores…
function M.fetch_service_detail(service_id) — One-shot: monta TODAS as chaves svc_*/f_* do painel de detalhe (equivalente a…

### environment.luau — variáveis de ambiente e segredos.
function M.add_secret(name, value) — Cria (ou sobrescreve) um secret do SERVIÇO aberto.
function service_secret_delete(name)
function env_to_secret(key) — "→ secret" numa variável em claro: o valor passa a ser guardado cifrado e a variável vira uma…
function service_secret_reveal(name) — 👁 num secret do serviço: pede o valor ao daemon (SecretReveal, que grava auditoria: quem, qual…
function service_secret_hide(name)
function secret_copy(ref) — Copia o valor já revelado (a chave é "escopo:nome", a mesma da linha).
function M.secret_name_change(name, value) — O nome de um secret do SERVIÇO aberto, editado no lugar (handlers/projects/secret_rows.luau)…
local service_move(op, name, done_message) — Move genérico (SecretMove) de uma coisa do SERVIÇO aberto; `done_message` é o aviso de sucesso.
function service_secret_to_env(name) — 🔓 num secret do serviço (ou numa variável que aponta para um): volta a ser uma variável em claro do…
function service_secret_to_project(name) — ↑ secret do serviço → secret do projeto (todos os serviços do projeto passam a enxergá-lo).
function env_to_project(key) — ↑ variável em claro do serviço → variável do projeto (todos os serviços herdam).
function env_delete(key)
function M.import_text(text)
function env_export()
function env_text_toggle()
function M.cancel_text()
function env_reorder(reorder_json) — Reordena env (arraste): `value` é um JSON array de keys na nova ordem.

### execution_logs.luau — logs por execução (aba Logs).
local render_log_executions()
function M.reset_log_executions()
function M.load_log_executions() — Lê `LogsExecutions` e separa a execução "atual" (a que a janela ao vivo mostra) das passadas.
function log_exec_toggle(key)
function log_exec_toggle_all()
function log_exec_open(key) — Janela só de uma execução passada: histórico daquela execução (com data e hora), sem ao vivo.
local delete_log_executions(keys, message)
function log_exec_delete(key)
function log_exec_delete_selected()
function open_logs_window() — Abre os "Logs de execução" — só a execução ATUAL (ou a mais recente, com o serviço parado) — numa…

### gitea_picker.luau — picker Gitea (conta → repos → branches).
function M.gitea_account_picked(provider_id)

### hub.luau — a tabela `M` do detalhe do serviço: cada módulo de detail/ define as suas funções nela, e…
types: ServicesModule

### lifecycle.luau — ciclo de vida (deploy/reload/stop).
local service_lifecycle(command, message)
local deploy_single(requested_service_id) — Deploy de um serviço (a partir de um card / detalhe).
local plan_order_text(items) — Texto da ordem do plano: "1.
local run_batch(command) — Executa um comando em lote (DeployWithDependencies/ProjectDeploy) e avisa quantos serviços entraram…
local start_deploy(requested_service_id)
function project_deploy() — Botão "Deploy" do projeto: mostra a ordem de tudo e pede aceitar/rejeitar.
function running_deploy(service_id) — Atalho "Deploy" do painel "Em execução": dispara o deploy sem abrir o serviço.
function service_deploy()
function service_card_deploy(service_id) — Botão ▶ do cartão do serviço na lista do projeto: o mesmo deploy da tela do serviço, sem abri-la.
function service_rebuild()
function service_reload()
function service_stop()
function service_warm() — Aquece o serviço (constrói a imagem para popular o cache de build) sem fazer deploy: o container no…

### links.luau — vínculos (dependências, consumidores, pré-deploy).
function M.refresh_links(spec, service_id)
local with_other_spec(other_id, mutate) — Grava o spec de OUTRO serviço (o consumidor), do mesmo jeito que o with_spec grava o deste: lê…
function M.add_link(link) — "Este serviço usa ...": acrescenta (ou substitui) o vínculo montado pelo formulário.
function link_delete(target_id)
local add_consumer(picked) — "Quem usa este serviço": a mesma edição, feita do lado de quem é usado (grava no serviço…
function consumer_delete(consumer_id)
function M.accept_links(accept) — A trava do banco compartilhado: aceita vínculos novos de outros projetos?
local add_dependency(picked) — Adiciona o serviço escolhido às dependências.
function dependency_delete(dependency_id)
local materialize_pre_deploy(spec) — Move o `pre_deploy_job_id` legado pra `pre_deploy_job_ids` — mesmo idioma de `materialize_domains`.
local add_pre_deploy_check(picked) — Adiciona o job escolhido ao FIM da fila — a ordem de adição É a ordem de execução; reordene…
function pre_deploy_check_delete(job_id)
function pre_deploy_check_reorder(reorder_json) — Reordena a fila (arraste): `v` é um JSON array de job_ids na nova ordem (mesmo formato de…
function M.add_picked(kind, picked) — - O botão "adicionar" de `service/pick_and_add.component.gv`.

### migration.luau — migração para banco compartilhado (aba Migrar).
function migration_refresh()
function migration_rollback()
function migration_discard()

### mounted_volumes.luau — volumes montados (aba Dados).
function M.publish_volumes(service_record)
function service_volume_detach(index_text)

### registry_picker.luau — select de repositório/tag do registry embutido.
local registry_image(repo, tag) — Imagem montada a partir da seleção; sempre pelo loopback do registry embutido (o mesmo endereço que…
local registry_picker_fetch_tags(repo)
function M.registry_picker_load(image) — Chamada quando o serviço abre: tags do repositório da imagem atual.
function M.registry_repo_picked(repo)
function M.registry_tag_picked(repo, tag)
function M.save_general(form)
function archive_upload_cancel()
function M.upload_zip(archive_path)

### releases.luau — comparar e voltar release.
function release_compare(release_id) — "Comparar": o que um "voltar para esta" mudaria (do declarado agora para a release), num painel na…
function release_diff_close()
function release_rollback(release_id) — "Voltar para esta": sobrescreve a configuração do serviço com a da release e faz o deploy com a…

### rename.luau — renomear o serviço (aba General).
function service_rename_show_validation_errors(_erros_json) — on_validation_error do form(name = service_rename): o motor já acendeu o :invalid e publicou…
function service_title_change(value) — on_change do título do cabeçalho (input disfarçado de título).
function M.title_change(value)
function save_service_name() — (legado: o botão "Renomear" da aba General foi substituído pelo título editável acima; mantido por…
function M.suggest_ports() — Sugestões de porta do container, para a aba Domains.
function M.save_compose(loaded_id, content)

### shared_database.luau — servidor de banco compartilhado (aba Databases).
function M.load_shared_state(spec, service_id) — Preenche service_can_share / service_shared e, se compartilhado, a aba Databases: os databases dele…
local shared_database_row(shared_database_id) — A linha (servidor ou consumidor) com esse id, das duas listas da aba.
function shared_database_edit_reset()
function shared_database_edit(shared_database_id) — Abre o formulário de edição com os valores atuais (nas duas pontas).
function shared_database_edit_cancel()
function M.update_shared_database(form) — Grava: env var (renomeia sem perder o valor) e limites.
function shared_enable()
function shared_disable()
function shared_database_show(shared_database_id)
function M.create_shared_database(form)
function shared_database_delete(shared_database_id)

### spec_mutation.luau — ServiceGet → muta → ServiceUpdate.
local with_spec(mutate) — `ServiceSpec.update` com o retorno na tela: a mensagem da aba, o toast e o fetch do detalhe.

### webhook.luau — webhook de deploy.
function M.set_webhook_url(url) — A URL do webhook é longa (base + service_id + token de 48 hex).
function regenerate_webhook() — Regenerar invalida o token antigo NA HORA: qualquer webhook já cadastrado no GitHub/Gitea/Docker…

## rustploy-gui/views/scripts/handlers/settings/

### language.luau — idioma da interface: restaura o escolhido da última vez, troca ao vivo e lembra.
local language_apply(locale) — Aplica a locale na tela e marca qual dos dois botões está ativo.
function M.restore() — Chamado uma vez na subida da janela principal.
function language_select_english()
function language_select_portuguese()

### recover.luau — Settings → Recuperar: recuperar este servidor a partir do git + chave de recuperação + backups no…
function M.step_label(step) — - O rótulo de uma etapa.
function M.service_row(service) — - A linha de um serviço na tela, a partir do que o daemon devolveu.
local apply(info)
function M.load() — - Lê em que ponto a recuperação está e, enquanto roda, repolla.
function recover_refresh()
function M.announce_kit(kit) — - Anuncia o kit lido.
function M.load_kit() — - "Carregar arquivo de recuperação": lê o `.rpkit` gerado junto com a chave - e preenche…
function M.start(form) — - Passo 1: traz a infra do git, recifra os segredos e lista o que foi achado.
function recover_run() — - Passo 2: restaura os dados e sobe os serviços na ordem das dependências (em - segundo plano).
function recover_cancel()

### recovery_key.luau — Settings → Chave de recuperação (docs/arquivo/plano-chave-de-recuperacao.md).
local set_defaults()
local refresh_flags() — - Deriva do estado (`configured`, `generated`) as flags e o rótulo que a tela - usa.
function M.load() — - Lê se há chave configurada e qual é a pública.
local save_file_now()
function recovery_key_open() — - Abre a aba (usada pelos avisos de "sem chave" em Backups e Sincronização).
function M.missing_field(remote_text, provider_id) — - O que falta para gerar o arquivo, ou `nil` se está tudo lá.
function M.generate(form) — - Gera a chave e já baixa o arquivo de recuperação em Downloads.
function recovery_key_save_again() — - "Baixar de novo" (a pessoa moveu/apagou o arquivo antes de guardar).
function recovery_key_copy()
function recovery_key_dismiss() — - "Guardei em lugar seguro": esquece a privada.

### settings.luau — Settings (Web Server) e Settings → Git (provedores Gitea: conectar via OAuth/PAT, atualizar lista…
local git_provider_refresh_list()
local git_provider_users(provider_id) — Quem (serviço ou job) ainda clona com esta conta, como "projeto/nome" — do snapshot.
function M.save(typed_email, typed_registry_domain) — Settings → Web Server → Salvar.
function git_provider_delete(provider_id)
function infra_download()
local runtime_cleanup_apply_config(config) — A config gravada vira o formulário da aba (JSON, para a prop `saved` do ViewModel de Manutenção…
local warm_targets_publish() — Republica no ctx tudo que lê `State.warm_targets`: a lista da Manutenção e o toggle da aba Advanced…
local warm_targets_apply(response)
function M.warm_targets_load()
local warm_target_choice_set(id, warm) — Grava a escolha de um item.
function warm_target_toggle(id, value) — Checkbox de um item na Manutenção: fica pendente até o "Salvar".
function M.set_service_warm(value) — Toggle da aba Advanced do serviço: grava na hora (não é campo do spec).
function M.runtime_cleanup_load() — Carregado uma vez na conexão (handlers/shell/connection.luau::load_settings) — não faz parte do…
function M.runtime_cleanup_save(config) — Grava a config (já no formato do protocolo, vinda do ViewModel).
function M.runtime_cleanup_run_now() — Botão "Executar agora" (a confirmação é do ViewModel): roda os recursos marcados fora do horário…
function M.update_check(force) — Pergunta ao daemon se há release mais nova (Command::CheckUpdate: só leitura, com cache de horas no…
function update_check_now()
function M.update_app_check() — Pergunta ao GitHub se há versão nova do app.
local update_app_poll(is_zip) — Acompanha a instalação que o Rust faz numa thread (`app_update.install_start`): atualiza a barra e…
function update_app_cancel() — Cancela o download em andamento (depois dele, a senha e a instalação não se cancelam).
function update_app_apply() — Baixa o pacote, pede a senha (pkexec) e instala; ao fim reabre o app.
local update_progress_text(update_progress) — Texto do que o daemon sabe sobre a atualização em curso ou a última tentativa…
function M.update_load_progress()
function update_apply() — Atualiza o daemon pelo app (Command::ApplyUpdate).
function update_rollback() — Volta os binários para os do backup da última atualização (Command::UpdateRollback).
function settings_tab_pick(id) — Item do menu vertical de Settings (home/settings.component.gv): abre a seção.

### state_git.luau — Settings → Sync: a sincronização do estado de infra com um repositório git (Fases 6 e 7 de…
function M.save(form) — Liga/desliga/configura.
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

## rustploy-gui/views/scripts/handlers/shell/

### connection.luau — ciclo de vida da sessão: init (semeia o contexto), login/logout, configurações do daemon buscadas…
local publish_saved_servers() — Publica `{label, value}` para o `<select>` de servidores salvos: o rótulo é o `host:porta` (para…
local publish_access_key_target() — A linha "conecta em host:porta" sob o campo, e o item do select que corresponde ao token…
local remember_server(url, token) — Salva/atualiza um par e o move pro topo da lista — o mais usado por último fica em primeiro, e é…
function M.set_token(value) — Campo do token de conexão (cada tecla/colagem) e o `<select>` de servidores salvos, cujo valor é o…
function M.forget() — Botão "Esquecer": remove da lista o servidor do token atual e limpa o campo.
function init() — ── init: semeia o contexto para a UI pintar antes de qualquer dado ─────────
local load_settings() — Configurações do daemon + provedores Git, buscados uma vez na conexão (não entram no snapshot para…
local resolve_base(address) — O esquema de um `host:porta`: o token de conexão não o carrega.
function connect() — on_submit/on_click do formulário de login: decodifica o token de conexão (base64 de…
function disconnect() — Logout: nada da sessão anterior pode sobreviver em RAM — nem no `ctx` (o espelho do contexto do…
function M.connect_with(token)

### history.luau — a pilha do "voltar" (Backspace, Alt+← e o botão "voltar" do mouse; o motor chama `on_back()`, em…
local snapshot()
local same(a, b)
function History.push() — - Empilha o estado atual.
function History.register(view, restore) — - Reabre a visão `view` pelo caminho do clique (ver o cabeçalho).
function History.back() — - Volta uma visão.
function History.drop(key, id) — - Esquece os retratos que apontam para `id` em `key` (o item foi removido).
function History.clear()
function History.size()

### nav.luau — navegação da sidebar/tabs.
local goto_view(view)
function nav_deployments()
function nav_deploy_engine()
function nav_running()
function nav_monitoring()
function nav_schedules()
function nav_ingress()
function nav_volumes()
function nav_infra()
function nav_runtime()
function nav_projects()
function nav_settings()
function state_git_open() — Botão "Abrir" do aviso do topo da sincronização com o git.
function nav_support()
function on_back() — Voltar uma visão: Backspace, Alt+← e o botão "voltar" do mouse (o motor chama `on_back` quando a…
function nav(view) — Genérico p/ NavItem que usa action="nav" com value=target (se algum usar).
function project_tab(tab_name) — Abas (TabButton dispara `project_tab:services`, `runtime_tab:images`, …).
function runtime_tab(tab_name)
function ingress_tab(tab_name) — Abas da tela Ingress: domains, ports, custom.
function deploy_engine_tab(tab_name)
function deploy_tab(tab_name)
function tab(tab_name) — Abas do service detail e do healthcheck kind.
function select_provider_tab(tab_name)

### stream.luau — consumidor do SSE de /api/events: aplica o snapshot periódico (2s) e os eventos vivos do bus…
local rebuild_lists() — Reconstrói as listas filtradas pela busca a partir do último snapshot — sem rede, para a busca…
local update_open_project() — Cabeçalho + grade de serviços do projeto aberto (view=project_services).
local refresh_jobs_summary_local() — Recomputa SÓ `ctx.jobs_summary`/`ctx.jobs_count` (tela global "Jobs") a partir do último snapshot…
local refresh_deploy_engine_detail(active)
function M.apply_update_info(update_info) — Preenche a aba Atualizações e o selo do Settings com um UpdateInfo.
local apply_status_section(daemon_status) — Status do daemon (versão, uptime, contagem de serviços).
local apply_engine_section(engine) — Deploy Engine: contadores, fila e o cronômetro do deploy em voo.
local only_light_sections(changed)
local refresh_now() — Refresh imediato após uma mutação: pega o snapshot completo num único RPC (o mesmo builder do SSE)…
function deployments_clear_finished() — Limpeza em massa da tela Deployments: apaga (DeployDelete) todo deployment em estado terminal…
local apply_bus_event(bus_event) — Eventos vivos do bus: métricas e transições de deploy.
function M.open_stream()
