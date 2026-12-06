# Rustploy × Dokploy: quem tem o quê, e o que falta para alcançar

> **Estudo** (2026-11-15). Não é plano de implementação. O lado Dokploy veio do README do GitHub e de ~40 páginas de
> `docs.dokploy.com/docs/core`, sem versão fixa (branch `canary`). O lado Rustploy veio do código (`domain/`,
> `protocol/command.rs`, `features/`) e dos planos em `docs/`. O que não deu para confirmar está marcado com **(?)**.

## 1. Antes da tabela: os dois não têm o mesmo formato

Comparar linha a linha engana se a gente não acertar o contexto primeiro:

- **Escala.** O Dokploy nasceu multi-servidor: um painel controla o servidor local, servidores remotos por SSH,
  nós de um Docker Swarm e servidores só de build. O Rustploy é **single-node por desenho**: um daemon por
  máquina; para várias máquinas, um cliente fala com vários daemons.
- **Proxy.** O Dokploy usa o Traefik (labels no Compose, file provider nas apps). O Rustploy tem **proxy próprio**
  (`features/ingress/`), com a tabela de rotas em memória. Por isso o swap sem downtime é nativo, mas cada recurso
  de roteamento (redirect, basic auth, path…) precisa ser escrito à mão.
- **Interface.** Dokploy: só web (Next.js + Postgres + Redis no servidor). Rustploy: app desktop (glacier-ui) +
  webui servida pelo daemon + MCP para agentes.
- **Backup da infra** (o ponto que você levantou):
  - **Dokploy:** "self-backup", que é um zip do Postgres do Dokploy + `/etc/dokploy` mandado para um destino S3.
    A restauração apaga e substitui tudo.
  - **Rustploy:** o estado vive em **YAML, versionado num repositório git privado** (`state_git`), com segredos
    cifrados por `age` e uma **chave de recuperação**. É mais forte que um zip: tem histórico, diff, edição à mão
    (`rustploy-cli secret encrypt`), sincronização com resolução de conflito e auditoria.
  - **Dados dos serviços:** os dois mandam para S3. Equivalentes no destino; o Rustploy amarra isso a uma tela de
    recuperação que reconstrói tudo sozinha (git + chave, S3 só para os dados).

## 2. Tabela por área

Legenda: ✅ tem · 🟡 parcial / de outro jeito · ❌ não tem

### Origem e build

| Funcionalidade | Dokploy | Rustploy | Nota |
|---|---|---|---|
| Imagem de registry | ✅ | ✅ | |
| Git genérico (HTTPS/SSH) | ✅ | ✅ | Rustploy: credenciais/usuário no `GitSource` |
| Provedor GitHub | ✅ | ✅ | OAuth/PAT |
| Provedor Gitea | ✅ | ✅ | |
| Provedor GitLab / Bitbucket | ✅ | 🟡 | só como git genérico, sem listar repo/branch nem webhook dedicado |
| Upload de .zip | ✅ | ✅ | `ArchiveSource` |
| Compose | ✅ | ✅ | Rustploy escolhe o container do ingress (`ingress_service`) |
| Compose "raw" (colado no editor) | ✅ | ✅ | `ComposeSource.content` |
| Dockerfile (path, contexto, stage) | ✅ | ✅ | |
| Build args / build secrets | ✅ | ❓ (?) | não confirmei no `GitSource` |
| **Nixpacks / Railpack / Heroku / Paketo / static** | ✅ | ❌ | Rustploy exige Dockerfile |
| Watch paths | ✅ | ✅ | |
| Submodules | (?) | ✅ | |
| Patches (editar arquivo antes do build) | ✅ | ❌ | |
| Build em servidor separado | ✅ | ❌ | |
| Builds concorrentes configuráveis | ✅ | 🟡 | fila de deploy com promover/reordenar/pausar; paralelismo (?) |

### Deploy e ciclo de vida

| Funcionalidade | Dokploy | Rustploy | Nota |
|---|---|---|---|
| Auto-deploy por webhook | ✅ | ✅ | |
| Deploy por push no registry | ✅ (Docker Hub) | ✅ | registry embutido, `registry_auto_deploy` |
| Rollback | ✅ (via registry externo / Swarm) | ✅ | `DeployRollback` |
| Zero-downtime | 🟡 (Swarm + `/health` + curl na imagem) | ✅ | nativo: healthcheck HTTP/TCP/Docker + troca atômica de rota |
| Healthcheck | 🟡 (só em Swarm) | ✅ | |
| **Preview deployments por PR** | ✅ | ❌ | |
| Cancelar deploy | ✅ (só na fila) | ✅ | `DeployAbort` |
| Réplicas | ✅ (Swarm) | ✅ | |
| Limites de CPU/memória | ✅ | ✅ | |
| Comando de execução | ✅ | ✅ | `run_command`/`run_args` |
| Dependências entre serviços + autostart no boot | ❌ (?) | ✅ | `DeployWithDependencies`, `autostart` |
| Gate pré-deploy (job que precisa passar) | ❌ | ✅ | `pre_deploy_job_ids` |
| Aquecer build (cache quente/frio) | ❌ | ✅ | |
| Exportar/importar serviço entre servidores | ❌ (?) | ✅ | bundle com dados |

