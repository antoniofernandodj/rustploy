# Plano: completar o MVVM da GUI, por área (começando por jobs)

**Status (2026-12-14):** Etapa 3 concluída — `ctx` zerado nas views (código, comentários e testes), entregue na
v0.1.136 (ver "Entrega v0.1.136" no fim); janelas auxiliares sem script na v0.1.139. **Histórico (2026-12-09):** dono autorizou (commit e push, nunca release). **ATENÇÃO: só a 1ª etapa (o `.gv` chama só comandos de VM) está feita; os scripts NÃO foram absorvidos — ver "Etapa 2" no fim.** Feitos na 1ª etapa: F0, jobs, platform, settings, projects, services e shell — ver "Andamento"
no fim. Depende do que já existe:
`docs/plano-viewmodel.md` (o motor e os formulários), `docs/plano-tipagem-viewmodel-sintaxe.md` (tipos) e a
reorganização em camadas de `views/scripts/` (passos 1–3, no `AGENTS.md`).

## Por que este plano existe (em linguagem simples)

Hoje o MVVM entrou **só nas telas de formulário**. Medido no código em 2026-12-09:

- 222 funções globais em `handlers/` (o `.gv` as chama pelo nome) contra 140 comandos de ViewModel;
- das 60 telas com ViewModel, 54 só **delegam**: o ViewModel guarda o que se digita e chama o handler, que continua
  sendo o dono do trabalho;
- o `ctx` (a "mochila" de estado do app inteiro) declara 275 campos, num espaço de nomes único e plano.

Isso funciona, mas tem três custos que já nos morderam: (1) para entender um botão é preciso abrir o `.gv`, um handler
global e uns 5 campos do `ctx` espalhados; (2) funções globais dividem um espaço só e se sobrescrevem em silêncio;
(3) o estado compartilhado mal alocado foi a origem de todos os bugs de campo de texto que tivemos (cursor que volta
ao início, campo que não grava).

Completar o MVVM **não muda o que o usuário vê**. O ganho é de manutenção: cada tela vira uma unidade (o `.gv`, o
`.vm.luau` ao lado e o Model que fala com a API), testável sem montar o app.

## O que significa "uma área está completa"

Para cada área, a definição de pronto é a mesma:

1. **Nenhum `.gv` da área chama função global** de `handlers/`: tudo é comando de ViewModel.
2. A conversa com a API mora num **Model** (`domain/` ou `handlers/<área>/…_api.luau`) que **não toca no `ctx`** e não
   abre toast nem diálogo: devolve o resultado, e o ViewModel decide o que mostrar.
3. Os campos de `ctx` que só essa área usava **saem** do `ctx.d.luau`; sobra no `ctx` apenas o **estado de aplicação**
   (a seleção atual, a navegação, o snapshot ao vivo), que não pertence a nenhuma tela.
4. Os testes da área passam a testar o ViewModel (`viewmodel_test`) e o Model; os testes de tela continuam.
5. `tests/layers.rs`, o lint e a linha de base do `glacier check` **não pioram**; o número de funções globais da área
   vai a **zero**.
6. **Smoke visual real** da área, com clique (ver F0 abaixo), antes de commitar o fim da área.

## Medição por área (2026-12-09)

| Área (`handlers/…`) | Arquivos | Linhas | Funções globais | Campos de `ctx` que toca | Observação |
|---|---|---|---|---|---|
| **jobs** | 7 | 1.852 | 27 | 31 | isolada; tem uma janela própria (motor à parte) |
| platform (ingress, infra, runtime, deploy engine, registry) | 6 | 1.503 | 30 | 52 | telas independentes entre si |
| settings | 5 | 1.565 | 26 | 66 | várias abas, algumas já com ViewModel |
| projects | 9 | 2.054 | 32 | 55 | divide o painel de env com services e jobs |
| services | 29 | 5.277 | 81 | 227 | a maior; muitas abas, deve ser feita aba por aba |
| shell (nav, stream, connection, history) | 4 | 1.830 | 26 | 225 | **estado de aplicação**: precisa de uma store; por último |

Ordem proposta: **jobs → platform → settings → projects → services → shell**. Razão: começar pelo que é isolado e
pequeno prova o método com pouco risco; `services` e `shell` ficam para o fim porque tocam o estado compartilhado.

