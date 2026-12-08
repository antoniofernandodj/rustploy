# Plano: infra gerenciada pelo próprio Rustploy (bancos, brokers e armazenamento)

**Status: publicado na v0.1.121 (2026-12-07). Falta mover o `pg-central` da rustploy-ms, depois do aval do dono sobre a prévia.**

## 1. O problema

Hoje, para ter um Postgres usado por vários projetos, é preciso:

1. criar um projeto só para ele (`infra`);
2. criar nele um serviço Compose (`pg-central`);
3. marcar o serviço como compartilhado;
4. autorizar projetos e criar databases por abas espalhadas (a do serviço e a do projeto).

O banco é infraestrutura do servidor, mas está vestido de "serviço de um projeto". Por isso a
navegação fica estranha.

## 2. Como deve ficar

Uma seção própria no menu, **Infra**, fora de Projetos, para bancos, brokers e armazenamento:

```
Infra
├── Bancos
│   └── pg-central      Postgres 18 · rodando
│       ├── gestao        acesso: projeto gestão
│       ├── rdo_itemize   acesso: projeto rdo-itemize
│       └── lpflow        acesso: projeto lpflow
├── Brokers
│   └── rabbit          RabbitMQ
│       └── pedidos       (vhost) acesso: projeto loja
└── Armazenamento
    └── s3              RustFS
        └── uploads       (bucket) acesso: projeto loja
```

(Brokers e armazenamento acima são exemplos.)

Todos seguem os mesmos três níveis: **instância** (o programa rodando), **recurso** dentro dela e
**acesso** (quais **projetos** usam o recurso, e com que nomes de variável). Todos os serviços do
projeto (a api, o worker) têm acesso, porque compartilham a mesma rede.

| Tipo | Motor | Recurso | Credencial por recurso |
|---|---|---|---|
| Banco | Postgres, MySQL, MariaDB, Mongo | database | usuário próprio (já existe) |
| Broker | RabbitMQ | vhost | usuário próprio (a fazer) |
| Armazenamento | RustFS, MinIO | bucket | a fazer; ver abaixo |
| Cache | Redis, Valkey | a instância inteira | uma senha só, no começo |

- **Armazenamento:** hoje o Rustploy só cria o bucket. Dar a cada um uma chave que só enxerga aquele
  bucket é trabalho novo, a validar no RustFS e no MinIO. Até lá, o projeto com acesso recebe a chave da
  instância e alcança todos os buckets, e a tela precisa dizer isso.
- **Redis** não tem um "database" isolado de verdade, por isso o acesso é à instância inteira.
  Sugestão: tratá-lo junto dos brokers, no grupo "Brokers e cache".
- **Kafka, NATS e outros** ficam para depois. O modelo aceita um motor novo sem mudar o formato.

**Criar** funciona como o "novo serviço": o botão **Novo** pergunta a categoria (banco, broker ou
armazenamento), depois o motor, depois nome e versão.

Em cada instância: ligar/parar, logs, métricas, backup, porta no host, domínio (para o S3 público,
por exemplo) e limites. Na tela do projeto, só a indicação do que ele usa, com link para a seção.
Vale para a GUI e para a webui.

## 0. Como foi decidido implementar (2026-12-07, vale sobre as §3, §4 e §6)

Na leitura do código apareceu um caminho muito mais seguro para um servidor em produção. **Nada muda
de lugar no estado.** A instância continua gravada como um serviço Compose num projeto hospedeiro, e
os recursos e acessos continuam onde estão. Entram só marcas novas, todas desligadas por padrão:

| Marca | Onde | Efeito |
|---|---|---|
| `shared.infra` | serviço | aparece na seção Infra, e não em Projetos |
| `infra_host` | projeto | projeto que só hospeda infra; as telas o escondem |
| `deliver` | recurso e acesso | a variável é entregue no deploy ao projeto consumidor |

