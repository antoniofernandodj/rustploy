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
function Core.save_dotenv()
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

### job_screen.luau — a tela de um job (shell/explorer/explorer_job): descrição editada no lugar, abas Geral, Variáveis…
function M.load_runs(job_id)
function M.load(job_id, tab_name) — - Carrega o job que o painel do Explorador desenha.
function M.open(job_id) — - Abre um job no Explorador.
local write_description()
function M.job_description_change(value)
function M.description_flush() — A gravação em si, para os testes (`glacier test` não dispara os `after`).

### jobs.luau — ações do mini-app Jobs e da aba "Jobs" do projeto: rodar agora, aquecer, pausar/ativar, remover…
function M.run_now(job_id) — Bloqueia o botão IMEDIATAMENTE ao clicar (antes de qualquer resposta do backend chegar) e trava…
function M.run_cancel(job_run_id) — Cancela um job_run em execução (ver docs/arquivo/plano-cancelamento-de-jobs.md): mata o processo…
function M.toggle(job_id) — Pausa/ativa um job: `JobUpdate` substitui o registro inteiro, então reenviamos os campos como estão…
local open_new_job(preset) — Abre a janela de cadastro de job (motor Glacier próprio, isolado).
function M.open_new_job_window()
function M.open_new_job_for_service() — "+ Novo job" da aba Jobs do serviço.
function M.open_new_job_for_project(project_id, name) — - "Novo job" da pasta de um projeto, no Explorador.
function M.open_logs_window(job_run_id) — Logs da última execução de um job — mesma janela genérica de logs (log_window.gv/.luau) usada por…
local pre_deploy_warning(job_id) — O daemon tira o job apagado da fila de pré-deploy dos serviços sem avisar: a confirmação nomeia…
function M.delete(job_id)
function M.rebuild(job_id) — Reconstrói o job do zero (`JobWarm` com `force`): rebaixa as imagens e refaz o build sem cache…
function M.warm(job_id) — Aquece o job (baixa as imagens que faltam e popula o cache de build) sem executá-lo.

## rustploy-gui/views/scripts/handlers/network/

### network.luau — a rede entre servidores (docs/plano-rede-entre-servidores.md) nas telas: a aba Settings →…
local explorer()
local publish_servers()
local changed() — A árvore do Explorador mostra os servidores: cada mudança a refaz.
function M.settings_refresh()
function M.settings_save(access_key, name) — - Cadastra um servidor pelo token de conexão dele (`rustployd access-key` - no outro servidor).
function M.settings_test(id)
function M.settings_rename(id, name)
function M.settings_delete(id)
function M.deploy_there() — - Deployar lá: um DeployStart no servidor remoto, depois de confirmar.
function M.export_here() — - Exportar para cá: o pacote do serviço remoto, sem valores, vai para o - passo "Importar" do…
function M.connect_local() — - Conectar a serviço local: abre a aba Avançado do serviço daqui com o - formulário "Conectar…