## Regras do método (o que aprendemos nos bugs anteriores)

Estas já custaram retrabalho; valem para toda a migração:

- **Campo de texto não pode regredir.** Cada `input`/`textarea` migrado é conferido com digitação real (inclusive
  renomear, onde o cursor foi para o início): nada de `key = nome` numa lista cujo item é renomeado, nada de `::value`
  ligado a `computed` (o motor recusa).
- **Estado do ViewModel só do que a tela edita.** O que vem do servidor (a lista de jobs, o job aberto) continua
  entrando como `prop`; o ViewModel não vira cópia do snapshot.
- **Migrar por substituição, não por reescrita.** Em cada passo o comando novo faz o que o handler fazia, o `.gv` passa
  a chamá-lo, e só então o handler antigo é apagado. A cada passo os testes de tela e o `cargo test` ficam verdes.
- **Nome de estado vaza para o widget** e `scope = parent` conta por nível (ver a memória
  `glacier_viewmodel_armadilhas_de_binding`).
- **Estado de aplicação não entra em ViewModel de tela.** Se uma tela precisa da seleção atual (`ctx.selected_job`), ela a
  recebe como `prop`.

## F0 — preparar o terreno (antes de qualquer área)

Duas lacunas nos impedem de migrar com segurança:

1. **A bancada de smoke visual se perdeu duas vezes** (ela morava em `target/tmp`, que é apagado). Recriar e **guardar
   dentro do repositório**, em `tools/smoke/` (Xvfb sem gerenciador de janelas, daemon de teste isolado, proxy, o
   `ui.py` de clique, config e banco semente), com um `README` de três comandos. Sem isso, "smoke" fica sendo promessa.
2. **Testes de caracterização das globais que vão sumir.** Para cada função global da área, um teste que chama a
   global e afirma o efeito (o `rpc` mandado, o `ctx` resultante). Assim, quando o comando do ViewModel a substituir,
   o mesmo teste (trocando o ponto de entrada) prova que o comportamento não mudou.

## Jobs, fase a fase

**O que existe hoje** (`handlers/jobs/` e arredores):

| Arquivo | Linhas | Papel |
|---|---|---|
| `jobs.luau` | 375 | ações do cartão: rodar, cancelar, ativar/pausar, aquecer, reconstruir, apagar, abrir logs; abre a janela de novo job |
| `job_screen.luau` | 252 | tela de um job: abas, voltar, nome e descrição editados no lugar |
| `job_env_actions.luau` + `job_env_core.luau` | 58 + 768 | env e segredos de um job (usados também pela janela de novo job) |
| `job_config.luau` | 318 | formulário de configuração do job (Git, compose, recorrência) |
| `new_job.luau` + `new_job_window.luau` | 58 + 181 | assistente "Novo job", numa **janela com motor próprio** |

Telas: `components/job_card`, `shell/job` (a tela do job), `shell/project_jobs`, `home/schedules`, `service/jobs`
(aba Jobs do serviço), `components/job_env_panel`, `components/job_config` e `components/job_form`. Já têm ViewModel:
`job_form`, `job_title`, `job_description`, `new_job_env_add`, `new_job_env_row`. Testes que existem:
`tests/handlers/jobs.test.luau`, `tests/windows/new_job.test.luau`, `tests/handlers/env_rows.test.luau`.

**J1 — Model de jobs.** Extrair de `jobs.luau` as chamadas à API (`JobRunNow`, `JobRunCancel`, `JobToggle`, `JobDelete`,
`JobRebuild`, `JobWarm`) para `domain/jobs_api.luau`, sem `ctx`, sem toast. As globais de `jobs.luau` passam a ser
cascas finas sobre o Model. *Pronto quando:* o Model tem testes próprios e os de `jobs.test.luau` seguem verdes.

**J2 — ViewModel do cartão de job** (`components/job_card`). Os 7 botões do cartão (`job_run_now`, `job_run_cancel`,
`job_toggle`, `job_warm`, `job_rebuild`, `job_delete`, `open_job_logs_window`, `job_open`) viram comandos do
ViewModel, com o `job_id` vindo como `prop`. As confirmações (apagar, reconstruir) continuam no comando.
*Pronto quando:* `job_card.component.gv` não chama nenhuma global e o cartão funciona nas três telas que o usam.

