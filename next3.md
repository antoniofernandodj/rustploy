# Plano: o ambiente como espelho da origem

> **Situação:** proposta (2026-12-17), nada implementado. Muda o daemon, a GUI e a webui.
> A etapa 1 corrige um risco aos dados e pode sair sozinha, antes do resto.

## O problema

Hoje um ambiente (homologação, preview…) é uma **cópia que vira projeto comum**. O
`EnvironmentCreate` (`rustploy-daemon/crates/daemon/src/features/environments.rs`,
`build_environment`) copia serviços, jobs, variáveis e secrets com ids novos e guarda só um
mapa "serviço da cópia → serviço da origem" (`EnvironmentOf.service_origins`). Depois disso o
daemon não distingue mais o ambiente de um projeto qualquer:

- dá para criar serviços e jobs só no ambiente, e apagar os que vieram da origem;
- todos os campos de todos os serviços podem ser editados (fonte, porta, healthcheck…);
- o que muda na origem (serviço novo, serviço apagado, configuração) **não chega** ao ambiente;
- apagar a origem (depois de esvaziá-la) deixa o ambiente órfão.

Na prática o ambiente se afasta da produção sem ninguém perceber, e o "Comparar" passa a
mostrar diferenças que ninguém quis criar. Um ambiente só serve para testar o que vai para a
produção se ele **for** a produção, com poucas diferenças escolhidas de propósito.

Há também um risco aos dados, que vem antes de tudo (etapa 1): a cópia leva o `spec.volumes`
como está.