**Migrar** (adotar) um servidor compartilhado é ligar `shared.infra` (e `infra_host`, se o projeto só
tiver infra). Há prévia (`InfraAdoptPlan`), aplicar (`InfraAdopt`) e voltar (`InfraRelease`). Nenhum
container é tocado. Um daemon antigo ignora as marcas: o item volta a aparecer como serviço comum e
continua funcionando. O preço é que, por dentro, o código ainda fala em "serviço compartilhado".

## 3. O modelo

Hoje tudo se pendura em projetos: o servidor é um serviço de um projeto, e os databases e as
autorizações ficam guardados no projeto que consome. Passa a ser:

```
InfraState
├── projects[]            (como hoje, sem managed_databases e shared_access)
└── instances[]
    ├── id, nome, tipo, motor, versão, nome da stack, volume, porta no host, domínios
    └── resources[]       (database, vhost ou bucket)
        ├── nome, credencial cifrada, limites
        └── grants[]  { project_id, nomes das variáveis }
```

**A variável passa a ser entregue no deploy** a todos os serviços do projeto autorizado, em vez de
ser escrita na env do projeto. Ela aparece na aba de variáveis do projeto como somente leitura, com
a origem ("vem de Infra › pg-central › gestao"). Uma variável de mesmo nome digitada por você ganha,
como já acontece com os vínculos. Serviços Compose só a recebem se o YAML a referenciar.

Cada motor implementa as mesmas operações (criar recurso, apagar, montar as variáveis, fazer backup).
Para bancos já existe (`features/databases/shared_db.rs`), para bucket existe a criação
(`platform::s3::ensure_bucket`), e a rede serve para todos (`features/deploy/shared_net.rs`).

### Revogar

Há um usuário por recurso, então os projetos que compartilham o mesmo recurso usam a mesma senha.
Revogar um projeto desconecta a rede dele (se não usar mais nada daquela instância) e para de
entregar a variável. Se o mesmo recurso continuar com outros projetos, vale trocar a senha.

## 4. A migração de infraestrutura

A ideia é a de uma migração de banco: passos numerados, registrados como aplicados, com prévia e
volta.

### O ponto principal: os dados não se mexem

Mover o `pg-central` é mudar **como o Rustploy o descreve**, não onde os dados estão. Ficam iguais:

| O quê | Valor hoje na rustploy-ms |
|---|---|
| id da instância (o do serviço) | `svc_01M3VRSKJG09FKV1HH1TN7TSYF` |
| stack Compose | `rp_1tn7tsyf_pg_central` |
| volume | `pgdata` da mesma stack |
| alias na rede | `rp-shared-1tn7tsyf-pg-central` |
| porta no host | 20000 |
| databases | `rdo_itemize`, `gestao`, `lpflow`, com as mesmas senhas |

Logo não há dump, cópia nem troca de connection string, e o container não precisa ser recriado.

### Como roda

1. **Prévia** (`InfraMigrationPlan`): lista o que vai mudar e o que fica igual. Não grava nada.
2. **Aplicar** (`InfraMigrationApply`): copia o estado para um backup, grava o formato novo, relê e
   compara. Se algo divergir, desfaz. É o mesmo roteiro da migração SQL → YAML
   (`store/infra/migrate.rs`).
3. **Conferir:** mesmo container, os três acessos presentes, e conexão de teste em cada database.
4. **Voltar** (`InfraMigrationRollback`): restaura o backup. Só vale enquanto nada novo tiver sido
   criado na seção Infra.

O mesmo comando serve para qualquer tipo: um serviço que já roda um broker ou um S3 pode ser
**adotado** pela seção Infra do mesmo jeito, mantendo stack, volume e credenciais. Na prévia você
escolhe quais mover; nada é adotado só por ser um RabbitMQ ou um RustFS.

É um comando disparado por você, com botão na seção Infra. Não roda sozinho no boot.

### Os acessos depois de migrar

O acesso já é por projeto hoje, então cada autorização atual vira uma autorização igual na seção
Infra. A URL está na env do projeto (`URL_BANCO_DADOS` no rdo-itemize, `DATABASE_URL` em gestão e
lpflow). A migração **não mexe nessas envs**: como a variável digitada ganha, nenhum app muda de
comportamento no próximo deploy.