**J3 — Tela do job** (`shell/job`). `job_tab`, `job_back`, ações do cabeçalho e as abas viram um ViewModel da tela;
`job_title`/`job_description` (que já são ViewModels) deixam de delegar para `job_screen.luau`. O estado de
**aplicação** (`ctx.selected_job`, `ctx.job_section`) **não** entra: continua no `ctx` e chega como `prop`.
*Pronto quando:* `job_screen.luau` perde as 7 globais e fica só com o que é carregamento de dados.

**J4 — Painel de env do job** (`components/job_env_panel`). As 11 globais de `job_env_actions.luau`
(`job_env_delete`, `job_env_to_secret`, `job_secret_reveal`…) viram comandos de um ViewModel do painel. O
`job_env_core.luau` (768 linhas) é dividido: a parte que fala com a API vira Model; a que monta linhas e estado de
edição vira o ViewModel. **Cuidado:** o mesmo painel existe em projetos e serviços (`add_env_form` já tem uma
`scope` job/project/service). Por isso o J4 define a interface do ViewModel **já pensando em `scope`**, para
projects e services reaproveitarem depois, mas só migra o de jobs. É a fase de maior risco (campos de texto, edição no
lugar, renomear).

**J5 — Janela "Novo job"** (`new_job_window` + `new_job.luau`). É um motor isolado (recebe os dados semeados por
`open_window`), então é a parte mais fácil de isolar: o assistente de passos (`ctx.new_job_step`, o filtro de serviços,
o projeto-alvo, as envs do rascunho) vira o ViewModel da janela. Os ~20 campos `ctx.new_job_*` saem.

**J6 — Fechamento.** Apagar as globais que sobraram, tirar os campos do `ctx.d.luau`, atualizar a linha de base do
lint e o `AGENTS.md`, regenerar o índice, e rodar o smoke de ponta a ponta (criar um job, rodar, ver execuções, editar
env, apagar, e o assistente de novo job).

**Estimativa de tamanho:** J1 e J2 pequenos; J3 e J5 médios; **J4 grande** (é o que concentra o risco). Cada fase é
um commit próprio, testado, e **nenhuma fase precisa de release sozinha**.

## Depois de jobs

Cada área repete o ciclo (Model → ViewModel da tela → fechamento), usando o que jobs deixar pronto, especialmente o
painel de env com `scope`:

- **platform:** uma tela por vez (Ingress, Infra, Runtime, Deploy Engine, Registry), todas independentes.
- **settings:** por aba; Manutenção, Backups e Git já têm ViewModel e só precisam parar de delegar.
- **projects:** reaproveita o painel de env de jobs; `projects.luau` (17 globais) é o maior arquivo.
- **services:** aba por aba (já está dividido em `detail/`), a maior e a mais arriscada por causa do `ctx` (227 campos).
- **shell:** exige a **store de aplicação** (seleção atual, navegação, snapshot ao vivo). É a única peça nova de
  arquitetura; fica por último porque só se sabe o desenho certo depois de ver o que as outras áreas realmente
  precisam do estado compartilhado.

## Riscos

- **Comportamento muda sem querer.** Mitigação: testes de caracterização (F0) e migrar por substituição.
- **Regressão em campo de texto.** Mitigação: conferir digitação real em cada input; o `viewmodel_test` não pega
  problema de cursor, só o smoke visual pega.
- **O ViewModel vira o novo handler gigante.** Mitigação: a API fica no Model; um ViewModel que passe de ~150 linhas
  é sinal de que a tela deve ser dividida em componentes.
- **Custo.** São ~14 mil linhas de handlers no total; jobs (1.852) é a medida de calibragem. Depois de jobs vale
  reestimar o resto com o tempo real gasto.

## O que preciso de você

1. **Aval para começar por F0 + jobs** (J1 a J6), em commits pequenos, sem push nem release até você dizer.
2. **Confirmar a regra do `ctx`:** estado de aplicação (seleção, navegação, snapshot) fica no `ctx` por enquanto e só
   ganha uma store no fim (área *shell*).
3. **Confirmar o smoke:** posso criar `tools/smoke/` no repositório (a bancada passa a ser versionada).

## Andamento

