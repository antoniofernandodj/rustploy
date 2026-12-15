# Índice: rustploy-gui: handlers Luau (as ações que os .gv disparam)

> Gerado por `make index`; não editar à mão. Sem números de linha:
> `grep -n "nome" <dir><arquivo>` dá a linha. Cada item: `nome(params) — doc`.
> Luau: `function x(a)` = global (handler que o `.gv` chama pelo nome), `local x(a)` = privada, `function M.x(a)` = exportada pelo módulo.

## rustploy-gui/views/scripts/handlers/

### env_owner.luau — Quem guarda as variáveis e os secrets de cada escopo (projeto, serviço, job).
function M.add_secret(scope, name, value)
function M.import_text(scope, text)
function M.cancel_text(scope)

## rustploy-gui/views/scripts/handlers/jobs/

### job_config.luau — o formulário de configuração de um job (fonte, main service, recorrência).
function M.client() — O cliente da API: o do app principal (`State.api`, montado ao conectar) ou, numa janela isolada (o…

### job_env_core.luau — a lógica das envs e secrets de UM job, sem depender da janela principal (sem State/Stream/History)…
function Core.job() — O Job cru mais recente (envs atuais), para quem precisa reenviar o JobUpdate.
local changed()
function Core.reset_forms()
local secret_names(service_id) — Os nomes dos secrets de um escopo (do projeto, ou do serviço com `service_id`).
local secret_options(job, job_names) — Os secrets que uma variável do job pode usar, na ordem em que o daemon procura (env_resolve): os do…
function Core.load() — Relê o job (e os nomes dos secrets dele) e espalha nos stores.
function Core.delete(key)
function Core.text_toggle()
function Core.cancel_text()
function Core.import_text(text)
function Core.reorder(reorder_json) — Reordena (arraste): `reorder_json` é um JSON array de keys na nova ordem (linhas `__c<idx>` são…
function Core.secret_name_change(name, value)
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
function M.load_runs(job_id)
local show(job_id, tab_name)
function M.open(job_id)
function M.back()
local write_name()
local write_description()
function M.job_name_change(value)
function M.job_description_change(value)
function M.name_flush() — As gravações em si, para os testes (`glacier test` não dispara os `after`).
function M.description_flush()

### jobs.luau — ações da tela global "Jobs" (sidebar) e da aba "Jobs" do projeto: rodar agora, aquecer…
function M.run_now(job_id) — Bloqueia o botão IMEDIATAMENTE ao clicar (antes de qualquer resposta do backend chegar) e trava…
function M.run_cancel(job_run_id) — Cancela um job_run em execução (ver docs/arquivo/plano-cancelamento-de-jobs.md): mata o processo…
function M.toggle(job_id) — Pausa/ativa um job: `JobUpdate` substitui o registro inteiro, então reenviamos os campos como estão…
local open_new_job(preset) — Abre a janela de cadastro de job (motor Glacier próprio, isolado).
function M.open_new_job_window()
function M.open_new_job_for_service() — "+ Novo job" da aba Jobs do serviço.
function M.open_logs_window(job_run_id) — Logs da última execução de um job — mesma janela genérica de logs (log_window.gv/.luau) usada por…
local pre_deploy_warning(job_id) — O daemon tira o job apagado da fila de pré-deploy dos serviços sem avisar: a confirmação nomeia…
function M.delete(job_id)
function M.rebuild(job_id) — Reconstrói o job do zero (`JobWarm` com `force`): rebaixa as imagens e refaz o build sem cache…
function M.warm(job_id) — Aquece o job (baixa as imagens que faltam e popula o cache de build) sem executá-lo.

## rustploy-gui/views/scripts/handlers/projects/

### env_rows.luau — a linha de variável editável no lugar, na aba Variáveis do projeto…
local publish_lists(scope, rows, options) — A lista que o ForEach de cada escopo lê, e a de secrets do select.
function M.is_secret_row(row)
function M.saved_state(row) — O que está gravado, na forma do rascunho (o formulário da linha).
local raw_rows(scope) — As linhas cruas do escopo (as de format.env_json_with_comments), decodificadas.
function M.row(scope, key) — A linha crua da variável `key` (nil se ela não existe mais).
function M.publish(scope, rows_json) — Publica a lista do escopo no store: as linhas cruas e a lista de secrets do select.
function M.set_secret_options(scope, options) — Os secrets que uma variável do escopo pode usar ({name, label}); republica a lista.
types: Row, Draft

### environments.luau — aba Ambientes do projeto (shell/project_environments.component.gv).
function M.open_project_record()
local release_label(number)
local note_label(note) — O que a tela diz quando um par não tem botão (ou o que o botão vai fazer).
local change_rows(changes)
function M.load()
function M.promote(index_text, direction)

### move_target.luau — O serviço de destino dos "↓ para o serviço" das abas do projeto.
function M.get()
function M.set(service_id)

### project_databases.luau — aba "Bancos compartilhados" do projeto (shell/project_databases.component.gv): os databases…
function M.seed() — Semeia as chaves que a aba lê (antes do primeiro load).
function M.load() — Recarrega a lista do projeto aberto e os servidores que ele pode usar.

### projects.luau — grade de projetos: criar/editar/remover projeto, variáveis de ambiente de projeto, ações de serviço…
function M.open_project(project_id, tab_name) — Abrir a lista de serviços de um projeto (grade read-only via snapshot).
function on_broadcast(event, payload) — Recebe mensagens de OUTRAS janelas (glacier broadcast).
function M.create_project(raw_name, raw_description) — NOTA: create_project (formulário inline, removido da UI em favor da janela acima) é mantido por ser…
function M.delete_project(project_id)
local project_edit_save()
local project_edit_schedule()
local project_title_change(value) — on_change do nome (título do cabeçalho).
function M.project_description_change(value) — on_change da descrição (subtítulo do cabeçalho).
local cancel_env_text()
local import_env_text(text)
function M.service_stop_id(service_id)
function M.stop_delete_service(service_id) — "Parar e remover" do cartão do serviço e do menu do Explorador: confirma (avisando os jobs que caem…
function M.deploy_all(project_id) — "Deploy" do projeto (cabeçalho do projeto e menu do Explorador): mostra a ordem de tudo e pede…
types: ProjectEnvRecord

### secret_rows.luau — o NOME do secret editável no lugar, nas listas de secrets do projeto…
local draft_id(scope, name)
function M.draft(scope, name)

### secrets.luau — aba "Secrets" do projeto: criar/sobrescrever e apagar valores cifrados, e o atalho "usar secret" da…
local known_names() — Nomes atualmente conhecidos (do snapshot já renderizado), para saber se um SecretSet cria ou…
function M.add_secret(name, value)
function M.target_service() — Devolve o serviço de destino escolhido, ou avisa e devolve nil.
function M.project_secret_to_env(name)

## rustploy-gui/views/scripts/handlers/services/

### bundle.luau — copiar um serviço para outro servidor (lado do app principal): o botão "Exportar serviço" da tela…
function M.open_export_window(requested_service_id) — `id` vem do card de serviço (`open_export_window:@id`); sem ele, é o serviço aberto na tela do…

### link_form.luau — a lógica do formulário de vínculo (service/links.component.gv).
function M.remember(spec, typed_origins)
local target_name(target_id)
function M.hint(form, suffix) — O nome padrão da variável, a partir do prefixo ou do serviço escolhido.
function M.warning(form, suffix)
function M.pick(form, target_id) — Escolheu o serviço em "Vincular a": limpa o que estava digitado e guarda o tipo dele…
function M.edit(form, target_id) — "Editar": carrega o vínculo no formulário; salvar substitui o vínculo inteiro.

### service_backup.luau — aba Dados → "Backup no S3": os backups dos dados do serviço no S3…
function M.reset()
function M.run_label(run) — - Uma linha para a última operação: "backup · concluído 11/11 10:00:05 (3 - MB)" / "· falhou: …".
function M.form_from_policy(policy) — - O formulário (como mora no store: flags bool, campos em texto) a partir da - política do daemon.
local fill_form(policy)
function M.apply(list, fill)
function M.load(fill) — - Lê os backups e a última operação; enquanto roda (e a aba segue aberta) - repolla.
function M.policy_from_values(form) — - O `BackupPolicy` do protocolo (horário em UTC) a partir dos valores do - formulário.

### service_description.luau — campo "Descrição" do cabeçalho do serviço (service.component.gv): grava só a descrição com…
function M.load(service_id, description) — Chamado pelo fetch_service_detail.
local service_description_write()
function M.service_description_change(value) — on_change da descrição do cabeçalho.
function M.service_description_flush() — A gravação em si, para os testes (`glacier test` não dispara os `after`).

### service_jobs.luau — o que a aba Jobs do serviço lista além da fila.
function M.update() — Aba Jobs do serviço aberto: os que o têm como gatilho e não estão na fila de pré-deploy (a fila é a…

### services.luau — detalhe do serviço (service.component.gv): a fachada.

### volumes.luau — tela Volumes (home/volumes.component.gv): cada volume com quem monta (serviço e caminho…
local format_bytes(bytes)
local mounts_label(volume)
local status_label(volume)
function M.publish()
function M.load()
function M.unused_options() — Volumes que dá para escolher no "usar volume existente": nomeados, sem quem monte (os órfãos…
function M.borrowed_by(service_id) — Os volumes emprestados (externos) que um serviço Compose monta, pelo último VolumeList (recarregado…
function M.volumes_remove(volume_name)

### wizard.luau — wizard "Novo serviço".
local new_service_is_broker(kind_id)
local new_service_is_storage(kind_id)
function M.open_wizard(project_id, start, infra)
function M.create(form) — - Cria o serviço com o que o formulário do passo atual tem.

## rustploy-gui/views/scripts/handlers/services/detail/

### common.luau — o que mais de um módulo do detalhe usa.
local split_registry_image(image) — Separa `host/repo:tag` em (repo, tag).
local repo_full_name(clone_url) — "dono/nome" a partir da URL de clone (GitHub e Gitea).
local pre_deploy_checks_ids(spec) — Fila efetiva de pré-deploy check: `pre_deploy_job_ids` quando não vazia, senão cai no…

### copy.luau — o "Copiar" dos botões: copia e avisa.
function M.copy_value(value) — Botões "Copiar" da markup: o valor chega pronto (`copy_value(@campo)`), e o toast avisa (o…

### data.luau — dados do serviço (aba Dados).
function M.data_reset()
function M.data_parts_text(parts) — - Texto das partes do plano: uma por linha, `BD`/`VOL` na frente.
function M.data_load() — - Abre a aba: pede o plano (só metadados) e mostra o que um export levaria.

### detail.luau — o fetch completo do painel de detalhe do serviço.
function M.open_service(service_id, tab_name) — Abrir o detalhe de um serviço: navega e dispara o fetch (spec + logs + deployments + provedores…
function M.fetch_service_detail(service_id) — One-shot: monta TODAS as chaves svc_*/f_* do painel de detalhe (equivalente a…

### environment.luau — variáveis de ambiente e segredos.
function M.add_secret(name, value) — Cria (ou sobrescreve) um secret do SERVIÇO aberto.
function M.secret_copy(ref) — Copia o valor já revelado (a chave é "escopo:nome", a mesma da linha).
function M.import_text(text)
function M.cancel_text()

### execution_logs.luau — logs por execução (aba Logs).
function M.key_of(execution) — A chave de uma execução na lista (o primeiro id curto de container).
function M.list(service_id) — Lê `LogsExecutions` e separa a execução "atual" (a que a janela ao vivo mostra) das passadas.
function M.open_past(target_server, target) — Janela só de uma execução passada: histórico daquela execução (com data e hora), sem ao vivo.
function M.open_live(target_server) — Abre os "Logs de execução" — só a execução ATUAL (ou a mais recente, com o serviço parado) — numa…
types: Target

### hub.luau — a tabela `M` do detalhe do serviço: cada módulo de detail/ define as suas funções nela, e…
types: ServicesModule

### lifecycle.luau — ciclo de vida (deploy/reload/stop).
local deploy_single(requested_service_id) — Deploy de um serviço (a partir de um card / detalhe).
function M.plan_order_text(items) — Texto da ordem do plano: "1.
function M.run_batch(command) — Executa um comando em lote (DeployWithDependencies/ProjectDeploy) e avisa quantos serviços entraram…
function M.start_deploy(requested_service_id)

### links.luau — vínculos (dependências, consumidores, pré-deploy).
function M.refresh_links(spec, _service_id) — O spec do serviço aberto vai para o store UMA vez; as abas Avançado e Vínculos derivam as suas…
function M.with_other_spec(other_id, mutate) — Grava o spec de OUTRO serviço (o consumidor), do mesmo jeito que o with_spec grava o deste: lê…
function M.materialize_pre_deploy(spec) — Move o `pre_deploy_job_id` legado pra `pre_deploy_job_ids` — mesmo idioma de `materialize_domains`.

### migration.luau — migração para banco compartilhado (aba Migrar).

### mounted_volumes.luau — volumes montados (aba Dados).
function M.publish_volumes(service_record)
function M.service_volume_detach(index_text)

### registry_picker.luau — select de repositório/tag do registry embutido.
function M.registry_image(repo, tag) — Imagem montada a partir da seleção; sempre pelo loopback do registry embutido (o mesmo endereço que…
function M.registry_picker_fetch_tags(repo)
function M.registry_picker_load(image) — Chamada quando o serviço abre: tags do repositório da imagem atual.

### releases.luau — comparar e voltar release.
function M.release_compare(release_id) — "Comparar": o que um "voltar para esta" mudaria (do declarado agora para a release), num painel na…
function M.release_diff_close()
function M.release_rollback(release_id) — "Voltar para esta": sobrescreve a configuração do serviço com a da release e faz o deploy com a…

### rename.luau — renomear o serviço (aba General).
function M.service_rename_show_validation_errors(_erros_json) — on_validation_error do form(name = service_rename): o motor já acendeu o :invalid e publicou…
function M.save_service_name() — (legado: o botão "Renomear" da aba General foi substituído pelo título editável acima; mantido por…

### shared_database.luau — servidor de banco compartilhado (aba Databases).
function M.load_shared_state(spec, service_id) — Preenche service_can_share / service_shared e, se compartilhado, a aba Databases: os databases dele…
function M.shared_database_edit_reset()

### spec_mutation.luau — ServiceGet → muta → ServiceUpdate.
function M.with_spec(mutate) — `ServiceSpec.update` com o retorno na tela: a mensagem da aba, o toast e o fetch do detalhe.

### webhook.luau — webhook de deploy.
function M.set_webhook_url(url) — A URL do webhook é longa (base + service_id + token de 48 hex).

## rustploy-gui/views/scripts/handlers/settings/

### language.luau — idioma da interface: restaura o escolhido da última vez, troca ao vivo e lembra.
local language_apply(locale) — Aplica a locale na tela e marca qual dos dois botões está ativo.
function M.restore() — Chamado uma vez na subida da janela principal.
function M.language_select_english()
function M.language_select_portuguese()

### recover.luau — Settings → Recuperar: recuperar este servidor a partir do git + chave de recuperação + backups no…
function M.step_label(step) — - O rótulo de uma etapa.
function M.service_row(service) — - A linha de um serviço na tela, a partir do que o daemon devolveu.
function M.apply(info)
function M.load() — - Lê em que ponto a recuperação está e, enquanto roda, repolla.
function M.recover_refresh()
function M.kit_message(kit) — - O anúncio do kit lido.

### recovery_key.luau — Settings → Chave de recuperação (docs/arquivo/plano-chave-de-recuperacao.md).
function M.set_defaults()
function M.refresh_flags() — - Deriva do estado (`configured`, `generated`) as flags e o rótulo que a tela - usa.
function M.load() — - Lê se há chave configurada e qual é a pública.
function M.save_file_now()
function M.recovery_key_open() — - Abre a aba (usada pelos avisos de "sem chave" em Backups e Sincronização).

### settings.luau — Settings (Web Server) e Settings → Git (provedores Gitea: conectar via OAuth/PAT, atualizar lista…
function M.git_provider_refresh_list()
function M.runtime_cleanup_apply_config(config) — A config gravada vira o formulário da aba (JSON, para a prop `saved` do ViewModel de Manutenção…
function M.warm_targets_publish() — Republica nos stores tudo que lê `State.warm_targets`: a lista da Manutenção e o toggle da aba…
local warm_targets_apply(response)
function M.warm_targets_load()
function M.warm_target_choice_set(id, warm) — Grava a escolha de um item.
function M.runtime_cleanup_load() — Carregado uma vez na conexão (handlers/shell/connection.luau::load_settings) — não faz parte do…
function M.update_check(force) — Pergunta ao daemon se há release mais nova (Command::CheckUpdate: só leitura, com cache de horas no…
function M.update_app_check() — Pergunta ao GitHub se há versão nova do app.
local update_app_poll(is_zip) — Acompanha a instalação que o Rust faz numa thread (`app_update.install_start`): atualiza a barra e…
function M.update_app_cancel() — Cancela o download em andamento (depois dele, a senha e a instalação não se cancelam).
function M.update_app_apply() — Baixa o pacote, pede a senha (pkexec) e instala; ao fim reabre o app.
local update_progress_text(update_progress) — Texto do que o daemon sabe sobre a atualização em curso ou a última tentativa…
function M.update_load_progress()

### state_git.luau — Settings → Sync: a sincronização do estado de infra com um repositório git (Fases 6 e 7 de…
function M.finish(ok, response, success_message)

## rustploy-gui/views/scripts/handlers/shell/

### connection.luau — ciclo de vida da sessão: init (semeia o contexto), login/logout, configurações do daemon buscadas…
function init() — ── init: semeia o contexto para a UI pintar antes de qualquer dado ─────────
local load_settings() — Configurações do daemon + provedores Git, buscados uma vez na conexão (não entram no snapshot para…
local resolve_base(address) — O esquema de um `host:porta`: o token de conexão não o carrega.
local connect(access_key) — on_submit/on_click do formulário de login: decodifica o token de conexão (base64 de…
function M.disconnect() — Logout: nada da sessão anterior pode sobreviver em RAM — nem nos stores e no estado dos ViewModels…
function M.connect_with(token)

### explorer.luau — o Explorador (docs/plano-explorador.md, etapa 1): a árvore à esquerda e a lista da pasta escolhida…
local sort_mode_key()
local order_key(parent)
local position_key(parent)
local sort_rows(rows, parent)
local open_set()
local save_open(paths)
local target() — O item escolhido: a linha escolhida na lista, senão a própria pasta.
local summary(shown, count) — O que a pasta é, no subtítulo: "Projeto de origem · 6 item(ns)".
local status_line(chosen) — A barra de status do rodapé: o item escolhido, `worker · serviço · falhou`.
local bar_actions(chosen) — As duas ações da barra do topo para o item escolhido: ver logs (serviços e itens da Infra) e fazer…
local publish_panel()
function M.publish() — - Refaz a árvore a partir do último snapshot e do último InfraList.
function M.enter() — - Ao entrar na visão: busca a Infra (não vem no snapshot) e publica.
function M.select(path) — - Clique num nó da árvore: mostra a pasta (ou a pasta do arquivo, com ele - escolhido na lista) e…
function M.toggle(path) — - A seta de um nó da árvore: abre ou fecha a pasta, sem escolhê-la.
function M.select_row(path) — - Clique numa linha da lista da direita.
function M.tile(path) — - Clique num ícone da vista de ícones: o primeiro escolhe, o segundo no - mesmo ícone abre (o duplo…
function M.up() — - O botão "subir uma pasta": a pasta de cima, ou a raiz.
function M.set_mode(mode) — - A vista da lista: `icons`, `large` ou `details`.
function M.set_sort(mode)
function M.move_row(path, direction)
function M.reorder_rows(order_json)
function M.enter_row(path) — - Entra na pasta de uma linha (o "abrir" de uma pasta dentro da lista).
function M.create_project_window()
function M.open(path) — - Abre a tela que já existe para o nó.
local reload_service(service_id) — Recarregar um serviço sem abrir a tela dele (o "Reiniciar" do menu).
local open_logs(node)
local new_service_in(node) — O projeto de uma pasta de projeto ou de ambiente, com o nome que o wizard de serviço mostra no…
function M.menu(action, path) — - Um item do menu de botão direito da lista: `action` é o que fazer e `path` - a linha onde se…
function M.bar(action) — - Os botões "Ver logs" e "Fazer deploy" da barra do topo: a mesma ação do - menu de botão direito…
function M.index() — Para os testes: o índice da última publicação.

### history.luau — a pilha do "voltar" (Backspace, Alt+← e o botão "voltar" do mouse; o motor chama `on_back()`, em…
local entry(name, store, field)
local snapshot()
local same(a, b)
function History.push() — - Empilha o estado atual.
function History.register(view, restore) — - Reabre a visão `view` pelo caminho do clique (ver o cabeçalho).
function History.back() — - Volta uma visão.
function History.drop(name, id) — - Esquece os retratos que apontam para `id` em `name` (o item foi removido; - `name` é o nome curto…
function History.clear()
function History.size()

### nav.luau — navegação da sidebar/tabs.
function M.goto_view(view)
function M.nav_infra()
function M.nav_projects()
function M.open_view(view) — Abre uma visão global com o que ela precisa carregar ao entrar: o mesmo caminho da sidebar e das…
function M.on_back() — Voltar uma visão: Backspace, Alt+← e o botão "voltar" do mouse (o motor chama `on_back` quando a…
function M.deploy_tab(tab_name)
function M.tab(tab_name) — Abas do detalhe do serviço (comando `tab` do service.vm).

### stream.luau — consumidor do SSE de /api/events: aplica o snapshot periódico (2s) e os eventos vivos do bus…
local rebuild_lists() — Reconstrói as listas filtradas pela busca a partir do último snapshot — sem rede, para a busca…
local update_open_project() — Cabeçalho + grade de serviços do projeto aberto (view=project_services).
local refresh_jobs_summary_local() — Recomputa SÓ o resumo e a contagem dos jobs (tela global "Jobs") a partir do último snapshot em…
local refresh_deploy_engine_detail(active)
function M.apply_update_info(update_info) — Preenche a aba Atualizações e o selo do Settings com um UpdateInfo.
local apply_status_section(daemon_status) — Status do daemon (versão, uptime, contagem de serviços).
local apply_engine_section(engine) — Deploy Engine: contadores, fila e o cronômetro do deploy em voo.
local only_light_sections(changed)
local refresh_now() — Refresh imediato após uma mutação: pega o snapshot completo num único RPC (o mesmo builder do SSE)…
function M.deployments_clear_finished() — Limpeza em massa da tela Deployments: apaga (DeployDelete) todo deployment em estado terminal…
local apply_bus_event(bus_event) — Eventos vivos do bus: métricas e transições de deploy.
function M.open_stream()

## rustploy-gui/views/scripts/handlers/windows/

### log_window.luau — a JANELA de logs (runtime, build ou job) de um serviço/deployment, um motor Glacier próprio e…
local with_date() — Set COMPLETO do textarea a partir do buf (usado no seed e no corte).
local set_full()
local push_batch(events) — Aplica um lote de eventos novos: appenda no fim (barato) ou, se estourou o teto, corta a cauda e…
local log_event_to_row(event) — Um evento do bus: os endpoints já filtram por id; pegamos o LogLine (runtime), BuildLog (build) ou…
function M.load_older() — Botão "Carregar anteriores": a página de log GUARDADO anterior ao que a janela já mostra…
function M.copy_all() — Botão "Copiar tudo": o texto inteiro do textarea.
function M.start() — O init da janela (os padrões do título, do "passado" e do "mais" vêm do store).
