# Banco compartilhado: o lado de quem usa vai para a tela do **projeto**

> **Status:** implementado na v0.1.105 (daemon 0.1.87, app 0.1.96), entrega autônoma de 2026-11-30. Corrige o lugar da tela da v0.1.104.
> Sem mudança de daemon, de protocolo nem de dados.

## O problema

Na v0.1.104 (`docs/plano-banco-compartilhado-nas-duas-pontas.md`) o lado de quem usa o banco
compartilhado entrou na aba **Databases de cada serviço**. Só que um database gerenciado pertence ao
**projeto** consumidor: a connection string vai numa variável **do projeto** e vale para todos os
serviços dele. Por isso a mesma lista aparecia repetida em todos os serviços (em `rdo-api` e em
`rdo-web`, por exemplo), e o formulário "usar um banco" num serviço criava, na verdade, um database para
o projeto inteiro. O dono notou e pediu: isso fica na tela do projeto, não na do serviço.

## O que muda

- **Tela do projeto, nos dois clientes:** uma aba nova, **Bancos compartilhados (n)**, ao lado de
  Serviços / Variáveis / Secrets / Jobs / Ambientes. Ela tem exatamente o que a v0.1.104 pôs no
  serviço: a lista dos databases do projeto (database ← servidor · projeto do servidor, env var, URL
  com Copiar, **Editar**, ✕ com confirmação), o formulário de edição (env var, limite de conexões,
  timeout, sobrescrever, só o registro) e **Usar um banco compartilhado** (escolher o servidor, o
  nome, a env var e os opcionais). Sem servidor compartilhado no daemon, a aba explica que não há
  nenhum e não mostra o formulário.
- **Tela do serviço:** a aba **Databases** volta a aparecer **só no servidor compartilhado** (como
  antes da v0.1.104), mantendo o **Editar** por database que ganhou na v0.1.104. Num serviço comum ela
  some.

Por baixo é o mesmo: `ManagedDatabaseListAll` para listar, `ManagedDatabaseCreate` (com o projeto
aberto) para usar e `ManagedDatabaseUpdate` / `ManagedDatabaseDelete` para editar e remover.

**Decisão tomada sem o dono:** a aba do projeto aparece sempre (com o aviso quando não há servidor), como
as outras abas do projeto, em vez de aparecer só quando há servidor. Assim o lugar é previsível e o
aviso diz por que não há o que fazer.

## Atualizar um servidor em produção

Só os dois clientes mudam (GUI e webui; a webui vem dentro do daemon, então o daemon sobe de versão,
mas o código do daemon não muda). Nenhum comando, formato ou dado muda; nada é apagado. Um app desktop
antigo contra o daemon novo continua mostrando o lado de quem usa no serviço (como na v0.1.104), sem
problema. O teste de atualização com dados não se aplica (nada de proxy, volume, rede ou nomes).
Conferido pelo MCP, só leitura, no Itemize (daemon 0.1.86): continuam os 2 databases no `pg-central`.