**F0 (2026-12-09):** bancada em `tools/smoke/` (Xvfb sem WM, daemon isolado, `ui.py` de clique/roda, `README`). Já
pagou: o smoke achou três falhas que o `glacier test` não vê (ver a seção "O que um smoke achou" do README dela).
Os testes de caracterização das globais viraram os testes dos comandos de ViewModel (mesmo efeito, novo ponto de
entrada); não foi escrita uma camada separada.

**Jobs, feito:**

- **J1** `domain/jobs_api.luau` (Model sem ctx/toast), com `tests/models/jobs_api.test.luau`.
- **J2** `components/job_card/job_card.vm.luau` (8 comandos); as três telas que usam o cartão ganharam VM
  (`schedules`, `project_jobs`, `service/jobs`).
- **J3** `shell/job/job.vm.luau`; `jobs.luau` e `job_screen.luau` não registram mais globais de ação.
- **J4** `components/job_env_panel/job_env_panel.vm.luau` (11 comandos); `job_env_actions.luau` apagado.
  **Não feito:** dividir `job_env_core.luau` (768 linhas, estado de módulo, usa `ctx`/`toast`) em Model + ViewModel, e
  o `scope` para projects/services reaproveitarem. O painel segue chamando o módulo; a divisão fica para quando
  projects for migrado, que é quando se sabe a interface comum.
- **J5** `new_job_window/new_job_wizard/` (VM com passo, projeto e serviço); saem 6 campos do `ctx`; o `JobForm`
  recebe projeto, serviço e conexão por prop. **Não feito:** as envs do rascunho (`new_job_env_*`, 4 campos) seguem
  no `ctx` via `domain/job_draft_env.luau`.
- **J6** `handlers/jobs/` sem nenhuma função global; índice regenerado; `check-gui.sh` e `tests/layers.rs` verdes.

Smoke de jobs (clicado): abrir o job pelo cartão, abas, botão `.env`, confirmação de apagar, o assistente inteiro
(projeto → serviço → formulário → Voltar). **Não clicado:** arrastar para reordenar env (`on_reorder` com comando de VM),
rodar/cancelar (precisa de container) e criar o job pelo assistente (precisa de teclado).

**platform, settings, projects, services, shell (2026-12-09), feitos na forma "módulo + VM fino":** cada
`handlers/<área>/*.luau` virou módulo (`local M`, `function M.x`, `return M`) sem globais de ação, e cada botão do
`.gv` chama um comando de ViewModel que faz `require` do módulo. Gerado por um script (conversão de globais →
funções de `M`, criação/extensão dos `.vm.luau`, reescrita dos testes para `require(...)`), depois ajustado à mão.

- **platform**: 10 VMs (registry, infra, access, fila, executando, containers, networks, images, volumes, ingress).
- **settings**: VMs novos (settings, updates, language, recoverykey, recover, gitsync) e estendidos (login, git,
  backups, maintenance).
- **projects**: VMs de cartões, abas (envs, secrets, serviços, ambientes). Ficam globais: `on_broadcast` e
  `project_title_change` (gancho do motor / usado de fora).
- **services**: ~60 comandos em VMs por aba (geral, conexão, variáveis, deployments, dados, logs, avançado, bancos),
  cartões e o wizard de serviço.
- **shell**: sidebar (`nav_*`), abas de Deploy Engine/Ingress/Runtime, limpar deployments. Ficam globais: `init`,
  `on_broadcast`, `connect`, `disconnect`, `nav`, `tab` (ganchos e nomes ambíguos).

**Não feito (honesto):** Model separado só existe para jobs (`jobs_api`); nas outras áreas o módulo ainda mistura
chamada à API com `ctx`/`toast`. Não existe store de estado do aplicativo para o shell (`ctx` segue sendo o estado
compartilhado; `selected_*`, `view`, abas). `job_env_core` não foi dividido. Telemetria `scope` para projects/services
não foi feita. Smoke clicado: projetos (cartão, abas, ambientes, reordenar), detalhe do serviço (todas as abas,
copiar), sidebar, Deploy Engine, Runtime, Settings. Não clicado: ações destrutivas e as que exigem teclado ou
container rodando.

**Armadilha nova:** componente filho que recebe `action` (NavItem, TemplateRow) precisa de `component(scope = parent)`;
e um componente `scope = parent` não pode ter VM própria (GeneralCompose/GeneralZip foram para o VM do pai).


## Etapa 2 — absorver os scripts nos ViewModels (o objetivo real do dono)