Depois, por database, um botão remove a env antiga do projeto (só se o valor ainda for a URL deste
database) e o Rustploy passa a entregá-la. Depois disso o projeto `infra`, vazio, pode ser apagado
por você.

## 5. O que precisa continuar funcionando

Cada item abaixo olha hoje para `shared_access` ou trata o servidor como serviço:

- ordem de subida e dependências (`deploy/autostart.rs`, `deploy/deps.rs`, `deploy/tree.rs`);
- reconexão da rede a cada 30 s;
- backup de dados e recuperação de servidor (`data_backup/recover.rs`);
- sincronização do estado com o git e o download da infra;
- vínculos com recurso "database" (`ServiceLink.resource`), que hoje criam database por **outro
  caminho**, sem registro. Para uma instância gerenciada, devem passar a registrar na seção Infra (o mesmo vale para o recurso "bucket");
- ambientes clonados, o assistente de migração de banco antigo e a API do agente (MCP).

## 6. Fases

| Fase | Entrega |
|---|---|
| 1 | Modelo genérico, comandos e migração (prévia, aplicar, voltar), com os itens da §5 |
| 2 | Seção Infra na GUI e na webui, com **bancos** (sai na mesma release da fase 1) |
| 3 | **Armazenamento**: instâncias S3 e buckets |
| 4 | **Brokers e cache**: RabbitMQ (vhost e usuário) e Redis |
| 5 | Retirar as telas antigas de compartilhamento (comentar, não apagar) |

Bancos vêm primeiro porque são o que está em uso na rustploy-ms. O modelo já nasce genérico, para
as fases 3 e 4 não exigirem outra migração.

## 7. Testes antes de tocar na rustploy-ms

1. Daemon isolado com a versão atual: montar um `pg-central` com três databases e dados.
2. Atualizar, migrar e conferir: mesmo id de container, contagem de linhas igual, apps conectando,
   redeploy de um consumidor, reinício do daemon.
3. Testar a volta.
4. Conferir o que um daemon antigo faz ao ler o estado novo (voltar de versão).
5. Na rustploy-ms: backup dos três databases, prévia revisada por você, e só então aplicar.

## 8. Decisões

1. ~~Nome e alcance da seção~~ **Decidido (2026-12-07):** infra como um todo (bancos, brokers e
   armazenamento), na seção **Infra**, com criação parecida com a de um serviço novo.
2. ~~Infra de um app só~~ **Decidido:** continua como serviço do projeto.
3. ~~Acesso por serviço~~ **Decidido:** o acesso é por **projeto**.

## 9. Atualizar um servidor em produção

**Para quem já tem dados, atualizar não muda nada.** Todas as marcas novas nascem desligadas. Um
servidor compartilhado só vai para a Infra quando alguém manda (`InfraAdopt`), e isso também não toca
em container, volume, rede, senha nem variável.

**Conferido na rustploy-ms (só leitura, 2026-12-07):** `pg-central` (`svc_01M3VRSKJG09FKV1HH1TN7TSYF`,
stack `rp_1tn7tsyf_pg_central`, porta 20000), três databases (`rdo_itemize`, `gestao`, `lpflow`) e os
três acessos por projeto.

**Teste de atualização (2026-12-07, daemon isolado, Podman):** daemon publicado 0.1.92 (v0.1.120) com um
`pg-central`, um database com 1000 linhas e um app consumidor; troca pelo binário novo no mesmo estado;
prévia e adoção. Id e hora de início dos dois containers, a `DATABASE_URL` e o volume ficaram
**idênticos**; depois do redeploy do app e do banco, as 1000 linhas continuavam lá.

**Voltar de versão:** o daemon 0.1.92 lê o estado, lista os databases e faz redeploy. Ele não conhece a
entrega no deploy: variáveis que só existiam por entrega (recursos criados pela Infra) somem no
redeploy. O `pg-central` adotado não usa entrega, porque as envs dele continuam gravadas nos projetos.

