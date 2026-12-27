# Índice: webui (HTML + Alpine.js) servida pelo daemon

> Gerado por `make index`; não editar à mão. Sem números de linha:
> `grep -n "nome" <dir><arquivo>` dá a linha. Cada item: `nome(params) — doc`.
> HTML: `seções` = comentários `── X ──`; `x-data` = componentes Alpine; `chama` = métodos usados em `@click`/`@submit`/….
> JS: `Alpine.store/data("x")` abre um bloco com seus métodos indentados; `get:` lista os getters; `function x(a)` = função de módulo.

## rustploy-daemon/crates/daemon/webui/

### app.css — Rustploy — web UI stylesheet.

### app.js — único <script type="module"> carregado por index.html.
function loadPrefs()
function savePrefs(preferences)
  Alpine.store("app")
    closeMenuOnPhone()
    saveJobConfig(jobId)
    toast(message, kind, durationMs)
    copyText(text, what) — Copia `text` e avisa por toast; falha (sem permissão/contexto inseguro) vira toast de erro.
    toastOk(message)
    toastError(message)
    toastWarn(message)
    toastResult(result, okMessage) — Desfecho de um rpc num passo só: `okMessage` omitido = sucesso silencioso (a tela já mostra o…
    dismissToast(toastId)
    serviceNameById(serviceId)
    nav(view)
    persistPrefs()
    connect()
    disconnect()
    openStream()
    onStreamEvent(streamMessage)
    applyBusEvent(busEvent) — Um evento do bus (mesmo formato que stream.luau::apply_bus trata) — unit variants chegam como…
    applySnapshot(snapshot)
    searchChanged(searchText)
    stopAll()
    clearFinished()
    refreshNow()
    createProject(name, description)
    updateProject(projectId, name, description)
    deleteProject(projectId)
    openProject(projectId, tab)
    saveProjectEnv(envVars, envComments)
    addSecret(name, value)
    deleteSecret(name)
    openNewService(step) — `step` opcional: "import" abre direto no passo Importar (ícone do card).
    closeNewService()
    remoteServerRefresh()
    openImportWin(options)
    openRemoteLinkWin(options)
    remoteLinkDelete(serviceId, link)
    openExportWin(serviceId)
    closeExportWin()
    openProjectWin(project)
    closeProjectWin()
    fetchWizardCatalog(search) — Catálogos do wizard (bancos/brokers/templates) — buscados uma vez ao abrir a tela "Novo serviço"…
    wizardCreate(createRequest) — `req` é o `WizardCreateReq` completo (ver screens/new_service.js) — o daemon…
    createServiceDirect(name, source, port, domain) — `source` já é o `ServiceSource` externally-tagged.
    openService(serviceId)
    fetchServiceDetail(serviceId)
    releaseCompare(releaseId) — "Comparar": o que um "voltar para esta" mudaria (do declarado agora para a release).
    closeReleaseDiff()
    releaseRollback(releaseId) — "Voltar para esta": sobrescreve a configuração do serviço com a da release e faz o deploy com a…
    saveServiceSpec(spec, okMessage)
    deleteService(serviceId)
    askDeleteBorrowed(serviceId) — Segunda pergunta ao apagar um serviço: os volumes (os dados) vão junto? Cancelar = ficam no…
    askDeleteVolumes()
    stopService(serviceId) — Botão "Parar" do card de serviço (grid do projeto) — porta de handlers/projects.luau::svc_stop_id.
    stopAndDeleteService(serviceId) — Botão "Remover" do card de serviço (grid do projeto) — porta de…
    deployServiceFromList(serviceId) — Atalho "Deploy" do painel "Em execução": dispara o deploy de um serviço sem abrir a tela dele.
    requestServiceDeploy(serviceId, fromDetail) — Pede o plano (ordem das dependências).
    requestProjectDeploy() — Botão "Deploy" do projeto: sempre mostra a ordem de tudo.
    openServicesReorder() — Abre o modal com os serviços do projeto na ordem atual do daemon.
    closeServicesReorder()
    servicesReorderMove(fromId, toId) — Move `fromId` para a posição de `toId` (solta A sobre B: A passa a ficar antes de B).
    servicesReorderStep(id, delta) — Botões ↑/↓: troca com o vizinho (alternativa ao arrastar).
    saveServicesReorder() — "Reordenar": grava no daemon (vai para o project.yml) e os cards se reordenam.
    closeDeployPlan()
    confirmDeployPlan() — "Confirmar"/"Aceitar": enfileira o lote na ordem do plano.
    deployPlanCanSkip(plan, skip) — Um daemon antigo ignora `skip` e faria deploy do que se mandou pular (esta página pode estar aberta…
    deployPlanOnlyService() — "Só o serviço": ignora as dependências.
    deployPlanLine(item, index) — Texto de uma linha do plano: "1.
    deploySingle(serviceId, fromDetail)
    trackDeployStart(serviceId, deployStartResponse) — Arma o acompanhamento do deploy que esta aba disparou: o desfecho vira toast (`deployTrackId`) e o…
    deployStart()
    deployStartNow()
    deployAbort(deploymentId)
    deleteDeployment(deploymentId)
    queueCancel(deploymentId) — Cancela um deploy que ainda espera na fila — reaproveita DeployAbort (o daemon já trata remoção da…
    queuePromote(deploymentId)
    queueReorder(order)
    queueTogglePause()
    toastPrune(result) — Toast de um prune, com o Response::PruneResult{count,reclaimed_bytes} quando o daemon o devolve…
    runtimePruneContainers()
    runtimePruneImages()
    runtimePruneBuildCache()
    runtimePruneVolumes()
    runtimePruneNetworks()
    runtimeStopContainer(containerId) — Para um container órfão ("removido no git").
    runtimeRemoveContainer(containerId)
    runtimeRemoveImage(imageId)
    runtimeRemoveVolume(name)
    runtimeRemoveNetwork(networkId)
    runtimeSetTab(tab) — Troca a sub-aba Runtime; ao entrar em "registry" busca os tokens (não vêm no snapshot periódico…
    registryOpenRepo(name)
    registryCloseRepo()
    registryRefreshTokens() — Sem rpcChecked de propósito (mesmo comportamento silencioso do Luau — falha aqui não é acionável…
    registryRemoveTag(tag)
    registryRemoveRepo(name)
    registryGc()
    registryRetentionSet(config)
    registryRemoveToken(name)
    registryCreateToken(name, scope) — Devolve {ok, secret} pro modal de "novo token" — o segredo só existe nesta resposta, nunca mais é…
    jobRunNow(jobId)
    jobRunCancel(jobRunId) — Cancela um job_run em execução (ver docs/arquivo/plano-cancelamento-de-jobs.md): mata o processo…
    jobToggle(jobId) — Reenvia o Job inteiro (só `enabled` inverte) — o daemon não tem um PATCH parcial; mesma limitação…
    jobDelete(jobId)
    jobWarm(jobId) — Aquece o job (baixa as imagens que faltam e popula o cache de build) sem executá-lo.
    jobRebuild(jobId) — Reconstrói o job do zero (`JobWarm` com `force`): rebaixa as imagens e refaz o build sem cache…
    serviceWarm(serviceId) — Aquece o serviço (constrói a imagem para popular o cache de build) sem fazer deploy: o container no…
    openJob(jobId) — Tela de um job; "Voltar" retorna à visão de onde se veio.
    jobBack()
    loadJobRuns(jobId)
    renameJob(jobId, value)
    describeJob(jobId, value)
    openNewJobForService(service) — "+ Novo job" da aba Jobs do serviço: projeto e serviço gatilho já escolhidos.
    projectNameById(projectId)
    jobCreate(payload) — `payload` = { project_id, trigger_service_id, name, compose, main_service, recurrence }.
    openNewJob()
    closeNewJob()
    newJobPickProject(projectId, name)
    newJobPickService(serviceId, name)
    newJobPickNoService()
    newJobBack()
    newJobSetSourceTab(kind) — ── Fonte do compose: aba "Compose" x aba "Git" (picker conta→repo→branch) ── Porta de…
    newJobGitProviderPick(providerId)
    newJobGitRepoPick(fullName)
    buildNewJobRecurrence() — Monta `recurrence` (Option<Recurrence>, externally-tagged) a partir de newJobKind.
    newJobCreate()
    loadJobForm(jobId) — Preenche o formulário da aba Geral da tela do job.
    openJobLogs(jobRunId)
    closeJobLogs()
    startJobLogs(jobRunId) — Logs ao vivo de UMA execução de job — mesmo par seed+SSE de startServiceLogs/stopServiceLogs…
    stopJobLogs()
    loadSettings()
    updateCheck(force) — Pergunta ao daemon se há release mais nova (Command::CheckUpdate: só leitura, com cache de horas no…
    applyUpdateInfo(updateInfo) — Preenche a aba Atualizações e o selo com um `UpdateInfo`.
    updateProgressText(updateProgress) — Texto do que o daemon sabe sobre a atualização em curso ou a última tentativa…
    updateLoadProgress() — Busca o estado da atualização; devolve o `stage` (ou `null` se o daemon não respondeu, por exemplo…
    updateApply() — Atualiza o daemon pelo app (Command::ApplyUpdate).
    updateFollowProgress() — Acompanha a atualização a cada 5 s, até um estado final.
    updateShowRunningVersion() — A versão que o daemon diz ter agora.
    updateRollback() — Volta os binários para os do backup da última atualização (Command::UpdateRollback).
    updateCheckNow()
    repoRef(id) — A situação do repositório de um serviço ou job, pronta para a tela.
    stateGitTimeLabel(isoTimestamp) — "dd/mm HH:MM:SS" local de um instante RFC 3339 do status, ou "—".
    stateGitPendingDeploy(serviceId) — O serviço mudou por um commit externo e ainda não foi redeployado.
    stateGitOpen() — Abre a aba da sincronização e carrega o formulário a partir do status atual.
    recoveryKeyOpen() — Abre a aba (usada pelos avisos de "sem chave" em Backups e Sincronização).
    recoveryKeyLoad()
    recoveryKeyMissingField() — O que falta para gerar o arquivo, ou "" — o daemon confere de novo (e recusa antes de trocar a…
    recoveryKeyGenerate() — Gera a chave, baixa o arquivo de recuperação na hora (pasta de downloads do navegador) e mostra a…
    recoveryKeySaveAgain() — Baixa (de novo) o arquivo de recuperação: o daemon o manda em base64 dentro do JSON.
    recoveryKeyDismiss() — "Já guardei": esquece a privada da memória da página.
    downloadBytesFile(filename, bytes) — Baixa bytes como arquivo (binário: o arquivo de recuperação).
    downloadTextFile(filename, contents, type) — Baixa um texto como arquivo (o navegador grava na pasta de downloads).
    recoverStatusLoad() — Lê em que ponto a recuperação está e, enquanto roda, repolla a cada 3 s.
    recoverLoadKit(file) — "Carregar arquivo de recuperação": lê o `.rpkit` escolhido e preenche repositório, branch, token e…
    recoverStart() — Passo 1: traz a infra do git, recifra os segredos e lista o que foi achado.
    recoverRun() — Passo 2: restaura os dados e sobe os serviços na ordem das dependências (em segundo plano).
    recoverCancel()
    recoverStepLabel(step) — Rótulo de cada etapa de um serviço.
    backupDestinationDraft() — O que a tela digitou, no formato do `BackupDestination` do protocolo.
    backupDestinationApply(view) — Espalha o que o daemon devolveu (sem a chave secreta) no formulário.
    backupDestinationLoad()
    backupDestinationSave()
    backupDestinationTest() — Grava, lê e apaga um objeto pequeno no S3, com o que está na tela (não precisa salvar antes).
    backupDestinationClear()
    stateGitFormLoad()
    stateGitProviderPick(providerId)
    stateGitLoadRepos() — Os repositórios da conta.
    stateGitRepoPick(fullName)
    stateGitLoadBranches(chosen)
    stateGitAuditRefresh() — A auditoria vem no snapshot: atualizar é reler o snapshot.
    stateGitConfigure()
    stateGitClear() — Limpa a configuração do sync (modo off, sem repositório/branch/conta).
    stateGitSyncNow()
    stateGitResume() — Depois de resolver à mão por SSH: o daemon relê a pasta e valida antes de voltar a andar.
    stateGitResolve(choice) — Resolve a divergência descartando um dos lados (com cópia de segurança do descartado).
    stateGitDismissRemoval(removalId) — Esquece a marca "removido no git" (a pessoa decidiu manter o que ainda roda, ou já limpou).
    stateGitFindingTarget(finding) — Onde se edita o que a auditoria achou: { kind, id, tab }, ou null se o dono não está no snapshot…
    stateGitOpenFinding(finding)
    stateGitAllowFinding(finding, allowed) — Marca/desmarca uma suspeita da auditoria como "não é segredo" (certezas não podem).
    settingsSave()
    gitProviderRefresh()
    gitProviderConnect() — Mesmas validações de handlers/settings.luau::gp_connect: GitHub cai pro github.com se a Base URL…
    gitProviderUsers(providerId) — Quem (serviço ou job) ainda clona com esta conta, como "projeto/nome" — do snapshot.
    gitProviderDelete(providerId)
    infraDownload() — "Baixar infra": o daemon devolve os mesmos arquivos que o `state_git` grava no repositório (secrets…
    runtimeCleanupApplyConfig(config) — Recorrência (Option<Recurrence>, externally-tagged) → campos do formulário — mesmo formato do…
    warmTargetsApply(targets)
    warmTargetsLoad()
    warmTargetChoiceSet(id, warm) — Grava a escolha de um item na hora (o toggle da tela do serviço).
    runtimeCleanupLoad()
    runtimeCleanupBuildRecurrence()
    runtimeCleanupSave()
    runtimeCleanupRunNow() — Botão "Executar agora": roda os recursos marcados fora do horário agendado, independente do…
    serviceStop()
    serviceReload()
    cleanLogEntry(logEntry) — LogEntry/LogLine cru → { stream, line, timestamp } com ANSI limpo e truncado (defesa contra uma…
    historyToLines(entries, previousContainer) — Entradas do LogsHistory (ordem cronológica) → linhas da tela, com um separador onde o container…
    firstLogContainer() — Container da primeira linha real da tela (para o separador ao prepor histórico).
    serviceLogLoadOlder() — "Carregar anteriores": a página de log guardado anterior ao que a tela já mostra.
    serviceLogExecutionsLoad() — Lê as execuções do serviço: a atual (ou, parado, a mais recente) alimenta o painel ao vivo, as…
    serviceLogToggle(key)
    serviceLogToggleAll()
    serviceLogSelectedBytes()
    serviceLogExecutionOpen(row) — Abre a janela de uma execução passada: só as linhas dela, com data e hora, sem ao vivo.
    serviceLogExecutionLoadOlder() — "Carregar anteriores" dentro da janela de uma execução passada.
    serviceLogExecutionsDelete(keys, message) — Exclui execuções (irreversível) e recarrega a lista.
    serviceLogExecutionDelete(row)
    serviceLogSelectedDelete()
    startServiceLogs()
    stopServiceLogs()
    setServiceTab(tab)
    get: gitProviderRedirect, servicesReorderRows, serviceSection, newJobProjects, newJobServicesFiltered, stateGitStatus, stateGitAuditFindings, stateGitAlertMessage, repoAlertMessage, stateGitConfigured, warmTargetGroups

### busy.js — feedback imediato e trava de clique para toda ação assíncrona.
const isBusy(element)
function arm(button)
function lock(button)
function wrap(originalFunction)
function wrapToast(originalFunction) — Toast de resposta: libera os botões ocupados (fora de eventos do stream).
function wrapStream(originalFunction) — Evento SSE: os toasts de dentro não são resposta a um clique.
function track(obj)
function registerBusy(Alpine)

### dependency_layout.js — onde fica cada projeto no mapa de dependências, e por onde passam as linhas.
function projectLinks(edges) — As ligações entre projetos diferentes, uma por par e sentido: `from` depende de `to`.
function columnOf(ids, links) — A coluna de cada projeto.
function sortColumns(columns, links) — Cada projeto perto dos de que depende: menos linhas se cruzam.
function layoutDependencies(graph)
function linkPath(layout, link) — O `d` do traço de uma ligação, do projeto que depende ao usado.

### directives.js — diretivas Alpine próprias da webui.
function registerDirectives(Alpine) — directives.js — diretivas Alpine próprias da webui.

### env_rows.js — a linha de variável editável no lugar, nas abas Variáveis do projeto e Environment do serviço e na…
function envRowState(row, draft) — O que a linha mostra: o rascunho, se houver, senão o que está gravado.
function envRowChanges(row, state) — O que mudou em relação ao gravado: `renameTo` (chave nova ou null) e `newValue` (o EnvVarValue novo…
function envRowEditor({ scope, secretOptions, afterSave, footer }) — Os métodos da linha editável, para espalhar no `Alpine.data` da tela.

### format.js
function toEpochMs(isoTimestamp) — epoch (ms) de um RFC3339 ("...Z" ou offset).
function timeHms(isoTimestamp) — "HH:MM:SS" local.
function dateDayMonthHourMinuteSecond(isoTimestamp) — "dd/mm HH:MM:SS" local.
function dateTimeFull(isoTimestamp) — "dd/mm/aaaa HH:MM:SS" local (log de uma execução antiga: a data importa).
function logExecutionRows(executions) — Linhas da lista "Execuções anteriores" (LogsExecutions): rótulos prontos para a tela.
function dateDayMonthHourMinute(isoTimestamp) — "dd/mm HH:MM" local (sem segundos — usado em listas Docker/Registry).
function matchesTerm(term, fields) — `term` já em minúsculas; casa se algum campo (string) contém `term` (substring, case-insensitive).
function hourMinuteJoin(hour, minute) — (hour, minute) -> "HH:MM", saturando na faixa válida.
function hourMinuteSplit(hourMinuteText) — "HH:MM" -> [hour, minute].
function formatSeconds(secs) — Ns ou Mm Ns.
function formatUptime(secs) — dd hh mm / hh mm / mm ss, o maior campo não-zero primeiro.
function formatDuration(deployment) — Duração de um deployment (finished_at ou agora) − started_at.
function stateLabelKind(state) — DeployState → (rótulo, kind semântico p/ .state_<kind>).
function deployStateTerminal(state) — Estados em que o deployment não anda mais (domain::DeployState::is_terminal).
function serviceStatusLabelKind(status) — ServiceStatus (string ou `{Error: "..."}`) → (rótulo, kind).
function shortReason(message, max) — Tamanho de bytes legível ("—" para 0/ausente).
function formatBytes(bytes)
function sourceSummary(source) — Resumo curto da origem de um serviço (ServiceSource externally-tagged).
function looksLikeGitUrl(url) — Heurística "isso parece uma URL de Git, não uma imagem de registry".
function parseSecretRef(text) — `<secret:NOME>` ou `secret:NOME` → "NOME" (ou null se não for referência).
function envValueFromDraft(draft, wasSecret) — O valor de uma env como o `EnvValueSet` espera, a partir do texto digitado na edição no lugar…
function dotenvFromVars(vars, comments) — env_vars + env_comments → texto `.env` (KEY=VALUE, secrets como `<secret:NOME>`, comentários `#…
function envRowsWithComments(vars, comments) — env_vars + env_comments → linhas pra exibição na lista normal (fora do editor `.env` bruto)…
function stripAnsi(text) — Remove sequências de escape ANSI (cor/cursor/erase) de uma linha de log.
function validEnvKey(key) — Nome aceito: começa com letra ou `_`; o resto são letras, dígitos, `_`, `.` e `-`.
function dotenvErrorsMessage(errors) — Texto de um toast com as 3 primeiras de `errors` e "+N".
function confirmEnvKey(store, key, existingVars) — Valida a chave nova do campo "adicionar": nome inválido avisa e aborta; chave que já existe pede…
function parseDotenv(text) — Parseia um blob .env em `{vars, comments, errors}`.
function safeName(name) — Normaliza um nome de serviço para `[a-z0-9_]`, mesmo algoritmo de `crate::normalize_name` (Rust) /…
function internalScheme(databaseKind)
function composeHost(content, ingressService) — Chave do serviço que recebe o tráfego dentro de um compose: `ingress_service` se declarado, senão a…
function internalUrl(databaseKind, safe, port, composeHostName) — URL de conexão dentro da rede Docker do daemon (`rp_<safe>:<porta>`, com esquema por tipo de banco).
function envPlain(vars, key)
function databaseCredentials(databaseKind, vars) — (database, user, password) lidos das env vars conhecidas do banco.
function withDatabaseCredentials(base, database, user, password)
function percentEncode(text)
function userinfo(user, password)
function externalScheme(databaseKind)
function databaseConnectionUrl(databaseKind, host, port, database, user, password)
function urlHost(apiUrl)
function externalUrl(domain, tls, hostPort, databaseKind, apiUrl, envVars) — URL de conexão externa: domínio HTTP tem prioridade; sem domínio, cai pro passthrough TCP…
function servicePairList(services) — `msg.services` (`[{project_name, service}]`) → `[{svc, proj}]`.
function domainRoutes(spec) — `spec.domains` se houver, senão o legado `domain`/`tls_enabled`.
function ingressRows(pairs) — Ingress: uma linha por rota de domínio (não filtrado pela busca).
function tcpRoutes(spec) — Portas TCP efetivas de um spec: a lista `tcp_ports`, ou o `host_port` legado (uma porta para a…
function hostPortRows(pairs, host) — Portas TCP de host: uma linha por porta TCP de cada serviço.
function monitoringRows(pairs, metricsById) — Monitoring: uma linha por serviço COM métricas vivas (`metricsById[id]` só existe depois do…
function deployStepIndex(state)
function deployStepper(info) — Linha de passos: [{label, status}] com status done|current|failed|pending.
function deployDetailRows(info) — Detalhe do deploy para o modal: uma linha por transição (estado em que entrou, quanto durou…
function itemLabel(info) — Deploy Engine: "Executando agora".
function deployEngineActiveRows(active)
function deployEngineQueuedRows(queued) — Deploy Engine: "Na fila" (o primeiro é o próximo a rodar).
function runtimeContainerRows(list, term) — Containers do host (rodando + parados).
function containerStateLabel(state) — Rótulo/kind de um estado bruto do Docker ("running","exited",...).
function containerStopped(state) — Porta literal de format/util.luau::container_stopped — só os parados podem ser removidos (o Docker…
function runtimeImageRows(list, term)
function runtimeVolumeRows(list, term)
function runtimeNetworkRows(list, term)
function registryRepoRows(list, term) — Lista de repositórios (filtrada pela busca global).
function registryTagRows(list) — Tags de UM repositório (sem filtro — lista pequena, buscada sob demanda).
function registryTokenRows(list) — Tokens de acesso Basic auth (sem filtro — lista pequena).
function recurrenceLabel(recurrence) — Resumo textual de uma `Recurrence?` (nil = só manual).
function jobRunStateLabel(run) — Rótulo/kind da última execução de um job.
function retentionHours(text) — Horas de retenção da limpeza do Docker, do formulário → inteiro >= 0. Vazio ou inválido volta ao…
function jobWarmLabel(warm) — Rótulo/cor do aquecimento de um job.
function warmReasonText(reason) — Rótulo/cor do aquecimento de um serviço com build.
function serviceWarmLabel(warm)
function repoRefView(repoRef) — A situação do repositório Git de um serviço ou job (`repo_refs` do snapshot).
function jobSummaryRows(list, term, inflight) — Tela global "Jobs": uma linha por job, de todos os projetos.
function oauthRedirectUri(base, kind) — Redirect URI do OAuth (`{base}/oauth/{gitea|github}/callback`).
function gitKindLabel(kind)
function gitProviderRows(list) — Porta literal de format/git.luau::git_providers.
function runtimeCleanupResourceLabel(name)
function runtimeCleanupLastRunSummary(lastRun) — `lr`: `RuntimeCleanupLastRun?` (`{ at, results: [{ resource, count, reclaimed_bytes, error }] }`).
function deployEngineRecentRows(recent) — Deploy Engine: "Histórico 24h".
function jobRunRows(runs) — Histórico de execuções de um job (`JobRunHistory`).
function reservedProjectName(name)
function isReservedProjectName(name)
function reservedProjectNameError(name)
function withBranch(branches, chosen) — As branches com a que já está escolhida no meio, mesmo que a conta não a devolva: senão o select a…

### i18n.js — idioma da webui: inglês por padrão, português (pt-BR) a um clique, escolha lembrada.
function storedLanguage()
function currentLanguage()
function lookup(source)
function fill(text, values)
function t(first, ...values) — `t("texto")` ou o template etiquetado `` t`texto ${valor}` ``.
function normalize(text)
function registerI18n(Alpine)
  Alpine.store("i18n")
    set(code)

### icons.js — conjunto de ícones SVG inline (traço 1.75, estilo Lucide) e a diretiva `x-icon="'nome'"`.
function iconSvg(name, size)
function registerIcons(Alpine)

### index.html — Casca única da webui (Alpine.js): login, shell e todas as telas, uma seção por view, cada uma com o…
seções: Login, Shell (sidebar + topbar + conteúdo), Deploy Engine, Monitoring, Ingress, Docker, Jobs, Tela de um job, Modais globais de Jobs, Dependências, Notificações, Settings, Projects, Projeto aberto, Novo serviço (wizard por passos, porta de new_service.gv), Janela: novo/editar projeto (wm.js), Janela: importar variáveis e secrets de outro servidor (screens/network.js), Janela: conectar serviço remoto (screens/network.js), Janela: exportar serviço (screens/service_bundle.js), Janela: logs ao vivo do serviço (destacável da aba Logs), Janela: log de uma execução passada (histórico, sem ao vivo), Detalhe de serviço
x-data: dashboard, dependencies, deployEngine, emailSettings, infraAccess, infraScreen, ingress, jobDetail, jobEnv, login, monitoring, networkScreen, newService, notificationsScreen, projectDetail, projectWin, projects, remoteEnvImport, remoteLinkWindow, remoteServersSettings, running, runtime, schedules, serviceDetail, serviceExport, serviceImport, settings, volumesScreen
chama: String, abortDeployment, addAdvance, addAdvanceDay, addDomain, addEnvVar, addRecipient, addRouteRule, addSecret, addServiceSecret, addTcpPort, addVariable, analyze, attachVolume, backupDestinationClear, backupDestinationLoad, backupDestinationSave, backupDestinationTest, backupNow, blur, cancel, cancelAdopt, cancelCompose, cancelProjectDatabaseEdit, cancelSharedDatabaseEdit, checkNow, chooseAllImport, chooseAllRemoteEnv, chooseEnv, clear, clearFinished, close, closeBuildLog, closeDeployPlan, closeDetail, closeEnvText, closeImport, closeJobLogs, closeMenuOnPhone, closeNewJob, closeNewService, closeProjectWin, closeReleaseDiff, closeRouteEditor, closeServicesReorder, closeTokenModal, compareRelease, confirmAdopt, confirmDeployPlan, confirmDestroyEnvironment, confirmImportData, connectToLocal, consumerAdd, consumerDelete, copy, copyProjectDatabaseUrl, copySecret, copyServiceSecret, copyText, copyToClipboard, create, createEnvironment, createSharedDatabase, deleteBackup, deleteDomain, deleteEnvVar, deleteProject, deleteProjectDatabase, deleteRoute, deleteSecret, deleteService, deleteServiceSecret, deleteSharedDatabase, deleteTcpPort, dependencyAdd, dependencyDelete, deployLocal, deployPlanOnlyService, deployRemote, deployRollback, deployServiceFromList, deployStart, deployThere, describeJob, descriptionBlur, descriptionInput, detachVolume, discardOldDatabase, disconnect, dismissToast, download, dragEnd, dragStart, dropOn, dueIn, editProjectDatabase, editSharedDatabase, editTemplate, enableBrowser, envToProject, envToSecret, exportData, exportHere, gitProviderConnect, gitProviderDelete, gitProviderPick, gitProviderRefresh, giteaProviderPick, gotoApp, gotoBroker, gotoCompose, gotoDatabase, gotoImport, gotoStorage, gotoTemplate, gotoType, grant, hideSecret, hideServiceSecret, importBack, importSelected, infraDownload, initAdvancedForm, initGeneralForm, initHealthcheckForm, insertComposeVolume, jobBack, jobDelete, jobRebuild, jobRunCancel, jobRunNow, jobToggle, jobWarm, linkAdd, linkDelete, linkEdit, linkFormReset, linkTargetChanged, load, loadBackups, loadData, loadEnvironments, loadImportPlan, loadInbox, loadJobRuns, loadMigration, loadMore, markAllRead, markHandled, markRead, nav, newJobBack, newJobCreate, newJobGitProviderPick, newJobPickNoService, newJobPickProject, newJobPickService, newJobSetSourceTab, newRegistryTokenCreate, onArchiveFileChange, open, openAdopt, openAll, openComposeVolume, openDatabasesTab, openDestroyEnvironment, openDetail, openEnvText, openEnvironmentsTab, openExportWin, openImportWin, openItem, openJob, openJobLogs, openNewJob, openNewJobForService, openNewService, openProject, openProjectWin, openRemoteLinkWin, openRouteEditor, openServer, openService, openServicesReorder, openTokenModal, persistPrefs, pick, pickAll, pickBranch, pickBroker, pickDataFile, pickDatabase, pickFile, pickImportDestProject, pickImportServer, pickImportSourceProject, pickNone, pickSecurity, pickStorage, pickSuggested, pickSuggestion, pickTab, pickTemplate, planAdopt, preDeployCheckAdd, preDeployCheckDelete, preDeployCheckMove, preview, previewImportData, previewTemplate, projectChanged, projectEnvToSecret, projectEnvToService, projectRename, projectSecretToEnv, projectSecretToService, promoteEnvironment, queueCancel, queuePromote, queueTogglePause, recoverCancel, recoverLoadKit, recoverRun, recoverStart, recoverStatusLoad, recoveryKeyDismiss, recoveryKeyGenerate, recoveryKeyLoad, recoveryKeyOpen, recoveryKeySaveAgain, regenWebhook, registryCloseRepo, registryGc, registryOpenRepo, registryPickerRepoPick, registryRemoveRepo, registryRemoveTag, registryRemoveToken, release, reload, remoteLinkDelete, remove, removeAdvance, removeDeployment, removeItem, removeRecipient, removeReminder, removeResource, removeRouteRule, removeTemplate, removeVariable, rename, renameJob, renameService, requestProjectDeploy, reset, resetEnvRow, restoreBackup, revealSecret, revealServiceSecret, revoke, rollbackMigration, rollbackRelease, runImport, runtimeCleanupRunNow, runtimeCleanupSave, runtimePruneBuildCache, runtimePruneContainers, runtimePruneImages, runtimePruneNetworks, runtimePruneVolumes, runtimeRemoveContainer, runtimeRemoveImage, runtimeRemoveNetwork, runtimeRemoveVolume, runtimeSetTab, runtimeStopContainer, save, saveAdvanced, saveBackupPolicy, saveCalendar, saveCompose, saveEnvRow, saveEnvText, saveHealthcheck, saveJobConfig, saveProjectDatabaseEdit, saveRetention, saveRoute, saveServicesReorder, saveSharedDatabaseEdit, saveSource, saveTemplate, searchChanged, secretToEnv, secretToProject, select, sendAgain, sendTest, serverChanged, serviceLogExecutionDelete, serviceLogExecutionLoadOlder, serviceLogExecutionOpen, serviceLogLoadOlder, serviceLogSelectedDelete, serviceLogToggle, serviceLogToggleAll, serviceReload, serviceRename, serviceSecretToEnv, serviceSecretToProject, serviceStop, serviceWarm, servicesReorderMove, servicesReorderStep, set, setData, setEnvDraft, setProviderTab, setServiceTab, setShared, settingsSave, showEmail, showProjectDatabase, showSharedDatabase, sortBy, startMigration, startRename, stateGitAllowFinding, stateGitClear, stateGitConfigure, stateGitDismissRemoval, stateGitFormLoad, stateGitOpen, stateGitOpenFinding, stateGitProviderPick, stateGitResolve, stateGitResume, stateGitSyncNow, stopAll, stopAndDeleteService, stopService, submit, submitApp, submitBroker, submitCompose, submitDatabase, submitSecret, submitStorage, submitTemplate, suggestPorts, test, titleBlur, titleInput, toImportDestination, toggleAcceptLinks, toggleBranch, toggleEnvSecretMode, toggleImportVariable, toggleReveal, toggleTcpTls, tryConnection, up, updateApply, updateCheckNow, updateRollback, uploadArchive, useProjectDatabase, viewBuildLog, warmTargetChoiceSet

### notifications.js — o sininho da webui: `Alpine.store("notifications")`.
function read(key, fallback)
function write(key, value)
function momentLabel(isoTimestamp) — "26/12/2027 09:00", na hora deste navegador.
function serverItem(notification)
function registerNotifications(Alpine)
  Alpine.store("notifications")
    save()
    add(id, title, body, destination) — Grava uma notificação nova.
    alert(id, title, body, destination) — `add`, e também um aviso do navegador.
    enableBrowser()
    show(id, title, body) — O `tag` faz o navegador trocar o aviso repetido, em vez de empilhar um por aba aberta.
    markRead(id) — A bolinha: marca como lida, sem abrir nada.
    markAllRead()
    changeServer(command, items, count) — Somem na hora e voltam se o daemon recusar.
    openItem(id) — O card: abre a tela do assunto e marca como lida.
    openAll()
    trackServer(inbox) — As não lidas do daemon, a cada snapshot.
    announce(id, title, body) — Aviso do navegador ou, sem a permissão dele, um toast.
    forgetServer() — Ao desconectar: as do daemon são de quem tem o token.
    trackDeploy(event, serviceName) — O começo e o fim de todo deploy, inclusive o de um webhook ou de outra pessoa.
    trackGitProblem(problem) — O problema da sincronização ("" = nenhum): avisa quando começa, e de novo se voltar.
    trackRepoProblems(repoRefs, reasonOf) — Repositórios que o próximo deploy não vai conseguir clonar: um aviso por serviço ou job.
    trackUpdate(version) — Uma versão nova do Rustploy: um aviso por versão.
    get: app, unread, unreadCount, browserProblem, canEnableBrowser

### recovery_kit.js — lê o arquivo de recuperação (`.rpkit`) que o daemon gera junto com a chave (Settings → Chave de…
function crc32(bytes) — CRC-32 (IEEE), bit a bit — o mesmo do daemon.
class RecoveryKitError — O arquivo recusado: a mensagem é a mesma do daemon e da GUI, já traduzida.
const fail(message)
function decodeRecoveryKit(bytes) — Lê e confere o arquivo (`Uint8Array`).
function base64ToBytes(text) — base64 → `Uint8Array` (a resposta JSON do daemon carrega o arquivo assim).

### repo_picker.js — escolher um repositório digitando: o campo filtra os repositórios da conta conectada, e só vale o…
function filterRepos(repos, typed) — Os repositórios cujo nome tem todas as palavras digitadas.
function registerRepoPicker(Alpine)
  Alpine.data("repoPicker")
    init()
    open(event)
    move(delta)
    choose(repo)
    close() — Texto que não virou escolha volta ao repositório que está valendo.
    get: placeholder, nothingFound, matches

### service_graph.js — as dependências serviço por serviço: a árvore e o grafo da tela Dependências.
const byText(a, b)
function serviceGraph(graph) — Os serviços com alguma ligação e as ligações entre eles, uma por par e sentido (`from` usa `to`).
function onlyProject(model, projectId) — Só o que toca o projeto: os serviços dele e os vizinhos diretos.
function targetsOf(model)
function levelsOf(order, targets) — Quantas ligações há até o fim da cadeia mais comprida.
function reachOf(targets, start)
function treeRows(model, projectId, toggled) — As linhas visíveis da árvore, na ordem.
function groupsOf(model) — Os grupos de serviços ligados entre si, do maior para o menor.
function crossings(layers, segments, column)
function layoutGroup(ids, links, level) — Um grupo: camadas de cima para baixo, com um corredor em cada camada que uma ligação pula.
function curvesOf(group, chain, x, y) — As curvas de uma ligação, da borda de quem usa à borda do usado.
function layoutServices(model) — O grafo: o canto de cima à esquerda de cada serviço e as curvas de cada ligação.
function curvesPath(curves)

### sw.js — service worker do PWA Rustploy.

### wm.js
function lsGet(key)
function lsSet(key, value)
function bringToFront(layer)
function clamp(box) — Mantém a janela alcançável: ao menos a barra de título dentro da tela.
function pin(box)
function registerWindows(Alpine)

### zip.js — monta um `.zip` no navegador, sem biblioteca.
const CRC_TABLE(()
function crc32(bytes)
function dosDateTime(date) — Data/hora no formato DOS (o zip não guarda fuso).
function buildZip(files) — Monta o zip a partir de `[{ path, content }]` (texto), sem compressão, na ordem recebida.

## rustploy-daemon/crates/daemon/webui/locales/

### en.js — catálogo em inglês, por texto de origem (ver i18n.js).

### pt-BR.js — catálogo em português (pt-BR), por texto de origem (ver i18n.js).

## rustploy-daemon/crates/daemon/webui/net/

### api.js
function fetchTimeout(url, init, timeoutMs) — `fetch` com timeout cobrindo cabeçalho E corpo; o erro de timeout vira mensagem legível.
function decodeAccessKey(accessKey) — Decodifica o token de conexão em `{ address, token }` (`address` = `host:porta`), ou `null` se a…
function encodeAccessKey(url, token) — Monta o token de conexão de um endereço (URL ou `host:porta`) + token da API — o inverso de…
function login(baseUrl, accessKey) — `POST /api/login`: troca o token de conexão pelo token da API.
class Api
  constructor(baseUrl, token)
  headers()
  rpc(command) — Executa um Command.
  rpcChecked(command) — Como rpc(), mas trata `Response::Err { code, message }` como falha.
  downloadServiceData(serviceId, stop, encrypt) — `GET /api/services/<id>/data/export` — baixa o pacote `.rpdata` (binário).
  uploadServiceData(serviceId, file, confirm) — `POST /api/services/<id>/data/import` — envia o pacote.
  uploadArchive(serviceId, file) — `POST /api/services/<id>/archive` — corpo binário cru (não é RPC JSON).

### sse.js
function openStream(baseUrl, token, path, handlers) — Abre a stream em `path` (relativo a `baseUrl`, ex.

## rustploy-daemon/crates/daemon/webui/screens/

### dashboard.js — tela "Deployments" (view padrão do shell).
  Alpine.data("dashboard")
    sortBy(key)
    sortMark(key)
    get: store, rows

### dependencies.js — quem depende de quem (na GUI, o mini-app "Dependências"), em três exibições: a plana (um cartão por…
  Alpine.data("dependencies")
    init()
    load()
    project(id)
    highlighted(layout) — O cartão em destaque.
    nodeDetail(node)
    nodeIcon(node)
    card(id, layout, model)
    toggleBranch(row)
    pickBranch(row) — A pasta abre e fecha; o serviço é escolhido.
    reason(kind)
    serviceName(projectId, serviceId)
    relations(belongs) — As ligações do projeto escolhido, serviço por serviço.
    serviceRelations(belongs) — As ligações do serviço escolhido.
    pick(id) — Clicar de novo no escolhido solta a escolha.
    open()
    get: store, isFlat, model, selectedName, selectedDetail, layout, lines, cards, isolated, unlinked, branches, groups

### deploy_engine.js — tela "Deploy Engine": fila global (um deploy por vez), execução em andamento e histórico das…
  Alpine.data("deployEngine")
    dragStart(dragEvent, deploymentId)
    dragEnd()
    dropOn(targetId)
    openDetail(deploymentId)
    closeDetail()
    get: store, engine, active, detail, queued, recent, paused, uptime, successCount, failedCount, totalCount

### email_settings.js — Settings → E-mail: o servidor SMTP, os destinatários, o teste automático e os modelos.
function emptyServer()
  Alpine.data("emailSettings")
    init()
    load()
    apply(view)
    pickSecurity(security)
    settings()
    save()
    tryConnection() — Com o que está na tela, sem gravar.
    checkNow()
    clear()
    change(command, message) — Muda algo no daemon e relê a aba.
    addRecipient()
    removeRecipient(recipient)
    reloadRecipients() — Só a lista: o formulário do servidor pode estar pela metade.
    sendTest(recipient)
    editTemplate(template)
    previewTemplate() — A prévia usa um lembrete de exemplo; cada variável própria aparece com o próprio nome.
    saveTemplate()
    removeTemplate(template)
    reloadTemplates()
    get: store, isConfigured, checkFailed, checkLabel

### infra.js — seção "Infra": bancos, brokers e armazenamentos que o servidor oferece aos projetos.
const projectsOf(store)
  Alpine.data("infraScreen")
    init()
    load()
    canDeleteItem(serviceId)
    removeItem(serviceId)
    planAdopt(serviceId)
    confirmAdopt()
    get: store, groups, candidates
  Alpine.data("infraAccess") — Aba "Acessos" da tela de serviço de um item da Infra.
    init()
    load()
    projectName(projectId)
    grant()
    removeResource(resource)
    revoke(projectId)
    release()
    get: store, projects, resourceLabel, rows

### ingress.js — tela "Ingress": rotas ativas no reverse proxy (por domínio) e portas TCP de host expostas…
function emptyRule()
  Alpine.data("ingress")
    init()
    serviceName(serviceId)
    servicesOfProject(projectId)
    loadCustomRoutes()
    openRouteEditor(route)
    closeRouteEditor()
    addRouteRule()
    removeRouteRule(index)
    saveRoute()
    deleteRoute(routeId, domain)
    get: store, pairs, routes, hostPorts, projects, customRouteRows

### job_env.js — aba "Variáveis e secrets" da tela do job: as envs e os secrets de UM job, com os mesmos botões da…
  Alpine.data("jobEnv")
    init()
    afterChange()
    saveEnv(vars, comments, doneMessage) — Reenvia o Job inteiro com as envs novas (o daemon não tem PATCH parcial).
    addEnvVar()
    toggleEnvSecretMode() — Checkbox "usar secret" do form de adicionar: troca o modo e limpa o valor (num modo é o texto…
    deleteEnvVar(key)
    openEnvText() — ── Editor .env de texto ───────────────────────────────────────────
    closeEnvText()
    saveEnvText()
    rename(kind, from) — ✏️ num secret/variável: renomeia sem o valor passar pela tela.
    move(op, name, doneMessage) — ── Movimentos (SecretMove) ────────────────────────────────────────
    envToSecret(key) — 🔒: a variável em claro passa a ser guardada cifrada.
    secretToEnv(name) — 🔓: volta a ser variável em claro.
    envToProject(key) — ↑ numa variável: sobe para o projeto (todos os serviços e jobs do projeto passam a herdar).
    secretToProject(name) — ↑ num secret: sobe para o projeto.
    loadSecrets() — ── Secrets do job ─────────────────────────────────────────────────
    addSecret()
    deleteSecret(name)
    revealSecret(name) — 👁: pede o valor ao daemon (SecretReveal grava auditoria: quem, qual, quando; nunca o valor).
    hideSecret(name)
    copySecret(name)
    get: store, job, envVars, envCount, envSecretChoices, scope

### login.js — tela de login.
  Alpine.data("login")
    submit()
    get: store, otherServerWarning

### monitoring.js — tela "Monitoring": uso de CPU/memória do host e por container.
  Alpine.data("monitoring")
    get: store, rows

### network.js — a rede de servidores (docs/plano-rede-entre-servidores.md).
function remoteRpc(api, remoteServerId, command) — `RemoteRpc` num servidor remoto; devolve o mesmo `{ ok, value, error }` do `rpcChecked`.
function remoteServerStatusLabel(server) — O status de um servidor como texto curto e uma classe de cor.
function remoteEndpointLabel(endpoint) — O texto de um endereço de remote link (`https://host:porta`).
  Alpine.data("remoteServersSettings") — ── Settings → Servidores ─────────────────────────────────────────────
    init()
    save()
    test(remoteServerId)
    startRename(row)
    rename()
    remove(row)
    get: store, rows
  Alpine.data("networkScreen") — ── Rede ──────────────────────────────────────────────────────────────
    init()
    load(step, run)
    openServer(remoteServerId)
    openProject(projectId)
    openService(serviceId)
    loadRemoteEnv() — As variáveis e os nomes dos secrets do que está aberto (o valor de um secret nunca vem).
    chooseAllRemoteEnv(chosen)
    importSelected() — "Importar…": abre o assistente com este item como origem e o que foi marcado.
    up()
    deployThere()
    exportHere() — Busca o pacote (sem valores) no remoto, copia os secrets que ele usa e abre o "Importar" do Novo…
    copySecretsHere(service) — Os secrets que o serviço remoto usa vão selados para o projeto daqui (`RemoteServiceSecretsCopy`…
    connectToLocal()
    get: store, server, serverRows, project, offline, localProjects, breadcrumb, serviceRows, serviceDetailRows, infraRows
  Alpine.data("remoteEnvImport") — ── Importar de outro servidor (modal) ──────────────────────────────── O assistente da GUI…
    init()
    importHereLabel(here)
    importLocation(serverId, projectId, serviceId)
    start(win)
    closeImport()
    pickImportServer()
    pickImportSourceProject()
    pickImportDestProject()
    toImportDestination()
    importBack()
    importSource()
    importDestination()
    loadImportPlan()
    toggleImportVariable(row, chosen) — Marcar uma variável que aponta para um secret marca o secret junto.
    chooseAllImport(chosen)
    runImport()
    get: store, importStepNumber, importLocalProjects, importLocalServices
  Alpine.data("remoteLinkWindow") — ── Janela: Conectar serviço remoto ───────────────────────────────────
    init()
    open(options)
    close()
    serverChanged(keepSelection)
    projectChanged(keepSelection)
    preview() — `RemoteLinkPlan`: nada é gravado.
    save() — Copia a chave (gera lá se faltar), grava o link e oferece os deploys.
    deployRemote()
    deployLocal()
    get: store, localServices, endpointOptions, chosenEndpoint, plainChosen, envRows, canSave

### new_service.js
  Alpine.data("newService")
    ensureCatalog()
    gotoType() — ── Navegação por passos ─────────────────────────────────────────
    gotoApp()
    gotoImport()
    gotoCompose()
    gotoDatabase()
    pickDatabase(database)
    gotoBroker()
    pickBroker(broker)
    gotoStorage()
    pickStorage(storage)
    gotoTemplate()
    pickTemplate(template)
    cancel()
    reset(resetEvent) — Janela reaberta: volta ao passo 1 sem lixo do uso anterior (o catálogo dos bancos/brokers/templates…
    baseReq(kind, selectedId) — ── Submissões ────────────────────────────────────────────────────
    gitProviderPick(providerId)
    gitRepoPick(fullName)
    submitApp()
    submitCompose()
    submitDatabase()
    submitBroker()
    submitStorage()
    submitTemplate()
    get: store, filteredTemplates

### notifications.js — tela "Notificações": a caixa de entrada do daemon (com a situação de cada e-mail) e a lista de…
function daysUntil(isoTimestamp) — Quantos dias de calendário faltam, na data deste navegador.
function timeLeft(isoTimestamp)
function repeatsLabel(everyMonths)
function deliveryLabel(delivery)
  Alpine.data("notificationsScreen")
    init()
    pickTab(tab)
    load()
    loadInbox(before)
    loadMore()
    loadReminders()
    isOpenDue(reminderId, dueAt) — "Resolvido" vale enquanto este vencimento estiver em aberto, lida ou não.
    change(command, message)
    markRead(id)
    markAllRead()
    sendAgain(id)
    markHandled(id, dueAt)
    saveCalendar(id)
    removeReminder(id, title)
    get: store, inboxRows, reminderRows

### project_detail.js — projeto aberto (view=project_services no client iced): sub-abas Serviços/Variáveis/Secrets/Jobs.
function descriptionFirstLine(description) — Primeira linha não vazia da descrição do serviço, cortada para caber no card.
function descriptionWhole(description) — Descrição inteira, aparada: o que o popover do card mostra.
function primaryContainer(service) — Container "primário" de um serviço pra exibir no card: o live, senão o primeiro em execução, senão…
function environmentNoteLabel(note) — O que a tela diz quando um par não tem botão (ou o que o botão vai fazer).
function serviceCardView(store, entry) — O card de serviço, o mesmo na tela de um projeto e na Infra.
  Alpine.data("projectDetail")
    init()
    takeRequestedTab()
    projectDatabaseServerLabel(serverId)
    openDatabasesTab()
    loadProjectDatabases()
    showProjectDatabase(database)
    copyProjectDatabaseUrl()
    editProjectDatabase(database)
    cancelProjectDatabaseEdit()
    saveProjectDatabaseEdit()
    useProjectDatabase()
    deleteProjectDatabase(database)
    openEnvironmentsTab()
    loadEnvironments()
    createEnvironment()
    promoteEnvironment(fromServiceId, toServiceId, pair, direction) — Promover / Trazer: o deploy da mesma imagem do outro lado, sem build e sem mudar a configuração do…
    openDestroyEnvironment(projectId, name)
    confirmDestroyEnvironment() — Destruir ambiente: o nome digitado é a confirmação; o daemon confere de novo.
    syncTitleFields() — Ressincroniza os campos com o servidor (troca de projeto ou snapshot novo).
    titleInput()
    titleBlur()
    titleSave()
    toggleEnvSecretMode()
    addEnvVar() — Os chips de secret saíram em 2026-11-16: o "usar secret" agora mostra uma lista (select).
    deleteEnvVar(key)
    openEnvText()
    closeEnvText()
    saveEnvText()
    revealSecret(name) — 👁: pede o valor ao daemon (SecretReveal grava auditoria: quem, qual, quando; nunca o valor).
    hideSecret(name)
    copySecret(name)
    projectRename(kind, from) — ── Renomear (EnvKeyRename / SecretRename) ───────────────────────── O valor nunca passa pela tela…
    projectMove(op, name, serviceId, doneMessage)
    targetService()
    projectEnvToSecret(key)
    projectSecretToEnv(name)
    projectSecretToService(name)
    projectEnvToService(key)
    submitSecret()
    get: store, projectSharedServers, environmentCompareTitle, environmentPairs, environmentProjectEnvRows, environmentOnlyLabel, project, services, canDelete, jobs, envVars, secrets, serviceOptions

### projects.js
function ellipsis(text, max) — Porta de Util.ellipsis (format/util.luau): corta por caractere, não por byte.
  Alpine.data("projects")
    submitNew()
    startEdit(row)
    cancelEdit()
    saveEdit()
    get: store, servicesCount, rows
  Alpine.data("projectWin") — Janela "Novo projeto"/"Editar projeto" (wm.js).
    init()
    submit()
    get: store, editing

### reminder_form.js — o formulário de um lembrete, dentro da tela "Notificações".
const pad(value)
const dayOf(date)
const clockOf(date)
function dayInMonths(months) — O dia de hoje daqui a `months` meses (31/01 + 1 mês = o último dia de fevereiro).
function localTimestamp(day, clock) — Dia e hora deste navegador com o fuso junto: "2027-12-26T09:00:00-03:00".
function advanceLabel({ amount, unit })
function emptyForm()
  Alpine.data("reminderForm") — Montado por um `x-if` a cada abertura; `reminderId` é o id, ou "new".
    init()
    fill(reminder)
    input()
    preview() — Pergunta ao daemon quando os avisos saem e como fica o e-mail.
    dueIn(months)
    pushAdvance(amount, unit)
    addAdvance()
    addAdvanceDay() — O dia escolhido vira "tantos dias antes", para valer também quando o lembrete repete.
    removeAdvance(index)
    addVariable()
    removeVariable(name)
    showEmail()
    cancel()
    save()
    get: store, alertsLabel

### running.js — tela "Em execução": só os projetos com serviço rodando e, dentro de cada um, só os serviços rodando.
function maskWebhook(url) — `https://host/webhook/<id>/<token>` → `https://host/webhook/<id>/••••••••`.
  Alpine.data("running")
    toggleReveal(serviceId)
    get: store, projects, totalServices

### runtime.js — tela "Docker": containers/imagens/volumes/networks do host inteiro (não só recursos geridos pelo…
  Alpine.data("runtime")
    syncRetention()
    saveRetention()
    openTokenModal()
    closeTokenModal()
    newRegistryTokenCreate()
    get: store, containers, images, volumes, networks, repos, tags, tokens, registryHost, registryStatusLabel

### schedules.js — tela "Schedules": jobs one-shot (docker-compose) agendados ou manuais, de todos os projetos.
  Alpine.data("schedules")
    get: store, rows
  Alpine.data("jobDetail") — Tela de um job (view "job").
    get: store, job, row, runs

### service_bundle.js
  Alpine.data("serviceExport") — ── Exportar ─────────────────────────────────────────────────────────
    init()
    reset()
    load(serviceId)
    pickSuggested()
    pickAll()
    pickNone()
    generate() — Pede o pacote ao daemon com as escolhas da tela.
    download()
    copy()
    close()
    get: store, projectVars, pickedKeys
  Alpine.data("serviceImport") — ── Importar ─────────────────────────────────────────────────────────
    init() — O "Exportar para cá" da Rede deixa o pacote do serviço remoto no store: analisa na hora.
    pickFile(changeEvent)
    clear()
    nonEmpty(map)
    buildReq(dryRun)
    analyze(first) — Pré-visualização (nada é gravado).
    chooseEnv(key, choice) — Sobrescrever mexe no projeto e vale para os outros serviços dele.
    stateLabel(state)
    choiceLabel(statusEntry, choice)
    choicesFor(statusEntry)
    create()
    get: store, hasMissing, canCreate

### service_detail.js — detalhe de um serviço.
  Alpine.data("serviceDetail")
    init() — `x-show` mantém este componente montado por toda a sessão — abrir um serviço não recria o…
    loadWebhook()
    regenWebhook()
    loadData()
    backupFormFromPolicy(policy)
    backupPolicyFromForm()
    saveBackupPolicy()
    formatSize(bytes)
    loadBackups(fillForm)
    backupNow()
    restoreBackup(entry)
    deleteBackup(entry)
    exportData()
    pickDataFile(event)
    previewImportData() — 1º passo: o daemon confere o pacote e diz o que será substituído (nada muda).
    confirmImportData() — 2º passo: confirmado, envia de novo e aplica.
    loadMigration()
    startMigration()
    rollbackMigration()
    discardOldDatabase()
    sharedDatabaseRow(database, project)
    loadSharedState()
    editSharedDatabase(database)
    cancelSharedDatabaseEdit()
    saveSharedDatabaseEdit()
    showSharedDatabase(database)
    createSharedDatabase()
    deleteSharedDatabase(database)
    loadConnectionUrl()
    attachVolume()
    detachVolume(mount)
    loadDescription() — Não atropela um rascunho: só troca o texto se for outro serviço ou se não há edição em curso.
    descriptionInput()
    descriptionBlur()
    descriptionSave()
    openComposeVolume()
    insertComposeVolume()
    initGeneralForm()
    registryPickerLoad(image) — Porta de registry_picker_load (GUI): separa `host/repo:tag`; o host é descartado.
    registryPickerRepoPick(repo)
    registryPickerFetchTags({ quiet)
    syncTitleField()
    titleInput()
    titleBlur()
    titleSave()
    renameService() — (legado: o card "Nome do serviço" + botão "Renomear" da aba General foi substituído pelo título…
    saveCompose()
    cancelCompose()
    setProviderTab(tab)
    giteaLoadCurrent(git) — As listas da conta que o serviço já usa, sem mudar o repositório nem a branch gravados.
    giteaProviderPick(providerId)
    giteaRepoPick(fullName)
    saveSource() — Porta de handlers/services.luau::gen_save — mesma heurística looksLikeGitUrl decide Git vs Registry…
    onArchiveFileChange(event)
    uploadArchive()
    copyToClipboard(text)
    toggleEnvSecretMode()
    addEnvVar()
    loadServiceSecrets() — Nomes dos secrets do serviço aberto (`SecretList` com `service_id`).
    revealServiceSecret(name) — 👁: pede o valor ao daemon (SecretReveal grava auditoria: quem, qual, quando; nunca o valor).
    hideServiceSecret(name)
    copyServiceSecret(name)
    addServiceSecret() — Cria (ou sobrescreve) um secret do serviço; o novo valor vale no próximo deploy.
    deleteServiceSecret(name)
    envToSecret(key) — "🔒" numa variável em claro: o valor passa a ser guardado cifrado e a variável vira uma referência…
    serviceRename(kind, from) — ✏️: renomeia a chave de uma variável (`kind` "env") ou o nome de um secret ("secret") DESTE…
    serviceMove(op, name, doneMessage)
    serviceSecretToEnv(name) — 🔓: volta a ser variável em claro (o valor deixa de ser cifrado).
    serviceSecretToProject(name) — ↑: do serviço para o projeto (todos os serviços do projeto passam a enxergar).
    envToProject(key)
    deleteEnvVar(key)
    openEnvText()
    closeEnvText()
    saveEnvText()
    addDomain()
    deleteDomain(domain)
    tcpSpec() — Mesmo idioma de domains: move o `host_port` legado para a lista e manda `host_port: null` (o daemon…
    addTcpPort()
    toggleTcpTls(hostPort) — Liga/desliga o HTTPS de uma porta (docs/plano-porta-tcp-com-https.md).
    deleteTcpPort(hostPort)
    suggestPorts() — "Sugerir portas": o que o container escuta, o que a imagem e o compose declaram, e a tabela do…
    pickSuggestion(suggestion) — Clicar numa sugestão preenche a porta do container (e o rótulo, se a porta tem nome).
    initHealthcheckForm() — Popula o form local a partir do spec atual — chamado ao abrir a aba (o form é editável, não reativo…
    saveHealthcheck()
    initAdvancedForm()
    saveAdvanced()
    dependencyAdd()
    dependencyDelete(dependencyId)
    linkEnvPrefix(name)
    linkDisplayName(pair)
    resourceKind(product) — Que recurso um provedor oferece (o mesmo de `domain::resource_kind`): "bucket", "database" ou null.
    linkEnvName(link, defaultPrefix, suffix) — O nome com que a variável `suffix` entra no container (o mesmo de `ServiceLink::env_name`): trocado…
    linkShadowWarning(names)
    linkSuffixes(kind, hasResource)
    linkFormReset()
    linkEdit(targetId) — "Editar": carrega o vínculo no formulário; salvar substitui o vínculo inteiro.
    linkTargetChanged()
    linkAdd()
    linkDelete(targetId)
    updateOtherSpec(otherId, mutate, okMessage) — "Quem usa este serviço": grava no serviço consumidor.
    consumerAdd()
    consumerDelete(consumerId)
    toggleAcceptLinks(accept)
    preDeployCheckAdd()
    preDeployCheckDelete(jobId)
    preDeployCheckMove(jobId, delta) — Sem drag-and-drop na web UI (sem lib de DnD): reordena com botões mover-pra-cima/baixo — mesmo…
    viewBuildLog(deploymentId)
    closeBuildLog()
    abortDeployment(deploymentId)
    removeDeployment(deploymentId)
    compareRelease(releaseId)
    rollbackRelease(releaseId)
    get: store, webhookSupported, backupRunning, backupRunLabel, dataIsDatabase, canMigrate, migrationSteps, canShare, isShared, showDatabasesTab, svc, volumesSupported, volumeMounts, volumeOptions, projectName, statusLabel, statusKind, warm, warmLabel, warmKind, warmReason, warmTarget, warmChoiceEditable, warmChoiceLockedReason, sourceText, isCompose, registryPickerRepos, registryLoopback, registryPickerImage, renameNote, liveContainers, connectionInfo, envVars, envSecretChoices, domains, tcpPorts, runArgsText, projectServicesForDeps, dependencyRows, dependencyOptions, allServicesForLinks, typedEnvOrigins, linkRows, linkNameRows, linkEditingName, linkTargetKind, linkOptions, consumerRows, consumerOptions, isSharedServer, acceptLinks, preDeployQueueIds, linkedJobs, preDeployChecks, preDeployAvailableJobs, deployments, releaseDiffGroups, releaseDiffTitle, releaseDiffCanRollback

### settings.js — tela "Settings": Web Server / Git / Sync / Manutenção / Updates.
  Alpine.data("settings")
    get: store, gitProviderRows

### volumes.js — tela "Volumes": os volumes que guardam dados, com quem monta cada um (serviço e caminho; emprestado…
  Alpine.data("volumesScreen")
    init()
    load()
    openAdopt(name)
    cancelAdopt()
    confirmAdopt()
    remove(name)
    get: store, rows, applicationServices