A etapa acima só trocou globais por módulos e pôs um VM fino na frente: `views/scripts` ainda tem ~100 arquivos e
~20,8 mil linhas (handlers 14 mil), contra ~3,9 mil nos 108 VMs. O objetivo é a lógica de cada área morar no VM
(`state` + comandos) com o acesso à API num Model (`domain/*_api`), e `handlers/<área>` sumir. Dono escolheu: **área por
área, apagando o script**; cada área commitada e empurrada ao fechar.

Receita (feita em `platform/deploy_queue`): Model em `domain/<x>_api.luau` (api → ok/resposta, sem ctx/toast); o VM faz
confirmação, toast e refresh; apagar o handler e o `require` em `app.luau`; testes passam a chamar o VM (`viewmodel_test`
se o VM tem props próprias, `tela:vm("Nome")` com a visão ligada se ele fica atrás de um `if`).

Dificuldade real: os handlers escrevem em campos de `ctx` que vários `.gv`, o `stream.luau` e os testes leem
(`deploy_engine_detail_*`, `route_form_*`, `new_registry_token_*`…). Absorver de verdade é levar esse estado para o `state`
do VM e religar o `.gv`, não só mover código.

**Etapa 2 — platform FEITA (2026-12-09):** `handlers/platform/` foi apagado (6 scripts, ~1,5 mil linhas). A lógica foi
para os ViewModels; as conversas com o daemon para Models em `domain/` (`deploy_queue_api`, `registry_api`,
`routes_store`, `infra_store`, `runtime_api`); o que a tela de Infra lê no ctx ficou em `presentation/infra_view` e a
lista de tokens do registry em `presentation/registry_view`. Efeito líquido em `views/scripts`: 100 → 101 arquivos e
20,8 → 20,0 mil linhas (os Models são arquivos novos; o ganho de verdade é a lógica de tela morar no VM).

Achados do smoke nesta etapa (o `glacier test` não vê): **a `init` de um ViewModel não pode esperar a rede** (a chamada
`rpc` dentro da init aborta em silêncio; carregue dentro de um comando, como `runtime_tab` ou `nav_ingress`);
**toast dentro da `init` não aparece**; um VM cujo `state` o `.gv` não lê não é instanciado na montagem (não conte com
a init dele).

Falta: settings (1565), projects (2055), services (5282, 29 arquivos), jobs (1800), shell (1834: `stream.luau`,
`nav.luau`, `connection.luau`) e as janelas soltas em `scripts/`.

**Etapa 2 — settings, projects e parte de services (2026-12-09):** feita com uma ferramenta que move para o VM dono
as funções de módulo usadas por um só ViewModel (as compartilhadas ficam no módulo, exportadas). settings: `state_git`
11/12, `recovery_key` 5/10, `settings` 12/26 absorvidas; projects: `new_project` e `env_row_save` apagados,
`environments` 11/17, `env_rows` 2/8, `secrets` 7/12, `projects` 11/24; services: `service_export` apagado,
`service_backup` 6/12, `link_form` 1/7, `service_description` 1/5. Testes reescritos para chamar os comandos dos VMs
(`tela:vm("Alias")`). Medido: `views/scripts` 100 arquivos / 18,8 mil linhas (era 101 / 20,0 mil).

**Etapa 2 — services/detail, wizard, bundle_import, jobs e nav (2026-12-09, final):** `detail/` (19 módulos sobre a tabela
`hub`) foi absorvido à mão com uma segunda ferramenta (`absorb_hub`): `deployments` e `gitea_picker` sumiram e os outros
perderam tudo o que só um VM usa. Também: `bundle_import` apagado, `wizard` 11 de 15, `volumes` 8 de 16, `dotenv_actions`
e `new_job` apagados, `job_screen` 4 de 14, `job_config` 7 de 10, `recover` 4 de 10 e `nav` 15 de 22. Medido:
`views/scripts` 95 arquivos / ~16,5 mil linhas (era 101 / 20,0 mil); `handlers/` caiu de ~14 mil para ~8 mil linhas.

Acidente e lição: a ferramenta apagava do módulo funções cujo VM tinha sido **pulado** (conflito de nome `Mod`); as cinco
ações da aba Variáveis do projeto sumiram por um commit e nenhum teste viu. Corrigido, com teste novo; as ferramentas agora só
removem o que de fato moveram, e uma checagem estática (`todo accessor().fn / Alias.fn aponta para função que existe`)
passou a rodar depois de cada passo.