### Rede, domínios e TLS

| Funcionalidade | Dokploy | Rustploy | Nota |
|---|---|---|---|
| Vários domínios por serviço, porta por domínio | ✅ | ✅ | |
| Let's Encrypt automático | ✅ | ✅ | HTTP-01 |
| Redirect HTTP→HTTPS | ✅ | ✅ | |
| Domínio grátis de teste (traefik.me) | ✅ | ❌ | |
| **Path / strip path / internal path** | ✅ | ❌ | rota é só por host |
| **Redirects por regex, www→raiz** | ✅ | ❌ | |
| **Basic auth na frente do app** | ✅ | ❌ | |
| **Certificado próprio (upload)** | ✅ | ❌ | |
| Wildcard / DNS-01 | 🟡 | ❌ | |
| Regras cruas do proxy | ✅ (Traefik) | ❌ | o proxy é próprio, não faz sentido igual |
| Portas TCP/UDP publicadas | ✅ TCP/UDP | 🟡 só TCP | até 8, porta automática e firewall (ufw) |
| Rede isolada por projeto | (?) | ✅ | |
| Diagnóstico de rota (502) | ❌ | ✅ | `ingress_routes`/`ingress_reconcile` |
| DNS gerenciado (Cloudflare/Route53) | ✅ Enterprise | ❌ | |

### Bancos e dados

| Funcionalidade | Dokploy | Rustploy | Nota |
|---|---|---|---|
| Banco como tipo de serviço (PG, MySQL, MariaDB, Mongo, Redis) | ✅ | 🟡 | via template/Compose, sem tela própria de "Database" |
| Servidor de banco compartilhado com databases por projeto | ❌ | ✅ | PG/MySQL/Mongo, usuário dedicado, limites |
| Assistente de migração para o banco compartilhado | ❌ | ✅ | |
| Backup de banco para S3 (agendado + manual) | ✅ | ✅ | dump lógico + volumes |
| Backup de volumes nomeados para S3 | ✅ | ✅ | Rustploy cobre todos os motores |
| Restaurar | ✅ (para volume novo) | ✅ | e recuperação total do servidor |
| Exportar dados manualmente (arquivo) | ❌ (?) | ✅ | `.rpdata` |
| Backup da infra | ✅ zip → S3 | ✅ **git cifrado** | ver §1 |

### Variáveis, segredos e jobs

| Funcionalidade | Dokploy | Rustploy | Nota |
|---|---|---|---|
| Env por projeto e por serviço | ✅ (+ ambiente) | ✅ | Rustploy não tem o nível "environment" |
| Referência entre variáveis (`${{project.X}}`) | ✅ | (?) | |
| Segredos cifrados em repouso | (?) | ✅ | `age` |
| **Provedores externos (Vault, Infisical, AWS SM, Doppler…)** | ✅ | ❌ | |
| Gerar/rotacionar segredo | ❌ | ❌ | projetado em `plano-geracao-e-rotacao-de-segredos.md` |
| Histórico/restauração de env | ❌ (?) | ✅ | `EnvBackupList/Restore` |
| Jobs agendados | ✅ cron | 🟡 | intervalo em horas, diário ou semanal; sem expressão cron |
| Tipos de job | exec no container, no host, no Dokploy | compose efêmero ligado a um serviço | modelos diferentes; falta "rodar comando no container que já está no ar" |

### Observar e operar

| Funcionalidade | Dokploy | Rustploy | Nota |
|---|---|---|---|
| Logs em tempo real | ✅ | ✅ | |
| Logs de runtime persistidos (sobrevivem ao swap) | ❌ (?) | ✅ | `LogsHistory` |
| Métricas CPU/mem/rede por container, host CPU/mem/disco | ✅ | ✅ | |
| **Alertas por limiar (CPU/mem)** | ✅ | ❌ | |
| **Notificações (Slack, Discord, Telegram, e-mail, ntfy, Gotify, webhook…)** | ✅ 12 canais | ❌ | só notificação de desktop no app |
| Exportar logs/métricas (Loki, Prometheus, Datadog…) | ✅ | ❌ | |
| **Terminal web no container** | ✅ | ❌ | |
| **Navegador de arquivos do container** | ✅ | ❌ | |
| Limpeza do Docker agendada | ✅ | ✅ | |
| Inventário Docker (imagens, volumes, redes) | (?) | ✅ | |
| Registry | 🟡 externo | ✅ **embutido** | com tokens, retenção e GC |
| Backend Podman | ❌ | ✅ | |
| Auto-update do daemon com rollback | (?) | ✅ | |

### Acesso, multi-servidor, integrações

