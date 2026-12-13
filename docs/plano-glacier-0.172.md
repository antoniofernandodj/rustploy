# Plano — o rustploy-gui no glacier-ui 0.172

**Status:** concluído; publicado na v0.1.112 em 2026-12-05 (notas em `docs/release.md`). Sobe o `rustploy-gui` para o **glacier-ui 0.172.0** do crates.io
(app 0.1.103). O daemon não muda.

> **Nota (2026-12-13):** desde a v0.1.136 o app não usa mais o `ctx` global — o estado mora em `app_store` e
> nos ViewModels (ver `docs/plano-mvvm-por-area.md`, "Entrega v0.1.136", e a seção Luau do `AGENTS.md`). As
> menções ao `ctx` abaixo descrevem o código da época deste plano.

## O problema

No glacier-ui 0.172 **a verdade vem do tipo**: falso é o bool `false`, o número `0`,
`null`/ausente, a lista ou o objeto vazio e o texto `""`. Todo outro texto é verdadeiro,
**inclusive `"false"` e `"0"`**. O `app(truthy = typed)`, que o app ligava, deixou de
existir.

O app ainda gravava dezenas de flags como o texto `"true"`/`"false"` (`data_loading`,
`data_backup_running`, os `has_*` das linhas de lista, o `flag()` do estado em git…).
Sem trocar, cada uma delas passaria a ligar a tela quando deveria desligar — e sem
erro nenhum.

## O que muda

- **Flags viram booleanos** em todo `views/scripts/`: atribuições, campos das linhas de
  lista, `open_window{ data }` e os `tostring(bool)` que iam para o `ctx`.
- **Sementes.** `ctx.x = ctx.x or "true"` não pode virar `ctx.x or true` (um `false`
  gravado voltaria a ligar): virou `if ctx.x == nil then ctx.x = true end`. A semeadura
  do estado em git passou a testar `== nil` pelo mesmo motivo.
- **Negações** (`x and "false" or "true"`) viraram `not (x)`.
- **Chaves `*_busy`** das janelas secundárias eram limpas com `""` e ligadas com bool:
  agora são sempre bool, e o tipo de cada chave é um só.
- **`views/app.gv`** perde `truthy = typed` (e o `gss_color = css`, que é o padrão desde a
  0.171).
- **Testes** passam a semear flags como bool. O `tela:get` continua devolvendo texto.

`net/api.luau` fica como está: ali `"true"`/`"false"` é texto de URL, não flag.

## Como se confere

O `glacier check` do motor novo aponta o teste nu numa chave em que um script grava o
texto `"false"`/`"0"`. Antes da conversão eram 47 apontamentos; depois, zero, e o total
volta aos 65 achados que o app já tinha (classes órfãs e handlers chamados só do Luau).
O que o `check` não vê (flag montada em variável, `tostring` de um booleano) foi
procurado à mão. Depois: `cargo clippy`, `make lint`, `make test`, `glacier test`.

## O que se viu

`make lint` e `make test` verdes (um teste do `app_manifest` media o `open` da gaveta com os
textos antigos e foi atualizado), `glacier test` 507/0, `fmt --check` sem mudanças. GUI num
Xvfb contra um daemon de teste isolado: login, Deployments, gaveta lateral abrindo e fechando,
Settings → Web Server e Sync. As janelas secundárias e as telas de serviço só foram
conferidas pelos testes de árvore.

## Atualizar um servidor em produção

Não há o que fazer no servidor: **o daemon não muda** (nem protocolo, nem armazenamento,
nem proxy). A mudança é só no app desktop. O que o app grava em disco (`storage`) são os
servidores salvos e o idioma — nenhum dos dois é flag, então o app novo lê o que o antigo
gravou, e voltar para a versão anterior também funciona. Por isso não há conferência na
produção pelo MCP nem teste de atualização com dados nesta entrega.

## O que fica de fora

- Juntar os três painéis de variáveis de ambiente (serviço, projeto, job) num componente
  só, com `props`: é a pendência da Frente 9 do `TODO.md` do glacier-ui. É uma reescrita
  de três telas de ~350 linhas, que pede conferência visual do dono.