**O que ficou nos handlers e por quê (não é esquecimento):** são os Models compartilhados — funções que **mais de um** VM usa
ou que carregam estado de módulo: `job_env_core` (estado do rascunho de variáveis do job), `jobs` (ações do card e da tela do
job), `stream` (SSE), `connection` (login), `detail`/`execution_logs`/`environment`/`lifecycle` (usadas por mais de uma aba e
pelo `stream`), `projects`/`secrets`/`environments`/`env_rows` (idem) e o que os testes substituem. Movê-las para um VM só
duplicaria código; o passo seguinte, se o dono quiser, é promovê-las a Models em `domain/` (reorganização, não absorção).
As janelas soltas (`*_window.luau`, ~600 linhas) são o `init()` de cada motor isolado e ficaram como estão.

## Etapa 3 — o estado da tela mora no ViewModel (aberta em 2026-12-09, a pedido do dono)

**O defeito que a Etapa 2 deixou.** Ela moveu o *código* dos handlers para os VMs, mas não o *estado*: os `.gv` seguem lendo
campos globais do `ctx`, e o VM guarda só o que se digita. Medido por `tools/ctx-na-view.py` (lê cada `.gv`, separa o que vem do
`state`/`props` do VM e o que vem do `ctx`): **570 leituras de VM/props contra 1.280 de `ctx` global, 504 campos de `ctx`
distintos, 48 arquivos que misturam os dois**. Exemplo clássico (login): `@token` e `@server_choice` do VM ao lado de
`@saved_servers`, `@access_key_target`, `@error_access_key` do `ctx`, escritos por um módulo e copiados de volta pelo VM.

**Regra.** Um `.gv` só lê (1) o `state` do seu VM, (2) as `props` que recebe, (3) `computed`. O `ctx` fica para o que é do app
inteiro (tela/visão atual, seleção, conexão, snapshot do daemon) e **chega à tela por `prop`**, nunca lido de dentro. Quem
fala com a API/`storage` é um Model (`domain/`), que não toca `ctx`; o VM chama o Model e guarda o resultado no seu `state`.

**Feito:** login (`saved_servers`, `saved_server_choice`, `access_key_target`, `error_access_key`, `login_seed` saíram do
`ctx`; Model `domain/saved_servers`). **Falta**, na ordem do `ctx-na-view.py` (mais leituras de `ctx` primeiro): service,
dados, job, environment, job_env_panel, new_service, deployments, gitsync, project_environments, settings, ingress… Cada tela:
mover os campos que só ela usa para `state`, receber o resto por `prop`, tirar de `ctx.d.luau`, rodar o `ctx-na-view.py` e
ver o número cair. Cuidado herdado da Etapa 2: o `glacier test` não vê função que sumiu de um caminho só do sucesso (o
`load_settings` do connect quase se perdeu e só o luau-lsp pegou) — rode `tools/check-gui.sh` a cada passo.

### Etapa 3 — estado em 2026-12-09 (padrões que funcionaram)

Medido: leituras de VM/props em `.gv` 570 → 627; leituras de `ctx` global 1.280 → 1.249; campos de `ctx` lidos por `.gv`
504 → 469; `ctx.` em `views/` 1.544 → ~1.440. glacier-ui 0.182.6 (`vm.ctx` dentro do VM) e 0.182.7 (`init` com
`fetch` em VM montado depois) foram publicados para isso.

1. **spec como prop.** O hub grava só `ctx.service_spec`; cada aba/VM recebe `spec` por prop e deriva suas linhas com
   `computed` (Conexão, Avançado, Links, Environment, domínios/portas/healthcheck no `service.vm`).
2. **Carga assíncrona no `init`.** Dados que exigem RPC (Logs, URL interna da Conexão, repositórios Git no `general.vm`)
   carregam no `init` do VM com `reset_on` na prop de identidade (`service_id`, `spec`, `session`).
3. **Lista de opções = `state` preenchido no `init`** (um `computed` não pode ir em `::options`; lista ligada a *prop*
   abre vazia → copiar para `state`, com a prop também em `reset_on`; prop e state não podem ter o mesmo nome).