## 10. O que ficou para depois

- Remover a env antiga do projeto e passar à entrega (o botão da §4). Hoje os databases adotados seguem
  com a env gravada, que funciona.
- Mostrar as variáveis entregues, como somente leitura, na aba de variáveis do projeto (o comando
  `InfraProjectEnv` já existe).
- Chave de acesso por bucket.
- As telas antigas de compartilhamento continuam existindo.
- Os vínculos com recurso (`ServiceLink.resource`) ainda não registram o recurso na Infra.

## 11. Redesenho da tela Infra (pedido do dono em 2026-12-07, FEITO na v0.1.123)

Vale para o app desktop **e** a webui. Começa só **depois** de terminada a manutenção da produção.

1. **Lista** parecida com a tela de um projeto: um card por item de infra, como o card de serviço.
2. **Novo item por wizard**, como o de novo serviço, completo: campos específicos de cada motor e
   senha já gerada automaticamente, que o usuário pode trocar. Substitui os selects atuais.
3. **Gerenciar um item**: ao clicar no card, uma tela bem parecida com a tela de serviço.
4. Título de categoria (Bancos, Brokers e cache, Armazenamento) só aparece se houver item nela.
5. Excluir um database/vhost/bucket não fica disponível enquanto houver serviço conectado a ele
   em execução (vale também no daemon, não só escondendo o botão).

Defeito achado junto: os `select` da tela atual não gravam a escolha no app (faltava `on_change`),
por isso não dá para criar item. Correção feita em `rustploy-gui`, ainda não vista rodando.
Conferir também os outros `select` só com `::value` (Volumes, env de job).
E ver por que o serviço Application não volta sozinho quando cai (caso do `lpflow`).
E: o backup de MySQL/MariaDB/Mongo compartilhados ainda para o servidor (só o Postgres é no ar).

### Desenho (2026-12-07)

Um item de Infra **é** um serviço Compose. Por isso o redesenho reaproveita as telas de serviço em vez
de copiá-las (o que garante que fiquem iguais e continuem iguais):

- **Lista:** uma grade de cards por categoria, no formato do card de serviço; categoria vazia não aparece.
- **Novo item:** o mesmo wizard de "Novo serviço", num modo Infra que só oferece Banco, Broker e
  Armazenamento e termina em `InfraCreate` + deploy. Campos por motor e senha gerada já existem nele.
- **Gerenciar:** "Abrir" leva à tela de serviço, que ganha a aba **Acessos** (dar acesso a um projeto,
  recursos entregues, revogar, tirar da Infra). O voltar leva à Infra.
- **Excluir recurso/acesso:** recusado pelo daemon enquanto o projeto consumidor tiver serviço no ar; a
  tela mostra quais e não oferece o botão. `InfraList` passa a trazer `in_use` (campo novo, só acrescenta).

**Atualizar um servidor com dados:** nada é migrado nem renomeado; muda a interface e uma recusa nova.
O servidor `rustploy-ms` tem o `pg-central` com três databases em uso: depois de atualizar, o excluir
deles fica bloqueado enquanto os apps estiverem no ar (que é o pedido).

## 12. Campos de senha e selects mortos no app (2026-12-07)

Causa no `glacier-ui` ≤ 0.181.0: campo `secure`, `select`, `radio` e `slider` só entregavam o valor ao
`on_change`; só com `::value` o que se digitava ou escolhia se perdia. Afetava token PAT, client secret,
senhas do wizard, de backup, de recuperação, do ingress e os selects da Infra e de Volumes. Corrigido na
0.181.1; reproduzido e conferido com teclado real (X virtual) no campo do token.

**Decisão na entrega:** a senha não é pré-preenchida no campo: como no "Novo serviço", vazio = o daemon gera uma
forte (a geração no cliente foi removida antes por ser fraca). Mostrar a senha gerada no campo fica para depois.
