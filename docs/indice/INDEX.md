# Índice do repositório

> Gerado por `make index`; não editar à mão. Sem números de linha:
> ache o arquivo aqui, o símbolo no índice da área e a linha com
> `grep -n "fn nome" <arquivo>`. Leia só o trecho, nunca o arquivo grande inteiro.

## Índices de símbolos por área

- `daemon-domain.md` — daemon: domínio, protocolo e nomes derivados (rustploy-daemon/crates/daemon/src/domain/, rustploy-daemon/crates/daemon/src/protocol/)
- `update-core.md` — update-core — atualização comum ao daemon e ao app (rustploy-shared/update-core/)
- `daemon-api.md` — daemon: API HTTP, web UI, agente MCP e handlers de Command (rustploy-daemon/crates/daemon/src/api/)
- `daemon-deploy.md` — daemon: deploy, jobs, manutenção e ciclo de vida do serviço (rustploy-daemon/crates/daemon/src/features/deploy/, rustploy-daemon/crates/daemon/src/handlers/jobs/, rustploy-daemon/crates/daemon/src/features/maintenance/, rustploy-daemon/crates/daemon/src/handlers/services/)
- `daemon-store.md` — daemon: persistência (store/) (rustploy-daemon/crates/daemon/src/store/)
- `daemon-engine.md` — daemon: motor de containers (engine/) e ingress (proxy, TLS) (rustploy-daemon/crates/daemon/src/engine/, rustploy-daemon/crates/daemon/src/features/ingress/)
- `daemon-registry.md` — daemon: registry embutido e provedores git (rustploy-daemon/crates/daemon/src/features/registry/, rustploy-daemon/crates/daemon/src/features/git_providers/)
- `daemon-features.md` — daemon: bancos, IaC, observabilidade, backup, templates e wizard (rustploy-daemon/crates/daemon/src/features/)
- `webui.md` — webui (HTML + Alpine.js) servida pelo daemon (rustploy-daemon/crates/daemon/webui/)
- `daemon-core.md` — daemon: main, bootstrap, platform (config, eventos, segredos) e o resto (rustploy-daemon/crates/daemon/)
- `gui-handlers.md` — rustploy-gui: handlers Luau (as ações que os .gv disparam) (rustploy-gui/views/scripts/handlers/)
- `gui-scripts.md` — rustploy-gui: demais scripts Luau (estado, rede, formatação, janelas) (rustploy-gui/views/scripts/)
- `gui-views.md` — rustploy-gui: telas e componentes .gv, estilos (rustploy-gui/views/)
- `gui.md` — rustploy-gui (Rust) (rustploy-gui/)
- `ui.md` — rustploy-ui: componentes .gv genéricos (props, slots) que a gui importa como @rustploy-ui/… (rustploy-ui/)
- `importer.md` — importer (rustploy-daemon/crates/importer/)
- `tools.md` — ferramentas do repositório (tools/)
- `comandos.md` — cada `Command`: handler no daemon + quem chama na GUI e na webui, e a paridade

## Documentação de dependências (fora do repo)

`glacier-ui` 0.201.0 (fixada em `rustploy-gui/Cargo.toml`), em `~/.cargo/registry/src/*/glacier-ui-0.201.0/`:
- README.md — tabela de primitivas e atributos de cada uma (`grep -n '^| `nome`'`)
- docs/LINGUAGEM.md — sintaxe do `.gv`: ligações `:attr`, props, expressões, `if`/`each`
- docs/GSS_MODERNO.md — o `.gss`: propriedades, estados (`:hover`, `:focus`), variáveis
- docs/PRIMITIVAS.md — como as primitivas renderizam e o que custa num quadro
- docs/BUILTINS.md — builtins (`badge`, `tabs`…) e quando algo é primitiva
- docs/TEXTO.md — `text` × `prose`: texto rico, links, seleção
- docs/I18N.md — `t("chave")` e os locales
- docs/TROUBLESHOOTING.md — armadilhas conhecidas
- src/widget.rs — o render de cada nó (`NodeType::X =>`) — a fonte quando a doc não basta

## Árvore

### (raiz)
- .gitignore
- .gitmodules
- AGENTS.md — Rustploy — guia do projeto
- CHANGELOG.md — Changelog
- CLAUDE.md — CLAUDE.md
- CONTINUE.md — rustploy-gui — plano de continuação
- GEMINI.md — Rustploy
- Makefile
- README.md — Rustploy
- TODO.md — TODO
- install.ps1
- install.sh
- next2
- next3.md — Plano: o ambiente como espelho da origem
- rust-toolchain.toml
- uninstall.sh

### .claude/
- settings.json

### .claude/skills/entrega-autonoma/
- SKILL.md — Entrega autônoma

### .github/workflows/
- ci.yml
- e2e.yml
- release.yml
- windows-smoke.yml

### .qwen/
- settings.json

### .vscode/
- settings.json