4. **Listas do snapshot por revisão.** O stream só avança `ctx.snap_rev`; cada aba do Runtime recebe `rev` por prop e refaz
   a lista no `init` (`reset_on = {"rev"}`). Filtro e busca já chamam `rebuild_lists`.
5. **Botão de copiar** = `copy_value(@valor)`; **Models** em `handlers/`/`domain/` recebem parâmetros, nunca leem `ctx`.
6. **Escrita morta**: varredura de `ctx.x =` que ninguém lê (8 campos removidos); vale repetir de vez em quando.

**Não feito (precisa de RPC extra ou de atualização ao vivo, e não foi visto numa GUI real):** deployments/releases, webhook,
pré-deploy (jobs do projeto), aquecimento (`service_warm_*`), cabeçalho do serviço (status/cores/tempo), o assistente de
novo serviço, o bloco de ~200 sementes do `connection.luau`, `stream.luau` e as janelas (`open_window{data}`). Também
pendentes do desenho combinado: prefixo `@app.` nos `.gv` + regra do `glacier check`, e passar `ctx` por parâmetro nos
pontos de entrada sem `vm` (janelas, callbacks do SSE). **Não verificado em GUI real:** `init` assíncrono (Logs, Conexão,
Git do general) — a GUI de desenvolvimento cede ao app instalado por `single_instance`.

### Estado do app em `app_store` (glacier-ui 0.182.8/9, 2026-12-10)

A primeira tentativa (store em módulo Luau + contador) foi descartada porque o runner avalia a tela num segundo
estado Luau. A solução entrou no motor: `app_store(nome, padrões)` guarda os valores no próprio contexto, sob
`store.<nome>.<campo>`, e `viewmodel { store = ... }` expõe cada campo à view como computed, aceitando também
`::value = @campo`.

- Os stores moram em `views/scripts/infra/screen_stores.luau`, agrupados por quem lê. Quem grava usa
  `Screens.<store>.<campo>`; campo não declarado é erro.
- Sessão e seleção: `Screens.api`, `Screens.credential`, `Screens.selection_*`. O `open_window` semeia a chave crua
  (lida pelo `.gv` da janela) **e** a do store (lida pelo Luau).
- Ação nativa e `copy_ctx` levam a chave completa (`drawer::toggle:store.shell.menu`).
- Campo ligado a widget com padrão não vazio precisa ser semeado no `init` do app (o widget lê a chave crua).
- Testes semeiam pelo nome curto: `tests/fixtures/stores_de_tela.luau` traduz.

`ctx.` nas views: de 1.160 para 142 usos. O que resta, de propósito:

- navegação (`screen`, `view`, `tab`, abas), lida pela raiz e pelas janelas, que não têm ViewModel;
- parâmetros das janelas auxiliares (o que o `open_window` entrega), sobretudo a janela de logs, que escreve de um
  callback de SSE;
- `service_spec`, os contadores `snap_rev`/`recover_rev` e alguns nomes que o ViewModel já usa para outra coisa.

## Entrega v0.1.136 (2026-12-13, entrega autônoma)

**O que entra.** O `ctx` global saiu de vez das views: navegação, janelas e o resto foram para `app_store`
(`views/scripts/infra/screen_stores.luau`), e nenhum `.luau` das views, comentário ou teste lê ou cita `ctx.`. O
`ctx.d.luau` ficou fechado (sem `[string]: any`): campo desconhecido é erro do luau-lsp, e o
`tools/check-gui.sh` roda `glacier check --sem-ctx`, que acusa qualquer volta do `ctx` (o `tools/ctx-na-view.py`
saiu, a regra virou do motor). Junto:

- **Desconectar** usa `app_reset()` (glacier-ui 0.183): os ViewModels montam de novo e o login volta com a chave e
  o servidor preenchidos. Antes voltava vazio (o estado era apagado, mas os ViewModels não rodavam o `init` de
  novo). Corrigido também o menu da tela inicial, que lia uma chave que não existia mais.
- **79 colunas** em todo `.luau`, `.gv` e `.gss` (stylua com `column_width = 79`; `.gv` com um atributo por linha),
  menos 9 `href` de import, que são um caminho só.
- glacier-ui 0.183.1 / glacier-cli 0.37.1 publicados para isso (`app_reset`, `--sem-ctx`, `tela:eval` com
  retorno, cabeçalho do `ctx.d.luau`).
