# Índice: Command → handler no daemon → quem chama

> Gerado por `make index`; não editar à mão. Uma linha por variante do
> `enum Command` (`rustploy-daemon/crates/daemon/src/protocol/command.rs`), agrupada pelos comentários do enum.
> `daemon:` = `<assunto>/<arquivo>` sob `rustploy-daemon/crates/daemon/src/api/handlers/` (ou `features/…` quando o handler delega a lógica), `::fn` quando não é `handle`;
> `gui:` = arquivos sob `rustploy-gui/views/scripts/`; `web:` = sob `rustploy-daemon/crates/daemon/webui/`; `—` = ninguém;
> `agente:` (só quando há) = sob `rustploy-gui/src/agent/` (API de agente da GUI; `catalog` = só documentado).

## Projects
ProjectCreate | daemon: projects/project_create | gui: handlers/projects/projects | web: app
ProjectDelete | daemon: projects/project_delete | gui: handlers/projects/projects | web: app
ProjectUpdate | daemon: projects/project_update | gui: handlers/projects/projects, handlers/shell/explorer_edit | web: app, screens/project_detail
ProjectList | daemon: projects/project_list | gui: domain/remote_network, handlers/projects/projects, handlers/services/detail/shared_database, handlers/services/wizard, types/protocol | web: screens/network, screens/service_detail
ProjectServicesReorder — Define a ordem de exibição dos serviços do projeto: `service_ids` na… | daemon: projects/project_services_reorder | gui: handlers/shell/explorer | web: app
EnvironmentCreate — Cria um **ambiente** (homologação, preview…) a partir do projeto… | daemon: projects/environments::create | gui: handlers/projects/environments | web: screens/project_detail
EnvironmentList — Os ambientes do projeto de origem `project_id`. | daemon: projects/environments::list | gui: — | web: screens/project_detail
EnvironmentCompare — Compara o ambiente `project_id` com a origem: serviço a serviço, a… | daemon: projects/environments::compare | gui: handlers/projects/environments | web: screens/project_detail
EnvironmentPromote — **Promove** a release no ar de `from_service_id` para o serviço irmão… | daemon: projects/environments::promote | gui: handlers/projects/environments | web: screens/project_detail
EnvironmentDestroy — **Destrói** o ambiente `project_id` (só um projeto que é ambiente; a… | daemon: projects/environments::destroy | gui: — | web: screens/project_detail
ProjectEnvSet | daemon: projects/project_env_set | gui: handlers/projects/projects | web: app

## Services
ServiceCreate | daemon: features/services/create | gui: — | web: app
ServiceUpdate | daemon: features/services/update | gui: domain/service_spec, handlers/services/detail/links | web: app, screens/service_detail
ServiceDescriptionSet — Grava só a **descrição** do serviço (texto livre: para que serve, o… | daemon: features/services/description/set | gui: handlers/services/service_description | web: screens/service_detail
ServiceDelete — Apaga o serviço. | daemon: services/crate::store::services::get | gui: handlers/projects/projects, handlers/shell/explorer_group | web: app
ServiceVolumeAttach — Monta um volume num serviço Application: `host_path` é o nome de um… | daemon: features/services/volumes/attach | gui: domain/service_volume | web: screens/service_detail, screens/volumes
ServiceVolumeDetach — Tira a montagem em `container_path` (os dados ficam no servidor). | daemon: features/services/volumes/detach | gui: handlers/services/detail/mounted_volumes | web: screens/service_detail
ServiceList | daemon: services/service_list | gui: domain/remote_network | web: screens/network
ServiceGet | daemon: services/service_get | gui: domain/service_spec, handlers/services/detail/detail, handlers/services/detail/links | web: app, screens/network, screens/service_detail

## Deployments
DeployStart | daemon: features/deploy/start | gui: handlers/network/network, handlers/services/detail/lifecycle, handlers/services/wizard | web: app, screens/network
DeployWithDependencies — Faz o deploy de um serviço **e da árvore de dependências dele**… | daemon: features/deploy/tree/deploy_with_dependencies | gui: handlers/services/detail/lifecycle, handlers/shell/explorer_group | web: app
ProjectDeploy — Faz o deploy de **todos os serviços do projeto**, cada um com as suas… | daemon: features/deploy/tree/project_deploy | gui: handlers/projects/projects | web: app
DeployWithDependenciesPlan — **Só mostra** o plano de `DeployWithDependencies`, sem enfileirar… | daemon: features/deploy/tree/plan_for_service | gui: handlers/services/detail/lifecycle, handlers/shell/explorer_group | web: app
ProjectDeployPlan — Como `DeployWithDependenciesPlan`, para o `ProjectDeploy` (o projeto… | daemon: features/deploy/tree/plan_for_project | gui: handlers/projects/projects | web: app
DeployAbort | daemon: deploys/deploy_abort | gui: domain/deploy_queue_api | web: app
DeployRollback — Legado: só **consulta** o deploy Live anterior (não redeploya). | daemon: deploys/deploy_rollback | gui: — | web: —
ReleaseList — As releases do serviço (o que rodou em cada deploy que chegou a… | daemon: deploys/releases::list | gui: handlers/services/detail/detail | web: app
ReleaseDiff — O que muda indo de `against_release_id` para `release_id`; sem… | daemon: deploys/releases::diff | gui: handlers/services/detail/releases, types/protocol | web: app
ReleaseRollback — **Voltar para uma release**: grava o spec dela como o spec atual do… | daemon: deploys/releases::rollback | gui: handlers/services/detail/releases | web: app
DeployHistory | daemon: deploys/deploy_history | gui: handlers/services/detail/detail | web: app
DeployDelete | daemon: deploys/deploy_delete | gui: handlers/shell/stream | web: app

## Service lifecycle
ServiceStop | daemon: features/deploy/stop | gui: handlers/projects/projects, handlers/shell/explorer_group | web: app
ServiceReload | daemon: services/service_reload | gui: handlers/shell/explorer_actions, handlers/shell/explorer_group | web: app

## Global views
RecentDeployments | daemon: deploys/recent_deployments | gui: — | web: —
GetBuildLogs | daemon: deploys/get_build_logs | gui: — | web: screens/service_detail

## Observability
LogsGet | daemon: observability/logs_get | gui: handlers/services/detail/execution_logs | web: app
LogsHistory — Log de runtime **persistido** do serviço (sobrevive à troca de… | daemon: observability/logs_history | gui: handlers/services/detail/execution_logs, handlers/windows/log_window | web: app
LogsExecutions — As execuções (um container = uma execução) com log guardado, da mais… | daemon: observability/logs_executions::list | gui: handlers/services/detail/execution_logs | web: app
LogsExecutionDelete — Apaga o log guardado de execuções (irreversível; vários de uma vez). | daemon: observability/logs_executions::delete | gui: handlers/services/detail/execution_logs | web: app
LogsSubscribe | daemon: (inline em dispatch.rs) | gui: — | web: —
LogsUnsubscribe | daemon: (inline em dispatch.rs) | gui: — | web: —
MetricsSubscribe | daemon: (inline em dispatch.rs) | gui: — | web: —
MetricsUnsubscribe | daemon: (inline em dispatch.rs) | gui: — | web: —
ServiceConnectionInfo — Host e URL de conexão **dentro** da rede Docker do projeto (montada… | daemon: services/service_connection_info | gui: — | web: screens/service_detail
SharedAccessList — Projetos autorizados a alcançar um servidor de banco compartilhado. | daemon: databases/shared_access::list | gui: — | web: —
SharedAccessGrant — Autoriza um projeto: conecta o servidor à rede dele sob o alias… | daemon: databases/shared_access::grant | gui: domain/infra_store | web: screens/infra
SharedAccessRevoke | daemon: databases/shared_access::revoke | gui: domain/infra_store | web: screens/infra
InfraList — Seção Infra: itens com seus recursos e projetos autorizados. | daemon: databases/infra::list | gui: domain/remote_network, presentation/infra_view, types/protocol | web: screens/infra, screens/network
DependencyGraph — Quem depende de quem, para desenhar o mapa: os projetos com seus… | daemon: databases/infra::dependency_graph | gui: types/protocol | web: screens/dependencies
InfraCreate — Cria um item de infra (o wizard de banco/broker/storage; `project_id`… | daemon: databases/infra::create | gui: handlers/services/wizard | web: app
InfraAdoptPlan — Prévia de adotar um serviço na Infra. | daemon: databases/infra::plan | gui: domain/infra_store, types/protocol | web: screens/infra
InfraAdopt — Adota o serviço: só marca; container, dados e variáveis não mudam. | daemon: databases/infra::adopt | gui: domain/infra_store, handlers/services/wizard | web: screens/infra
InfraRelease — Desfaz a adoção. | daemon: databases/infra::release | gui: domain/infra_store | web: screens/infra
InfraProjectEnv — Nomes das variáveis que a Infra entrega a um projeto. | daemon: databases/infra::delivered_env | gui: — | web: —
ManagedDatabaseList — Databases gerenciados de um servidor compartilhado. | daemon: databases/managed_database::list | gui: handlers/services/detail/shared_database | web: screens/service_detail
ManagedDatabaseCreate — Cria database + usuário, autoriza o projeto e grava a env var nele. | daemon: databases/managed_database::create | gui: domain/infra_store, domain/managed_database | web: screens/infra, screens/project_detail, screens/service_detail
ManagedDatabaseDelete — Remove database + usuário do servidor (**apaga os dados**). | daemon: databases/managed_database::delete | gui: domain/infra_store, domain/managed_database | web: screens/infra, screens/project_detail, screens/service_detail
ManagedDatabaseUpdate — Edita um database gerenciado sem apagar dados: renomeia a env var… | daemon: databases/managed_database::update | gui: domain/managed_database | web: screens/project_detail, screens/service_detail
ManagedDatabaseListAll — Todos os databases gerenciados (de todos os servidores). | daemon: databases/managed_database::list_all | gui: handlers/projects/project_databases, handlers/services/detail/migration, types/protocol | web: screens/project_detail, screens/service_detail
MigrationStart — Inicia a migração (corre em segundo plano; acompanhe com… | daemon: databases/migration::start | gui: domain/migration | web: screens/service_detail
MigrationGet | daemon: databases/migration::get | gui: — | web: —
MigrationList | daemon: databases/migration::list | gui: handlers/services/detail/migration | web: screens/service_detail
MigrationRollback — Volta a app para o banco antigo (env var + serviços). | daemon: databases/migration::rollback | gui: — | web: screens/service_detail
MigrationDiscard — Remove o banco antigo (**apaga os dados dele**) após o período de… | daemon: databases/migration::discard | gui: — | web: screens/service_detail

## Webhooks
GetWebhookUrl | daemon: services/get_webhook_url | gui: handlers/services/detail/detail | web: screens/service_detail
RegenerateWebhookToken | daemon: services/regenerate_webhook_token | gui: — | web: screens/service_detail
GetDaemonSettings | daemon: settings/get_daemon_settings | gui: handlers/settings/server_settings, types/protocol | web: app
SetDaemonSettings | daemon: settings/set_daemon_settings | gui: — | web: app

## Secrets
SecretSet | daemon: secrets/secret_set | gui: handlers/jobs/job_env_core, handlers/projects/secrets, handlers/services/detail/environment | web: app, screens/job_env, screens/service_detail
SecretGenerate — Sorteia um valor **dentro do daemon** e o grava como secret cifrado… | daemon: secrets/secret_generate | gui: — | web: —
SecretDelete | daemon: secrets/secret_delete | gui: handlers/jobs/job_env_core | web: app, screens/job_env, screens/service_detail
SecretList | daemon: secrets/secret_list | gui: handlers/jobs/job_env_core, handlers/jobs/jobs, handlers/services/detail/detail, handlers/shell/explorer_remote | web: screens/job_env, screens/network, screens/service_detail
SecretReveal — Devolve o **valor** de um secret (botão "ver valor"). | daemon: secrets/secret_reveal | gui: handlers/jobs/job_env_core | web: screens/job_env, screens/project_detail, screens/service_detail
InfraAudit — Lista o que está em claro (ou parece estar) no estado de infra — a… | daemon: secrets/infra_audit | gui: types/protocol | web: —
InfraDownload — Baixa a infra: os mesmos arquivos que o `state_git` grava no… | daemon: secrets/infra_download | gui: types/protocol | web: app
StateGitStatus — Situação da sincronização do estado de infra com o git. | daemon: (inline em dispatch.rs) | gui: types/protocol | web: —
StateGitConfigure — Liga/desliga/configura a sincronização. | daemon: (inline em dispatch.rs) | gui: — | web: app
StateGitSyncNow — "Sincronizar agora": faz o commit pendente e, em `sync`, o `fetch`, a… | daemon: (inline em dispatch.rs) | gui: types/protocol | web: app
StateGitResume — Retoma a sincronização pausada por histórico divergido (depois de… | daemon: (inline em dispatch.rs) | gui: types/protocol | web: app
StateGitResolve — Resolve a divergência **sem usar o terminal**: descarta um dos lados… | daemon: (inline em dispatch.rs) | gui: — | web: app
StateGitDismissRemoval — Esquece uma marca de "removido no git" (`id` vem em… | daemon: (inline em dispatch.rs) | gui: — | web: app
InfraAuditAllow — Marca (ou desmarca) uma **suspeita** da auditoria como "não é… | daemon: (inline em dispatch.rs) | gui: — | web: app
StopContainer — Para um container (`id` completo, vindo de `RuntimeContainers`). | daemon: runtime/runtime_remove::stop_container | gui: domain/runtime_api | web: app
SecretMove — Move um item entre env e secret, ou entre escopos. | daemon: secrets/secret_move | gui: handlers/jobs/job_env_core, handlers/projects/secrets | web: screens/job_env, screens/project_detail, screens/service_detail
EnvKeyRename — Renomeia a **chave** de uma env (do projeto, ou do serviço se… | daemon: secrets/env_key_rename | gui: handlers/jobs/job_env_core | web: env_rows, screens/job_env, screens/project_detail, screens/service_detail
EnvValueSet — Troca só o **valor** de uma env existente (do projeto, ou do serviço… | daemon: secrets/env_value_set | gui: handlers/jobs/job_env_core | web: env_rows
SecretRename — Renomeia um **secret** (do projeto, ou do serviço se `service_id`… | daemon: secrets/secret_rename | gui: handlers/jobs/job_env_core | web: screens/job_env, screens/project_detail, screens/service_detail

## Pacote de serviço
ServiceExportPlan — O que dá para levar do serviço: suas variáveis e as do projeto (com a… | daemon: features/iac/service_export/plan | gui: handlers/services/bundle, types/protocol | web: screens/service_bundle
ServiceExport — Gera o pacote (YAML) do serviço. | daemon: features/iac/service_export/export | gui: handlers/network/network, handlers/shell/explorer_edit | web: screens/network, screens/service_bundle
ServiceDataPlan — Dados do serviço (volumes): o que um export levaria. | daemon: (inline em dispatch.rs) | gui: handlers/services/detail/data, types/protocol | web: screens/service_detail
ServicePortSuggestions — Portas do container que o serviço provavelmente tem (o que o… | daemon: (inline em dispatch.rs) | gui: — | web: screens/service_detail
BackupDestinationGet — O destino S3 dos backups de dados (sem a chave secreta). | daemon: data_backup/backup_destination_get | gui: domain/backup_destination, types/protocol | web: app
BackupDestinationSet — Grava o destino S3. | daemon: data_backup/backup_destination_set | gui: domain/backup_destination | web: app
BackupDestinationClear — Apaga o destino gravado (os backups já enviados ficam no S3). | daemon: data_backup/backup_destination_clear | gui: domain/backup_destination, types/protocol | web: app
BackupDestinationTest — Testa a conexão: grava, lê e apaga um objeto pequeno. | daemon: data_backup/backup_destination_test | gui: domain/backup_destination | web: app

## Notificações, lembretes e e-mail
NotificationList — As notificações, da mais nova para a mais antiga, com a situação de… | daemon: notifications/inbox::list | gui: handlers/notifications/notifications | web: screens/notifications
NotificationMarkRead — "Entendi": marca como lidas, para todos os clientes. | daemon: notifications/inbox::mark_read | gui: domain/desktop_notifications | web: notifications, screens/notifications
NotificationMarkAllRead — Marca todas como lidas. | daemon: notifications/inbox::mark_all_read | gui: domain/desktop_notifications, types/protocol | web: notifications, screens/notifications
NotificationEmailRetry — "Reenviar": devolve à fila os e-mails da notificação que falharam. | daemon: notifications/inbox::retry_email | gui: — | web: screens/notifications
ReminderList — Os lembretes com o próximo vencimento e os próximos avisos já… | daemon: notifications/reminders::list | gui: handlers/notifications/notifications, types/protocol | web: screens/notifications, screens/reminder_form
ReminderPreview — As datas dos avisos e o e-mail montado, sem gravar. | daemon: notifications/reminders::preview | gui: types/protocol | web: screens/email_settings, screens/reminder_form
ReminderCalendar — O lembrete como arquivo de calendário (`.ics`). | daemon: notifications/reminders::calendar | gui: handlers/notifications/notifications | web: screens/notifications
ReminderCreate — Cria um lembrete. | daemon: notifications/reminders::create | gui: — | web: screens/reminder_form
ReminderUpdate — Troca o cadastro inteiro do lembrete. | daemon: notifications/reminders::update | gui: — | web: screens/reminder_form
ReminderDelete — Apaga o lembrete e cancela os avisos dele. | daemon: notifications/reminders::delete | gui: — | web: screens/notifications
ReminderMarkHandled — "Resolvido": encerra o vencimento `due_at` e cancela os avisos que… | daemon: notifications/reminders::mark_handled | gui: handlers/notifications/notifications | web: screens/notifications
NotificationTemplateList — Os modelos de e-mail; o primeiro é o padrão, com id vazio. | daemon: notifications/templates::list | gui: types/protocol | web: screens/email_settings, screens/reminder_form
NotificationTemplateSave — Cria (id vazio) ou altera um modelo. | daemon: notifications/templates::save | gui: — | web: screens/email_settings
NotificationTemplateDelete — Recusa um modelo em uso. | daemon: notifications/templates::delete | gui: — | web: screens/email_settings
EmailSettingsGet — O servidor de e-mail (**sem** a senha), os destinatários e o último… | daemon: notifications/email::get | gui: types/protocol | web: screens/email_settings, screens/reminder_form
EmailSettingsSet — Grava o servidor de e-mail. | daemon: notifications/email::set | gui: — | web: screens/email_settings
EmailSettingsTest — Conecta e faz login; com `recipient_id`, manda um e-mail de teste. | daemon: notifications/email::test | gui: — | web: screens/email_settings
EmailSettingsClear — Apaga o servidor de e-mail (destinatários e lembretes ficam). | daemon: notifications/email::clear | gui: types/protocol | web: screens/email_settings
EmailRecipientSave — Cria (id vazio) ou altera um destinatário. | daemon: notifications/email::save_recipient | gui: — | web: screens/email_settings
EmailRecipientDelete — Recusa um destinatário em uso por um lembrete. | daemon: notifications/email::delete_recipient | gui: — | web: screens/email_settings
ServiceBackupList — Os backups de dados de um serviço no S3 e a última operação. | daemon: data_backup/service_backup_list | gui: handlers/services/service_backup | web: screens/service_detail
ServiceBackupNow — Faz o backup dos dados do serviço para o S3 **em segundo plano**… | daemon: data_backup/service_backup_now | gui: — | web: screens/service_detail
ServiceBackupRestore — Restaura um backup do S3 **substituindo** os dados atuais do serviço… | daemon: data_backup/service_backup_restore | gui: — | web: screens/service_detail
ServiceBackupDelete — Apaga um backup do S3. | daemon: data_backup/service_backup_delete | gui: — | web: screens/service_detail
ServiceBackupPolicySet — Grava (ou, com `None`, apaga) a política de backup automático do… | daemon: data_backup/service_backup_policy_set | gui: — | web: screens/service_detail
ServerRecoverStart — **Recuperar este servidor** (passo 1): num servidor **limpo**, traz a… | daemon: data_backup/server_recover::start | gui: — | web: app
ServerRecoverStatus — Em que ponto a recuperação está. | daemon: data_backup/server_recover::status | gui: handlers/settings/recover, handlers/shell/desktop_layout, types/protocol | web: app
ServerRecoverRun — Recuperação (passo 2): restaura os dados e sobe cada serviço na ordem… | daemon: data_backup/server_recover::run | gui: types/protocol | web: app
ServerRecoverCancel — Desiste: esquece a chave de recuperação da memória. | daemon: data_backup/server_recover::cancel | gui: types/protocol | web: app
RecoveryKeyStatus — A chave **pública** de recuperação deste servidor (`[secrets]… | daemon: data_backup/recovery_key_status | gui: handlers/settings/recovery_key, types/protocol | web: app
RecoveryKeyGenerate — **Gera** a chave de recuperação: grava só a pública no `config.toml`… | daemon: data_backup/recovery_key_generate | gui: — | web: app
ServiceImport — Cria UM serviço novo a partir de um pacote, sem sobrescrever nada. | daemon: features/iac/service_import | gui: handlers/shell/explorer_edit | web: screens/service_bundle

## Jobs
JobCreate | daemon: jobs/job_create | gui: handlers/shell/explorer_edit | web: app
JobUpdate | daemon: jobs/job_update | gui: domain/jobs_api, handlers/jobs/job_env_core | web: app, screens/job_env
JobDelete | daemon: jobs/job_delete | gui: domain/jobs_api, handlers/shell/explorer_edit | web: app
JobDescriptionSet — Troca só a descrição do job (`""` apaga), sem reenviar o resto. | daemon: jobs/job_description_set | gui: handlers/jobs/job_screen | web: app
JobRename — Troca só o nome do job, sem reenviar o resto nem mexer no agendamento. | daemon: jobs/job_rename | gui: handlers/shell/explorer_edit | web: app
JobList — Jobs de um único projeto (aba "Jobs" do projeto). | daemon: jobs/job_list | gui: handlers/jobs/job_env_core, handlers/services/detail/detail | web: —
JobListAll — Todos os jobs, de todos os projetos (tela global da sidebar "Jobs"). | daemon: jobs/job_list_all | gui: types/protocol | web: —
JobRunNow — Dispara o job imediatamente, fora do agendamento. | daemon: jobs/job_run_now | gui: domain/jobs_api | web: app
JobRunCancel — Cancela um `job_run` em andamento: mata o processo `docker compose… | daemon: jobs/job_run_cancel | gui: domain/jobs_api | web: app
JobRunHistory | daemon: jobs/job_run_history | gui: handlers/jobs/job_screen | web: app
GetJobLogs | daemon: jobs/get_job_logs | gui: domain/jobs_api | web: app
JobWarmStatus — Fonte única da verdade de "este job está quente?": confere se as… | daemon: jobs/job_warm_status | gui: types/protocol | web: —
JobWarm — Aquece o job (baixa as imagens que faltam e popula o cache de build)… | daemon: jobs/job_warm | gui: domain/jobs_api | web: app
ServiceWarmStatusList — O status de aquecimento (`ServiceWarmStatus`) de todos os serviços… | daemon: runtime/runtime_cleanup::service_warm_status_list | gui: types/protocol | web: —
ServiceWarm — Aquece o serviço: constrói a imagem dele na vaga única da fila, para… | daemon: runtime/runtime_cleanup::service_warm | gui: — | web: app

## Docker cleanup
PruneContainers | daemon: runtime/runtime_prune::prune_containers | gui: domain/runtime_api, types/protocol | web: app
PruneVolumes — `all=true` remove volumes mesmo que não sejam anônimos (equivalente… | daemon: runtime/runtime_prune::prune_volumes | gui: domain/runtime_api | web: app
PruneImages — `all=true` remove toda imagem sem uso, não só as dangling/untagged… | daemon: runtime/runtime_prune::prune_images | gui: domain/runtime_api | web: app
PruneBuildCache | daemon: runtime/runtime_prune::prune_build_cache | gui: domain/runtime_api, types/protocol | web: app
PruneNetworks | daemon: runtime/runtime_prune::prune_networks | gui: domain/runtime_api, types/protocol | web: app

## Limpeza automática
RuntimeCleanupConfigGet | daemon: runtime/runtime_cleanup::get_config | gui: handlers/settings/settings, infra/net/legacy, types/protocol | web: app
RuntimeCleanupConfigSet | daemon: runtime/runtime_cleanup::set_config | gui: infra/net/legacy | web: app
RuntimeCleanupRunNow | daemon: runtime/runtime_cleanup::run_now | gui: infra/net/legacy, types/protocol | web: app
WarmAfterCleanupTargets — Os serviços (com build) e jobs que a limpeza pode aquecer em seguida… | daemon: runtime/runtime_cleanup::warm_targets | gui: handlers/services/detail/detail, handlers/settings/settings, types/protocol | web: app
WarmAfterCleanupChoiceSet — Escolhe se `id` (serviço ou job) é aquecido depois da limpeza. | daemon: runtime/runtime_cleanup::warm_choice_set | gui: handlers/settings/settings | web: app

## Docker inventory
RuntimeImages | daemon: runtime/runtime_inventory::list_images | gui: types/protocol | web: —
RuntimeVolumes | daemon: runtime/runtime_inventory::list_volumes | gui: types/protocol | web: —
RuntimeNetworks | daemon: runtime/runtime_inventory::list_networks | gui: types/protocol | web: —
RuntimeContainers — Todo container do host (rodando + parado), para a sub-aba Containers. | daemon: runtime/runtime_inventory::list_containers | gui: types/protocol | web: —

## Remoção INDIVIDUAL de um recurso Docker
RemoveContainer | daemon: runtime/runtime_remove::remove_container | gui: domain/runtime_api | web: app
RemoveImage | daemon: runtime/runtime_remove::remove_image | gui: domain/runtime_api | web: app
RemoveVolume | daemon: runtime/runtime_remove::remove_volume | gui: domain/runtime_api, handlers/services/volumes | web: app, screens/volumes
VolumeList — A tela **Volumes**: cada volume com o dono, o órfão, o backup e… | daemon: runtime/runtime_inventory::list_volume_info | gui: handlers/services/volumes, types/protocol | web: app, screens/service_detail, screens/volumes
ComposeInsertExternalVolume — Insere no texto de um Compose a declaração `external: true` de um… | daemon: features/service_data/compose_volumes/insert_external_volume | gui: — | web: screens/service_detail
RemoveNetwork | daemon: runtime/runtime_remove::remove_network | gui: domain/runtime_api | web: app
StopAllManaged — Stops every container labeled `rustploy.managed=true`, regardless of… | daemon: runtime/runtime_inventory::stop_all_managed | gui: handlers/services/stop_all, types/protocol | web: app

## Ingress proxy
IngressRoutes — Lê a tabela de rotas do ingress (domínios + portas). | daemon: observability/ingress::routes | gui: types/protocol | web: —
RouteList — As rotas próprias (domínio → caminhos de serviços, redirect, senha)… | daemon: observability/RpResponse::Routes | gui: domain/routes_store, types/protocol | web: screens/ingress
RouteSave — Cria (`id` vazio) ou atualiza uma rota. | daemon: observability/ingress::route_save | gui: domain/routes_store | web: screens/ingress
RouteDelete — Apaga uma rota (o domínio passa a responder 404). | daemon: observability/ingress::route_delete | gui: domain/routes_store | web: screens/ingress
IngressReconcile — Recalcula as rotas a partir dos containers que realmente existem no… | daemon: observability/ingress::reconcile | gui: — | web: —

## Env var backup / restore
EnvBackupList — Lista os snapshots disponíveis (retorna Vec<String> com nomes de… | daemon: settings/env_backup::list | gui: types/protocol | web: —
EnvBackupRestore — Restaura o snapshot com o nome dado (caminho relativo ao backup_dir). | daemon: settings/env_backup::restore | gui: — | web: —

## Infrastructure
Ping | daemon: observability/ping | gui: types/protocol | web: —
DaemonStatus | daemon: observability/daemon_status | gui: handlers/settings/daemon_restart, handlers/shell/connection, types/protocol | web: app
DeployEngineStatus | daemon: deploys/deploy_engine_status | gui: types/protocol | web: —
CheckUpdate — Pergunta ao GitHub se há release mais nova que o daemon. | daemon: observability/check_update | gui: handlers/settings/settings | web: app
ApplyUpdate — Atualiza o daemon para a última release **estável** (a que o… | daemon: observability/apply_update | gui: — | web: app
UpdateStatus — Estado da atualização em curso, ou o resultado da última. | daemon: observability/update_status | gui: handlers/settings/settings, types/protocol | web: app
UpdateRollback — Volta os binários para os do backup da última atualização (o único… | daemon: observability/update_status::rollback | gui: types/protocol | web: app
ApplyAppUpdate — Atualiza o **app desktop** (`rustploy-gui`) desta máquina para o da… | daemon: observability/apply_update::handle_app | gui: types/protocol | web: —

## Git providers
GitProviderList | daemon: git/git_provider_list | gui: handlers/services/detail/detail, handlers/settings/server_settings, handlers/settings/settings, types/protocol | web: app, screens/service_bundle, screens/service_detail
GitProviderCreate | daemon: git/git_provider_create | gui: domain/git_provider | web: app
GitProviderDelete — Remove uma conta git. | daemon: git/git_provider_delete | gui: — | web: app
GitOAuthStart — Returns the Gitea authorization URL for the client to open in a… | daemon: git/git_oauth_start | gui: domain/git_provider | web: app
GitRepoList | daemon: git/git_repo_list | gui: — | web: app, screens/new_service, screens/service_detail
GitBranchList | daemon: git/git_branch_list | gui: — | web: app, screens/new_service, screens/service_detail
GitRepoRefList — Os repositórios em uso por serviços e jobs e se cada um está… | daemon: git/git_repo_refs::list | gui: types/protocol | web: —
GitRepoRefPin — Grava os IDs conferidos. | daemon: git/git_repo_refs::pin | gui: — | web: —

## Wizard "Novo serviço"
WizardCatalog | daemon: services/wizard::catalog | gui: handlers/services/wizard | web: app
WizardCreate | daemon: services/wizard::create | gui: handlers/services/wizard | web: app
Snapshot — Snapshot completo do dashboard como JSON (o mesmo que o SSE… | daemon: (inline em dispatch.rs) | gui: domain/routes_store, handlers/shell/stream, presentation/state_git, types/protocol, types/snapshot | web: app

## Registry OCI embutido
RegistryStatus | daemon: registry/commands::status | gui: types/protocol | web: —
RegistryRepoList | daemon: registry/commands::repo_list | gui: types/protocol | web: —
RegistryTagList | daemon: registry/commands::tag_list | gui: domain/registry_api, handlers/services/detail/registry_picker | web: app, screens/service_detail
RegistryTagDelete — Remove a tag; se outra tag apontar pro mesmo digest (mesmo manifest)… | daemon: registry/commands::tag_delete | gui: domain/registry_api | web: app
RegistryRepoDelete | daemon: registry/commands::repo_delete | gui: domain/registry_api | web: app
RegistryGc — Garbage collection do registry: remove manifests pendurados (sem tag… | daemon: registry/commands::gc | gui: domain/registry_api, types/protocol | web: app
RegistryRetentionSet — Grava a política de retenção de tags (ligar/desligar e quantas… | daemon: registry/commands::retention_set | gui: domain/registry_api | web: app
RegistryTokenCreate — Cria um token de acesso (Basic auth) — `scope` é `"pull"` ou `"push"`. | daemon: registry/commands::token_create | gui: domain/registry_api | web: app
RegistryTokenList | daemon: registry/commands::token_list | gui: domain/registry_api, types/protocol | web: app
RegistryTokenRevoke | daemon: registry/commands::token_revoke | gui: domain/registry_api | web: app
DeployQueuePromote — Move um deploy enfileirado para o início da fila ("furar fila"). | daemon: deploys/deploy_queue_promote | gui: domain/deploy_queue_api | web: app
DeployQueueReorder — Reordena a fila para exatamente a ordem dada (ids de deployment). | daemon: deploys/deploy_queue_reorder | gui: domain/deploy_queue_api | web: app
DeployQueuePause — Pausa (`true`) ou retoma (`false`) a fila global. | daemon: deploys/deploy_queue_pause | gui: domain/deploy_queue_api | web: app

## Rede de servidores
RemoteServerList — Os servidores rustploy remotos cadastrados **neste daemon**, sem… | daemon: remote_network/remote_server::list | gui: domain/remote_network, types/protocol | web: app, screens/network
RemoteServerSave — Cadastra (sem `id`) ou atualiza (com `id`) um servidor remoto. | daemon: remote_network/remote_server::save | gui: domain/remote_network | web: screens/network
RemoteServerDelete — Remove o cadastro. | daemon: remote_network/remote_server::delete | gui: domain/remote_network | web: screens/network
RemoteServerTest — Conecta, confere o token, lê a versão e a chave pública de secrets do… | daemon: remote_network/remote_server::test | gui: domain/remote_network | web: screens/network
RemoteRpc — Executa um `Command` **no servidor remoto**, com o token cadastrado. | daemon: remote_network/remote_rpc | gui: domain/remote_network | web: screens/network
SecretsPublicKey — A chave pública `age` deste daemon (`age1…`), para onde outro daemon… | daemon: remote_network/secret_sealed::public_key | gui: types/protocol | web: —
SecretSealedExport — Decifra um secret aqui e o sela **só** para `recipient_public_key`. | daemon: remote_network/secret_sealed::export | gui: — | web: —
SecretSealedSet — Recebe um envelope selado para a identidade deste daemon e o grava… | daemon: remote_network/secret_sealed::set | gui: — | web: —
RemoteSecretCopy — Copia um secret de um servidor para outro **sem o valor passar por… | daemon: remote_network/remote_secret_copy | gui: handlers/network/remote_links | web: screens/network
RemoteServiceSecretsCopy — Copia para o projeto `project_id` **daqui** todos os secrets que o… | daemon: remote_network/remote_secret_copy::service_secrets | gui: handlers/network/network | web: screens/network
RemoteEnvImportPlan — Prévia do "Importar de outro servidor": as variáveis (com valor) e os… | daemon: remote_network/remote_secret_copy::env_import_plan | gui: types/protocol | web: screens/network
RemoteEnvImport — Traz de `source` para `destination` as variáveis `variables` e os… | daemon: remote_network/remote_secret_copy::env_import | gui: — | web: screens/network
RemoteLinkPlan — O que `RemoteLinkSet` gravaria no serviço local `service_id`… | daemon: remote_network/remote_link::plan | gui: handlers/network/remote_links, types/protocol | web: screens/network
RemoteLinkSet — Grava (ou troca, pelo mesmo serviço remoto) um remote link no serviço… | daemon: remote_network/remote_link::set | gui: handlers/network/remote_links | web: screens/network
RemoteLinkDelete — Tira o remote link para `remote_service_id` do serviço local. | daemon: remote_network/remote_link::delete | gui: handlers/network/remote_links | web: app

## Paridade

- Só GUI (19): InfraAudit, StateGitStatus, JobList, JobListAll, JobWarmStatus, ServiceWarmStatusList, RuntimeImages, RuntimeVolumes, RuntimeNetworks, RuntimeContainers, IngressRoutes, EnvBackupList, Ping, DeployEngineStatus, ApplyAppUpdate, GitRepoRefList, RegistryStatus, RegistryRepoList, SecretsPublicKey
- Só webui (37): EnvironmentList, EnvironmentDestroy, ServiceCreate, GetBuildLogs, ServiceConnectionInfo, MigrationRollback, MigrationDiscard, RegenerateWebhookToken, SetDaemonSettings, StateGitConfigure, StateGitResolve, StateGitDismissRemoval, InfraAuditAllow, ServicePortSuggestions, NotificationEmailRetry, ReminderCreate, ReminderUpdate, ReminderDelete, NotificationTemplateSave, NotificationTemplateDelete, EmailSettingsSet, EmailSettingsTest, EmailRecipientSave, EmailRecipientDelete, ServiceBackupNow, ServiceBackupRestore, ServiceBackupDelete, ServiceBackupPolicySet, ServerRecoverStart, RecoveryKeyGenerate, ServiceWarm, ComposeInsertExternalVolume, ApplyUpdate, GitProviderDelete, GitRepoList, GitBranchList, RemoteEnvImport
- Nem GUI nem webui (15): DeployRollback, RecentDeployments, LogsSubscribe, LogsUnsubscribe, MetricsSubscribe, MetricsUnsubscribe, SharedAccessList, InfraProjectEnv, MigrationGet, SecretGenerate, IngressReconcile, EnvBackupRestore, GitRepoRefPin, SecretSealedExport, SecretSealedSet