### remote_links.luau — "Conectar serviço remoto", na aba Avançado do serviço (docs/plano-rede-entre-servidores.md)…
local services()
local this_service()
function M.server_options()
local project_options(server_id)
local forget_plan(form)
function M.refresh_servers(form) — - Busca de novo a lista de servidores (o botão sob o formulário vazio).
function M.start(form) — - Volta ao começo, com a lista de servidores que o Explorador ou o - Settings já buscaram (abrir a…
function M.pick_server(form, server_id)
function M.pick_project(form, project_id)
function M.pick_service(form, service_id)
local chosen_endpoint(form)
local show_plan(form, shown)
function M.preview(form) — - Pede ao daemon a prévia (Command::RemoteLinkPlan): ele lê o serviço - remoto, sugere o endereço e…
local project_of(service_id)
function M.save(form) — - Copia a chave entre os servidores e grava o remote link.
function M.delete(server_id, remote_service_id)

### remote_service.luau — o painel do serviço de outro servidor, aberto na pasta Rede do Explorador…
local service_pairs(record)
local local_projects()
function M.show_service(server_id, service_id) — - O painel do serviço remoto (ExplorerRemoteService): o que o último - ServiceList trouxe.
function M.pick_local_project(project_id)

## rustploy-gui/views/scripts/handlers/notifications/

### notifications.luau — a tela Notificações: busca as listas no daemon, muda algo nele (com o erro ou a confirmação em…
local notice_rows()
local publish_inbox(rows)
local load_page(before, limit) — `before` = o id da última linha: acrescenta a página seguinte.
function M.load_inbox() — - A caixa de entrada, do começo, com tantas linhas quantas já estavam na - tela.
function M.load_more()
function M.filter_unread(unread_only)
function M.load_reminders()
function M.refresh() — - Refaz a lista que esta janela mostra.
function M.mark_handled(id, due_at) — - "Resolvido": encerra o vencimento `due_at` do lembrete.
function M.save_calendar(id) — - O lembrete como `.ics`, na pasta Downloads.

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
function M.load()
function M.promote(index_text, direction) — - Promover ou Trazer, na janela Comparar: o par pela posição na lista.
function M.create(project_id, name) — - Cria um ambiente (uma cópia do projeto).
function M.open_destroy(project_id, name) — - Abre a confirmação de destruir (o nome digitado e a escolha dos dados).

### move_target.luau — O serviço de destino dos "↓ para o serviço" das abas do projeto.
function M.get()
function M.set(service_id)

### project_databases.luau — aba "Bancos compartilhados" do projeto (shell/project_databases.component.gv): os databases…
function M.seed() — Semeia as chaves que a aba lê (antes do primeiro load).
function M.load() — Recarrega a lista do projeto aberto e os servidores que ele pode usar.

### projects.luau — criar e remover projeto, a descrição e as variáveis dele, e as ações de serviço que os cartões e os…
function M.open_project(project_id) — - Abre a pasta de um projeto no Explorador.
function M.create_project(raw_name, raw_description) — - Cria um projeto.
function M.delete_project(project_id)
local project_edit_save()
local project_edit_schedule()
function M.project_description_change(value) — on_change da descrição (aba Geral das Propriedades).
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

### deploy_plan.luau — o diálogo com a ordem de um deploy e a caixa "Pular" de cada serviço.
function M.rows(steps) — - Uma linha por serviço, na ordem da fila.
local read_choice() — - Os ids marcados para pular, e se ainda sobra algo para deployar.
types: Step, Row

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

### stop_all.luau — "Parar tudo": para todos os serviços do servidor, depois de dizer quantos são.
local running_count()
function M.run()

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
local existing_infra_project(api) — O projeto que deve receber um item novo da Infra quando o servidor ainda não tem um hospedeiro…
function M.create(form) — - Cria o serviço com o que o formulário do passo atual tem.
types: ImportPreset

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
function M.open_service(service_id, tab_name) — - Abre um serviço no Explorador.
function M.load_service(service_id, tab_name) — - Carrega o detalhe de um serviço (spec, deployments e provedores Git).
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

### shared_database.luau — servidor de banco compartilhado (aba Databases).
function M.load_shared_state(spec, service_id) — Preenche service_can_share / service_shared e, se compartilhado, a aba Databases: os databases dele…
function M.shared_database_edit_reset()

### spec_mutation.luau — ServiceGet → muta → ServiceUpdate.
function M.with_spec(mutate) — `ServiceSpec.update` com o retorno na tela: a mensagem da aba, o toast e o fetch do detalhe.

### webhook.luau — webhook de deploy.
function M.set_webhook_url(url) — A URL do webhook é longa (base + service_id + token de 48 hex).

## rustploy-gui/views/scripts/handlers/settings/

### daemon_restart.luau — acompanha o daemon enquanto ele se atualiza (ou volta de versão) e reinicia.
local say(message)
function M.expect() — - O daemon vai cair: até o prazo, a queda da conexão é esperada.
function M.refresh(version) — - O daemon voltou: a tela mostra a versão nova já, sem esperar a consulta ao - GitHub (que o daemon…
local running_version()
local wait_and_poll()
function M.poll()
function M.follow() — - Chamado assim que o daemon aceita atualizar ou reverter.

### language.luau — idioma da interface: restaura o escolhido da última vez, troca ao vivo e lembra.
local language_apply(locale) — Aplica a locale na tela.
function M.restore() — Chamado uma vez na subida da janela principal.
local language_choose(locale) — Troca, lembra e avisa as outras janelas: o `storage` é um arquivo por janela, e é o da principal…
function M.remember(locale) — A principal guarda a escolha feita noutra janela.
function M.language_select_english()
function M.language_select_portuguese()

### recover.luau — Settings → Recuperar: recuperar este servidor a partir do git + chave de recuperação + backups no…
function M.step_label(step) — - O rótulo de uma etapa.
function M.service_row(service) — - A linha de um serviço na tela, a partir do que o daemon devolveu.
function M.apply(info)
function M.load() — - Lê em que ponto a recuperação está e, enquanto roda, repolla.
function M.kit_message(kit) — - O anúncio do kit lido.

### recovery_key.luau — Settings → Chave de recuperação (docs/arquivo/plano-chave-de-recuperacao.md).
function M.set_defaults()
function M.refresh_flags() — - Deriva do estado (`configured`, `generated`) as flags e o rótulo que a tela - usa.
function M.load() — - Lê se há chave configurada e qual é a pública.
function M.save_file_now()
function M.recovery_key_open() — - Abre a aba (usada pelos avisos de "sem chave" em Backups e Sincronização).

### server_settings.luau — o que o mini-app Configurações busca ao abrir: as configurações do daemon, o token de conexão, os…
function M.load()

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
function M.update_load_progress() — - Mostra o ponto em que a atualização está e o devolve (nil: sem resposta).

### state_git.luau — Settings → Sync: a sincronização do estado de infra com um repositório git (Fases 6 e 7 de…
function M.finish(ok, response, success_message)

## rustploy-gui/views/scripts/handlers/shell/

### broadcasts.luau — o que cada janela faz com as mensagens das outras.
local announce(message) — As confirmações só aparecem onde a pessoa está: a janela principal e as do Explorador.
local refresh_infra()
local refresh_dependencies()
local publish_explorer()
function M.handle(event, payload)

### connection.luau — ciclo de vida da sessão: init (semeia o contexto), login e logout.
function init() — ── init: semeia o contexto para a UI pintar antes de qualquer dado ─────────
local resolve_base(address) — O esquema de um `host:porta`: o token de conexão não o carrega.
local connect(access_key) — on_submit/on_click do formulário de login: decodifica o token de conexão (base64 de…
function M.disconnect() — Logout: nada da sessão anterior pode sobreviver em RAM — nem nos stores e no estado dos ViewModels…
function M.connect_with(token)

### desktop_layout.luau — a área de trabalho: os atalhos fixados e os widgets numa grade só, a ordem e a posição de cada um.
local pin_key(pin) — A chave de um atalho no mapa de posições.
local storage_key()
function M.payload() — O `storage` é um arquivo por janela: quem muda o layout manda tudo o que é preferência, e as outras…
local broadcast_layout_change()
function M.receive(payload)
local layout() — O layout salvo, com o padrão no que faltar.
local save(changed)
local save_and_tell(changed)
function M.widgets() — Quais widgets aparecem.
local icon(kind)
local is_loaded(pin) — Se a lista de onde o atalho sai já chegou do servidor.
local find_infra_service(ref) — Um item da Infra é um serviço: a lista da Infra só vem com a tela dela ou o Explorador abertos, e o…
local find(index, pin)
local shortcut_items(saved)
local widget_items(saved)
local next_job() — O próximo job agendado: "limpeza · 20/12 03:00".
function M.refresh()
function M.set_widget(name, visible)
function M.load_last_backup()
function M.pin_all(pins) — - Fixa vários de uma vez; os que já estão na área de trabalho ficam como - estão.
function M.pin(kind, ref)
function M.remove(kind, ref)
local published()
local blocks() — - Os mesmos itens como a grade os lê: só a chave e o tamanho.
function M.move_item(move) — - Um item foi solto noutra célula: quem estava ali é empurrado, e a ordem - passa a ser a livre.
function M.move(kind, ref, direction) — - "Mover para a esquerda/direita" do menu de um atalho: uma célula.
function M.set_sort(mode)
types: Pin, Payload

### explorer.luau — o Explorador (docs/plano-explorador.md): a árvore à esquerda e, à direita, a pasta, o serviço ou o…
local server_key(prefix)
local sort_mode_key()
local order_key(parent)
local location()
local folder_modes_key()
local saved_folder_modes()
local default_mode()
local mode_for(path)
local apply_folder_mode()
local load_view_preferences()
local remember_sizes() — O `splitter` não avisa quando é arrastado: a largura é guardada quando a tela republica (a cada…
local selection()
local choose(paths)
local open_set()
local save_open(paths)
function M.target() — - O item escolhido: a linha escolhida na pasta, senão o próprio lugar.
function M.current() — - O nó onde a aba está (nil na raiz).
function M.chosen() — - Os itens escolhidos na pasta.
function M.node(path)
function M.find(kind, ref)
local sort_freely(rows, parent) — A ordem livre: os serviços primeiro, na ordem gravada no servidor (a das linhas, que vêm do…
local sort_rows(rows, parent)
local rows_at(path)
local summary(shown, count) — O que a pasta é, no subtítulo: "Projeto de origem · 6 item(ns)".
local status_line(chosen, group) — A barra de status do rodapé: o item escolhido, `worker · serviço · falhou`, ou quantos e de que…
local item_buttons(chosen) — Os botões do item escolhido: ver logs e fazer deploy num serviço ou job, fazer deploy de tudo num…
local group_buttons(chosen) — Os mesmos botões para vários: só o que vale para todos.
local new_in_category(category)
local new_button(shown) — O botão "novo" da pasta aberta: projeto em Projetos, serviço num projeto, e só o que a categoria…
local publish_tabs()
local publish_location(shown)
local shown_rows() — As linhas da pasta aberta ou, com o filtro, o que casa com ele nela e nas subpastas.
local network_hint(shown) — A pasta Rede vazia ensina onde cadastrar; um servidor que falhou diz por quê.
local empty_hint()
local apply_cells(rows) — A célula gravada de cada item, na ordem livre.
local publish_drop_target(shown) — Um projeto ou ambiente aberto aceita um item da Infra solto no fundo dele.
local publish_folder(shown)
local publish_panel()
local exists(path)
local original(path) — Um atalho da Infra dentro de um projeto leva ao item original.
local build_tree()
local load_remote(path) — Abrir um servidor da Rede busca, na primeira vez, o que ele tem: um RemoteRpc por projeto, que não…
local go(path, row)
function M.navigate(path, row) — - Leva a aba a um lugar (pasta, serviço ou job), guardando o atual no - histórico.
function M.back()
function M.forward()
function M.up() — - O botão "nível acima": a pasta de cima, com a de onde se veio escolhida.
local open_project_tab(node, tab_name) — As abas de um projeto ficam no diálogo Propriedades.
function M.open_ref(kind, ref, tab_name) — - Abre um objeto do daemon (`kind` + `ref`) na aba atual, na aba interna - `tab_name` (ver…
local open_target() — O item pedido por quem abriu a janela, quando ele já chegou do servidor.
local leave_missing_location() — Se o lugar da aba sumiu (o item foi excluído), sobe até a pasta que ainda existe.
function M.publish() — - Refaz a árvore a partir do último snapshot e do último InfraList.
function M.publish_metrics() — - Chegaram métricas novas: só o painel de um serviço aberto as mostra.
function M.enter() — - Ao entrar na visão: busca a Infra (não vem no snapshot) e publica.
function M.refresh() — - Exibir → Atualizar (F5): busca tudo de novo, inclusive o detalhe aberto.
local leave_edit()
function M.select(path) — - Clique num nó da árvore: uma pasta abre; num serviço ou job, o primeiro - clique o escolhe na…
function M.toggle(path) — - A seta de um nó da árvore: abre ou fecha a pasta, sem escolhê-la.
function M.select_row(path) — - Clique numa linha da pasta: só escolhe.
function M.select_items(gesture) — - Um gesto na pasta (clique, Ctrl, Shift, laço ou o vazio): a `surface` diz - o que foi tocado e a…
function M.move_item(move) — - Um item foi solto noutra célula: quem estava ali é empurrado, e a pasta - passa à ordem livre.
function M.press(action) — - O aperto fora de um controle (o `on_press` das views).
local is_second_click(path) — Se este clique é o segundo no item.
function M.tile(path) — - Clique no ícone de um item: o primeiro escolhe, o segundo abre.
function M.name_click(path) — - Clique no nome de um item: o primeiro escolhe, o segundo renomeia.
function M.enter_row(path) — - Abre um item da pasta: entra na subpasta, no serviço ou no job.
function M.select_all()
function M.invert_selection()
function M.edit_address() — - Clique no crachá: ele vira um campo com o endereço.
function M.type_address(text)
function M.go_to_address() — - "Ir" (ou Enter): vai ao endereço digitado.
function M.start_filter() — - Ctrl+F: mostra o campo que filtra a pasta aberta e as subpastas.
function M.type_filter(text)
function M.stop_filter() — - Esc, ou o ✕ do campo: volta a mostrar a pasta inteira.
local show_active_tab()
function M.new_tab(path) — - Uma aba nova, em `path` ou no mesmo lugar da atual.
function M.switch_tab(id)
function M.close_tab(id) — - Fechar a última aba fecha a janela do Explorador.
function M.new_window()
function M.set_mode(mode) — - A vista da lista: `icons`, `large` ou `details`.
function M.toggle_toolbar()
function M.toggle_status()
function M.set_sort(mode)
local move_service(node, direction) — Muda a posição de um serviço no projeto dele.
function M.move_row(path, direction) — - Muda a posição de um item na pasta, que passa à ordem livre.
function M.receive_layout(payload) — - Outra janela mudou a ordem de uma pasta.
function M.index() — Para os testes: o índice da última publicação.
function M.menu(action, path) — - Os menus e os botões da tela (ver explorer_actions.luau).

### explorer_actions.luau — o que cada entrada dos menus e cada botão do Explorador faz.
local changed()
local reload_service(node)
local open_logs(node)
local new_project()
local project_folder(node) — O projeto ou ambiente onde se clicou, senão o que está aberto.
local new_environment(node)
local create_environment(project_id, name)
function M.type_project_name(text) — - O nome digitado no diálogo: o aviso do nome reservado aparece na hora - (um ambiente vira "loja…
function M.create_project() — - Cria o projeto (ou o ambiente) com o nome digitado (Enter ou o botão).
local new_service(node) — Vale para a pasta de projeto onde se clicou ou para a que está aberta.
local new_job(node)
local compare(node) — O ambiente comparado com a origem, numa janela própria.
local carry(node, direction)
local new_infra(node) — A categoria da Infra limita o wizard ao que ela guarda.
local delete_project(node)
local properties(node)
function M.run(action, path) — - Roda a ação do menu.
function M.exists(action) — Para os testes: se o markup pede uma ação que existe.

### explorer_api.luau — o que as partes do Explorador (menus, edição, propriedades) pedem a ele.
function M.register(explorer)
function M.get()
types: Explorer

### explorer_detail.luau — o serviço ou o job aberto dentro do painel do Explorador: carrega o detalhe quando a aba chega nele…
function M.content_of(node) — - O painel que um nó pede: folder | service | job | remote_service.
local publish_overview(node)
function M.remember_tab(node) — - A aba interna (Geral, Ambiente…) que a pessoa deixou aberta.
function M.sync(node) — - Acerta o painel com o nó em que a aba está.
function M.forget() — - Recarrega o que está aberto (Exibir → Atualizar).

### explorer_edit.luau — o menu Editar do Explorador: renomear no lugar, copiar/recortar/colar serviços e jobs entre…
local warn(message)
local changed() — Depois de mudar algo no servidor: esta janela já, as outras pelo aviso.
local can_rename(node)
local can_copy(node)
local paste_folder() — A pasta onde colar: o projeto escolhido, senão o projeto aberto.
local chosen_or_target()
function M.publish(chosen) — - O que os menus habilitam para o item escolhido.
local rename_project(id, name)
local rename_service(id, name)
local rename_job(id, name)
local rename(kind, ref, name)
function M.start_rename(path) — - Troca o nome do item por um campo, já com o nome atual.
function M.type_name(text)
function M.cancel_rename()
function M.commit_rename() — - Grava o nome digitado (Enter, ou um clique em outro lugar).
function M.undo()
function M.redo()
local take(nodes, is_cut)
function M.copy(path)
function M.cut(path)
local free_name(folder, kind, name) — Um nome livre na pasta: `api`, `api-copia`, `api-copia-2`…
local paste_service(item, folder) — Copia um serviço pelo mesmo pacote do "Exportar…", sem deploy e sem os domínios (que continuam no…
local paste_job(item, folder)
function M.paste(path) — - Cola na pasta de projeto `path`, ou na escolhida/aberta.

### explorer_grant.luau — o item da Infra solto num projeto: o diálogo que cria o acesso (e o recurso), e o menu do atalho…
function M.payload(node) — - A carga de um nó da árvore ou da pasta (nil = não é um item da Infra que se - possa dar a um…
function M.drop(target_path, source_path) — - Solta o item `source_path` no projeto ou ambiente `target_path`: abre o - diálogo.
function M.close() — - Fecha o diálogo, menos enquanto o daemon cria o recurso.
local link_path(project_path, item_id) — O atalho do item dentro do projeto.
local reload()
function M.open_existing() — - "Abrir" no aviso de que o projeto já tem acesso: vai ao atalho dele.
function M.submit(typed) — - Envia o formulário.
local in_use_text(service_id, project_id) — Os serviços do projeto que estão no ar usando o item.
local finish(problem, message)
local project_of(link)
function M.revoke(link) — - "Remover acesso" do atalho: o projeto deixa de alcançar a instância.
function M.delete_resource(link) — - "Excluir recurso" do atalho: o database, vhost ou bucket do projeto.
types: Payload

### explorer_group.luau — as ações sobre vários itens do Explorador.
function M.items(nodes) — - Os itens como as regras da seleção os leem.
function M.label(action, count) — - "Parar (3)".
function M.entries(nodes) — - As entradas do menu para os itens escolhidos.
function M.summary(nodes) — - O que a barra de status diz do grupo: `3 itens escolhidos · serviços`.
local names_of(nodes)
local report(done, count, failures) — `3 parados · 1 falhou: worker (o container não respondeu)`.
local refresh()
local each(nodes, done, attempt) — Um por vez, e o resumo no fim.
local ask(title, message, label)
local send(command)
local reload(nodes)
local stop(nodes)
local triggered_jobs(nodes) — Os jobs disparados por estes serviços: o daemon os remove junto.
local delete_services(nodes)
local export(nodes)
local plan_steps(steps)
local deploy(nodes)
local run_jobs(nodes)
local set_enabled(nodes, enabled) — Só os que mudam: pausar um pausado não conta como feito.
local delete_jobs(nodes)
local pin(nodes)
function M.run(action, nodes) — - Roda a ação em todos os escolhidos, ou diz por que ela não vale para eles.
function M.is_complete(action) — Para os testes: toda ação de grupo tem quem a execute e um nome.
types: Entry

### explorer_layout.luau — onde cada item de uma pasta do Explorador fica na grade.
local server()
local grid_key()
function M.saved() — - As pastas arrumadas deste servidor, como estão gravadas: pasta → item → - célula.
function M.restore(saved) — - Uma janela nova parte das pastas já arrumadas de quem a abriu.
function M.cells(parent) — - A célula de cada item da pasta, pelo id dele (que sobrevive a um nome - novo).
local write(parent, cells)
function M.save(parent, cells)
function M.receive(payload) — - Outra janela arrumou uma pasta.
types: Change

### explorer_links.luau — "abrir este projeto/serviço/job" a partir de qualquer tela.
function M.register(open)
function M.open(kind, ref, tab_name)

### explorer_properties.luau — o diálogo Propriedades de um projeto: descrição, variáveis, secrets e bancos.
local summary(node) — O resumo da aba Geral: quantos itens de cada tipo o projeto tem.
function M.open(node)
function M.tab(name)
function M.enter() — - "Abrir": fecha o diálogo e entra no projeto.
function M.close()

### explorer_remote.luau — o que o Explorador faz com um projeto ou serviço de OUTRO servidor (a pasta Rede), além de olhar:
local value_label(value) — Uma variável de lá como o diálogo a mostra (o valor de um secret não existe aqui: só o nome dele).
local variables_of(node)
local project_id_of(node)
local secret_names(node)
local summary(node, variables, secrets)
function M.open_properties(node) — - Propriedades de um projeto ou serviço de outro servidor.
function M.close_properties()
function M.tab(name)
local current_rows()
function M.toggle_variable(key, value)
function M.toggle_secret(name, value)
function M.choose_all(chosen)
function M.open_import(seed) — - O assistente.
function M.import_from_properties(node) — - "Importar…" nas Propriedades: fecha o diálogo e abre o assistente com a - origem e o que estava…
function M.import_selected() — - O botão "Importar…" das Propriedades abertas.
function M.close_import()
types: Seed

### explorer_tabs.luau — as abas do Explorador.
local new_tab(location)
function M.list()
function M.current()
function M.save() — - Guarda na aba o que o store mostra agora.
local restore()
function M.open(location) — - Abre uma aba ao lado da atual e vai para ela, com a vista e as pastas - abertas da atual.
local position_of(id)
function M.switch(id) — - `true` se trocou de aba.
function M.close(id) — - Fecha uma aba (a última fica: ver explorer.close_tab).
function M.remember(location) — - Registra a saída de `location` (antes de navegar).
types: Tab

### mini_apps.luau — abre os mini-apps da área de trabalho, cada um numa janela Glacier própria.
local windows()
local window_size(view) — O motor supõe uma janela de 1280×800 até o primeiro redimensionamento, e é com essa medida que ele…
local add_pill(pill)
local register_window(view, title)
function M.receive_window(pill) — - A pill de uma janela que outra abriu sem passar por `open`.
function M.close_if_mine(id) — - O ✕ da pill `id`: fecha esta janela se for a dela.
function M.toggle_if_mine(id) — - O clique na pill `id`: minimiza esta janela ou a traz de volta, se for a - dela.
function M.forget(id) — - A pill da janela `id` sai da barra de tarefas.
function M.say_goodbye() — - A janela deste mini-app está fechando, por qualquer caminho: avisa a - principal.
function M.is_mini_app() — - Se esta janela é a de um mini-app (e não a principal).
function M.open(request)
function M.open_log(request) — - Abre uma janela de logs, com pill na barra de tarefas.
function M.open_explorer(target) — - Uma janela nova do Explorador, já no item `target`.
types: Request, Pill, LogWindow

### nav.luau — a visão de cada janela e as abas do serviço.
function M.open_view(view) — - Mostra a visão de um mini-app, com o que ela precisa carregar ao entrar.
function M.on_back() — - Backspace, Alt+← e o botão "voltar" do mouse: só o Explorador tem aonde - voltar.
function M.tab(tab_name) — Abas do detalhe do serviço (comando `tab` do service.vm).

### seeds.luau — o que toda janela publica ao nascer, antes de qualquer dado do servidor.
function M.publish()

### shell_loader.luau — carrega a área de trabalho só depois do login (`lazy_import` em main_window/body): quem abre o app…
function M.load() — - Carrega uma vez; chamar de novo depois de um erro tenta outra vez.

### start_menu.luau — o menu Iniciar: os aplicativos e a busca, que acha projetos, serviços, jobs, itens da Infra…
local icon_path(name)
local apps() — Funções, e não tabelas: o texto muda com o idioma.
local system_apps()
function M.publish_apps() — - Os aplicativos do menu, no idioma atual.
function M.open_app(view) — - Abre um mini-app pelo nome da visão.
local publish(results)
local results_for(term)
local load_infra() — A Infra não vem no snapshot: é buscada uma vez, sem segurar o resto.
function M.type_search(text) — - O texto da busca mudou.
local results()
function M.open() — - Ctrl+K: abre o menu, com o campo de busca já em foco.
function M.close()
function M.pick(position) — - Abre o resultado `position`.
function M.submit() — - Enter: abre o primeiro resultado.

### stream.luau — consumidor do SSE de /api/events: aplica o snapshot periódico (2s) e os eventos vivos do bus…
function M.listen(view, listener) — - Registra quem republica a visão `view`; só é chamado com ela na tela.
local listener()
local publish_monitoring()
local publish_running()
local rebuild_lists() — Reconstrói as listas filtradas pela busca a partir do último snapshot — sem rede, para a busca…
local update_open_project() — O projeto aberto nas Propriedades: descrição, variáveis e secrets.
local refresh_jobs_summary_local() — Recomputa SÓ o resumo e a contagem dos jobs (tela global "Jobs") a partir do último snapshot em…
local refresh_deploy_engine_detail(active)
function M.apply_update_info(update_info) — Preenche a aba Atualizações e o selo do Settings com um UpdateInfo.
local apply_status_section(daemon_status) — Status do daemon (versão, uptime, contagem de serviços).
function M.publish_deploy_timer(active) — - O tempo do deploy em voo do serviço aberto, seja quem for que o disparou - (esta janela, outra…
local apply_engine_section(engine) — Deploy Engine: contadores, fila e o cronômetro do deploy em voo.
local only_light_sections(changed)
local is_infra_item(record)
local services_signature(snapshot)
local refresh_now() — Refresh imediato após uma mutação: pega o snapshot completo num único RPC (o mesmo builder do SSE)…
function M.deployments_clear_finished() — Limpeza em massa da tela Deployments: apaga (DeployDelete) todo deployment em estado terminal…
function M.notify_deploy(deploy_event, service_name)
local publish_metrics() — Redesenha a tela aberta com as métricas novas.
local schedule_metrics()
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