- O daemon entra com o commit que já estava na `main` desde a v0.1.135 (`Docker*` → `Runtime*`).

**Atualizar um servidor em produção.** Nada muda para quem já tem dados:

- A GUI não grava nada no servidor que não gravasse antes; as mudanças são de organização interna da tela.
- O daemon muda nomes **do protocolo**, não de dados: os comandos `Docker*` seguem aceitos e a resposta volta no
  nome usado (`protocol/legacy.rs`, com teste), o SSE só manda `runtime_*` a quem pede `names=runtime`, e as chaves
  gravadas `docker_cleanup_*` não mudaram. App antigo contra daemon novo: funciona (nomes antigos). App novo contra
  daemon antigo: funciona (`views/scripts/infra/net/legacy.luau` traduz comandos e quadros).
- Conferido pelo MCP (só leitura, `status`, 2026-12-13): Chiquitos, Itemize (rustploy-ms), rustploy-dev e o daemon
  local estão todos no daemon 0.1.102 — a versão publicada anterior, de onde a atualização parte.
- Nenhum nome de stack, rede, volume, container ou id muda; nenhuma migração de banco ou de YAML.
- Teste de atualização com dados: **não se aplica** — a entrega não mexe em proxy, volumes, rede, nomes nem
  formato gravado. Voltar de versão: o estado não muda de formato, então a versão anterior lê tudo.

**Decisão tomada no lugar do dono:** nenhuma de desenho; o daemon foi junto porque o commit já estava na `main`
e tem a compatibilidade dos dois lados.

## Entrega v0.1.137 (2026-12-13, entrega autônoma)

**O que entra.** Só o app (0.1.127). As últimas funções globais de `views/scripts/` que não eram ganchos do motor
viraram comandos de ViewModel ou funções de módulo: `disconnect` (shell), `tab` (serviço), `cancel` (janela de
novo projeto), `project_title_change` (local no módulo) e `nav` (removida: nenhum `.gv` a chamava). Sobram só
`init`, `on_back` e `on_broadcast`, que o motor chama pelo nome. Documentação (`AGENTS.md`, README do app, TODO e
planos) sem `ctx`.

**Atualizar um servidor em produção.** Nada muda: daemon, protocolo e dados são os da v0.1.136 (daemon 0.1.103),
e o app não grava nada diferente no servidor. Teste de atualização com dados não se aplica. Voltar de versão: sem
mudança de estado.

**Decisão tomada no lugar do dono:** nenhuma.

## Entrega v0.1.139 (2026-12-14, entrega autônoma)

**O que entra.** Só o app (0.1.129). As 5 janelas auxiliares (logs, novo projeto, novo token do registry, novo
serviço e novo job) tinham um script de tela só para o `init`. O que cada uma prepara ao abrir passou para o `init`
do ViewModel do corpo, e os scripts saíram: o único script de tela que sobra é o da janela principal
(`app.luau`), que carrega os handlers e define os ganchos que o motor chama pelo nome. Junto:

- o `job_config` acha o cliente da API sozinho (a conexão do app principal, ou a que a janela recebeu ao abrir); o
  `JobConfig.setup` acabou;
- o passo inicial dos wizards não é decidido no `init`: o "Novo serviço" começa em "escolher o tipo" (padrão do
  store) e quem abre a janela para importar já manda o passo de importação (o campo `new_service_start` saiu); o
  token do registry começa em "form".

**Achado:** quando o `init` de um ViewModel grava um campo do próprio store que o markup usa num `if`, o motor de
testes do glacier não remonta a tela quando o campo muda depois (no app real remonta). Registrado em
`docs/limites-dos-testes-luau.md` §5; foi o motivo de o passo inicial ir para o padrão do store.

**Atualizar um servidor em produção.** Nada muda no servidor: daemon, protocolo e dados são os da v0.1.138 (daemon
0.1.103; conferido pelo MCP em 2026-12-14: Chiquitos, Itemize, rustploy-dev e esta máquina estão todos na 0.1.103).
As janelas recebem os mesmos dados de antes por `open_window`; a única chave nova semeada
(`store.new_service.new_service_step`) é da própria janela, que nasce e morre com ela. Teste de atualização com
dados não se aplica. Voltar o app para a 0.1.128: seguro, nada é gravado fora da memória da janela.

**Decisão tomada no lugar do dono:** nenhuma.