- **Volume nomeado** num serviço Application (ex.: `pgdata`): a cópia monta **o mesmo volume**
  da produção. Dois bancos no mesmo diretório corrompem os dados. O `attach` de volume
  (`features/services/volumes.rs`) recusa exatamente isso ("dois serviços no mesmo volume
  corrompem os dados"), mas a cópia não passa por ele.
- **Pasta do servidor** (ex.: `/srv/app`): também fica compartilhada.
- **Destruir ambiente com "apagar também os dados"** chama `services::delete` com
  `own = true`, que remove os volumes de `named_volumes` (inclui os de `spec.volumes`). O
  Docker só recusa se houver container usando (`force: false`): com a produção parada, **o
  volume da produção é apagado**.
- Volumes declarados no Compose ficam separados (cada stack tem o seu `compose_project`);
  os `external: true` são compartilhados de propósito e nunca saem por aqui.

A documentação (`rustploy-docs/.../guias/ambientes.mdx`) promete que "o ambiente não deve
alcançar os dados da produção"; para volumes isso hoje não vale.

## O modelo proposto

O ambiente é um **espelho**: a estrutura vem da origem e só a origem a muda. No ambiente
ajusta-se apenas o que precisa ser diferente entre homologação e produção.

### O que cada campo vira

| Coisa | No ambiente | Por quê |
|---|---|---|
| Criar serviço ou job | **bloqueado** | a estrutura é a da origem |
| Apagar serviço ou job | **bloqueado** (só destruindo o ambiente inteiro) | idem |
| Nome, descrição, ordem dos serviços | espelho | idem |
| `source` (repositório, imagem, Dockerfile, Compose, zip) | espelho, exceto a **branch** (decisão 1) | o código testado é o que vai para a produção |
| `port`, `healthcheck`, `run_command`, `run_args`, `product` | espelho | fazem parte de "como o serviço roda" |
| `depends_on`, `links`, pré-deploy | espelho, reapontados para os irmãos | como hoje na criação |
| Jobs: comando, imagem, gatilho | espelho | idem |
| Variáveis (projeto, serviço, job) | **editáveis** | outro banco, outra chave de API |
| Secrets (projeto, serviço, job) | **editáveis** | idem |
| Volumes | **editáveis**, nascem próprios (etapa 1) | dados nunca compartilhados com a produção |
| Domínios, TLS, portas do host, rotas | **editáveis**, nascem vazios | únicos no servidor |
| Réplicas e recursos (CPU, memória) | **editáveis** | homologação costuma ser menor |
| Job agendado ligado/desligado e o horário | **editáveis**, nascem desligados | não rodar duas vezes o que roda na origem |
| `autostart` | editável | ambiente de preview não precisa subir com o servidor |
| Backup, push-to-deploy do registry, servidor compartilhado, bancos gerenciados | não existem no ambiente | como hoje |

Regra geral: **um campo é espelho, salvo se está na lista de editáveis.** Um campo novo no
`ServiceSpec` nasce espelho; deixá-lo editável é uma decisão explícita.

### Onde fica cada lado

O estado guarda as duas metades separadas, para a sincronização nunca pisar no que foi
ajustado:

- no serviço do ambiente, os campos editáveis continuam no `spec` dele;
- os campos de espelho são **sempre** os da origem. Em vez de guardar uma cópia que pode
  desatualizar, o daemon monta o spec efetivo na hora: `spec da origem` + `ajustes do
  ambiente` + reapontamento de ids (o que `build_environment` já faz).

Isso tira a "sincronização" como processo separado: não há o que sincronizar, o ambiente lê a
origem. Um serviço novo na origem aparece no ambiente; um apagado some (com os cuidados da
etapa 4).

Alternativa mais simples, se ler a origem na hora custar caro: manter a cópia e
**re-sincronizar** a cada mudança na origem, sobrescrevendo só os campos de espelho. Funciona,
mas abre janelas em que os dois lados divergem e exige migrar a cópia a cada campo novo. Fica
como plano B.

## Etapas

### 1. Volumes próprios na cópia (urgente, independente)

- `build_environment`: volume nomeado `X` vira `X-<ambiente>` (sanitizado pelo
  `is_named_volume`; se já existir, sufixo numérico). Pasta do servidor **não** é copiada: a
  montagem sai e a resposta avisa ("monte outra pasta em `/dados` no serviço `api`").
- `CopyNotes` ganha os volumes renomeados e as pastas removidas; a GUI e a webui mostram isso
  ao criar o ambiente.
- **Ambientes que já existem:** uma checagem no boot (ou um comando) lista os serviços de
  ambiente que montam volume nomeado ou pasta também montados pela origem. Não corrige
  sozinha (trocar o volume esvazia os dados do ambiente): avisa na tela Volumes e no
  Comparar, e o "Destruir ambiente" **nunca** apaga um volume que outro serviço monta,
  marcado ou não.
- `services::delete` com `own = true`: antes de remover, pula o volume que outro serviço
  ainda declara (mesma regra do `other_owner`). Vale para qualquer serviço, não só ambiente.
- Testes: cópia com volume nomeado, com pasta, com Compose e com `external`; destruir com
  produção parada não apaga o volume dela.

### 2. Travas no daemon

Um ponto só decide se uma mudança é aceita num projeto-ambiente, chamado pelos handlers:

- **Recusados** num ambiente: `ServiceCreate`, `ServiceDelete`, `ServiceImport`, `JobCreate`,
  `JobDelete`, `ProjectServicesReorder`, `ProjectUpdate` do nome/descrição.
  Mensagem: "este projeto é o ambiente X de Y: crie/apague na origem".
- **Filtrados** num ambiente: `ServiceUpdate` e `JobUpdate` só aplicam os campos editáveis; se
  o pedido muda um campo de espelho, recusa dizendo qual (não ignora em silêncio).
- **Livres**: variáveis e secrets (`ProjectEnvSet`, `EnvValueSet`, `EnvKeyRename`,
  `SecretSet`, `SecretDelete`, `SecretRename`, `SecretMove` dentro do ambiente), volumes,
  domínios, rotas, réplicas, recursos, deploy, parar, logs.
- A origem não pode ser apagada enquanto tiver ambientes ("destrua os ambientes antes").
- O MCP e a API de agente passam pelos mesmos handlers, então herdam as travas.

### 3. Spec efetivo lido da origem

- `store::services::get` (e a lista) de um serviço de ambiente devolve o spec efetivo
  (origem + ajustes). O deploy, o Comparar e as telas passam a ver sempre o mesmo.
- O `EnvironmentOf` ganha, por serviço, o conjunto de ajustes (os campos editáveis). A
  migração de quem já tem ambiente: os campos editáveis atuais viram ajustes; os de espelho
  que diferem da origem entram num relatório (etapa 4).
- O Comparar passa a mostrar só o que importa: release no ar e os ajustes (variáveis,
  secrets, volumes…). Diferença de campo de espelho deixa de existir.

### 4. Ambientes que já existem

Quem tem ambientes hoje pode ter serviços só no ambiente, serviços da origem apagados ou
campos de espelho editados. A migração não apaga nada sozinha:

- serviço **só no ambiente**: continua rodando, marcado como "fora do espelho" na árvore e no
  Comparar, com duas saídas: levar para a origem (cria lá e passa a espelhar) ou apagar;
- serviço da origem **apagado no ambiente**: volta a aparecer, parado, como qualquer serviço
  novo da origem;
- campo de espelho **diferente**: o relatório da migração lista; vale o da origem a partir da
  migração (anotado na release note).

### 5. GUI e webui (os dois clientes, como manda o AGENTS.md)

- Explorador: num ambiente, "Novo serviço", "Novo job", "Excluir" e renomear somem (ou
  aparecem desligados com o motivo no tooltip). O ícone do serviço mostra que é espelho.
- Abas do serviço e do job: campos de espelho em somente leitura, com um link "editar na
  origem" (via `explorer_links.open`, como os valores em claro). Abas editáveis iguais às de
  hoje.
- Ao criar o ambiente: o resumo do que foi copiado, dos volumes renomeados e das pastas que
  precisam ser escolhidas.
- Documentação pt e en (`guias/ambientes.mdx`) reescrita com o modelo novo.

## Decisões em aberto

1. **Branch do Git editável?** Sim
2. **Réplicas e recursos editáveis?** Recomendo sim (tabela acima).
3. **`healthcheck` e `run_command` editáveis?** Recomendo **não**: diferença aqui é exatamente
   o que o ambiente deveria pegar antes da produção.
4. **Serviço "fora do espelho" pode ser criado de propósito?** Não
5. **Spec lido da origem (etapa 3) ou re-sincronização (plano B)?** Recomendo ler da origem.

## Ordem e tamanho

| Etapa | Repos | Tamanho | Depende de |
|---|---|---|---|
| 1. Volumes próprios | daemon (+ aviso na GUI e webui) | pequeno | — |
| 2. Travas | daemon | médio | — |
| 3. Spec efetivo | daemon | grande | 2 |
| 4. Migração | daemon | médio | 3 |
| 5. Telas | gui, webui, docs | médio | 2 (travas) e 3 (somente leitura) |

A etapa 1 pode ir numa versão do daemon sozinha. As etapas 2 a 5 saem juntas, numa versão só,
para nenhum cliente mostrar como editável o que o daemon recusa.