### docs/
- comparacao-dokploy.md — Rustploy × Dokploy: quem tem o quê, e o que falta para alcançar
- conectar-agente-mcp.md — Conectar um agente (Claude Code) ao MCP de um rustploy
- estudo-seguranca-e-desempenho.md — Estudo: segurança, desempenho e economia de recursos (daemon, GUI e glacier-ui)
- explicacao-chaves-de-segredos.md — As chaves do Rustploy, explicadas do zero (e repetidas de propósito)
- ingress-proxy.md — Como funciona o ingress proxy e o zero-downtime deploy
- internal-networking.md — Comunicação interna entre serviços do projeto
- inventario-paridade-telas.md — Inventário de paridade — GUI iced × webui
- licoes-aprendidas.md — Lições aprendidas — erros, causas e soluções
- limites-dos-testes-luau.md — Limites dos testes Luau do rustploy-gui
- plano-abas-variaveis-secrets-vazias.md — Abas Variáveis e Secrets do projeto vazias na GUI
- plano-acao-de-widget-em-componente.md — Botão principal do Deploy sem efeito (ação de widget dentro de componente)
- plano-ajustes-da-recuperacao.md — Plano: ajustes da recuperação de servidor (achados no teste de 2026-11-13)
- plano-ajustes-da-tela-do-job.md — Plano: ajustes da tela do job
- plano-app-store-gravacao-explicita.md — Plano: gravação explícita nos `app_store` (`Stores.x.set { … }`)
- plano-banco-compartilhado-na-tela-do-projeto.md — Banco compartilhado: o lado de quem usa vai para a tela do **projeto**
- plano-banco-compartilhado-nas-duas-pontas.md — Banco compartilhado nas duas pontas: configurar pelo servidor **e** pelo serviço que usa
- plano-campos-de-entrada.md — Campos de entrada do app: colar, copiar, `Tab` e o que a revisão achou
- plano-capturas-en.md — Capturas em inglês para o site en (levantamento)
- plano-completar-viewmodel.md — Plano: completar a migração da rustploy-gui para ViewModel
- plano-convergencia-templates-gui-webui.md — Plano: convergência dos templates (GUI iced ↔ web UI)
- plano-dependencias-e-ajustes-v0.1.152.md — Mapa de dependências, pular serviços no deploy e ajustes de tela
- plano-dependencias-tres-exibicoes.md — Dependências em três exibições: plana, árvore e grafo
- plano-descricao-do-job-e-nome-jobs.md — Descrição do job e o nome "Jobs" na interface
- plano-doze-fatores-e-explorador.md — Doze fatores, horário do servidor, visual novo e arraste em grupo
- plano-entrega-v0.1.143.md — Entrega v0.1.143: Explorador, área de trabalho e rede de servidores
- plano-evolucao-do-backend-grafico.md — Plano (preliminar): tirar o glacier-ui de dentro do iced, sem reescrever o que é difícil
- plano-flags-e-contadores-tipados.md — Flags e contadores com tipo na GUI
- plano-geracao-e-rotacao-de-segredos.md — Geração e rotação de segredos (senha de banco, broker, storage, token JWT, par VAPID)
- plano-glacier-0.170.md — Plano — o rustploy-gui no glacier-ui 0.170
- plano-glacier-0.171.md — Plano — o rustploy-gui no glacier-ui 0.171
- plano-glacier-0.172.md — Plano — o rustploy-gui no glacier-ui 0.172
- plano-glacier-0.173.md — glacier-ui 0.173: a tela principal em arquivo e o `style { }`
- plano-glacier-0.174.md — App no glacier-ui 0.174: `key` nas listas, `match` nas telas, `computed` no Git
- plano-glacier-0.194.md — glacier-ui 0.194: ver um componente sem abrir o app
- plano-glacier-0.201.md — glacier-ui 0.201: só a versão nova do motor
- plano-honeypot.md — Plano: armadilha para robôs e agentes de IA (honeypot)
- plano-importar-env-e-secrets-entre-servidores.md — Importar variáveis e secrets de outro servidor
- plano-infra-gerenciada.md — Plano: infra gerenciada pelo próprio Rustploy (bancos, brokers e armazenamento)
- plano-infra-novo-item-project-id.md — Correção: criar item de Infra falhava na web UI
- plano-ingress-tcp-nodelay.md — Plano: respostas sem o atraso de ~50 ms no ingress (`TCP_NODELAY`)
- plano-jobs-como-servicos.md — Plano: jobs com a mesma interface dos serviços
- plano-mac-fixo-na-troca.md — Plano: o domínio não fica mudo depois de um deploy (mesmo MAC na troca)
- plano-mcp-na-443-e-firewall-automatico.md — Plano: MCP na porta 443 e firewall do Podman sem comando manual
- plano-mvvm-por-area.md — Plano: completar o MVVM da GUI, por área (começando por jobs)
- plano-notificacoes-e-lembretes.md — Plano: notificações, lembretes e e-mail
- plano-porta-tcp-com-https.md — Plano: HTTPS numa porta TCP do host (sem domínio próprio)
- plano-recursos-e-vinculos.md — Plano: vínculos entre serviços (e confirmação em toda ação destrutiva)
- plano-rede-entre-servidores.md — Plano: Rede entre servidores Rustploy
- plano-referencia-de-repo-por-id.md — Plano: referenciar repositórios Git por ID
- plano-roteiro-de-deploy-para-o-agente.md — Plano: o agente orienta como subir um projeto (roteiro de deploy)
- plano-settings-responsivo.md — Settings responsivo: menu vertical na janela larga, abas na estreita
- plano-tela-ingress-em-abas.md — Plano: tela de Ingress em abas, com a coluna TLS das portas TCP
- plano-tipagem-viewmodel-sintaxe.md — Plano: sintaxe estável, tipos de ponta a ponta e ViewModel na GUI
- plano-viewmodel.md — Plano: ViewModel com escopo (glacier-ui + rustploy-gui)
- plano-webui-celular.md — Web UI no celular
- plano-webui-voltar-e-tags.md — Plano: "‹ projeto" leva ao projeto certo e o aviso de tags só sai quando alguém pede
- release.md — Como publicar uma release
- secrets.md — Secrets — Gerenciamento de Credenciais
- services.md
- tls-acme.md — TLS automático via ACME (Let's Encrypt)
- webhooks-exemplos.md — Webhooks: exemplos de requisição e resposta
- webhooks.md — Webhooks de Deploy
- windows-code-signing.md — Assinatura de código no Windows (rustploy-gui)

### docs/arquivo/
- 2026-07-13-remocao-tui-e-registry-fase2.md — 2026-07-13 — Remoção do TUI + Registry Docker embutido (Fase 2)
- api-agente-no-gui.md — A API de agente vive no app, não no daemon
- compressao-gzip-api.md — Compressão gzip da API (daemon → GUI)
- conceitos-tls-csr-acme.md — Conceitos: TLS, Certificados, CSR, CN, SANs, ACME e rcgen
- correcao-persistencia-geometria-janela.md — Correção: a janela não reabria no último tamanho (glacier 0.49.0 → 0.49.1)
- embedded-docker-registry.md — Rustploy — Registry Docker embutido, Fase 3 (integração com o deploy executor)
- empacotamento-styles-e-cross-compile-windows.md — Empacotamento do rustploy-gui: mover styles/ e cross-compile Windows (cargo-xwin)
- env-backup.md — Backup automático de env vars
- estudo-consumo-de-ram.md — Estudo: consumo de RAM (daemon, GUI e glacier-ui)
- example-iced-system-tray.md
- infra-as-code-organizacao-repo.md — Infra-as-Code — Onde versionar os manifestos
- infra-as-code.md — Infra-as-Code — Manifestos YAML declarativos
- luau-modularizacao-pacotes.md — Modularização da camada Luau em pacotes (`fmt/`, `handlers/`, `net/`)
- memoria-threads-e-runtime.md — Memória de threads e runtime async — base teórica
- migracao-http-luau.md — Plano: migrar RWP → HTTP/SSE + lógica de rede em Luau (rustploy.chiquitos.tech)
- migration.md — Migração de Outras Plataformas
- notificacao-so.md — Notificação nativa do SO ao concluir um deploy
- plano-acao-banco-compartilhado.md — Plano de ação: implementar o banco compartilhado (Postgres) e migrar rdo-itemize e gestão
- plano-ambientes-ajustes.md — Ambientes: explicar os botões, comparar por nomes, trazer o que está no ar e destruir
- plano-aquecer-job.md — Aquecer job: saber se o cache existe e deixá-lo pronto antes de rodar
- plano-arquivo-de-recuperacao.md — Plano: arquivo de recuperação (`.rpkit`)
- plano-atritos-do-agente.md — Plano: os atritos que um agente encontrou subindo um projeto do zero
- plano-backend-podman.md — Plano: backend Podman (alternativa ao Docker)
- plano-backup-de-dados-para-s3.md — Backup dos dados dos serviços para S3, com restauração por uma tela de recuperação
- plano-backup-estado-em-git.md — Plano: YAML como fonte da verdade da infra, com git e religamento em ordem
- plano-banco-compartilhado.md — Plano: banco compartilhado entre projetos + migração dos bancos antigos
- plano-cancelamento-de-jobs.md — Cancelamento de `job_run` em andamento
- plano-chave-de-acesso-e-mcp.md — Plano: chave de acesso única + API de agente no daemon (via MCP)
- plano-chave-de-recuperacao.md — Plano: chave de recuperação gerada e baixada pela interface
- plano-colisao-nome-container.md — Plano: colisão de nome de container entre projetos
- plano-copiar-servico-entre-servidores.md — Copiar um serviço de um servidor para outro
- plano-credenciais-cifradas-e-storage.md — Credenciais cifradas por padrão, renomear chaves e o serviço Storage
- plano-dashboard-servicos-em-execucao.md — Plano: dashboard "o que está rodando agora"
- plano-dependencias-e-autostart.md — Dependências entre serviços + auto-restart no boot do daemon
- plano-descricao-do-servico.md — Descrição do serviço: um texto livre que diz para que cada serviço existe
- plano-erro-de-deploy-invisivel.md — Erro de deploy invisível: a causa da falha é gravada, mas nunca chega no log que o usuário lê
- plano-exportar-importar-dados-de-servico.md — Exportar e importar os dados de um serviço
- plano-fila-deploys.md — Plano: fila global de deploys (um por vez), visível e gerenciável
- plano-file-io-luau-e-geometria.md — Plano: I/O de arquivo no Luau + geometria da janela fora do Rust
- plano-indice-de-codigo.md — Plano: índice de código para busca barata
- plano-jobs-na-fila-de-deploy.md — Plano: jobs e deploys na mesma fila (uma coisa por vez)
- plano-jobs-visiveis-na-fila.md — Plano: a execução de um job entra na fila de deploy de verdade
- plano-limites-do-agente-mcp.md — Limites do agente (MCP): o que ele pode editar, e como fechar os buracos
- plano-limpeza-automatica-docker.md — Limpeza automática do Docker: liberar espaço em disco sozinho, todos os dias
- plano-log-de-runtime-persistido.md — Plano: persistir o log de runtime dos containers
- plano-multi-login-clients.md — Plano: login multi-servidor no client iced + login simplificado na webui
- plano-multiplas-portas-tcp.md — Plano: mais de uma porta TCP por serviço
- plano-nome-gravado-rede-e-stack.md — Plano: nome de rede e de stack Compose gravados, não derivados
- plano-nomes-das-variaveis-do-vinculo.md — Plano: escolher o nome de cada variável que o vínculo entrega
- plano-nomes-descritivos.md — Plano: nomes descritivos em toda a base (GUI glacier + webui)
- plano-pre-deploy-gate.md — Pré-deploy gate: rodar um check antes do deploy, e só prosseguir se ele passar
- plano-reforma-gui-glacier-0.102.md — Plano: reforma do `rustploy-gui` sobre o glacier-ui moderno (0.87 → 0.102)
- plano-registry-embutido.md — Registry Docker embutido no rustployd
- plano-releases-ambientes-rotas-volumes.md — Plano: quatro abstrações novas — Release, Ambiente, Rota e Volume
- plano-reordenar-servicos.md — Reordenar os serviços de um projeto
- plano-reorganizacao-daemon-e-shared.md — Plano (preliminar): reorganizar o daemon e o shared
- plano-site-documentacao.md — Plano: site de documentação do Rustploy (SSG, SEO e GEO)
- plano-tray-bandeja-e-ciclo-de-vida.md — Plano — ícone de bandeja e o app que sobrevive à última janela
- plano-unificacao-webhook-api.md — Plano: unificar o webhook na porta da API
- plano-updaters-daemon-e-gui.md — Plano: updaters (daemon e GUI) — um instalador root minúsculo para cada app
- plano-volumes-tela-e-emprestados.md — Volumes: tela própria, "usar volume existente" e volumes emprestados
- plano-webui-janelas-e-polimento.md — Plano: webui com acabamento da GUI, janelas arrastáveis e paridade total
- plano-widgets-glacier-0.68.md — Widgets novos do glacier-ui (0.63 → 0.68): o que dá pra aproveitar no rustploy
- prompt-depurar-infra-com-agente.md — Prompt: depurar a infra pela API de agente
- relatorio-porta-externa-automatica.md — Relatório: URL de conexão externa sem burocracia — porta automática + firewall gerenciado pelo…
- status-2026-05-26.md — Status do Projeto — 26 de maio de 2026

### keys/
- rustploy-update-maquina-2.pub
- rustploy-update.pub

### rustploy-daemon/
- .gitignore
- Cargo.lock
- Cargo.toml
- README.md — Rustploy
- docker-compose.test.yml
- install.sh
- rust-toolchain.toml

### rustploy-daemon/crates/daemon/ → daemon-core.md
- Cargo.toml — Rustploy PaaS daemon — lightweight self-hosted deployment platform
- build.rs — Gera, em tempo de compilação, os assets estáticos da web UI/PWA (`crates/daemon/webui/`, ver…

### rustploy-daemon/crates/daemon/build/ → daemon-core.md
- templates_catalog.rs — Gera, em tempo de compilação, o catálogo estático de templates a partir dos blueprints escritos à…

### rustploy-daemon/crates/daemon/src/ → daemon-core.md
- main.rs — Ponto de entrada do `rustployd`: delega tudo à montagem do sistema em `bootstrap`.

### rustploy-daemon/crates/daemon/src/api/ → daemon-api.md
- dispatch.rs — `dispatch`: o `match` que manda cada `Command` para o seu handler em `handlers/`.
- mod.rs — API do daemon: adaptadores (HTTP, web UI, agente MCP) que traduzem pedidos em chamadas às features.

### rustploy-daemon/crates/daemon/src/api/agent/ → daemon-api.md
- access_key.rs — Token de conexão: o endereço do daemon e o token da API numa string só.
- deploy_guide.md — Roteiro: subir um projeto no rustploy de forma segura e completa
- manual.md — Rustploy — manual do agente
- mcp.rs — Servidor MCP em `POST /mcp` — transporte Streamable HTTP, sempre respondendo `application/json` (o…
- mod.rs — Acesso de agente servido pelo próprio daemon: a chave de acesso, o `POST /api/login`, o manual e o…
- policy.rs — Níveis da chave de **visitante** (docs/arquivo/plano-limites-do-agente-mcp.md, itens 0 e D).
- redigir.rs — Redação de segredos nas respostas que vão para o **agente** (MCP/`rpc`).
- tools.rs — As ferramentas do agente: os caminhos frequentes já resolvidos ("deployou? por quê não?", "qual é o…

### rustploy-daemon/crates/daemon/src/api/handlers/ → daemon-api.md
- 2 arquivos, um arquivo por `Command` (exceto `mod.rs`); o que cada um faz está em `comandos.md` e `daemon-api.md`: mod, state_git

### rustploy-daemon/crates/daemon/src/api/handlers/data_backup/ → daemon-api.md
- backup_destination_clear.rs — `Command::BackupDestinationClear`: apaga o destino gravado (os backups já enviados ficam no S3).
- backup_destination_get.rs — `Command::BackupDestinationGet`: o destino S3 dos backups, sem a chave secreta.
- backup_destination_set.rs — `Command::BackupDestinationSet`: grava o destino S3 (chave secreta cifrada).
- backup_destination_test.rs — `Command::BackupDestinationTest`: grava, lê e apaga um objeto pequeno no S3.
- mod.rs — Handlers do backup de dados para S3: o `dispatch` recebe os `Command` da seção e chama o handler…
- recovery_key_generate.rs — `Command::RecoveryKeyGenerate`: gera a chave de recuperação; a privada sai só nesta resposta…
- recovery_key_status.rs — `Command::RecoveryKeyStatus`: há chave de recuperação e qual é a pública (nunca a privada).
- server_recover.rs — Handlers `Command::ServerRecover*`: recuperar um servidor limpo (git + chave de recuperação + S3).
- service_backup_delete.rs — `Command::ServiceBackupDelete`: apaga um backup do S3.
- service_backup_list.rs — `Command::ServiceBackupList`: os backups de dados de um serviço no S3 e a última operação.
- service_backup_now.rs — `Command::ServiceBackupNow`: começa o backup dos dados do serviço (em segundo plano).
- service_backup_policy_set.rs — `Command::ServiceBackupPolicySet`: grava a política de backup automático do serviço.
- service_backup_restore.rs — `Command::ServiceBackupRestore`: restaura um backup do S3 **substituindo** os dados atuais (em…

### rustploy-daemon/crates/daemon/src/api/handlers/databases/ → daemon-api.md
- infra.rs — `Command::Infra*`: a seção Infra.
- managed_database.rs — `Command::ManagedDatabase{List,Create,Update,Delete}`: databases (com usuário próprio) dentro de um…
- migration.rs — `Command::Migration*`: assistente de migração para banco compartilhado (ver…
- mod.rs — Handlers de databases: o `dispatch` recebe os `Command` da seção e chama o handler certo.
- shared_access.rs — `Command::SharedAccess{List,Grant,Revoke}`: quais projetos alcançam um servidor de banco…

### rustploy-daemon/crates/daemon/src/api/handlers/deploys/ → daemon-api.md
- deploy_abort.rs — `Command::DeployAbort`: aborta um deploy.
- deploy_delete.rs — `Command::DeployDelete`: apaga um deployment terminado e seus logs de build; recusa um em andamento.
- deploy_engine_status.rs — `Command::DeployEngineStatus`: estado da tela Deploy Engine: fila (na ordem da fila), o que está…
- deploy_history.rs — `Command::DeployHistory`: últimos deployments de um serviço, com o `live` velho corrigido por…
- deploy_queue_pause.rs — `Command::DeployQueuePause`: pausa/retoma a fila global de deploys.
- deploy_queue_promote.rs — `Command::DeployQueuePromote`: fura a fila (move um enfileirado para o início).
- deploy_queue_reorder.rs — `Command::DeployQueueReorder`: reordena a fila global (arrastar na GUI).
- deploy_rollback.rs — `Command::DeployRollback`: acha o deploy Live anterior de um serviço (só consulta; não redeploya).
- get_build_logs.rs — `Command::GetBuildLogs`: linhas do log de build de um deployment.
- mod.rs — Handlers de deploys: o `dispatch` recebe os `Command` da seção e chama o handler certo.
- recent_deployments.rs — `Command::RecentDeployments`: deployments recentes de todos os serviços, com o Live velho corrigido…
- reconcile.rs — Corrige deployments marcados Live que já não estão no ar (`fix_stale_live`), sem tocar em serviço…
- releases.rs — `Command::ReleaseList`, `ReleaseDiff` e `ReleaseRollback`.

### rustploy-daemon/crates/daemon/src/api/handlers/git/ → daemon-api.md
- git_branch_list.rs — `Command::GitBranchList`: branches de um repositório num provedor git conectado.
- git_oauth_start.rs — `Command::GitOAuthStart`: monta a URL de autorização OAuth do provedor git e guarda o `state` CSRF.
- git_provider_create.rs — `Command::GitProviderCreate`: conecta um provedor git (Gitea/GitHub) por OAuth ou token pessoal.
- git_provider_delete.rs — `Command::GitProviderDelete`: desconecta (apaga) um provedor git.
- git_provider_list.rs — `Command::GitProviderList`: provedores git conectados, sem os tokens.
- git_repo_list.rs — `Command::GitRepoList`: repositórios de um provedor git, com um refresh OAuth e nova tentativa se o…
- git_repo_refs.rs — `Command::GitRepoRefList` e `Command::GitRepoRefPin`: conferir e gravar o ID dos repositórios que…
- mod.rs — Handlers de git: o `dispatch` recebe os `Command` da seção e chama o handler certo.

### rustploy-daemon/crates/daemon/src/api/handlers/iac/ → daemon-api.md
- mod.rs — `Command`s de IaC (manifesto e pacote de serviço): só roteia para `features::iac`.

### rustploy-daemon/crates/daemon/src/api/handlers/jobs/ → daemon-api.md
- get_job_logs.rs — `Command::GetJobLogs`: linhas do log de uma execução de job.
- job_create.rs — `Command::JobCreate`: cria um job one-shot de um projeto.
- job_delete.rs — `Command::JobDelete`: apaga um job (e o registro de aquecimento dele) e limpa o `pre_deploy_job_id`…
- job_description_set.rs — `Command::JobDescriptionSet`: grava só a descrição do job.
- job_list.rs — `Command::JobList`: jobs (Schedules) de um projeto.
- job_list_all.rs — `Command::JobListAll`: jobs de todos os projetos, com nomes de projeto/serviço resolvidos.
- job_rename.rs — `Command::JobRename`: troca só o nome do job.
- job_run_cancel.rs — `Command::JobRunCancel`: sinaliza o cancelamento de uma execução de job em andamento.
- job_run_history.rs — `Command::JobRunHistory`: últimas execuções de um job.
- job_run_now.rs — `Command::JobRunNow`: dispara uma execução avulsa de um job (`jobs::runner::spawn`).
- job_update.rs — `Command::JobUpdate`: edita um job (compose ou fonte git, serviço principal, env, recorrência…
- job_warm.rs — `Command::JobWarm`: aquece um job (baixa as imagens que faltam e popula o cache de build) sem…
- job_warm_status.rs — `Command::JobWarmStatus`: se as imagens e o cache de build de um job já estão no host — a fonte…
- mod.rs — Handlers de jobs: o `dispatch` recebe os `Command` da seção e chama o handler certo.

### rustploy-daemon/crates/daemon/src/api/handlers/notifications/ → daemon-api.md
- email.rs — `EmailSettings*` e `EmailRecipient*`: o servidor de e-mail e quem recebe.
- inbox.rs — `Notification*`: a caixa de entrada.
- mod.rs — Handlers das notificações, dos lembretes e do e-mail: traduzem o `Command` para…
- reminders.rs — `Reminder*`: o cadastro dos lembretes.
- templates.rs — `NotificationTemplate*`: os modelos de e-mail.

### rustploy-daemon/crates/daemon/src/api/handlers/observability/ → daemon-api.md
- apply_update.rs — `Command::ApplyUpdate`: atualiza o daemon para a última release estável.
- check_update.rs — `Command::CheckUpdate`: há release mais nova que este daemon? Só consulta, nunca instala.
- daemon_status.rs — `Command::DaemonStatus`: versão, uptime e contagem de serviços rodando/total.
- ingress.rs — Leitura e conserto da tabela de rotas do ingress proxy.
- logs_executions.rs — `Command::LogsExecutions` e `Command::LogsExecutionDelete`: as execuções (um container = uma…
- logs_get.rs — `Command::LogsGet`: últimas linhas de log de um serviço, do container ou (Compose) via `docker…
- logs_history.rs — `Command::LogsHistory`: o log de runtime **persistido** do serviço (sobrevive à troca de container…
- mod.rs — Handlers de observability: o `dispatch` recebe os `Command` da seção e chama o handler certo.
- ping.rs — `Command::Ping`: responde `Pong` com o uptime.
- update_status.rs — `Command::UpdateStatus`: o passo da atualização em curso, ou o resultado da última.

### rustploy-daemon/crates/daemon/src/api/handlers/projects/ → daemon-api.md
- environments.rs — `Command::EnvironmentCreate`, `EnvironmentList`, `EnvironmentCompare`, `EnvironmentPromote` e…
- mod.rs — Handlers de projects: o `dispatch` recebe os `Command` da seção e chama o handler certo.
- project_create.rs — `Command::ProjectCreate`: cria um projeto.
- project_delete.rs — `Command::ProjectDelete`: apaga um projeto; recusa se ainda tiver serviços ou jobs.
- project_env_set.rs — `Command::ProjectEnvSet`: substitui as env vars (e comentários) de nível de projeto.
- project_list.rs — `Command::ProjectList`: todos os projetos.
- project_services_reorder.rs — `Command::ProjectServicesReorder`: ordem de exibição dos serviços de um projeto.
- project_update.rs — `Command::ProjectUpdate`: renomeia/redescreve um projeto.

### rustploy-daemon/crates/daemon/src/api/handlers/registry/ → daemon-api.md
- commands.rs — Sub-aba Runtime > Registry: navegação (repositórios/tags), delete e GC do registry OCI embutido…
- mod.rs — Handlers de registry: o `dispatch` recebe os `Command` da seção e chama o handler certo.

### rustploy-daemon/crates/daemon/src/api/handlers/remote_network/ → daemon-api.md
- integration_tests.rs — Dois daemons de verdade em `127.0.0.1` (sem Docker): o caso de aceitação do plano — a chave de…
- mod.rs — Handlers da rede de servidores (`RemoteServer*`, `RemoteRpc`, `RemoteSecretCopy`, `RemoteLink*` e…
- remote_link.rs — `RemoteLinkPlan`, `RemoteLinkSet` e `RemoteLinkDelete`: o remote link de um serviço local.
- remote_rpc.rs — `Command::RemoteRpc`: um `Command` da lista permitida executado num servidor remoto, com o token…
- remote_secret_copy.rs — `Command::RemoteSecretCopy`: o único comando de alto nível que a GUI, a webui e o agente usam para…
- remote_server.rs — `RemoteServerList`, `RemoteServerSave`, `RemoteServerDelete` e `RemoteServerTest`.
- secret_sealed.rs — Os comandos internos da cópia de secret entre servidores: `SecretsPublicKey`, `SecretSealedExport`…

### rustploy-daemon/crates/daemon/src/api/handlers/runtime/ → daemon-api.md
- mod.rs — Handlers de runtime: o `dispatch` recebe os `Command` da seção e chama o handler certo.
- runtime_cleanup.rs — `Command::RuntimeCleanupConfig*` e `RuntimeCleanupRunNow`: config e disparo manual da limpeza…
- runtime_inventory.rs — Docker-wide inventory for the Runtime tab: every image/volume/network on the host (not just…
- runtime_prune.rs — `Command::Prune*`: limpeza manual de containers, volumes, imagens, build cache e redes; a lógica…
- runtime_remove.rs — Remoção INDIVIDUAL de um recurso Docker (o par por-item dos `runtime_prune`): um container, imagem…

### rustploy-daemon/crates/daemon/src/api/handlers/secrets/ → daemon-api.md
- env_key_rename.rs — `Command::EnvKeyRename`: renomeia a chave de uma env (projeto ou serviço) mantendo o valor.
- env_value_set.rs — `Command::EnvValueSet`: troca só o valor de uma env (projeto ou serviço), na mesma posição.
- infra_audit.rs — `Command::InfraAudit`: o que está em claro no estado de infra (sem os valores).
- infra_download.rs — `Command::InfraDownload`: a infra como os arquivos que o `state_git` grava no repositório.
- mod.rs — Handlers de secrets: o `dispatch` recebe os `Command` da seção e chama o handler certo.
- secret_delete.rs — `Command::SecretDelete`: apaga um secret (do projeto, ou de um serviço).
- secret_generate.rs — `Command::SecretGenerate`: sorteia e grava um secret cifrado sem que o valor saia do daemon.
- secret_list.rs — `Command::SecretList`: nomes (nunca valores) dos secrets de um projeto, ou de um serviço.
- secret_move.rs — `Command::SecretMove`: mover entre env e secret, ou entre escopos (R5 do plano).
- secret_rename.rs — `Command::SecretRename`: renomeia um secret e reaponta as envs que o referenciam.
- secret_reveal.rs — `Command::SecretReveal`: o valor de um secret ("ver valor").
- secret_set.rs — `Command::SecretSet`: cria/sobrescreve um secret cifrado (do projeto, ou de um serviço).

### rustploy-daemon/crates/daemon/src/api/handlers/services/ → daemon-api.md
- get_webhook_url.rs — `Command::GetWebhookUrl`: URL de webhook de deploy de um serviço; `build_url` monta…
- mod.rs — Handlers de services: o `dispatch` recebe os `Command` da seção e chama o handler certo.
- regenerate_webhook_token.rs — `Command::RegenerateWebhookToken`: gera um token novo de webhook para o serviço e devolve a URL…
- service_archive_upload.rs — Upload de `.zip` para serviço com fonte Archive: valida o tamanho e extrai com proteção contra path…
- service_connection_info.rs — `Command::ServiceConnectionInfo`: host e connection string internos de um serviço (ver…
- service_get.rs — `Command::ServiceGet`: um serviço pelo id.
- service_list.rs — `Command::ServiceList`: serviços de um projeto.
- service_reload.rs — `Command::ServiceReload`: reinicia o container live de um serviço (stop gracioso + start) sem…
- wizard.rs — Wizard "Novo serviço" server-side: catálogos (`WizardCatalog`) e criação (`WizardCreate`).

### rustploy-daemon/crates/daemon/src/api/handlers/settings/ → daemon-api.md
- env_backup.rs — `Command::EnvBackupList`/`EnvBackupRestore`: lista e restaura snapshots de env vars…
- get_daemon_settings.rs — `Command::GetDaemonSettings`: e-mail ACME, domínio do registry e a URL pública derivada de `[api]`.
- mod.rs — Handlers de settings: o `dispatch` recebe os `Command` da seção e chama o handler certo.
- set_daemon_settings.rs — `Command::SetDaemonSettings`: grava e-mail ACME e domínio do registry, ligando/desligando ACME e a…

### rustploy-daemon/crates/daemon/src/api/http/ → daemon-api.md
- dashboard.rs — O painel "Em execução" (`dashboard` no snapshot): só os projetos que têm serviço rodando e, dentro…
- mcp_route_tests.rs — O `/mcp` pela porta HTTPS do ingress, com TLS e API de verdade (sem Docker).
- mod.rs — HTTP/JSON + SSE control API — the daemon's remote administrative channel.
- public_routes.rs — Rotas HTTP **públicas** (sem Bearer): o webhook de deploy e o callback OAuth do Gitea.
- snapshot.rs — O snapshot do painel (o `kind:"snapshot"` do SSE `/api/events` e o `Command::Snapshot`): calculado…

### rustploy-daemon/crates/daemon/src/api/web_ui/ → daemon-api.md
- headless_tests.rs — Testes da web UI num Chrome sem cabeça (exigem `google-chrome` instalado): login, telas, janelas e…
- mod.rs — Servidor de estáticos da web UI/PWA (`crates/daemon/webui/`) — alternativa ao client iced…

### rustploy-daemon/crates/daemon/src/bin/ → daemon-core.md
- rustploy-cli.rs — `rustploy-cli`: ferramentas de linha de comando do servidor.
- rustployd-fw.rs — `rustployd-fw` — helper privilegiado de firewall do rustploy.

### rustploy-daemon/crates/daemon/src/bin/rustploy_cli/ → daemon-core.md
- repos.rs — `rustploy-cli repos check|fix`: troca a referência dos repositórios em uso, de nome para ID.

### rustploy-daemon/crates/daemon/src/bin/rustployd-update/ → daemon-core.md
- main.rs — `rustployd-update` — o helper root que instala pacotes **assinados** do rustploy.
- protocol.rs — O protocolo do socket: uma linha JSON por pedido, uma de resposta.

### rustploy-daemon/crates/daemon/src/bootstrap/ → daemon-core.md
- config.rs — Resolução de diretórios (banco, chave age) com fallback para o home e inicialização do log.
- listeners.rs — Listeners do daemon: registry OCI embutido (storage e rota), proxy de ingress e API HTTP.
- mod.rs — Montagem do `rustployd`: config e diretórios, banco, Docker, ingress, `AppState`, recuperação de…
- state.rs — Estado compartilhado do daemon (`AppState`) e os caches do inventário Docker.
- workers.rs — Tarefas de fundo do daemon: backup de env, métricas, logs, GC do registry, watchdog, agendadores…

### rustploy-daemon/crates/daemon/src/domain/ → daemon-domain.md
- audit.rs — Auditoria de valores em claro no estado de infra (plano…
- data_backup.rs — Backup dos dados dos serviços para um S3.
- database.rs
- dependency_graph.rs — Quem depende de quem: a resposta de `Command::DependencyGraph`.
- deployment.rs
- env.rs
- environment.rs — **Ambiente**: o mesmo projeto, outra instância (homologação, preview…).
- git.rs
- infra.rs — Seção **Infra**: bancos, brokers e armazenamentos que o servidor oferece aos projetos.
- ingress.rs
- job.rs
- metrics.rs
- mod.rs — Modelos de domínio: projeto, serviço e suas fontes, deployment, jobs, bancos, registry e inventário…
- naming.rs — Nomes derivados de um projeto ou serviço: containers, redes, stacks Compose e aliases DNS.
- notification.rs — Notificações, lembretes com data e o e-mail que os leva.
- project.rs
- registry.rs
- release.rs — **Release**: o que rodou num deploy que chegou a Live — a imagem fixada e a configuração congelada…
- remote_network.rs — **Rede de servidores**: outros daemons rustploy que este conhece e controla, e o **remote link**…
- route.rs — **Rota**: o que o proxy faz com um domínio, fora do serviço.
- runtime_inventory.rs
- service.rs
- service_bundle.rs
- service_data.rs — Dados de um serviço (volumes) que podem ser exportados e importados.
- source.rs
- state_git.rs — Sincronização do estado de infra com um repositório git (plano…
- update.rs — Verificação de versão: o que o daemon responde a `Command::CheckUpdate`.
- wizard.rs

### rustploy-daemon/crates/daemon/src/engine/ → daemon-engine.md
- images.rs — Imagens: pull (com credenciais) e build a partir de um contexto empacotado em tar, com progresso no…
- inventory_cache.rs — Cache do inventário do host (imagens, volumes, redes), que é lento de consultar.
- mod.rs — Cliente Docker (`DockerClient`, via bollard) e os submódulos por recurso.
- networks.rs — Rede Docker por projeto: nome e criação sob demanda.

### rustploy-daemon/crates/daemon/src/engine/compose/ → daemon-engine.md
- down.rs — `compose down` de uma stack.
- jobs.rs — Execução de jobs one-shot via compose: arquivos, imagens, aquecimento e cancelamento.
- logs.rs — Leitura e limpeza da saída do compose, linha a linha, para o log do job/deploy.
- mod.rs — Serviços e jobs Docker Compose: `up` de stack com a rede do projeto injetada, execução one-shot de…
- up.rs — `compose up` de uma stack de serviço: login no registry, rede do projeto e volumes externos.

### rustploy-daemon/crates/daemon/src/engine/containers/ → daemon-engine.md
- inspect.rs — Inspeção de um container: IP, logs e metadados.
- lifecycle.rs — Ciclo de vida de um container: criar o staging, start, stop, rename, remover e alias de rede.
- mod.rs — Containers de serviços Application: nomes (live, staging, réplicas, legado), busca por label…
- naming.rs — Nomes dos containers de serviços Application: live, staging, réplicas e o formato legado.
- query.rs — Busca de containers por label, nome e prefixo, e o índice dos gerenciados.

### rustploy-daemon/crates/daemon/src/features/ → daemon-features.md
- dependency_graph.rs — Monta o mapa de dependências (`Command::DependencyGraph`): só lê o estado, e nenhum valor de…
- environments.rs — **Ambientes** (homologação, preview…): criar a partir de um projeto, comparar com a origem e…
- infra.rs — Seção **Infra**.
- infra_resources.rs — Recursos dentro de um item de infra além de database: vhost (RabbitMQ) e bucket (S3).
- mod.rs — Um diretório por assunto de produto; a camada `api` só adapta pedidos para estas funcionalidades.
- wizard.rs — Lógica do wizard "Novo serviço" (Application / Database / Broker / Storage / Compose /Template)…

### rustploy-daemon/crates/daemon/src/features/backup/ → daemon-features.md
- mod.rs — Backup periódico das env vars de projetos e serviços em snapshots JSON, com listagem, restauração e…

### rustploy-daemon/crates/daemon/src/features/data_backup/ → daemon-features.md
- destination.rs — O destino S3 dos backups.
- mod.rs — Backup dos **dados** dos serviços (volumes e bancos) para um S3.
- policy.rs — A política de backup automático de cada serviço e a conta de "está na hora?"…
- recover.rs — **Recuperar este servidor** (`docs/arquivo/plano-backup-de-dados-para-s3.md`, Fase 4): num servidor…
- recovery_kit.rs — Arquivo de recuperação (`.rpkit`): a chave privada de recuperação junto com o que a tela Recuperar…
- scheduler.rs — O agendador dos backups automáticos (`docs/arquivo/plano-backup-de-dados-para-s3.md`, Fase 3): a…
- service_backup.rs — Backup dos dados de **um serviço** para o S3 e a restauração a partir dele…

### rustploy-daemon/crates/daemon/src/features/databases/ → daemon-features.md
- context.rs — O que a migração de banco precisa do resto do daemon.
- env_switch.rs — Troca de uma env var de conexão (`DATABASE_URL`…) num projeto, com o valor antigo guardado para…
- managed_view.rs — Visão de um banco gerenciado: monta a connection URL como o projeto consumidor a enxerga.
- migration.rs — Assistente de migração: banco antigo (serviço Compose do projeto) → database gerenciado de um…
- mod.rs — Bancos de dados gerenciados: assistente de migração, acesso compartilhado e troca de variável de…
- shared_db.rs — Provisionamento de database + usuário dentro de um servidor de banco compartilhado, por motor, via…

### rustploy-daemon/crates/daemon/src/features/deploy/ → daemon-deploy.md
- autostart.rs — Orquestrador de **subida em ordem**: religa serviços respeitando as dependências.
- context.rs — O que o motor de deploy (fila, executor, start, stop) precisa do resto do daemon.
- deps.rs — Grafo de dependências entre serviços: ordenação em **ondas**, detecção de ciclo e validação.
- env_resolve.rs — Resolução de env vars com secrets decifradas — extraído de `DeployExecutor::resolve_env` pra ser…
- git.rs — Clone de repositório git para build, com progresso, credenciais de provedor conectado ou secret, e…
- mod.rs — Motor de deploy: fila global, executor, recuperação no boot, clone git e resolução de env vars.
- queue.rs — Fila **global** de deploys: no máximo um deploy rodando por vez no daemon.
- queue_state.rs — O que a fila de deploys guarda no banco para sobreviver a um restart: a pausa e as dependências dos…
- recovery.rs — Recuperação no boot: aborta deploys interrompidos, reconcilia status com o Docker e restaura as…
- release.rs — Releases fora do executor: a lista com o estado de cada uma (é a atual? a imagem ainda existe?) e o…
- shared_net.rs — Servidor de banco compartilhado: conecta o container dele às redes dos projetos autorizados, sob o…
- start.rs — Iniciar um deploy (`Command::DeployStart`): valida a fonte do serviço, cria o deployment e o…
- stop.rs — Parar um serviço (`Command::ServiceStop`): para um serviço (todas as réplicas live, ou a stack…
- tree.rs — Deploy com a árvore de dependências (`Command::DeployWithDependencies` e `Command::ProjectDeploy`).

### rustploy-daemon/crates/daemon/src/features/deploy/executor/ → daemon-deploy.md
- compose_flow.rs — Caminho Compose: `compose up` da stack e espera do healthcheck.
- drain.rs — Estágio `Draining`: espera as conexões do container antigo terminarem.
- healthcheck.rs — Estágio de healthcheck: espera o staging (ou a stack Compose) ficar saudável.
- mod.rs — `DeployExecutor`: roda um deployment pela máquina de estados (clone/pull/build, staging…
- promote.rs — Estágios de promoção: troca do tráfego para o container novo e promoção a live.
- provision.rs — Recursos dos vínculos (`ServiceLink::resource`): no deploy do consumidor, antes dos pré-deploy…
- release.rs — Releases no executor: gravar a release quando o deploy chega a Live e, num deploy que é um "voltar…
- resolve.rs — Estágios iniciais: rede do projeto, pré-deploy checks e escolha do caminho pela fonte do serviço.
- rollback.rs — Estágio `RollingBack`: remove o staging e restaura o estado anterior, guardando a causa.
- source.rs — Estágios de obtenção da imagem: pull do registry, clone do Git e build.
- staging.rs — Estágio `Staging`: sobe o container novo ao lado do live.
- state_machine.rs — Máquina de estados do deploy: o laço `execute` e o despacho de cada `DeployState` para o seu…
- tests.rs

### rustploy-daemon/crates/daemon/src/features/git_providers/ → daemon-registry.md
- gitea.rs — Minimal Gitea API client: OAuth2 token exchange/refresh plus the few REST endpoints the UI needs…
- github.rs — Minimal GitHub API client: OAuth2 token exchange/refresh plus the few REST endpoints the UI needs…
- mod.rs — Clients for hosted Git providers.
- repo_monitor.rs — Conferência periódica dos repositórios em uso: grava o ID de quem ainda está só por URL, acompanha…
- repo_monitor_tests.rs
- repo_ref.rs — Referência forte a um repositório: o **ID** no provedor, e não o nome.
- repo_ref_tests.rs

### rustploy-daemon/crates/daemon/src/features/iac/ → daemon-features.md
- context.rs — O que o manifesto e o pacote de serviço (export/import) precisam do resto do daemon.
- manifest.rs — Infra-as-Code: structs do manifesto declarativo (`rustploy.yml`).
- mod.rs — Infraestrutura como código: manifesto de projeto/servidor e pacote de serviço (export/import).
- service_bundle.rs — Pacote de serviço: UM serviço (mais as variáveis do projeto que o usuário escolheu levar) num…
- service_export.rs — `Command::ServiceExportPlan` e `Command::ServiceExport`: o lado de cá de copiar um serviço para…
- service_import.rs — `Command::ServiceImport`: cria UM serviço novo a partir de um…

### rustploy-daemon/crates/daemon/src/features/ingress/ → daemon-engine.md
- api_route.rs — O `/mcp` da API na porta HTTPS do ingress.
- external_ports.rs — Alocação automática de portas externas (`ServiceSpec.tcp_ports`, e o `host_port` legado).
- firewall.rs — Cliente do helper privilegiado de firewall (`rustployd-fw`).
- mod.rs — Ingress: proxy reverso HTTP/HTTPS embutido, tabela de rotas e TLS/ACME.
- port_suggestions.rs — Sugestões de porta do container para as portas TCP de um serviço…
- proxy.rs — Proxy reverso HTTP/1.1 embutido, construído sobre hyper.
- router.rs — Tabela de rotas do ingress (domínio → backends, porta → backends) com round-robin, lida sem lock…
- routes.rs — Rotas próprias (`domain::Route`): gravar no estado de infra, apagar, listar sem a senha e compilar…
- tls.rs — Certificados TLS: resolução por SNI, emissão e renovação ACME (Let's Encrypt) e os desafios HTTP-01.

### rustploy-daemon/crates/daemon/src/features/ingress/honeypot/ → daemon-engine.md
- game.rs — O jogo da armadilha: Tetris por texto, uma peça por requisição, que "revela" uma chave falsa.
- mod.rs — Armadilha para robôs e agentes de IA que varrem os sites atrás de credenciais (`[honeypot]`).
- paths.rs — Quais endereços são isca, e com que prêmio.
- tests.rs — A armadilha pelo proxy de verdade: o que ela pega e, principalmente, o que ela deixa em paz.

### rustploy-daemon/crates/daemon/src/features/jobs/ → daemon-features.md
- context.rs — O que os jobs (runner, agendador, aquecimento) precisam do resto do daemon.
- mod.rs — Jobs one-shot (Schedules): execução (`runner`) e agendamento (`scheduler`).
- runner.rs — Execução de um `Job` (tarefa one-shot via docker-compose): resolve rede + env vars do serviço…
- scheduler.rs — Ticker de agendamento dos jobs one-shot — mesmo formato de `metrics.rs`/`env_backup.rs`…
- source.rs — Checkout do repositório de um job git-sourced, compartilhado pela execução (`runner`) e pelo…
- warm.rs — Aquecimento de jobs: deixar no host as imagens e o cache de build que um job usa, para a próxima…

### rustploy-daemon/crates/daemon/src/features/maintenance/ → daemon-deploy.md
- context.rs — O que a limpeza do Docker precisa do resto do daemon.
- mod.rs — Limpeza automática (agendada) de recursos Docker não usados — ver…
- prune.rs — Limpeza de containers, volumes, imagens, build cache e redes do Docker: o miolo que o botão manual…
- run.rs — Execução de uma limpeza (agendada ou "Executar agora"): roda os recursos marcados em…
- scheduler.rs — Ticker que verifica se a limpeza automática de Docker está devida — mesmo idioma de…
- service_warm.rs — Aquecimento de serviços: deixar no host o cache de build da imagem de um serviço com fonte Git ou…
- warm_targets.rs — Quem a limpeza aquece em seguida: a lista de serviços (com build) e jobs, com a escolha de cada um.

### rustploy-daemon/crates/daemon/src/features/notifications/ → daemon-features.md
- calendar.rs — O lembrete como arquivo de calendário (`.ics`).
- certificates.rs — Aviso de certificado TLS que não se renovou.
- context.rs — O que as notificações precisam do resto do daemon.
- delivery.rs — O carteiro: envia os e-mails da fila, um por destinatário, para um endereço errado não derrubar os…
- email_check.rs — O teste automático do e-mail: descobre hoje que a senha mudou, e não em novembro, quando o aviso…
- email_settings.rs — O servidor de e-mail e os destinatários.
- mod.rs — Notificações: lembretes com data, avisos do próprio servidor e o e-mail que os leva.
- reminders.rs — Cadastro dos lembretes: criar, editar, apagar, "Resolvido" e a prévia.
- scheduler.rs — O laço das notificações: a cada 30 segundos vê os lembretes, o teste do e-mail e a fila.
- template.rs — Monta o e-mail a partir de um modelo com `{{variavel}}`.
- templates.rs — Cadastro dos modelos de e-mail.
- tests.rs — O caminho inteiro sem rede de verdade e sem esperar 11 meses: o "agora" é passado a cada passo e o…

### rustploy-daemon/crates/daemon/src/features/observability/ → daemon-features.md
- container_logs.rs — Streaming dos logs dos containers gerenciados para o event bus, reconectando e encerrando streams…
- context.rs — O que o watchdog precisa do resto do daemon.
- metrics.rs — Coleta periódica de métricas de CPU/memória/disco do host e por container, publicadas no event bus.
- mod.rs — Observabilidade: watchdog dos serviços, métricas do host e transmissão de logs de container.
- watchdog.rs — Watchdog dos serviços no ar: checa se o container roda e passa no healthcheck, reinicia com limite…

### rustploy-daemon/crates/daemon/src/features/registry/ → daemon-registry.md
- auth.rs — Basic auth do registry OCI embutido — checada em TODA rota (inclusive `GET /v2/`), sem bypass mesmo…
- error.rs — Envelope de erro da OCI Distribution Spec: `{"errors":[{"code","message","detail"}]}`, sempre com o…
- gc.rs — Garbage collection do registry: libera do disco o que nenhuma tag alcança.
- http.rs — Rotas HTTP da OCI Distribution API v2 — dispatch manual (hyper cru não tem router)…
- internal_token.rs — Token interno usado pelo próprio deploy executor pra puxar imagens do registry embutido, sem ação…
- mod.rs — Registry Docker OCI Distribution API v2 embutido — push/pull, GC e Basic auth por token.
- name.rs — Validação de `<name>`, `<reference>` (tag) e `<digest>` da OCI Distribution Spec — implementada…
- push_deploy.rs — Push-to-deploy: cada tag publicada no registry embutido redeploya os serviços que apontam para ela…
- retention.rs — Retenção de tags do registry embutido: antes de cada GC, apaga as tags mais antigas de cada…
- storage.rs — CAS (content-addressable store) do registry: blobs em disco, sessões de upload em memória com hash…

### rustploy-daemon/crates/daemon/src/features/remote_network/ → daemon-features.md
- allowlist.rs — O que pode atravessar um `RemoteRpc`.
- client.rs — O cliente daemon → daemon: `POST /api/rpc` de outro rustploy, com o token dele.
- env_import.rs — "Importar de outro servidor" (`RemoteEnvImportPlan` / `RemoteEnvImport`): as variáveis e os secrets…
- links.rs — Remote links: os endereços que um serviço remoto oferece, a prévia do que o link entrega e as…
- mod.rs — **Rede de servidores**: este daemon conhece outros rustploy (cadastro cifrado em `remotes.yml`)…
- registry.rs — O cadastro dos servidores remotos (`remotes.yml`): salvar, testar, remover e abrir um cliente.
- secret_transfer.rs — `RemoteSecretCopy`: um secret de um servidor para outro **sem o valor passar por cliente nenhum**.
- service_secrets.rs — `RemoteServiceSecretsCopy`: o "Exportar para cá" leva junto os secrets que o serviço remoto usa.

### rustploy-daemon/crates/daemon/src/features/service_data/ → daemon-features.md
- compose_volumes.rs — O que um arquivo Compose diz sobre volumes: quais a stack monta, onde, e quais são **externos**…
- database.rs — Dump lógico de banco (Postgres, MySQL/MariaDB, MongoDB), feito **dentro do container do próprio…
- hot_postgres.rs — Cópia **no ar** do volume de um Postgres compartilhado (`pg_basebackup`).
- mod.rs — Exportar e importar os **dados** de um serviço (volumes).
- pack.rs — O pacote `.rpdata`: um tar aberto com `manifest.json` **primeiro**, depois `parts/<arquivo>`, um…
- parts.rs — Quais volumes pertencem a um serviço.
- stream.rs — Roda um comando do motor ligando o stdin/stdout a **arquivos por cópia explícita** (pipes), em vez…
- transfer.rs — Mover os bytes: tirar o tar de cada volume (exportar) e devolvê-los (importar), com rede de…

### rustploy-daemon/crates/daemon/src/features/services/ → daemon-features.md
- context.rs — O que criar, atualizar e remover um serviço precisam do resto do daemon.
- create.rs — `Command::ServiceCreate`: cria um serviço, alocando a porta externa automática e liberando-a no…
- delete.rs — `Command::ServiceDelete`: para e REMOVE os containers do serviço (ou a stack Compose), apaga o…
- description.rs — `Command::ServiceDescriptionSet`: grava só a descrição do serviço, sem reenviar o spec.
- links.rs — Validação dos **vínculos** de um spec que vai ser gravado (`ServiceSpec::links`).
- mod.rs — Ciclo de vida de um serviço: criar, atualizar (com a sincronização do firewall) e remover.
- update.rs — `Command::ServiceUpdate`: grava um ServiceSpec novo (porta externa, TLS dos domínios, firewall) sem…
- volumes.rs — Montar e desmontar volumes de um serviço Application (`ServiceVolumeAttach`/`Detach`): o jeito de…

### rustploy-daemon/crates/daemon/src/features/state_git/ → daemon-features.md
- git.rs — Invólucro fino do binário `git` do sistema (decisão da R9.0: nada de `git2`/`reqwest`).
- mod.rs — Sincronização do estado de infra com um repositório git (Fase 6 do plano…

### rustploy-daemon/crates/daemon/src/features/templates/ → daemon-features.md
- mod.rs — Catálogo de templates de aplicações (formato Dokploy), lido dos blueprints em…

### rustploy-daemon/crates/daemon/src/features/update/ → daemon-features.md
- apply.rs — `ApplyUpdate`: baixa o pacote assinado e o entrega ao helper root `rustployd-update`.
- checker.rs — `UpdateChecker`: compara a versão do daemon com a última release, com cache.
- github_release.rs — A última release estável de um repositório do GitHub (`GET /repos/{repo}/releases/latest`).
- mod.rs — Verificação de versão: pergunta ao GitHub qual é a última release e compara com a do daemon.

### rustploy-daemon/crates/daemon/src/platform/ → daemon-core.md
- age_format.rs — O formato `ENC[age:<base64>]` dos segredos, **sem nenhuma dependência do daemon** (nada de banco…
- config.rs — Configuração do daemon (`config.toml`): structs de cada seção com defaults e o singleton `CONFIG`.
- connection.rs — Connection string de banco/broker, montada num lugar só.
- env_validation.rs — Validação das env vars gravadas por serviço, projeto e job: nome válido e sem chave repetida.
- errors.rs — Mensagens de erro amigáveis para o usuário.
- event_bus.rs — Bus de eventos em memória (broadcast): o que alimenta o SSE `/api/events` dos clientes.
- health.rs — Checagens de saúde HTTP e TCP usadas pelo healthcheck do deploy e pelo watchdog.
- https_client.rs — Cliente HTTPS de saída mínimo: um GET, hyper cru sobre `tokio-rustls`.
- log_sink.rs — Destino das linhas de log de build/job: o motor de containers escreve aqui sem saber que existe…
- log_store.rs — Armazenamento do **log de runtime** dos containers (plano…
- mod.rs — Infraestrutura transversal (barramento de eventos, segredos, health checks), sem regra de negócio.
- s3.rs — Cliente S3 mínimo, em hyper cru (o daemon não usa `reqwest`), para o backup dos dados dos serviços…
- secrets.rs — `SecretsManager`: cifra e decifra os segredos do daemon.
- shutdown.rs — Encerramento gracioso: no SIGTERM os listeners param de aceitar, as conexões HTTP terminam o pedido…
- smtp.rs — Envio de e-mail por SMTP (crate `lettre`) e a tradução dos erros para algo que uma pessoa resolve.
- ttl_cache.rs — Cache de um valor só, com TTL, que junta chamadas concorrentes numa só ida à fonte lenta.

### rustploy-daemon/crates/daemon/src/protocol/ → daemon-domain.md
- command.rs — `Command`: tudo o que o cliente pede ao daemon.
- event.rs — `Event`: o que o SSE entrega ao cliente.
- legacy.rs — Os nomes `Docker*` de antes de a seção virar **Runtime**: clientes já instalados e agentes…
- logs.rs — Linhas de log: stream de origem e entradas de container/build.
- luau_types.rs — Os tipos Luau da API (`rustploy-gui/views/scripts/types/protocol.luau`), gerados do esquema JSON…
- mod.rs — Protocolo da API: `Command` (o que o cliente pede), `Response` e `Event` (o que o SSE entrega).
- response.rs — `Response`: a resposta a cada `Command`.

### rustploy-daemon/crates/daemon/src/store/ → daemon-store.md
- build_logs.rs — Tabela `build_log`: linhas do log de build de cada deployment.
- daemon_settings.rs — Tabela chave-valor de configurações do daemon editáveis pela UI (ACME, registry, limpeza do Docker).
- deployments.rs — Tabela `deployment`: criar, transicionar de estado, histórico por serviço e estatísticas de 24h.
- git_providers.rs — Persistence for connected Git providers (Gitea OAuth2 / PAT).
- job.rs — Tabela `job`: jobs one-shot, incluindo quais estão vencidos para o agendador.
- job_log.rs — Tabela `job_log`: linhas de log (stdout/stderr) de cada execução de job.
- job_run.rs — Tabela `job_run`: cada execução de um job e seu exit code.
- log_sink.rs — Grava as linhas de log de build/job nas tabelas `build_log` e `job_log`.
- managed_database.rs — Tabela `managed_database`: databases criados em servidores compartilhados.
- migration.rs — Tabela `migration`: estado do assistente de migração (passos, log, o que foi parado e as env vars…
- mod.rs — Conexão SQLite (`Db`) e as migrações do schema, feitas à mão com `add_column_if_missing`.
- notifications.rs — As notificações geradas e a fila de e-mails de cada uma (runtime, no SQLite).
- orphan_volumes.rs — Tabela `orphan_volume`: os volumes que ficaram para trás quando um serviço foi apagado sem "apagar…
- projects.rs — Tabela `project`: CRUD de projetos e suas env vars de nível de projeto.
- registry.rs — Wrappers SQL do registry OCI embutido (metadados; os bytes de blob/manifest vivem no CAS em disco…
- registry_tokens.rs — Tokens de acesso do registry OCI embutido (Basic auth — ver `crate::features::registry::auth`).
- releases.rs — Tabela `release`: o que rodou em cada deploy que chegou a Live (imagem fixada + configuração…
- repo_refs.rs — Gravação da referência de um repositório (`url` + `repo_id`) num serviço ou job, sem mexer no resto.
- services.rs — Serviços: o `ServiceSpec` e o nome da stack Compose moram no **YAML de infra** (`store::infra`); o…
- shared_access.rs — Tabela `shared_access`: quais projetos podem alcançar cada servidor de banco compartilhado.
- state_git_marks.rs — Marcas de runtime da sincronização com o git (Fase 7): o que o `pull` deixou **pendente de decisão…
- webhook_tokens.rs — Tabela de tokens de webhook de deploy, um por serviço.

### rustploy-daemon/crates/daemon/src/store/infra/ → daemon-store.md
- audit.rs — **Auditoria de valores em claro** no estado de infra (plano…
- migrate.rs — A migração **única** SQL → YAML (Fase 4 do plano, seção R4).
- mod.rs — Camada de repositório da **infraestrutura** declarada (projetos, serviços, jobs…), que passa a…
- model.rs — O **estado de infra tipado** (Fase 4 do plano `docs/arquivo/plano-backup-estado-em-git.md`, R2/R3)…
- rekey.rs — Recifra **tudo** o que está cifrado (`ENC[age:…]`) na infra para a identidade deste servidor e a…
- repo.rs — O **repositório** do estado de infra: o `InfraState` em memória (as leituras vêm daqui) mais a…
- seal.rs — Cifra no lugar o que a migração SQL → YAML deixou em claro.
- txn.rs — Transação de "tudo ou nada" sobre um conjunto de arquivos num diretório.
- yaml.rs — Serialização YAML **determinística** do estado de infra.

### rustploy-daemon/crates/daemon/templates/
- logos.txt
- blueprints/ — catálogo de templates de app (formato Dokploy), compilado pelo build.rs do daemon (775 arquivos, não indexados)

### rustploy-daemon/crates/daemon/tests/e2e-podman-ufw/
- lab.sh
- run.sh

### rustploy-daemon/crates/daemon/tests/e2e-updater/
- Containerfile
- run.sh

### rustploy-daemon/crates/daemon/webui/ → webui.md
- app.css — Rustploy — web UI stylesheet.
- app.js — único <script type="module"> carregado por index.html.
- busy.js — feedback imediato e trava de clique para toda ação assíncrona.
- dependency_layout.js — onde fica cada projeto no mapa de dependências, e por onde passam as linhas.
- directives.js — diretivas Alpine próprias da webui.
- env_rows.js — a linha de variável editável no lugar, nas abas Variáveis do projeto e Environment do serviço e na…
- format.js
- i18n.js — idioma da webui: inglês por padrão, português (pt-BR) a um clique, escolha lembrada.
- icons.js — conjunto de ícones SVG inline (traço 1.75, estilo Lucide) e a diretiva `x-icon="'nome'"`.
- index.html — Casca única da webui (Alpine.js): login, shell e todas as telas, uma seção por view, cada uma com o…
- manifest.webmanifest
- notifications.js — o sininho da webui: `Alpine.store("notifications")`.
- recovery_kit.js — lê o arquivo de recuperação (`.rpkit`) que o daemon gera junto com a chave (Settings → Chave de…
- repo_picker.js — escolher um repositório digitando: o campo filtra os repositórios da conta conectada, e só vale o…
- service_graph.js — as dependências serviço por serviço: a árvore e o grafo da tela Dependências.
- sw.js — service worker do PWA Rustploy.
- wm.js
- zip.js — monta um `.zip` no navegador, sem biblioteca.

### rustploy-daemon/crates/daemon/webui/locales/ → webui.md
- en.js — catálogo em inglês, por texto de origem (ver i18n.js).
- pt-BR.js — catálogo em português (pt-BR), por texto de origem (ver i18n.js).

### rustploy-daemon/crates/daemon/webui/net/ → webui.md
- api.js
- sse.js

### rustploy-daemon/crates/daemon/webui/screens/ → webui.md
- dashboard.js — tela "Deployments" (view padrão do shell).
- dependencies.js — quem depende de quem (na GUI, o mini-app "Dependências"), em três exibições: a plana (um cartão por…
- deploy_engine.js — tela "Deploy Engine": fila global (um deploy por vez), execução em andamento e histórico das…
- email_settings.js — Settings → E-mail: o servidor SMTP, os destinatários, o teste automático e os modelos.
- infra.js — seção "Infra": bancos, brokers e armazenamentos que o servidor oferece aos projetos.
- ingress.js — tela "Ingress": rotas ativas no reverse proxy (por domínio) e portas TCP de host expostas…
- job_env.js — aba "Variáveis e secrets" da tela do job: as envs e os secrets de UM job, com os mesmos botões da…
- login.js — tela de login.
- monitoring.js — tela "Monitoring": uso de CPU/memória do host e por container.
- network.js — a rede de servidores (docs/plano-rede-entre-servidores.md).
- new_service.js
- notifications.js — tela "Notificações": a caixa de entrada do daemon (com a situação de cada e-mail) e a lista de…
- project_detail.js — projeto aberto (view=project_services no client iced): sub-abas Serviços/Variáveis/Secrets/Jobs.
- projects.js
- reminder_form.js — o formulário de um lembrete, dentro da tela "Notificações".
- running.js — tela "Em execução": só os projetos com serviço rodando e, dentro de cada um, só os serviços rodando.
- runtime.js — tela "Docker": containers/imagens/volumes/networks do host inteiro (não só recursos geridos pelo…
- schedules.js — tela "Schedules": jobs one-shot (docker-compose) agendados ou manuais, de todos os projetos.
- service_bundle.js
- service_detail.js — detalhe de um serviço.
- settings.js — tela "Settings": Web Server / Git / Sync / Manutenção / Updates.
- volumes.js — tela "Volumes": os volumes que guardam dados, com quem monta cada um (serviço e caminho; emprestado…

### rustploy-daemon/crates/importer/
- Cargo.toml — Migration importer tool for the Rustploy PaaS platform

### rustploy-daemon/crates/importer/src/ → importer.md
- main.rs — CLI do importer: migra projetos e serviços de outra plataforma (hoje, Dokploy) para o rustploy.
- warnings.rs — `Report` do importer: problemas encontrados na migração, por severidade (bloqueante, aviso…

### rustploy-daemon/crates/importer/src/sink/ → importer.md
- mod.rs — Grava os dados transformados no banco do rustploy (ou num arquivo SQL), casando projetos pelo nome.

### rustploy-daemon/crates/importer/src/source/ → importer.md
- dokploy.rs — Leitura dos projetos, aplicações, stacks Compose e domínios direto do Postgres do Dokploy.
- mod.rs — Fontes de dados do importer, uma por plataforma de origem.

### rustploy-daemon/crates/importer/src/transform/ → importer.md
- dokploy.rs — Converte os dados do Dokploy em projetos e serviços do rustploy, anotando o que não dá para migrar…
- mod.rs — Conversão dos dados de origem para os modelos do rustploy (`TransformedData`).

### rustploy-daemon/packaging/
- config.toml
- rustploy-podman-ufw
- rustployd-fw.service
- rustployd-fw.socket
- rustployd-update.service
- rustployd-update.socket
- rustployd.service

### rustploy-daemon/packaging/debian/
- postinst
- prerm

### rustploy-daemon/scripts/
- migrate_id_prefixes.sh

### rustploy-docs/
- .gitignore
- .nvmrc
- README.md — rustploy-docs
- astro.config.mjs
- package-lock.json
- package.json
- wrangler.jsonc

### rustploy-docs/public/
- robots.txt
- (+3 imagens/fontes)

### rustploy-docs/scripts/
- check-links.mjs
- gen-faq.mjs
- gen-manifest.mjs
- gen-protocol.mjs
- gen-templates.mjs
- sync-manual.mjs

### rustploy-docs/scripts/data/
- faq.mjs
- protocol-en.mjs
- template-descriptions-en.tsv

### rustploy-docs/scripts/lib/
- i18n.mjs

### rustploy-docs/src/
- content.config.ts

### rustploy-docs/src/components/
- Shot.astro

### rustploy-docs/src/content/docs/
- faq.mdx
- index.mdx
- templates/ — site de docs (pt): uma página por template de app do catálogo (387 arquivos, não indexados)

### rustploy-docs/src/content/docs/agentes/
- conectar-claude-code.mdx
- ferramentas.mdx
- manual.md
- receitas.mdx
- seguranca.mdx
- skills.mdx
- visao-geral.mdx

### rustploy-docs/src/content/docs/comece/
- docker-para-rustploy.mdx
- glossario.mdx
- o-que-e.mdx

### rustploy-docs/src/content/docs/comparativos/
- rustploy-vs-caprover.mdx
- rustploy-vs-coolify.mdx
- rustploy-vs-dokploy.mdx
- visao-geral.mdx

### rustploy-docs/src/content/docs/conceitos/
- ciclo-de-vida.mdx
- projeto.mdx
- rede-e-nomes.mdx
- servico-e-fontes.mdx
- variaveis-de-ambiente.mdx

### rustploy-docs/src/content/docs/en/
- faq.mdx
- index.mdx
- templates/ — site de docs (en): uma página por template de app do catálogo (387 arquivos, não indexados)

### rustploy-docs/src/content/docs/en/agentes/
- conectar-claude-code.mdx
- ferramentas.mdx
- receitas.mdx
- seguranca.mdx
- skills.mdx
- visao-geral.mdx

### rustploy-docs/src/content/docs/en/comece/
- docker-para-rustploy.mdx
- glossario.mdx
- o-que-e.mdx

### rustploy-docs/src/content/docs/en/comparativos/
- rustploy-vs-caprover.mdx
- rustploy-vs-coolify.mdx
- rustploy-vs-dokploy.mdx
- visao-geral.mdx

### rustploy-docs/src/content/docs/en/conceitos/
- ciclo-de-vida.mdx
- projeto.mdx
- rede-e-nomes.mdx
- servico-e-fontes.mdx
- variaveis-de-ambiente.mdx

### rustploy-docs/src/content/docs/en/guias/
- ambientes.mdx
- backup-no-s3.mdx
- backup.mdx
- banco-compartilhado.mdx
- bancos-e-brokers.mdx
- chaves-e-segredos.mdx
- compose.mdx
- copiar-servico.mdx
- dados-do-servico.mdx
- dependencias-e-religar.mdx
- diagnosticar-502.mdx
- dominios-e-tls.mdx
- fila-de-deploys.mdx
- git.mdx
- healthcheck.mdx
- infra-as-code.mdx
- infra.mdx
- jobs.mdx
- lembretes-e-notificacoes.mdx
- limpeza-docker.mdx
- migrar-banco.mdx
- pre-deploy.mdx
- recuperar-servidor.mdx
- registry.mdx
- rotas.mdx
- sincronizacao-git.mdx
- templates.mdx
- variaveis-e-secrets.mdx
- webhooks.mdx
- zip.mdx

### rustploy-docs/src/content/docs/en/instalacao/
- atualizar.mdx
- config-toml.mdx
- instalacao-rapida.mdx
- instalar-clientes.mdx
- instalar-daemon.mdx
- primeiro-acesso.mdx
- requisitos.mdx

### rustploy-docs/src/content/docs/en/interface/
- configuracoes.mdx
- dependencias.mdx
- deploy-engine.mdx
- docker-e-registry.mdx
- em-execucao.mdx
- entrar.mdx
- idioma.mdx
- ingress.mdx
- logs.mdx
- monitoring.mdx
- novo-servico.mdx
- projetos.mdx
- schedules.mdx
- servico-configuracao.mdx
- servico.mdx
- visao-geral.mdx
- web-ui.mdx

### rustploy-docs/src/content/docs/en/migracao/
- dokploy.mdx

### rustploy-docs/src/content/docs/en/operacao/
- monitoramento-e-saude.mdx
- seguranca-do-servidor.mdx

### rustploy-docs/src/content/docs/en/referencia/
- api-http.mdx
- comandos.md — no fields
- eventos.md
- manifesto.mdx
- paridade.md
- respostas.md

### rustploy-docs/src/content/docs/en/tutorial/
- primeiro-deploy.mdx

### rustploy-docs/src/content/docs/guias/
- ambientes.mdx
- backup-no-s3.mdx
- backup.mdx
- banco-compartilhado.mdx
- bancos-e-brokers.mdx
- chaves-e-segredos.mdx
- compose.mdx
- copiar-servico.mdx
- dados-do-servico.mdx
- dependencias-e-religar.mdx
- diagnosticar-502.mdx
- dominios-e-tls.mdx
- fila-de-deploys.mdx
- git.mdx
- healthcheck.mdx
- infra-as-code.mdx
- infra.mdx
- jobs.mdx
- lembretes-e-notificacoes.mdx
- limpeza-docker.mdx
- migrar-banco.mdx
- pre-deploy.mdx
- recuperar-servidor.mdx
- registry.mdx
- rotas.mdx
- sincronizacao-git.mdx
- templates.mdx
- variaveis-e-secrets.mdx
- webhooks.mdx
- zip.mdx

### rustploy-docs/src/content/docs/instalacao/
- atualizar.mdx
- config-toml.mdx
- instalacao-rapida.mdx
- instalar-clientes.mdx
- instalar-daemon.mdx
- primeiro-acesso.mdx
- requisitos.mdx

### rustploy-docs/src/content/docs/interface/
- configuracoes.mdx
- dependencias.mdx
- deploy-engine.mdx
- docker-e-registry.mdx
- em-execucao.mdx
- entrar.mdx
- idioma.mdx
- ingress.mdx
- logs.mdx
- monitoring.mdx
- novo-servico.mdx
- projetos.mdx
- schedules.mdx
- servico-configuracao.mdx
- servico.mdx
- visao-geral.mdx
- web-ui.mdx

### rustploy-docs/src/content/docs/migracao/
- dokploy.mdx

### rustploy-docs/src/content/docs/operacao/
- monitoramento-e-saude.mdx
- seguranca-do-servidor.mdx

### rustploy-docs/src/content/docs/referencia/
- api-http.mdx
- comandos.md — sem campos
- eventos.md
- manifesto.mdx
- paridade.md
- respostas.md

### rustploy-docs/src/content/docs/tutorial/
- primeiro-deploy.mdx

### rustploy-docs/src/styles/
- custom.css

### rustploy-gui/ → gui.md
- .gitignore
- .luaurc
- .styluaignore
- AGENTS.md — rustploy-gui — regras para agentes
- Cargo.lock
- Cargo.toml — Rustploy — desktop client (glacier-ui) for the Rustploy PaaS daemon
- README.md — rustploy-gui por dentro
- TODO.md — TODO: adotar o que a glacier-ui 0.196–0.200 trouxe
- build.rs — Build script: logos dos blueprints para o release, `.desktop` no `cargo install` e recursos do…
- glacier.jsonc
- rust-toolchain.toml
- stylua.toml
- .glacier/ — cópia da `rustploy-ui` feita pelo `glacier add`, com o commit em `glacier.lock`: não edite; ver `ui.md` (15 arquivos, não indexados)

### rustploy-gui/.vscode/
- settings.json

### rustploy-gui/assets/
- application.manifest
- rustploy.rc
- (+2 imagens/fontes)

### rustploy-gui/design/
- topics.txt

### rustploy-gui/design/rustploy_design/
- rustploy_explorer_design_system.md

### rustploy-gui/design/rustploy_design/rustploy_configura_es/ → gui.md
- code.html

### rustploy-gui/design/rustploy_design/rustploy_gerenciador_de_tarefas/ → gui.md
- code.html

### rustploy-gui/design/rustploy_design/rustploy_gerenciador_de_volumes/ → gui.md
- code.html

### rustploy-gui/design/rustploy_design/rustploy_ingress/ → gui.md
- code.html

### rustploy-gui/design/rustploy_design/rustploy_login/ → gui.md
- code.html

### rustploy-gui/design/rustploy_design/rustploy_o_explorador/ → gui.md
- code.html

### rustploy-gui/design/rustploy_design/rustploy_rea_de_trabalho/ → gui.md
- code.html

### rustploy-gui/design/rustploy_design/rustploy_runtime/ → gui.md
- code.html

### rustploy-gui/design/rustploy_design/rustploy_servi_o_worker/ → gui.md
- code.html

### rustploy-gui/docs/
- plano-explorador.md — Plano: o Explorador (Rustploy como sistema de arquivos)
- plano-layout-mobile.md — Plano: layout para celular (< 560px)
- plano-paridade-desktop.md — Plano: recuperar na área de trabalho o que a tela antiga fazia

### rustploy-gui/locales/
- en.json
- pt-BR.json

### rustploy-gui/packaging/
- br.com.rustploy.gui-update.policy
- postinst
- rustploy-gui.desktop

### rustploy-gui/src/ → gui.md
- embedded.rs — Assets embutidos no binário — modo standalone (só em builds de release).
- main.rs — Rustploy (glacier-ui) — desktop client whose UI is described in XML templates and rendered by the…

### rustploy-gui/src/app/ → gui.md
- mod.rs — Rustploy (glacier-ui) — desktop client whose UI is described in XML templates and rendered by the…
- updater.rs — A ponte nativa do "Atualizar app": o que o Luau não consegue fazer sozinho (baixar o pacote pela…

### rustploy-gui/src/bin/rustploy-gui-update/ → gui.md
- helper.rs — O helper de verdade (só Unix: `geteuid`, `getpwuid_r`, dpkg).
- main.rs — `rustploy-gui-update` — o helper root que instala o `.deb` **assinado** do app desktop.
- portable.rs — O helper no Windows: troca a pasta do app portátil (`%LOCALAPPDATA%\Rustploy`) pela do zip…

### rustploy-gui/src/startup/ → gui.md
- mod.rs — A partida do app no Windows, onde não há terminal: sem isto, um driver de vídeo que derruba o…
- windows.rs — A parte do Windows: a trava, o vigia da janela, o filtro de exceções e a mensagem de erro.

### rustploy-gui/tests/ → gui.md
- app_manifest.rs — O que o Luau não alcança: o manifesto do `app(...)` (título, tamanho e fontes das janelas), a…
- columns.rs — Nenhuma linha de `.gv`, `.gss` ou `.luau` passa de 79 colunas.
- layers.rs — A arquitetura em camadas de `views/scripts/`: cada camada só requer as de baixo.
- locales.rs — Os catálogos de idioma (`locales/en.json` e `locales/pt-BR.json`) e as views que os usam.
- start_menu.rs — O menu Iniciar abre com a janela maximizada e depois de restaurada.

### rustploy-gui/tests/e2e-updater-gui/
- Containerfile
- run.sh

### rustploy-gui/tests/fixtures/ → gui.md
- every_view.component.gv — A tela de cada visão, pela chave `view` do store.
- stores_de_tela.luau — Os testes semeiam e leem estado de tela por nome.
- views.gv — O app dos testes: os estilos do app de verdade e uma janela só, que mostra a tela da visão pedida…
- views.screen.gv — A janela única dos testes, com o script da janela principal.

### rustploy-gui/tests/fixtures/windows-update/
- arm.zip.minisig
- good.zip
- good.zip.minisig
- noexe.zip
- noexe.zip.minisig
- otherpkg.zip.minisig
- outside.zip
- outside.zip.minisig
- slip.zip
- slip.zip.minisig
- test.pub

### rustploy-gui/tests/format/ → gui.md
- dashboard.test.luau
- explorer_search.test.luau — A busca por nome (presentation/explorer_search.luau).
- explorer_tree.test.luau — A árvore do Explorador (docs/plano-explorador.md): projetos como pastas, ambientes como subpastas…
- git_registry.test.luau
- jobs.test.luau
- legacy_names.test.luau — Um daemon de antes do nome "Runtime" (infra/net/legacy.luau).
- links.test.luau — Vínculos (aba Advanced): docs/plano-recursos-e-vinculos.md.
- remote_network.test.luau — Os textos da rede entre servidores (docs/plano-rede-entre-servidores.md): o endereço de um remote…
- repo_refs.test.luau
- runtime_cleanup.test.luau
- server_clock.test.luau
- service_detail.test.luau
- shared_databases.test.luau — Banco compartilhado do lado de quem usa (aba Databases num serviço comum)…
- state_git.test.luau
- time.test.luau
- util.test.luau

### rustploy-gui/tests/handlers/ → gui.md
- connection.test.luau — Sessão e login (handlers/shell/connection.luau).
- dados.test.luau — Aba Dados: sem conexão os handlers são inertes (o botão pode ser clicado quando a sessão cai).
- daemon_restart.test.luau — A atualização do daemon: a janela pergunta a cada 5 s até a versão nova responder, e aí a tela muda…
- deploy_plan.test.luau — "Deploy com dependências": start_deploy pede o plano ao daemon, mostra a ordem num `dialog`…
- desktop_layout.test.luau — A área de trabalho numa grade só: a leitura do layout antigo, o arrasto que empurra e o que fica…
- desktop_notifications.test.luau — Avisos da área de trabalho (domain/desktop_notifications.luau): quando nascem, quando se repetem e…
- env_rows.test.luau — Linha de variável editável no lugar (handlers/projects/env_rows.luau + o ViewModel…
- explorer.test.luau — O menu de botão direito da lista do Explorador (docs/plano-explorador.md, etapa 2): cada entrada…
- explorer_environments.test.luau — Ambientes e jobs pelo menu do Explorador (docs/plano-paridade-desktop.md, etapa 2): criar, levar…
- explorer_grant.test.luau — Levar um item da Infra a um projeto: quem aceita, o diálogo de cada tipo, o que vai ao daemon e o…
- explorer_group.test.luau — A seleção múltipla do Explorador: os gestos da `surface`, o menu do grupo e o que cada ação manda…
- explorer_remote.test.luau — As Propriedades de um projeto ou serviço de OUTRO servidor (handlers/shell/explorer_remote.luau)…
- explorer_view_prefs.test.luau — O Explorador lembra, neste computador, a vista de cada pasta (por servidor) e as barras de…
- infra_refresh.test.luau — A lista da Infra (InfraList) acompanha o snapshot: um item excluído some do projeto sem reconectar.
- jobs.test.luau — Ações dos jobs: Remover e Reconstruir pedem confirmação antes de mandar.
- language.test.luau — A janela de Settings não passa pelo `restore` da principal: o botão do idioma em uso tem de vir…
- metrics.test.luau — As métricas chegam pelo bus e a tela aberta se redesenha sem esperar um snapshot: o daemon só manda…
- misc.test.luau — Handlers que só mexem nos stores, ou que não fazem nada sem conexão: deploy_queue, secrets e bundle.
- nav.test.luau — A visão de cada janela, as abas e o "voltar" (handlers/shell/nav.luau), sem conexão.
- network_export.test.luau — "Exportar para cá" (handlers/network/network.luau): busca o pacote no remoto, copia os secrets que…
- project_name.test.luau — "Infra" e "Projects"/"Projetos" são pastas do sistema: nenhum projeto da pessoa pode ter esses…
- recover.test.luau — Settings → Recuperar: sem conexão os handlers são inertes (o botão pode ser clicado quando a sessão…
- recovery_key.test.luau — Settings → Chave de recuperação: sem conexão os handlers são inertes, a tela nasce sem chave, e…
- recovery_kit.test.luau — O arquivo de recuperação (`.rpkit`): o leitor em Luau abre o MESMO vetor de bytes que o teste do…
- registry_picker.test.luau — Sub-aba Registry do serviço: o select de repositório/tag monta a imagem do registry embutido.
- registry_retention.test.luau — Retenção de tags do registry (views/home/runtime/retention_form/retention_form.component.gv).
- service_backup.test.luau — Aba Dados → Backup no S3: sem conexão os handlers são inertes (o botão pode ser clicado quando a…
- service_deploy_timer.test.luau — O cronômetro de deploy na tela do serviço vale para qualquer deploy dele, também o que outra pessoa…
- service_description.test.luau — Descrição do serviço no cabeçalho (handlers/services/service_description.luau): grava sozinha…
- service_detail.test.luau — Abrir um serviço no Explorador: o detalhe inteiro é publicado nos stores.
- settings_claude_connector.test.luau — Settings → Web Server → "Claude no celular e na web": a URL vem do daemon (`mcp_https_url`) e o…
- settings_save.test.luau — Settings → Web Server → Salvar (`handlers/settings/settings.save`).
- start_menu.test.luau — A busca do menu Iniciar e o filtro do Explorador.
- state_git_clear.test.luau — Settings → Sincronização → "Limpar configuração" (`state_git_clear`) e o projeto editado no lugar…
- stop_all.test.luau — "Parar tudo" (handlers/services/stop_all.luau).

### rustploy-gui/tests/layout/ → gui.md
- abas_do_projeto.test.luau — As abas do projeto têm ÁREA (largura e altura) quando abertas.
- abas_do_servico.test.luau — Linhas de lista das abas Domains e Data: o nome ocupa o que sobra da linha.
- pin_desktop.test.luau — "Fixar na área de trabalho" (menu de contexto do Explorador → desktop): o pin grava no storage do…
- pin_desktop_janelas.test.luau — "Fixar na área de trabalho" a partir do Explorador aberto como mini-app: o storage do glacier é um…

### rustploy-gui/tests/lib/ → gui.md
- access_key.test.luau
- api.test.luau
- dependency_layout.test.luau — A conta do mapa de dependências: colunas, posições e traços.
- grid_layout.test.luau
- helpers.test.luau
- remote_env_import.test.luau — As contas do "Importar de outro servidor" (domain/remote_env_import).
- save_dotenv.test.luau — O botão ".env": pergunta onde salvar e grava o texto, sem abrir o editor.
- service_graph.test.luau — As dependências serviço por serviço: a árvore e o grafo.

### rustploy-gui/tests/models/ → gui.md
- explorer_selection.test.luau — As regras da seleção múltipla do Explorador: o que cada gesto escolhe e o que o menu de um grupo…
- grid_layout.test.luau — A grade do Explorador e da área de trabalho: onde os itens ficam, quem é empurrado numa colisão e o…
- jobs_api.test.luau — O Model de jobs (views/scripts/domain/jobs_api.luau): o comando certo na API, sem store.
- routes_store.test.luau — O Model das rotas próprias (views/scripts/domain/routes_store.luau): do `Route` do protocolo ao…
- service_spec.test.luau — domain/service_spec.luau: o que muda no spec ao mexer em domínios e portas.

### rustploy-gui/tests/tela/ → gui.md
- missing.test.luau — Toda chave que uma tela LÊ tem de ser publicada por alguém.
- render.test.luau — O que a tela MOSTRA, não só o estado que os handlers escrevem.
- running.test.luau

### rustploy-gui/tests/viewmodel/ → gui.md
- add_env.test.luau — AddEnvForm: com on_toggle o motor não grava a caixa; quem grava é o comando.
- backups.test.luau — Settings → Backups pelo ViewModel (views/home/settings/backups/backups.vm.luau): o formulário nasce…
- dependencies.test.luau — O mapa de dependências (views/home/dependencies): o grafo do daemon vira cartões e linhas, e…
- domains.test.luau — A aba Domains pelo ViewModel (views/service/domains/domains.vm.luau): o que se digita é da aba, os…
- email.test.luau — Settings → E-mail pelo ViewModel (views/home/settings/email/): a senha nunca volta nem é apagada…
- env_reorder.test.luau — Arrastar uma linha: o comando da tela repassa a ordem nova a quem grava.
- git.test.luau — Settings → Git pelo ViewModel (views/home/settings/git/git.vm.luau): o formulário de conexão é da…
- gitsync_form.test.luau — Settings → Git sync: a conta traz os repositórios, o repositório escolhido traz as branches, e nada…
- healthcheck.test.luau — A aba Healthcheck pelo ViewModel (views/service/healthcheck.vm.luau): os campos nascem do…
- job_card.test.luau — Os botões do cartão de job e da tela do job (job_card.vm.luau, explorer_job.vm.luau): cada comando…
- job_env_panel.test.luau — Os botões do painel de envs do job (job_env_panel.vm.luau): cada comando chega ao job_env_core.
- maintenance.test.luau — Settings → Manutenção pelo ViewModel (views/home/settings/maintenance/maintenance.vm.luau): o…
- migration.test.luau — O formulário da aba Migrar (views/service/migrar/migrar.component.gv).
- notifications.test.luau — A tela Notificações pelos ViewModels: a caixa de entrada, a lista de lembretes e o formulário…
- project_databases.test.luau — A aba "Bancos compartilhados" do projeto pelo ViewModel…
- queries.test.luau — As leituras em `queries`: carregando, erro com "tentar de novo" e o dado na tela, sem rede.
- remote_env_import.test.luau — O assistente "Importar de outro servidor" (remote_env_import.vm.luau), em quatro passos: De onde →…
- runtime.test.luau — O formulário de execução da aba Avançado (views/service/runtime.vm.luau): réplicas, comando…
- volume_attach.test.luau — O formulário "montar volume" da aba Data (views/service/volume_attach.vm.luau).

### rustploy-gui/tests/windows/ → gui.md
- new_job.test.luau — Janela "Novo job" (new_job_window.screen.gv): passos do assistente e a validação do formulário.
- windows.test.luau — Janelas auxiliares (cada uma é um motor isolado, aberto por open_window com `data`).

### rustploy-gui/vendor/
- README.md — vendor/

### rustploy-gui/vendor/iced_tiny_skia/
- Cargo.toml — A software renderer for iced on top of tiny-skia

### rustploy-gui/vendor/iced_tiny_skia/src/ → gui.md
- engine.rs
- geometry.rs
- layer.rs
- lib.rs
- primitive.rs
- raster.rs
- settings.rs
- text.rs
- vector.rs
- window.rs

### rustploy-gui/vendor/iced_tiny_skia/src/window/ → gui.md
- compositor.rs

### rustploy-gui/views/ → gui-views.md
- app.gv — Raiz do app: a janela (tamanho, decorações), tema, fontes, bandeja e as telas, uma por arquivo…

### rustploy-gui/views/components/accept_links_toggle/ → gui-views.md
- accept_links_toggle.component.gv — A trava do banco compartilhado: aceita vínculos novos de outros projetos?
- accept_links_toggle.vm.luau

### rustploy-gui/views/components/add_env_form/ → gui-views.md
- add_env_form.component.gv — "Nova variável" do projeto, do serviço ou do job.
- add_env_form.vm.luau

### rustploy-gui/views/components/add_secret_form/ → gui-views.md
- add_secret_form.component.gv — "Novo secret" do projeto, do serviço ou do job.
- add_secret_form.vm.luau

### rustploy-gui/views/components/deploy_plan/ → gui-views.md
- deploy_plan.component.gv — O plano de um deploy, com a caixa "Pular" ao lado de cada serviço…

### rustploy-gui/views/components/dotenv_editor/ → gui-views.md
- dotenv_editor.component.gv — O editor .env em texto (projeto, serviço e job).
- dotenv_editor.vm.luau

### rustploy-gui/views/components/env_row/ → gui-views.md
- env_row.component.gv — Uma variável de ambiente editável no lugar (projeto, serviço ou job): chave e valor sem borda…
- env_row.vm.luau — uma variável de ambiente editável no lugar (projeto, serviço ou job).

### rustploy-gui/views/components/export_actions/ → gui-views.md
- export_actions.component.gv — Opção de valores, botões e a pré-visualização da janela "Exportar serviço".
- export_actions.vm.luau

### rustploy-gui/views/components/filter_flag/ → gui-views.md
- filter_flag.component.gv — Um filtro de lista (checkbox).
- filter_flag.vm.luau

### rustploy-gui/views/components/infra_move_picker/ → gui-views.md
- infra_move_picker.component.gv — "Mover um serviço para a Infra".
- infra_move_picker.vm.luau — escolher um serviço existente para mover para a Infra: mostra o plano (o que muda, o que fica, o…

### rustploy-gui/views/components/job_card/ → gui-views.md
- job_card.component.gv — Card de job (mini-app Jobs e aba Jobs do serviço), com a cara do card de serviço.
- job_card.vm.luau — os botões do cartão de job; sem estado, o `job_id` vem de cada clique.

### rustploy-gui/views/components/job_config/ → gui-views.md
- job_config.component.gv — Campos de configuração do job (fonte do compose, main service e recorrência).

### rustploy-gui/views/components/job_description/ → gui-views.md
- job_description.component.gv — Descrição do job.
- job_description.vm.luau

### rustploy-gui/views/components/job_env_panel/ → gui-views.md
- job_env_panel.component.gv — Painel das envs e dos secrets de UM job, com os mesmos botões da aba Environment do serviço.
- job_env_panel.vm.luau — os botões do painel de envs e secrets de um job; a lógica e o estado do job aberto moram em…

### rustploy-gui/views/components/job_form/ → gui-views.md
- job_form.component.gv — O formulário de um job: a janela "Novo job" (`mode = "new"`) e a aba Geral da tela do job (`mode =…
- job_form.vm.luau

### rustploy-gui/views/components/list_filter/ → gui-views.md
- list_filter.component.gv — O filtro de uma lista (Em execução, Deployments, Runtime, Infra).
- list_filter.vm.luau — guarda o termo e refaz as listas da janela com ele.

### rustploy-gui/views/components/manual_command/ → gui-views.md
- manual_command.component.gv — O comando de atualização manual: campo só de leitura com o Copiar colado.
- manual_command.vm.luau

### rustploy-gui/views/components/move_target_picker/ → gui-views.md
- move_target_picker.component.gv — Seletor do serviço de destino.
- move_target_picker.vm.luau

### rustploy-gui/views/components/new_job_env_add/ → gui-views.md
- new_job_env_add.component.gv — "Adicionar variável" da janela Novo job.
- new_job_env_add.vm.luau

### rustploy-gui/views/components/new_job_env_row/ → gui-views.md
- new_job_env_row.component.gv — Uma variável do job novo, editável no lugar.
- new_job_env_row.vm.luau

### rustploy-gui/views/components/project_description/ → gui-views.md
- project_description.component.gv — Descrição do projeto, no cabeçalho.
- project_description.vm.luau

### rustploy-gui/views/components/prune_bar/ → gui-views.md
- prune_bar.component.gv — "Limpar tudo, não só dangling" + o botão de limpeza.
- prune_bar.vm.luau — a barra "Limpar sem uso" das abas Imagens e Volumes (só os dangling/anônimos, ou todos os sem uso).

### rustploy-gui/views/components/registry_token_steps/ → gui-views.md
- registry_token_steps.component.gv — Os dois passos da janela "Novo token do registry": pedir e revelar.
- registry_token_steps.vm.luau — a janela "Novo token do registry": cria o token, mostra o comando de login e grava o arquivo com o…

### rustploy-gui/views/components/remote_env_import/ → gui-views.md
- remote_env_import.component.gv — "Importar de outro servidor": o assistente, em quatro passos (De onde → Para onde → O quê →…
- remote_env_import.vm.luau — o assistente "Importar de outro servidor" (docs/plano-importar-env-e-secrets-entre-servidores.md).

### rustploy-gui/views/components/running_card/ → gui-views.md
- running_card.component.gv — Card de serviço do painel "Em execução": o resumo especializado por tipo (branch para Git, motor…
- running_card.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/components/secret_name/ → gui-views.md
- secret_name.component.gv — O nome de um secret, editável no lugar (renomeia sozinho; ver handlers/projects/secret_rows.luau).
- secret_name.vm.luau

### rustploy-gui/views/components/service_card/ → gui-views.md
- service_card.component.gv — Card de serviço da aba "Serviços" de um projeto — o análogo do ProjectCard.
- service_card.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/components/service_description/ → gui-views.md
- service_description.component.gv — Descrição no cabeçalho do serviço.
- service_description.vm.luau

### rustploy-gui/views/components/table_link/ → gui-views.md
- table_link.component.gv — Hiperlink de célula de tabela: o nome de um serviço ou de um projeto que abre a tela dele (os…
- table_link.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/components/template_row/ → gui-views.md
- template_row.component.gv — Linha do catálogo de templates de aplicação: logo à esquerda (vetor ou raster conforme logo_kind)…

### rustploy-gui/views/components/template_search/ → gui-views.md
- template_search.component.gv — Busca do catálogo de templates.
- template_search.vm.luau

### rustploy-gui/views/components/warm_toggle/ → gui-views.md
- warm_toggle.component.gv — "Reaquecer após a limpeza": grava na hora (não é campo do spec).
- warm_toggle.vm.luau

### rustploy-gui/views/components/webhook_url/ → gui-views.md
- webhook_url.component.gv — A URL do webhook num campo só de leitura, com o Copiar colado.
- webhook_url.vm.luau

### rustploy-gui/views/home/adopt_volume/ → gui-views.md
- adopt_volume.component.gv — Adotar um volume sem dono: o serviço (Application) e o caminho no container.
- adopt_volume.vm.luau

### rustploy-gui/views/home/dependencies/ → gui-views.md
- dependencies.component.gv — Dependências, em três exibições: plana (um cartão por projeto, os usados à esquerda de quem os…
- dependencies.vm.luau — quem depende de quem, em três exibições: a plana (um cartão por projeto…

### rustploy-gui/views/home/deploy_engine/ → gui-views.md
- deploy_engine.component.gv — Seção `deploy_engine` (view = deploy_engine) das telas globais; importada por home.component.gv.
- deploy_engine.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/home/deploy_engine/executando/ → gui-views.md
- executando.component.gv — Aba "Executando" do Deploy Engine; importada por deploy_engine.component.gv.
- executando.vm.luau — deploys em execução: cancelar e abrir/fechar o painel de detalhe de um serviço.

### rustploy-gui/views/home/deploy_engine/fila/ → gui-views.md
- fila.component.gv — Aba "Fila" do Deploy Engine; importada por deploy_engine.component.gv.
- fila.vm.luau — a fila global de deploys (um por vez): cancelar, furar fila, reordenar por arraste e pausar/retomar.

### rustploy-gui/views/home/deploy_engine/historico/ → gui-views.md
- historico.component.gv — Aba "Histórico" do Deploy Engine; importada por deploy_engine.component.gv.
- historico.vm.luau — a tela só lê o que o app publica no(s) store(s).

### rustploy-gui/views/home/desktop/ → gui-views.md
- desktop.component.gv — Desktop com atalhos para os aplicativos nativos e widgets do host.
- desktop.vm.luau — Lançadores da área de trabalho.
- widgets.component.gv
- widgets.vm.luau

### rustploy-gui/views/home/desktop/desktop_context/ → gui-views.md
- desktop_context.component.gv — O menu de botão direito na área de trabalho.

### rustploy-gui/views/home/desktop/shortcut_context/ → gui-views.md
- shortcut_context.component.gv — O menu de botão direito de um atalho da área de trabalho.

### rustploy-gui/views/home/desktop/start_menu/ → gui-views.md
- start_menu.component.gv — O menu Iniciar: a busca, os aplicativos e o Desconectar.
- start_menu.vm.luau — os botões do menu; a lógica está em handlers/shell/start_menu.luau.

### rustploy-gui/views/home/infra/ → gui-views.md
- infra.component.gv — Tela Infra (handlers/platform/infra.luau): bancos, brokers e armazenamentos que o servidor oferece…
- infra.vm.luau — a tela Infra: recarregar, abrir o assistente e o painel de "mover para a Infra" (plano → confirmar).

### rustploy-gui/views/home/ingress/ → gui-views.md
- ingress.component.gv — Seção `ingress` (view = ingress) das telas globais; importada por home.component.gv.
- ingress.vm.luau — a tela Ingress: abas e a lista de rotas próprias (abrir o editor, apagar).

### rustploy-gui/views/home/monitoring/ → gui-views.md
- monitoring.component.gv — Seção `monitoring` (view = monitoring) das telas globais; importada por home.component.gv.
- monitoring.vm.luau — a tela só lê o que o app publica no(s) store(s).

### rustploy-gui/views/home/notifications/ → gui-views.md
- notifications.component.gv — Notificações: a caixa de entrada do daemon e os lembretes com data.
- notifications.vm.luau — as abas da tela Notificações.

### rustploy-gui/views/home/notifications/notifications_inbox/ → gui-views.md
- notifications_inbox.component.gv — A caixa de entrada: o que o daemon avisou, lido e não lido, com a situação de cada e-mail.
- notifications_inbox.vm.luau — os botões da caixa de entrada; a lógica está em handlers/notifications/notifications.luau.

### rustploy-gui/views/home/notifications/reminder_form/ → gui-views.md
- reminder_form.component.gv — O formulário de um lembrete (`reminder_id = "new"` cria): vencimento, repetição, antecedências…
- reminder_form.vm.luau — cria ou edita um lembrete.

### rustploy-gui/views/home/notifications/reminders/ → gui-views.md
- reminders.component.gv — Os lembretes cadastrados: o vencimento, o próximo aviso e "Resolvido".
- reminders.vm.luau — os botões da lista de lembretes; a lógica está em handlers/notifications/notifications.luau.

### rustploy-gui/views/home/route_editor/ → gui-views.md
- route_editor.component.gv — Editor de uma rota própria.
- route_editor.vm.luau — o editor de uma rota (painel da tela Ingress): projeto, domínio, TLS, caminhos ou redirect e senha.

### rustploy-gui/views/home/route_rule/ → gui-views.md
- route_rule.component.gv — Uma regra de caminho da rota.
- route_rule.vm.luau — uma linha de caminho do editor de rotas (caminho → serviço:porta).

### rustploy-gui/views/home/running/ → gui-views.md
- running.component.gv — Seção `running` (view = running) das telas globais; importada por home.component.gv.
- running.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/home/runtime/ → gui-views.md
- runtime.component.gv — Seção `runtime` (view = runtime) das telas globais; importada por home.component.gv.
- runtime.vm.luau — as abas da tela Runtime.

### rustploy-gui/views/home/runtime/containers/ → gui-views.md
- containers.component.gv — Containers — um por serviço gerido pelo Rustploy (ligação com projeto/serviço é direta, já que o…
- containers.vm.luau — Runtime > Containers: limpar os parados, parar e remover um container.

### rustploy-gui/views/home/runtime/images/ → gui-views.md
- images.component.gv — Images — projeto/serviço é melhor esforço (inferido pela tag; imagens manuais/de terceiros ficam…
- images.vm.luau — Runtime > Imagens: remover uma imagem (a limpeza em lote é do prune_bar).

### rustploy-gui/views/home/runtime/networks/ → gui-views.md
- networks.component.gv — Networks — projeto reconhecido pela convenção rp_net_&lt;id curto&gt;.
- networks.vm.luau — Runtime > Networks: limpar as redes sem uso e remover uma rede.

### rustploy-gui/views/home/runtime/registry/ → gui-views.md
- registry.component.gv — Registry — repositórios/tags do registry OCI embutido (Fase 1: só push/pull via docker CLI; sem…
- registry.vm.luau — Runtime > Registry: navega repositório → tags (buscadas sob demanda, não vêm no snapshot), remove…

### rustploy-gui/views/home/runtime/retention_form/ → gui-views.md
- retention_form.component.gv — Retenção de tags do registry: ligar e quantas tags manter.
- retention_form.vm.luau — política de retenção de tags do registry (ligar/desligar e quantas manter).

### rustploy-gui/views/home/runtime/volumes/ → gui-views.md
- volumes.component.gv — Volumes do motor, com o dono (serviço e projeto, pela etiqueta ou pela stack Compose) ou, se o…
- volumes.vm.luau — Runtime > Volumes: remover um volume (a limpeza em lote é do prune_bar).

### rustploy-gui/views/home/schedules/ → gui-views.md
- schedules.component.gv — Seção `schedules` (view = schedules) das telas globais; importada por home.component.gv.
- schedules.vm.luau — a tela global de Jobs: abre a janela "Novo job".

### rustploy-gui/views/home/settings/ → gui-views.md
- settings.component.gv — Seção `settings` (view = settings) das telas globais; importada por home.component.gv.
- settings.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/home/settings/backups/ → gui-views.md
- backups.component.gv — Settings → Backups: o destino S3 dos backups de dados dos serviços (plano em…
- backups.vm.luau — Settings → Backups: o formulário do destino S3.

### rustploy-gui/views/home/settings/email/ → gui-views.md
- email.component.gv — Settings → E-mail: o servidor que envia os avisos, o teste automático, os destinatários e os…
- email.vm.luau — Settings → E-mail: o servidor SMTP e o teste automático.

### rustploy-gui/views/home/settings/email_recipients/ → gui-views.md
- email_recipients.component.gv — Quem recebe os e-mails.
- email_recipients.vm.luau — cadastro dos destinatários dos e-mails.

### rustploy-gui/views/home/settings/email_templates/ → gui-views.md
- email_templates.component.gv — Os modelos de e-mail, com a prévia montada pelo daemon.
- email_templates.vm.luau — os modelos de e-mail: assunto e corpo em texto com `{{variavel}}`.

### rustploy-gui/views/home/settings/git/ → gui-views.md
- git.component.gv — Git: contas conectadas + formulário de conexão
- git.vm.luau — Settings → Git: o formulário de conexão de uma conta Gitea ou GitHub.

### rustploy-gui/views/home/settings/gitsync/ → gui-views.md
- gitsync.component.gv — Settings → Sincronização: o estado de infra (projetos, serviços, jobs, secrets cifrados) versionado…
- gitsync.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/home/settings/gitsync_form/ → gui-views.md
- gitsync_form.component.gv — Configuração do Git Sync: modo, repositório, conta e branch.
- gitsync_form.vm.luau

### rustploy-gui/views/home/settings/language/ → gui-views.md
- language.component.gv — Idioma: escolha do idioma da interface (antes ficava na barra do topo e no login).
- language.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/home/settings/maintenance/ → gui-views.md
- maintenance.component.gv — Manutenção: limpeza automática de recursos do runtime sem uso (ver…
- maintenance.vm.luau — Settings → Manutenção: o formulário da limpeza automática do Docker.

### rustploy-gui/views/home/settings/recover/ → gui-views.md
- recover.component.gv — Settings → Recuperar: recuperar este servidor (git + chave de recuperação + backups no S3), Fase 4…
- recover.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/home/settings/recover_form/ → gui-views.md
- recover_form.component.gv — Dados para recuperar o servidor.
- recover_form.vm.luau

### rustploy-gui/views/home/settings/recovery_file_form/ → gui-views.md
- recovery_file_form.component.gv — O que vai no arquivo de recuperação junto com a chave (parte do que o Git Sync usa).
- recovery_file_form.vm.luau

### rustploy-gui/views/home/settings/recoverykey/ → gui-views.md
- recoverykey.component.gv — Settings → Chave de recuperação (plano em docs/arquivo/plano-chave-de-recuperacao.md).
- recoverykey.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/home/settings/servers/ → gui-views.md
- servers.component.gv — Servidores: os outros servidores rustploy que este controla (docs/plano-rede-entre-servidores.md).
- servers.vm.luau — o formulário de cadastro e os botões de cada servidor; a lógica está em…

### rustploy-gui/views/home/settings/updates/ → gui-views.md
- updates.component.gv — Atualizações: pergunta ao daemon se há release mais nova (Command::CheckUpdate).
- updates.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/home/settings/web/ → gui-views.md
- web.component.gv — Web Server (default)
- web.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/home/settings/web_form/ → gui-views.md
- web_form.component.gv — E-mail do Let's Encrypt e domínio público do registry.
- web_form.vm.luau

### rustploy-gui/views/home/volumes/ → gui-views.md
- volumes.component.gv — Tela Volumes (handlers/services/volumes.luau): os volumes que guardam dados, com quem monta cada um…
- volumes.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/log_window/ → gui-views.md
- log_window.screen.gv — Janela de LOGS AO VIVO (runtime OU build): motor Glacier próprio e ISOLADO do app principal, aberta…

### rustploy-gui/views/log_window/log_body/ → gui-views.md
- log_body.component.gv — Corpo da janela de logs (tudo dentro da `screen`): a `screen` não leva ViewModel, e o título, a…
- log_body.vm.luau — o corpo da janela de logs: título, contagem, "Carregar anteriores", ir ao topo/fim, copiar e o…

### rustploy-gui/views/login/ → gui-views.md
- login.component.gv — Tela de login: um campo, o token de conexão (base64 de host:porta::token), com um select dos…
- login.vm.luau

### rustploy-gui/views/main_window/ → gui-views.md
- main_window.screen.gv — Janela principal: titlebar própria, bordas de resize e o login ou o shell, com o script…

### rustploy-gui/views/main_window/body/ → gui-views.md
- body.component.gv — O corpo da janela principal: o login ou a área de trabalho, pela tela do store `navigation`.

### rustploy-gui/views/mini_app_window/ → gui-views.md
- mini_app_window.vm.luau — Inicializa uma janela de aplicativo com sessão própria e tela selecionada.

### rustploy-gui/views/mini_app_window/apps/ → gui-views.md
- dependencies.component.gv — Janela individual do mini-app dependencies.
- deploy_engine.component.gv — Janela individual do mini-app deploy_engine.
- deployments.component.gv — Janela individual do mini-app deployments.
- environment_compare.component.gv — Janela individual do mini-app Comparar ambiente.
- explorer.component.gv — Janela individual do mini-app explorer.
- infra.component.gv — Janela individual do mini-app infra.
- ingress.component.gv — Janela individual do mini-app ingress.
- monitoring.component.gv — Janela individual do mini-app monitoring.
- notifications.component.gv — Janela individual do mini-app notifications.
- running.component.gv — Janela individual do mini-app running.
- runtime.component.gv — Janela individual do mini-app runtime.
- schedules.component.gv — Janela individual do mini-app schedules.
- settings.component.gv — Janela individual do mini-app settings.
- support.component.gv — Janela do mini-app de suporte.
- volumes.component.gv — Janela individual do mini-app volumes.
- widgets.component.gv

### rustploy-gui/views/mini_app_window/screens/ → gui-views.md
- dependencies.screen.gv — Tela filha dependencies; carrega os recursos globais do app e o mini-app correto.
- deploy_engine.screen.gv — Tela filha deploy_engine; carrega os recursos globais do app e o mini-app correto.
- deployments.screen.gv — Tela filha deployments; carrega os recursos globais do app e o mini-app correto.
- environment_compare.screen.gv — Tela filha environment_compare; carrega os recursos globais do app e o mini-app correto.
- explorer.screen.gv — Tela filha explorer; carrega os recursos globais do app e o mini-app correto.
- infra.screen.gv — Tela filha infra; carrega os recursos globais do app e o mini-app correto.
- ingress.screen.gv — Tela filha ingress; carrega os recursos globais do app e o mini-app correto.
- monitoring.screen.gv — Tela filha monitoring; carrega os recursos globais do app e o mini-app correto.
- notifications.screen.gv — Tela filha notifications; carrega os recursos globais do app e o mini-app correto.
- running.screen.gv — Tela filha running; carrega os recursos globais do app e o mini-app correto.
- runtime.screen.gv — Tela filha runtime; carrega os recursos globais do app e o mini-app correto.
- schedules.screen.gv — Tela filha schedules; carrega os recursos globais do app e o mini-app correto.
- settings.screen.gv — Tela filha settings; carrega os recursos globais do app e o mini-app correto.
- support.screen.gv — Tela filha Suporte.
- volumes.screen.gv — Tela filha volumes; carrega os recursos globais do app e o mini-app correto.
- widgets.screen.gv

### rustploy-gui/views/new_job_window/ → gui-views.md
- new_job_window.screen.gv — Janela "Novo job": motor Glacier próprio, aberto por open_window a partir do app principal…

### rustploy-gui/views/new_job_window/new_job_wizard/ → gui-views.md
- new_job_wizard.component.gv — O assistente do "Novo job": escolher o projeto, o serviço gatilho e preencher o formulário.
- new_job_wizard.vm.luau — os passos do "Novo job": projeto, serviço gatilho e formulário.

### rustploy-gui/views/new_registry_token_window/ → gui-views.md
- new_registry_token_window.screen.gv — Janela "Novo token do registry": motor Glacier próprio, aberto por open_window a partir do app…

### rustploy-gui/views/new_service/ → gui-views.md
- new_service.component.gv — Wizard "Novo serviço" (view=new_service): tipo → formulário por tipo, espelhando o fluxo do antigo…
- new_service.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/new_service/app_form/ → gui-views.md
- app_form.component.gv — Nova aplicação ou stack Compose: só o nome; a origem se configura depois.
- app_form.vm.luau

### rustploy-gui/views/new_service/database_form/ → gui-views.md
- database_form.component.gv — Novo banco, broker ou storage do tipo escolhido no passo anterior.
- database_form.vm.luau

### rustploy-gui/views/new_service/import_form/ → gui-views.md
- import_form.component.gv — Passo "Importar" do assistente: o que se digita é do ViewModel; o relatório da análise é do…
- import_form.vm.luau

### rustploy-gui/views/new_service/template_form/ → gui-views.md
- template_form.component.gv — Configuração de um template: o nome é do ViewModel; cada variável tem o ViewModel dela.
- template_form.vm.luau

### rustploy-gui/views/new_service/template_var/ → gui-views.md
- template_var.component.gv — Uma variável de template.
- template_var.vm.luau

### rustploy-gui/views/new_service_window/ → gui-views.md
- new_service_window.screen.gv — Janela do wizard "Novo serviço": motor Glacier próprio, aberto por open_window…

### rustploy-gui/views/scripts/ → gui-scripts.md
- app.luau — o script da janela principal (main_window.screen.gv), o único script de tela do app: as janelas…
- ctx.d.luau — GERADO POR `glacier check --tipos` — não edite à mão: a próxima geração apaga.
- glacier.d.luau — Tipos dos globais que o motor glacier-ui injeta em runtime.
- stylua.toml

### rustploy-gui/views/scripts/domain/ → gui-scripts.md
- access_key.luau — o token de conexão: endereço do daemon + token da API numa string só, para o login ter um campo.
- backup_destination.luau — o destino S3 dos backups de dados: o que se digita vira o `BackupDestination` do protocolo e as…
- dependency_layout.luau — onde fica cada projeto no mapa de dependências, e por onde passam as linhas.
- deploy_queue_api.luau — a conversa com a API da fila de deploys: devolve (resposta, nil) ou (nil, erro), sem store, toast…
- desktop_notifications.luau — As notificações do sininho.
- git_provider.luau — conectar uma conta Git (Gitea ou GitHub) ao servidor: monta o comando a partir do formulário e fala…
- healthcheck.luau — o healthcheck de um serviço: do spec para os campos do formulário (texto) e dos campos de volta…
- infra_store.luau — o Model da tela Infra (home/infra.component.gv): bancos, brokers e armazenamentos que o servidor…
- inherited_env.luau — o que um serviço ou um job herda além das próprias variáveis, como seções do `.env` (o mesmo que o…
- job_draft_env.luau — As variáveis do job NOVO: o job ainda não existe, então ficam nesta lista e vão no próprio…
- jobs_api.luau — a conversa com a API dos jobs: devolve (resposta, nil) ou (nil, erro), sem store, toast nem diálogo.
- managed_database.luau — os databases gerenciados que um projeto usa: monta os comandos de criar e atualizar e fala com a…
- migration.luau — iniciar a migração de um banco para um servidor compartilhado.
- project_name.luau — o nome de um projeto.
- recovery_kit.luau — lê o arquivo de recuperação (`.rpkit`) que o daemon gera junto com a chave (Settings → Chave de…
- registry_api.luau — a conversa com a API do registry embutido: devolve (resposta, nil) ou (nil, erro), sem store, toast…
- remote_env_import.luau — "Importar de outro servidor" (docs/plano-importar-env-e-secrets-entre-servidores.md): as contas…
- remote_network.luau — o Model da rede entre servidores (docs/plano-rede-entre-servidores.md): os servidores rustploy…
- routes_store.luau — o Model das rotas próprias (tela Ingress): as rotas do último RouteList, as linhas de caminho do…
- runtime_api.luau — a conversa com a API do runtime (containers, imagens, volumes e redes do host): limpeza em lote e…
- runtime_cleanup.luau — a configuração da limpeza automática do Docker: da `RuntimeCleanupConfig` do daemon para os campos…
- saved_servers.luau — Model dos servidores lembrados no login: a lista de `{url, token}` guardada no `storage` do glacier…
- service_graph.luau — as dependências serviço por serviço: a árvore e o grafo da tela Dependências.
- service_runtime.luau — o que a aba Avançado edita no serviço: réplicas, comando de execução, autostart e auto-deploy pelo…
- service_spec.luau — o spec de um serviço: o que fala com a API (ServiceGet → muta → ServiceUpdate) e o que transforma…
- service_volume.luau — montar um volume num serviço: valida o que se digitou e fala com a API.
- shared_access.luau — dar a um projeto acesso a um item da Infra: o que ele já tem lá, se o nome do recurso serve e o…

### rustploy-gui/views/scripts/handlers/ → gui-handlers.md
- env_owner.luau — Quem guarda as variáveis e os secrets de cada escopo (projeto, serviço, job).

### rustploy-gui/views/scripts/handlers/jobs/ → gui-handlers.md
- job_config.luau — o formulário de configuração de um job (fonte, main service, recorrência).
- job_env_core.luau — a lógica das envs e secrets de UM job, sem depender da janela principal (sem State/Stream/History)…
- job_screen.luau — a tela de um job (shell/explorer/explorer_job): descrição editada no lugar, abas Geral, Variáveis…
- jobs.luau — ações do mini-app Jobs e da aba "Jobs" do projeto: rodar agora, aquecer, pausar/ativar, remover…

### rustploy-gui/views/scripts/handlers/network/ → gui-handlers.md
- network.luau — a rede entre servidores (docs/plano-rede-entre-servidores.md) nas telas: a aba Settings →…
- remote_links.luau — "Conectar serviço remoto", na aba Avançado do serviço (docs/plano-rede-entre-servidores.md)…
- remote_service.luau — o painel do serviço de outro servidor, aberto na pasta Rede do Explorador…

### rustploy-gui/views/scripts/handlers/notifications/ → gui-handlers.md
- notifications.luau — a tela Notificações: busca as listas no daemon, muda algo nele (com o erro ou a confirmação em…

### rustploy-gui/views/scripts/handlers/projects/ → gui-handlers.md
- env_rows.luau — a linha de variável editável no lugar, na aba Variáveis do projeto…
- environments.luau — aba Ambientes do projeto (shell/project_environments.component.gv).
- move_target.luau — O serviço de destino dos "↓ para o serviço" das abas do projeto.
- project_databases.luau — aba "Bancos compartilhados" do projeto (shell/project_databases.component.gv): os databases…
- projects.luau — criar e remover projeto, a descrição e as variáveis dele, e as ações de serviço que os cartões e os…
- secret_rows.luau — o NOME do secret editável no lugar, nas listas de secrets do projeto…
- secrets.luau — aba "Secrets" do projeto: criar/sobrescrever e apagar valores cifrados, e o atalho "usar secret" da…

### rustploy-gui/views/scripts/handlers/services/ → gui-handlers.md
- bundle.luau — copiar um serviço para outro servidor (lado do app principal): o botão "Exportar serviço" da tela…
- deploy_plan.luau — o diálogo com a ordem de um deploy e a caixa "Pular" de cada serviço.
- link_form.luau — a lógica do formulário de vínculo (service/links.component.gv).
- service_backup.luau — aba Dados → "Backup no S3": os backups dos dados do serviço no S3…
- service_description.luau — campo "Descrição" do cabeçalho do serviço (service.component.gv): grava só a descrição com…
- service_jobs.luau — o que a aba Jobs do serviço lista além da fila.
- services.luau — detalhe do serviço (service.component.gv): a fachada.
- stop_all.luau — "Parar tudo": para todos os serviços do servidor, depois de dizer quantos são.
- volumes.luau — tela Volumes (home/volumes.component.gv): cada volume com quem monta (serviço e caminho…
- wizard.luau — wizard "Novo serviço".

### rustploy-gui/views/scripts/handlers/services/detail/ → gui-handlers.md
- common.luau — o que mais de um módulo do detalhe usa.
- copy.luau — o "Copiar" dos botões: copia e avisa.
- data.luau — dados do serviço (aba Dados).
- detail.luau — o fetch completo do painel de detalhe do serviço.
- environment.luau — variáveis de ambiente e segredos.
- execution_logs.luau — logs por execução (aba Logs).
- hub.luau — a tabela `M` do detalhe do serviço: cada módulo de detail/ define as suas funções nela, e…
- lifecycle.luau — ciclo de vida (deploy/reload/stop).
- links.luau — vínculos (dependências, consumidores, pré-deploy).
- migration.luau — migração para banco compartilhado (aba Migrar).
- mounted_volumes.luau — volumes montados (aba Dados).
- registry_picker.luau — select de repositório/tag do registry embutido.
- releases.luau — comparar e voltar release.
- shared_database.luau — servidor de banco compartilhado (aba Databases).
- spec_mutation.luau — ServiceGet → muta → ServiceUpdate.
- webhook.luau — webhook de deploy.

### rustploy-gui/views/scripts/handlers/settings/ → gui-handlers.md
- daemon_restart.luau — acompanha o daemon enquanto ele se atualiza (ou volta de versão) e reinicia.
- language.luau — idioma da interface: restaura o escolhido da última vez, troca ao vivo e lembra.
- recover.luau — Settings → Recuperar: recuperar este servidor a partir do git + chave de recuperação + backups no…
- recovery_key.luau — Settings → Chave de recuperação (docs/arquivo/plano-chave-de-recuperacao.md).
- server_settings.luau — o que o mini-app Configurações busca ao abrir: as configurações do daemon, o token de conexão, os…
- settings.luau — Settings (Web Server) e Settings → Git (provedores Gitea: conectar via OAuth/PAT, atualizar lista…
- state_git.luau — Settings → Sync: a sincronização do estado de infra com um repositório git (Fases 6 e 7 de…

### rustploy-gui/views/scripts/handlers/shell/ → gui-handlers.md
- broadcasts.luau — o que cada janela faz com as mensagens das outras.
- connection.luau — ciclo de vida da sessão: init (semeia o contexto), login e logout.
- desktop_layout.luau — a área de trabalho: os atalhos fixados e os widgets numa grade só, a ordem e a posição de cada um.
- explorer.luau — o Explorador (docs/plano-explorador.md): a árvore à esquerda e, à direita, a pasta, o serviço ou o…
- explorer_actions.luau — o que cada entrada dos menus e cada botão do Explorador faz.
- explorer_api.luau — o que as partes do Explorador (menus, edição, propriedades) pedem a ele.
- explorer_detail.luau — o serviço ou o job aberto dentro do painel do Explorador: carrega o detalhe quando a aba chega nele…
- explorer_edit.luau — o menu Editar do Explorador: renomear no lugar, copiar/recortar/colar serviços e jobs entre…
- explorer_grant.luau — o item da Infra solto num projeto: o diálogo que cria o acesso (e o recurso), e o menu do atalho…
- explorer_group.luau — as ações sobre vários itens do Explorador.
- explorer_layout.luau — onde cada item de uma pasta do Explorador fica na grade.
- explorer_links.luau — "abrir este projeto/serviço/job" a partir de qualquer tela.
- explorer_properties.luau — o diálogo Propriedades de um projeto: descrição, variáveis, secrets e bancos.
- explorer_remote.luau — o que o Explorador faz com um projeto ou serviço de OUTRO servidor (a pasta Rede), além de olhar:
- explorer_tabs.luau — as abas do Explorador.
- mini_apps.luau — abre os mini-apps da área de trabalho, cada um numa janela Glacier própria.
- nav.luau — a visão de cada janela e as abas do serviço.
- seeds.luau — o que toda janela publica ao nascer, antes de qualquer dado do servidor.
- shell_loader.luau — carrega a área de trabalho só depois do login (`lazy_import` em main_window/body): quem abre o app…
- start_menu.luau — o menu Iniciar: os aplicativos e a busca, que acha projetos, serviços, jobs, itens da Infra…
- stream.luau — consumidor do SSE de /api/events: aplica o snapshot periódico (2s) e os eventos vivos do bus…

### rustploy-gui/views/scripts/handlers/windows/ → gui-handlers.md
- log_window.luau — a JANELA de logs (runtime, build ou job) de um serviço/deployment, um motor Glacier próprio e…

### rustploy-gui/views/scripts/infra/ → gui-scripts.md
- download.luau — salvar um arquivo "para baixar" (chave de recuperação, token do registry): vai direto para a pasta…
- revision.luau — Manda os campos do cabeçalho voltarem ao valor do servidor.
- screen_stores.luau — o estado que stream e handlers gravam e as telas leem, agrupado por quem lê (`app_store` do…
- state.luau — estado mutável compartilhado entre todos os handlers/*.luau (mesmo interpretador, mesma tabela…

### rustploy-gui/views/scripts/infra/net/ → gui-scripts.md
- api.luau — cliente HTTP/JSON da API do daemon.
- legacy.luau — um daemon de antes do nome "Runtime" fala `Docker*` / `docker_*`.

### rustploy-gui/views/scripts/presentation/ → gui-scripts.md
- dashboard.luau — builders de lista do dashboard (deployments/projects/ services/docker/ingress/monitoring/deploy…
- explorer_search.luau — a busca por nome do menu Iniciar e do filtro do Explorador.
- explorer_selection.luau — as regras da seleção do Explorador: o que um clique (com Ctrl ou Shift) escolhe, que grupo os itens…
- explorer_tree.luau — a árvore do Explorador (docs/plano-explorador.md): projetos como pastas, serviços e jobs como…
- format.luau — fachada: reexporta os builders de views/scripts/fmt_*.luau sob um único módulo, para os handlers…
- git.luau — builders dos provedores/repositórios/branches Git conectados (Gitea/GitHub) — Settings → Git e o…
- grid_layout.luau — onde cada item fica numa grade de células (a pasta do Explorador e a área de trabalho).
- infra_view.luau — o que a tela Infra lê dos stores, derivado do Model (domain/infra_store): cartões por categoria…
- jobs.luau — formata Job/JobSummary/JobRun (tarefas one-shot via docker-compose) pra exibição: tela global…
- notifications.luau — os textos das notificações e dos lembretes: datas, prazos, antecedências e a situação dos e-mails.
- registry.luau — formata repositórios/tags do registry OCI embutido pra exibição na sub-aba Runtime > Registry.
- registry_view.luau — a lista de tokens do registry no store `registry` (`registry_tokens`, `registry_tokens_count`).
- remote_network.luau — os textos da rede entre servidores (docs/plano-rede-entre-servidores.md): a linha de um servidor na…
- repo_refs.luau — a situação do repositório Git de cada serviço e job (`repo_refs` do snapshot).
- running.luau — painel "Em execução".
- runtime_cleanup.luau — resumo textual da limpeza automática de Docker (Settings → Manutenção).
- service_detail.luau — builders da tela de detalhe de serviço (source, healthcheck, env vars, logs, deployments, domains…
- service_overview.luau — o cabeçalho e a aba "Geral" do serviço aberto no Explorador: de onde ele vem, como roda, o que…
- state_git.luau — a sincronização do estado com o git (Fases 6 e 7 de docs/arquivo/plano-backup-estado-em-git.md)…
- time.luau — timestamps e durações.
- types.luau — tipos compartilhados entre os submódulos fmt_*.luau (as formas dos modelos que chegam via…
- util.luau — busca, codificação de array e mapas de estado (paleta = view.rs).

### rustploy-gui/views/scripts/support/ → gui-scripts.md
- filters.luau — Filtros das listas (Runtime e Volumes).
- helpers.luau — utilitários puros compartilhados pelos handlers_*.luau (sem estado, sem I/O).
- hour_minute.luau — "HH:MM" ↔ hora e minuto, saturando na faixa válida.

### rustploy-gui/views/scripts/types/ → gui-scripts.md
- kinds.luau — os valores fixos que as telas e os scripts dividem.
- protocol.luau — GERADO pelo daemon (src/protocol/luau_types.rs) a partir do esquema de `Command`, `Response` e…
- rows.luau — as linhas de lista que mais de uma tela mostra: opções de select e o histórico de execuções.
- snapshot.luau — o snapshot do painel (`Command::Snapshot` e o SSE), com os tipos gerados do daemon…

### rustploy-gui/views/service/ → gui-views.md
- service.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/service/access/ → gui-views.md
- access.component.gv — Aba "Acessos" de um item da Infra (handlers/platform/infra.luau): quais projetos o alcançam, o que…
- access.vm.luau — acessos do item da Infra aberto: tirá-lo da Infra, apagar um banco/bucket e revogar o acesso de um…

### rustploy-gui/views/service/advanced/ → gui-views.md
- advanced.component.gv — Aba Avançado do serviço: autostart, auto-deploy pelo registry, dependências (ordem de subida) e…
- advanced.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/service/backup_policy/ → gui-views.md
- backup_policy.component.gv — Política de backup no S3: liga, frequência, horário (UTC), cópias e parar o serviço.
- backup_policy.vm.luau

### rustploy-gui/views/service/connection/ → gui-views.md
- connection.component.gv — Connection (valores copiáveis)
- connection.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/service/dados/ → gui-views.md
- dados.component.gv — Dados do serviço: exportar/importar os volumes (ou o dump do banco)
- dados.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/service/databases/ → gui-views.md
- databases.component.gv — Databases (só no servidor compartilhado): os databases dele, para quais projetos, com Editar.
- databases.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/service/deployments/ → gui-views.md
- deployments.component.gv — Deployments
- deployments.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/service/domains/ → gui-views.md
- domains.component.gv — Domains (editável): lista de rotas HTTP (domínio → porta de container, TLS por rota), mais o form…
- domains.vm.luau — aba Domains: o que está sendo digitado nos dois formulários (domínio e porta TCP) e os comandos da…

### rustploy-gui/views/service/edit_shared_database/ → gui-views.md
- edit_shared_database.component.gv — Edição de um database compartilhado: variável, limites e como entregar.
- edit_shared_database.vm.luau

### rustploy-gui/views/service/environment/ → gui-views.md
- environment.component.gv — Environment
- environment.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/service/export_data/ → gui-views.md
- export_data.component.gv — Exportar os dados do serviço, cifrados ou não.
- export_data.vm.luau

### rustploy-gui/views/service/general/ → gui-views.md
- general.component.gv — General (source / build, editável)
- general.vm.luau

### rustploy-gui/views/service/general_compose/ → gui-views.md
- general_compose.component.gv — Editor do YAML de um serviço Compose (bancos/brokers); o corpo do `if @service_source_kind ==…

### rustploy-gui/views/service/general_git/ → gui-views.md
- general_git.component.gv — Sub-aba Git do provider: URL/imagem crua; corpo do `if @provider_tab == "git"` de…

### rustploy-gui/views/service/general_gitea/ → gui-views.md
- general_gitea.component.gv — Sub-aba conta conectada (Gitea/GitHub): picker conta/repo/branch; corpo do `if @provider_tab ==…

### rustploy-gui/views/service/general_registry/ → gui-views.md
- general_registry.component.gv — Sub-aba Registry do provider: escolhe repositório e tag do registry embutido; corpo do `if…

### rustploy-gui/views/service/general_zip/ → gui-views.md
- general_zip.component.gv — Sub-aba Zip do provider: upload local com Dockerfile na raiz; corpo do `if @provider_tab == "zip"`…

### rustploy-gui/views/service/healthcheck/ → gui-views.md
- healthcheck.component.gv — Healthcheck (editável)
- healthcheck.vm.luau — aba Healthcheck: os campos em edição.

### rustploy-gui/views/service/infra_grant/ → gui-views.md
- infra_grant.component.gv — Dar a um projeto acesso a um item da Infra (banco, vhost, bucket ou a instância).
- infra_grant.vm.luau — dar a um projeto acesso ao item da Infra aberto (instância inteira, ou um banco/bucket com nome).

### rustploy-gui/views/service/jobs/ → gui-views.md
- jobs.component.gv — Aba "Jobs" do serviço: a fila de pré-deploy, na ordem em que roda, e os jobs que têm este serviço…
- jobs.vm.luau — a aba Jobs do serviço: "Novo job" já com o serviço e abrir um job.

### rustploy-gui/views/service/links/ → gui-views.md
- links.component.gv — Vínculos: os serviços que este USA (docs/plano-recursos-e-vinculos.md).
- links.vm.luau

### rustploy-gui/views/service/logs/ → gui-views.md
- logs.component.gv — Aba Logs do detalhe do serviço (importada por service.component.gv).
- logs.vm.luau — a aba Logs: a lista "Execuções anteriores" e a seleção são do ViewModel.

### rustploy-gui/views/service/migrar/ → gui-views.md
- migrar.component.gv — Migrar este banco para um servidor compartilhado
- migrar.vm.luau

### rustploy-gui/views/service/new_shared_database/ → gui-views.md
- new_shared_database.component.gv — Novo database num servidor compartilhado, para um projeto consumidor.
- new_shared_database.vm.luau

### rustploy-gui/views/service/pick_and_add/ → gui-views.md
- pick_and_add.component.gv — Escolher um item e adicioná-lo: dependência, consumidor ou job de pré-deploy.
- pick_and_add.vm.luau

### rustploy-gui/views/service/remote_links/ → gui-views.md
- remote_links.component.gv — Remote links: os serviços de OUTROS servidores rustploy que este usa…
- remote_links.vm.luau — o estado do formulário "Conectar serviço remoto"; a lógica está em…

### rustploy-gui/views/service/runtime/ → gui-views.md
- runtime.component.gv — O formulário de execução da aba Avançado: réplicas, comando de execução, autostart e auto-deploy…
- runtime.vm.luau — o formulário de execução da aba Avançado (réplicas, comando, autostart, auto-deploy).

### rustploy-gui/views/service/volume_attach/ → gui-views.md
- volume_attach.component.gv — O formulário "montar volume" da aba Data: um volume existente (ou um nome novo), o caminho no…
- volume_attach.vm.luau — o formulário "montar volume" da aba Data: o volume existente (ou um nome novo), o caminho no…

### rustploy-gui/views/service_export_window/ → gui-views.md
- service_export_window.screen.gv — Janela "Exportar serviço": motor Glacier próprio, aberto por open_window a partir do app principal…

### rustploy-gui/views/service_export_window/export_body/ → gui-views.md
- export_body.component.gv
- export_body.vm.luau — a janela "Exportar serviço": o usuário marca quais variáveis do PROJETO levar (o rustploy não sabe…

### rustploy-gui/views/shell/deployments/ → gui-views.md
- deployments.component.gv — Lista de deployments (view = deployments); importada por shell.component.gv.
- deployments.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/shell/destroy_environment/ → gui-views.md
- destroy_environment.component.gv — O corpo de "Destruir ambiente": o nome digitado é a confirmação, com a escolha de apagar os dados.
- destroy_environment.vm.luau

### rustploy-gui/views/shell/environment_compare/ → gui-views.md
- environment_compare.component.gv — A comparação de um ambiente com a origem, com Promover e Trazer por serviço.
- environment_compare.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/shell/explorer/ → gui-views.md
- explorer.component.gv — O Explorador: a árvore à esquerda e, à direita, as abas com a pasta, o serviço ou o job aberto.
- explorer.vm.luau — os cliques e os atalhos do Explorador; a lógica está em handlers/shell/explorer.luau.

### rustploy-gui/views/shell/explorer/explorer_bar/ → gui-views.md
- explorer_bar.component.gv — A barra de ferramentas: voltar, avançar, nível acima, o endereço e os botões de ação da pasta…

### rustploy-gui/views/shell/explorer/explorer_dialog/ → gui-views.md
- explorer_dialog.component.gv — A casca de todo diálogo do Explorador: o fundo que prende o clique, o cartão, o título, o subtítulo…

### rustploy-gui/views/shell/explorer/explorer_drag/ → gui-views.md
- explorer_drag.component.gv — O arrasto com significado do Explorador, na árvore e na pasta: um item da Infra se leva a um…

### rustploy-gui/views/shell/explorer/explorer_folder/ → gui-views.md
- explorer_folder.component.gv — A pasta aberta: o título, a ordem, a vista e os itens em grade ou tabela.

### rustploy-gui/views/shell/explorer/explorer_folder_menu/ → gui-views.md
- explorer_folder_menu.component.gv — O menu de botão direito na parte vazia: da pasta aberta ou, com `tree = true`, da árvore.

### rustploy-gui/views/shell/explorer/explorer_grant/ → gui-views.md
- explorer_grant.component.gv — O corpo do diálogo "Dar acesso", aberto ao soltar um item da Infra num projeto.
- explorer_grant.vm.luau — os campos do diálogo "Dar acesso"; a lógica está em handlers/shell/explorer_grant.luau.

### rustploy-gui/views/shell/explorer/explorer_job/ → gui-views.md
- explorer_job.component.gv — O job aberto no Explorador: o cabeçalho, as ações e as abas.
- explorer_job.vm.luau — a tela de um job: trocar de aba e as ações do cabeçalho.

### rustploy-gui/views/shell/explorer/explorer_menu/ → gui-views.md
- explorer_menu.component.gv — O menu de botão direito de um item (na árvore e na pasta): o conteúdo escrito dentro da tag fica na…

### rustploy-gui/views/shell/explorer/explorer_menubar/ → gui-views.md
- explorer_menubar.component.gv — A barra de menus do Explorador: Arquivo, Editar e Exibir, e os atalhos de teclado das mesmas ações.

### rustploy-gui/views/shell/explorer/explorer_new_project/ → gui-views.md
- explorer_new_project.component.gv — O corpo do diálogo "Novo projeto" (ou "Novo ambiente"): só o nome; Enter cria.

### rustploy-gui/views/shell/explorer/explorer_properties/ → gui-views.md
- explorer_properties.component.gv — O corpo do diálogo Propriedades de um projeto ou ambiente: o resumo e a descrição, as variáveis, os…
- explorer_properties.vm.luau — as abas e o fechar do diálogo; a lógica está em handlers/shell/explorer_properties.luau.

### rustploy-gui/views/shell/explorer/explorer_remote_properties/ → gui-views.md
- explorer_remote_properties.component.gv — O corpo do diálogo Propriedades de um projeto ou serviço de OUTRO servidor: o resumo e, só para…
- explorer_remote_properties.vm.luau — as abas, as caixas de marcar e os botões do diálogo Propriedades de um projeto ou serviço de outro…

### rustploy-gui/views/shell/explorer/explorer_remote_service/ → gui-views.md
- explorer_remote_service.component.gv — O serviço de outro servidor rustploy, aberto na pasta Rede: só mostra o que o ServiceList remoto…
- explorer_remote_service.vm.luau — os botões do serviço remoto; a lógica está em handlers/network/network.luau.

### rustploy-gui/views/shell/explorer/explorer_service/ → gui-views.md
- explorer_service.component.gv — O serviço aberto no Explorador: o cabeçalho, as ações e as abas.
- explorer_service_general.component.gv — A aba Geral: o motivo da última falha, a origem, a execução e o consumo.
- explorer_service_tab.component.gv — Um botão da faixa de abas de um serviço ou job.

### rustploy-gui/views/shell/explorer/explorer_tabs/ → gui-views.md
- explorer_tabs.component.gv — As abas do Explorador e o botão de abrir mais uma.

### rustploy-gui/views/shell/explorer/explorer_tree/ → gui-views.md
- explorer_tree.component.gv — A árvore do Explorador: Projetos, Infra e o sistema.

### rustploy-gui/views/shell/project_databases/ → gui-views.md
- project_databases.component.gv — Aba "Bancos compartilhados" do projeto: os databases gerenciados que o projeto usa (a env var é do…
- project_databases.vm.luau — aba "Bancos compartilhados" do projeto: o formulário de "usar um banco compartilhado", a edição de…

### rustploy-gui/views/shell/project_env/ → gui-views.md
- project_env.component.gv — Aba Variáveis do projeto.
- project_env.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/shell/project_secrets/ → gui-views.md
- project_secrets.component.gv — Aba Secrets do projeto; a condição de carregamento vai na chamada.
- project_secrets.vm.luau — os botões da tela; a lógica está nos handlers.

### rustploy-gui/views/styles/ → gui-views.md
- app.gss — Rustploy — glacier-ui stylesheet.
- cards.gss — Os cartões de serviço e job.
- explorer.gss
- home.gss — As visões da casca.
- service.gss — As telas de um serviço.
- theme.json
- workspace.gss — Janelas de ferramenta com a cara do Explorador Settings, Runtime, Ingress e Gerenciador de tarefas.

### rustploy-shared/
- .gitignore
- Cargo.toml — Shared types and protocol definitions for the Rustploy PaaS platform
- rust-toolchain.toml

### rustploy-shared/src/
- lib.rs — Tipos compartilhados entre o daemon e os clientes: domínio, protocolo e nomes derivados.
- naming.rs — Nomes derivados de um projeto ou serviço: containers, redes, stacks Compose e aliases DNS.

### rustploy-shared/src/domain/
- audit.rs — Auditoria de valores em claro no estado de infra (plano `docs/plano-backup-estado-em-git.md`, R6).
- data_backup.rs — Backup dos dados dos serviços para um S3.
- database.rs
- deployment.rs
- docker_inventory.rs
- env.rs
- git.rs
- ingress.rs
- job.rs
- metrics.rs
- mod.rs — Modelos de domínio: projeto, serviço e suas fontes, deployment, jobs, bancos, registry e inventário…
- project.rs
- registry.rs
- service.rs
- service_bundle.rs
- service_data.rs — Dados de um serviço (volumes) que podem ser exportados e importados.
- source.rs
- state_git.rs — Sincronização do estado de infra com um repositório git (plano…
- update.rs — Verificação de versão: o que o daemon responde a `Command::CheckUpdate`.
- wizard.rs

### rustploy-shared/src/protocol/
- command.rs — `Command`: tudo o que o cliente pede ao daemon.
- event.rs — `Event`: o que o SSE entrega ao cliente.
- logs.rs — Linhas de log: stream de origem e entradas de container/build.
- mod.rs — Protocolo da API: `Command` (o que o cliente pede), `Response` e `Event` (o que o SSE entrega).
- response.rs — `Response`: a resposta a cada `Command`.

### rustploy-shared/update-core/
- Cargo.toml — Shared update logic for the Rustploy daemon and desktop app: release version comparison

### rustploy-shared/update-core/src/ → update-core.md
- dpkg_version.rs — Comparação de versões de **pacote Debian** (`1:0.1.10-1`), pelo algoritmo da política Debian (o…
- installer.rs — A instalação de um pacote assinado, em duas fases:
- lib.rs — Lógica de atualização comum ao daemon e ao app: um só lugar decide se uma versão é mais nova que…
- outcome.rs — O resultado da última atualização, gravado pelo updater (root) e lido pelo daemon depois de…
- package.rs — A decisão "este pacote assinado pode ser instalado aqui?", como função pura: cruza o que a…
- release.rs — Os arquivos de uma release do GitHub e a escolha do pacote certo para esta máquina.
- signature.rs — Verificação da assinatura minisign de um pacote e leitura do comentário confiável.
- staging.rs — Cópia segura do pacote para um diretório que só o root controla.
- system.rs — Tudo que o updater pede ao sistema (rodar comando, esperar) passa por aqui, para os testes trocarem…
- version.rs — Comparação de versões de release (semver), tolerante ao `v` das tags.

### rustploy-shared/update-core/tests/fixtures/
- other.pub
- payload.bin
- payload.bin.minisig
- payload.noclaims.minisig
- test.pub

### rustploy-skills/
- CHANGELOG.md — Changelog
- README.md — rustploy-skills

### rustploy-skills/.claude-plugin/
- marketplace.json

### rustploy-skills/plugins/rustploy-apps/.claude-plugin/
- plugin.json

### rustploy-skills/plugins/rustploy-apps/skills/rustploy-app/
- SKILL.md — Apps da Itemize no rustploy-ms
- templates/ — esqueleto de app (backend + frontend) que a skill rustploy-app copia (34 arquivos, não indexados)

### rustploy-skills/plugins/rustploy-apps/skills/rustploy-app/references/
- backend-rust-axum.md — Backend: Rust + Axum + Postgres, em camadas
- dns-hostinger.md — Subdomínio na Hostinger e HTTPS no rustploy
- erros-comuns.md — Erros que acontecem (e como evitar)
- frontend-vue.md — Frontend: Vue 3 + Vite + TypeScript, servido por nginx
- rustploy-mcp.md — Operar o rustploy-ms pelo MCP

### rustploy-ui/
- LICENSE
- README.md — rustploy-ui
- glacier-lib.toml

### rustploy-ui/components/ → ui.md
- badge.gv — Ponto e rótulo na cor que o app manda.
- loading_row.gv — Um spinner e "Carregando dados…", ou o texto de `note`.
- picker_row.gv — Linha de escolha: título e subtítulo à esquerda, um botão à direita.
- stat_card.gv — Um número com o rótulo em cima.
- state_cell.gv — Estado numa tabela: ponto e rótulo na cor de `kind` (ok, bad, info, warn ou muted).
- tab_button.gv — Uma aba, acesa quando `current` é `target`.
- window_frame.gv — Moldura de uma janela sem decoração: as bordas e os cantos redimensionam, e o conteúdo vai no meio.

### rustploy-ui/locales/
- en.json
- pt-BR.json

### rustploy-ui/styles/ → ui.md
- colors.gss — As cores padrão.

### tools/
- check-gui.sh
- glacier-check.baseline
- luau-any.baseline
- sign-release.sh

### tools/e2e/
- honeypot.py
- server.py
- upgrade.py

### tools/indexer/
- Cargo.lock
- Cargo.toml — Gera docs/indice/: índice de arquivos e símbolos para busca barata por agentes

### tools/indexer/src/ → tools.md
- commands.rs — `comandos.md`: uma linha por variante de `Command` ligando as três pontas de uma feature: o handler…
- main.rs — Gera `docs/indice/`: um mapa de arquivos e símbolos pensado para um agente achar "onde está a…
- script.rs — Índice dos arquivos que não são Rust: scripts Luau e JS, templates `.gv` (e o nome antigo `.gvb`…

### tools/smoke/
- README.md — Bancada de smoke visual da GUI
- daemon.toml
- down.sh
- fake_daemon.json
- fake_daemon.py
- gui.sh
- seed.sh
- ui.py
- up.sh
- windows.ps1
- windows_menu.py
