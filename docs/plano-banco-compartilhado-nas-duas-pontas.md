# Banco compartilhado nas duas pontas: configurar pelo servidor **e** pelo serviço que usa

> **Status:** implementado na v0.1.104 (daemon 0.1.86, app 0.1.95), entrega autônoma de 2026-11-30. Sem mudança de formato de dados.

## O problema, em linguagem simples

Hoje, um servidor de banco compartilhado (exemplo real: `pg-central`, no projeto `infra` do
servidor Itemize) tem uma aba **Databases**. Nela se cria um database para um projeto
consumidor (`rdo_itemize` para o projeto `rdo-itemize`, `gestao` para o projeto `gestão`) e se
escolhe a env var em que a connection string é entregue (`URL_BANCO_DADOS`, `DATABASE_URL`).

Só que essa informação **só aparece do lado do servidor**. Quem abre o serviço `rdo-api` (do
projeto `rdo-itemize`) não vê em lugar nenhum que ele usa o `pg-central`. Também não dá para,
estando no serviço, dizer "quero usar o banco compartilhado": é preciso saber que o servidor existe,
ir até outro projeto e criar o database lá. E, depois de criado, não dá para editar nada (nem o
nome da env var, nem o limite de conexões, nem o timeout): só apagar, e apagar **destrói os dados**.

O dono pediu: a configuração tem de poder ser feita **nas duas pontas**, no banco compartilhado e
no serviço que usa o banco, com edição.

## O modelo (o que já existe e não muda)

Um database gerenciado pertence a um **projeto** consumidor, não a um serviço. Ele mora no YAML
de infra, dentro do projeto consumidor (`ProjectInfra.managed_databases`), e a connection string
vai numa env var **do projeto** (ou nos serviços que já tinham aquela chave, para a troca não ficar
pela metade). Por isso todos os serviços do projeto enxergam a mesma variável.

Esta entrega **mantém esse modelo**. Motivo: é o que a produção já usa (conferido abaixo) e mudar
para "um database por serviço" exigiria migrar os registros existentes. Na tela do serviço, então,
o texto diz com clareza: "este projeto usa…", e o mesmo uso aparece em todos os serviços do
projeto (no Itemize: em `rdo-api` e `rdo-web` aparece o `rdo_itemize` no `pg-central`; em `api`,
`frontend` e `ui-clientes` aparece o `gestao`).

## O que entra

### 1. Um comando novo no daemon: `ManagedDatabaseUpdate`

Edita um database que já existe, **sem apagar dados**:

- **Nome da env var.** Grava a connection string na variável nova (mesma regra da criação: se a
  chave nova já existe no projeto ou num serviço, recusa, a não ser que se peça para sobrescrever)
  e tira a variável antiga **só onde o valor dela ainda é a connection string deste database**.
  Se alguém pôs outro valor ali à mão, a variável antiga fica: não apagamos o que não fomos nós
  que escrevemos.
- **Limite de conexões e timeout de query.** Aplicados no servidor na hora (Postgres:
  `ALTER ROLE … CONNECTION LIMIT` / `SET statement_timeout`, e `-1` / `RESET` para tirar;
  MySQL/MariaDB: `MAX_USER_CONNECTIONS`, `0` para tirar; Mongo não tem nenhum dos dois, e o
  timeout só vale no Postgres, como na criação).
- **"Não mexer em env var".** Opção para mudar só o registro (o nome que a tela mostra), sem tocar
  nas variáveis — o mesmo escape que a criação já tem para quem vai migrar dados antes.

O nome do database e o projeto consumidor **não** são editáveis: mudar qualquer um dos dois é,
na prática, outro database (outro usuário, outra senha, outra rede). Para isso continua existindo
criar e remover.

### 2. Do lado do servidor (aba Databases do `pg-central`)

Cada linha ganha um botão **Editar**, que abre o formulário de edição (env var, limite, timeout,
sobrescrever, não mexer em env var) com **Salvar** e **Cancelar**.

### 3. Do lado de quem usa (o serviço consumidor)

A aba **Databases** passa a aparecer também em serviços que **não** são servidores
compartilhados, sempre que houver algum servidor compartilhado no daemon ou o projeto já usar
algum database gerenciado. Nesse modo ela mostra:

- **"Bancos compartilhados que este projeto usa"**: cada database com o servidor de onde vem
  (`pg-central · infra`), o nome do database, a env var, e os botões Editar (o mesmo formulário do
  lado do servidor), ver a URL / copiar e Remover (com confirmação: apaga os dados).
- **"Usar um banco compartilhado"**: escolher o servidor (lista dos serviços marcados como
  compartilhados, de qualquer projeto), o nome do database, a env var e os opcionais. O projeto
  consumidor é o do próprio serviço, então não se pergunta. Por baixo é o mesmo
  `ManagedDatabaseCreate` que a aba do servidor já usa.

Tudo isso nos **dois clientes** (GUI glacier e webui). Ação nova na GUI entra em `busy_actions`.

## O que fica para depois

- Database por **serviço** (em vez de por projeto). Exigiria mudar o modelo e migrar o que existe.
- Trocar a senha do usuário (rotação) — já está no `docs/plano-geracao-e-rotacao-de-segredos.md`.
- Renomear o database.

## Atualizar um servidor em produção

- **Conferido pelo MCP, só leitura, em 2026-11-30:** no Itemize (`rustploy-ms.itemize.com.br`)
  `ManagedDatabaseListAll` devolve 2 databases no `pg-central` (`rdo_itemize` → projeto
  `rdo-itemize`, `URL_BANCO_DADOS`; `gestao` → projeto `gestão`, `DATABASE_URL`), ambos sem
  limite nem timeout. Nos outros servidores registrados a feature não muda nada que exista.
- **Nada muda de formato.** O YAML de infra, as tabelas do SQLite e os comandos existentes ficam
  iguais; só há um comando novo (`ManagedDatabaseUpdate`). Nenhum nome de rede, stack, volume ou
  container muda. Os databases existentes continuam como estão até alguém editar.
- **Clientes antigos** (app desktop ainda não atualizado) continuam funcionando: nenhuma resposta
  muda; eles só não mostram o lado consumidor.
- **Voltar de versão:** um daemon antigo lê o estado normalmente; o que for editado com a versão
  nova é só valor de campo que já existia (env var, limite, timeout).
- **Teste de atualização com dados:** não se aplica no sentido da regra (a feature não mexe em
  proxy, volume, rede ou nomes, e não muda formato). O teste de ponta a ponta roda num daemon
  isolado com Postgres de verdade: criar, editar (renomear env var, mudar limite/timeout, conferir
  no `pg_roles`) e conferir que os dados do database continuam lá depois da edição.