| Funcionalidade | Dokploy | Rustploy | Nota |
|---|---|---|---|
| **Usuários, organizações, papéis (Owner/Admin/Member)** | ✅ | ❌ | Rustploy tem um token mestre + uma chave de visitante (`observer`/`operator`) |
| 2FA / passkeys | ✅ | ❌ | |
| SSO OIDC/SAML, SCIM, audit log, whitelabel | ✅ Enterprise | ❌ | |
| **Servidores remotos (SSH) num painel só** | ✅ | ❌ | por desenho; o cliente com várias conexões está em `plano-multi-login-clients.md` |
| Docker Swarm / cluster | ✅ | ❌ | |
| API | ✅ REST com x-api-key | ✅ `POST /api/rpc` | |
| Agente de IA | 🟡 LLM próprio (gera compose, analisa log) | ✅ **MCP** | o agente de fora opera o servidor inteiro |
| CLI | (?) + comunidade | 🟡 | `rustploy-cli` só cifra/decifra segredo |
| Templates | ✅ 600+ | ✅ ~386 | mesmo formato de blueprint |
| Cliente desktop | ❌ | ✅ | |

## 3. Onde o Rustploy já está na frente

Estado da infra em git cifrado, recuperação de desastre guiada, zero-downtime e healthcheck sem Swarm,
dependências e autostart, gate pré-deploy, registry embutido, banco compartilhado com migração assistida, log de
runtime persistido, diagnóstico de rota, MCP, Podman, cliente desktop, exportar e importar serviço com dados.

## 4. O que falta para alcançar, em ordem de peso

A ordem segue o que mais aparece no uso diário de quem vem do Dokploy, não o que é mais fácil de fazer.

### Prioridade 1: o usuário sente falta na primeira semana

1. **Build sem Dockerfile** (Railpack, sucessor do Nixpacks, mais "static" com nginx). É o que permite "aponta o
   repo e sobe". Rodar o binário do Railpack como etapa antes do build no executor resolve, sem reinventar nada.
2. **Notificações**: deploy falhou/subiu, backup falhou, servidor reiniciou. Comece com webhook genérico +
   Telegram + Discord + e-mail (SMTP). Os eventos já existem no barramento interno; falta só a saída.
3. **Terminal web no container** (exec + websocket/SSE). Nos dois clientes, o que no iced não é trivial.
4. **Alertas por limiar** de CPU/mem/disco, usando as métricas que já são coletadas e saindo pelas notificações
   do item 2.
5. **Recursos do proxy**: redirect (incluindo www→raiz), basic auth, rota por path com strip prefix, upload de
   certificado próprio. Como o proxy é próprio, cada um é uma regra na tabela de rotas.

### Prioridade 2: completa a paridade

6. **Preview deployments por PR** (GitHub e Gitea), com limite por app e limpeza ao fechar o PR. Depende de
   domínio wildcard, que leva ao item 7.
7. **Wildcard / ACME DNS-01** (Cloudflare primeiro).
8. **Jobs com expressão cron** e um tipo "rodar comando no container em execução" (exec), além do compose efêmero.
9. **Usuários de verdade**: vários logins com papéis e 2FA. Hoje o modelo é token mestre + visitante; o
   `AGENTS.md` já aponta o gate de bearer em `api/http_api.rs` como o ponto único onde escopo entraria.
10. **GitLab e Bitbucket** como provedores (listar repo/branch, webhook).
11. **Provedores externos de segredo** (Vault/OpenBao, Infisical, Doppler…), resolvidos na hora do deploy.
12. **Navegador de arquivos** do container (ler/baixar/subir).
13. **Tela de "Banco"** como tipo de serviço de primeira classe (PG/MySQL/MariaDB/Mongo/Redis), em vez de template
    Compose, com porta externa e string de conexão.
14. **Exportar logs e métricas** (Prometheus remote-write e Loki bastam para a maioria).
15. UDP nas portas publicadas; build args/secrets se não existirem (?); patches antes do build.

### Prioridade 3: decisão de produto, não lacuna

- **Multi-servidor / Swarm / build server.** Alcançar o Dokploy aqui muda a natureza do Rustploy. O caminho
  coerente com o desenho atual é o **cliente com várias conexões** (`plano-multi-login-clients.md`) e, talvez,
  uma visão agregada de vários daemons, sem controlar uma máquina pela outra.
- **SSO/SCIM/whitelabel/audit log**: só faz sentido depois do item 9.
- **IA embutida**: o Rustploy escolheu expor tudo via MCP para um agente externo. Isso cobre "gerar compose" e
  "analisar log" sem embutir chave de LLM no servidor.

### Dívidas próprias que também pesam na comparação

Do `AGENTS.md`, Parte 4: `ServiceUpdate` substitui tudo em vez de aplicar patch pela `/api/rpc`; não há schema
gerado do protocolo; não há CLI de operação (a REST + CLI + GitHub Actions do Dokploy são o que deixa integrar
em CI sem cliente gráfico).
