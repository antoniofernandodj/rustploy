# Plano — o rustploy-gui no glacier-ui 0.171

**Status:** em andamento (2026-12-03). Sobe o `rustploy-gui` para o **glacier-ui 0.171.1**
do crates.io e fecha a Frente 9 do `TODO.md` do glacier-ui. (Começou pela 0.171.0; a
0.171.1 é o mesmo motor com o `glacier check` sem falsos positivos em componente com
`state` — foi a versão que passou a valer antes do commit.)

> **Nota (2026-12-13):** desde a v0.1.136 o app não usa mais o `ctx` global — o estado mora em `app_store` e
> nos ViewModels (ver `docs/plano-mvvm-por-area.md`, "Entrega v0.1.136", e a seção Luau do `AGENTS.md`). As
> menções ao `ctx` abaixo descrevem o código da época deste plano.

## O problema

O glacier-ui 0.171 é uma versão com **quebras**:

- **Cor do CSS por padrão.** No `.gss`, `color` num `button`/`select`/`comboedit`/`menu`
  passa a ser a cor do **texto**, como no CSS; o fundo é `background`. Na 0.170, `color`
  num botão era o fundo e o texto era `text_color`. Sem migrar, todo botão do app
  trocaria fundo por texto.
- **Forma antiga do `.gv` é erro de parse** (a tela não carrega): ação sem `()`,
  `:attr = nome`, `{x|padrão}`, `equals =` & cia. O app já tinha passado pelo
  `glacier fmt --migrate` na 0.170 e não usa nenhuma — conferido com o parser da 0.171
  em todos os 77 `.gv`.
- **`ContextMap` deixou de ser um `HashMap`.** O `rustploy-gui` não constrói contexto à
  mão em Rust (só usa `define_data`/`Context`), então não há o que trocar — confirmado
  pelo `cargo check`.

E traz o que a Frente 1 pedia: a **regra de verdade tipada** (`app(truthy = typed)`), que
deixa testar uma flag como `if = @x` em vez de `@x == "true"`.

## O que foi trocado

- **Cor:** `glacier fmt --migrate-color` em 8 arquivos (22 regras no `app.gss`, 13 nos
  `style` de componente); duas sobras de `text_color` em textarea saíram. O resultado é
  o **mesmo desenho**: só a palavra muda (`color` → `background` no fundo do botão,
  `text_color` → `color` no rótulo).
- **Verdade:** os 166 `@x == "true"` / `!= "true"` / `== "false"` dos `.gv` viraram `@x` /
  `!@x`, e `truthy = typed` está ligado no `app.gv`. Conferido chave a chave que essas
  chaves só guardam `"true"`, `"false"` ou bool (nas duas regras, `"false"` é falso), e
  que as comparadas com `"false"` são inicializadas antes da tela. As flags
  `docker_cleanup_*`, `export_values` e `data_backup_enabled` passaram a ser bool no
  Luau; quem as lê já usava `Helpers.is_true`.
- **Sinais:** os `"@x"` usados como valor inteiro viraram `@x` (o mesmo XML). Saiu o
  `environment_name_change`, que só repetia o que o `::value` ao lado já grava.

## Os tipos do `ctx` no editor — a armadilha do `globals`

O `ctx.d.luau` (gerado pelo `glacier check --tipos`) só chega ao editor pelo
`luau-lsp.types.definitionFiles`. A config em `.vscode/settings.json` era de 2026-07 e usava
a **lista** de caminhos; o luau-lsp 1.70 pede um **mapa** `pacote → caminho`, então as
definições não carregavam e todo `ctx` virava global desconhecido. O remédio tentado — pôr
`ctx` em `globals` do `.luaurc` — é o pior caso: nome em `globals` é tratado como `any` e
**anula** o tipo declarado, exatamente o que o arquivo existe para dar (armadilha registrada
no `AGENTS.md` do glacier-ui).

A cura é no `settings.json` (agora em forma de mapa, com `glacier` e `ctx`), e `ctx` **fora**
de `globals` — o `.luaurc` voltou ao que estava commitado. O mesmo desenho foi publicado no
template do `glacier new` (glacier-cli 0.30.3), com um `.vscode/settings.json` e um
`ctx.d.luau` inicial em todo projeto novo.

- **Reserva reaberta no `ctx.d.luau`:** o arquivo commitado estava **fechado** (sem
  `[string]: any`) — escolha anterior que o `check --tipos` preserva. Fechado, os acessos por
  chave que o scanner não conhece (dinâmicos, `ctx["…"]`, chaves de widgets) viram erro. Para
  um app deste tamanho o contrato aberto é o padrão do motor; fechar de novo é trabalho
  próprio, com varredura chave a chave — ficou de fora.
- **A varredura com o mapa correto achou 6 erros reais** (antes escondidos pelos `globals` ou
  pelo `ctx` fechado), todos corrigidos: quatro `x == true or x == "true"` em Luau
  (`environments.luau`, `routes.luau` ×3, `services.luau`), que com o contexto tipado é o
  mesmo `== "true"` que saiu dos `.gv` — passaram por `Helpers.is_true`; a assinatura de
  `M.policy_from_values`, que recebia `{ [string]: string }` e agora recebe o
  `data_backup_enabled` **bool** do `ctx` (bug de tipo real, invisível até aqui); e a
  declaração de `open_window` no `glacier.d.luau` local, que não cobria a forma
  `open_window("componente", { … })` do prelúdio.
- **Fica para depois:** os outros ~50 nomes em `globals` deste `.luaurc` anulam os tipos
  correspondentes do `glacier.d.luau`, como o `ctx` anulava. O template novo mostra o caminho
  (só `require` fica em `globals`), mas abrir tudo aqui exigiria varrer os erros reais que os
  tipos achariam — entrega própria.

## Verificação

- **`glacier check` (motor 0.171.1) na árvore commitada: 98 achados únicos; na migrada: 65 —
  zero novos, 33 resolvidos.** Os 65 que ficam são de sempre (classes órfãs, handlers chamados
  só do Luau) e não pertencem a esta entrega.
- **`luau-lsp` com os dois `.d.luau` em `definitionFiles`: zero achados** em `views/` e
  `tests/` (eram 6 reais em `views/` + 6 latentes em `tests/`, todos corrigidos — nos testes,
  helpers sem anotação caindo no `any` do `assert_eq`, um `nil` num campo `string` e um
  `tonumber → string.char` sem fallback).
- **Suíte completa:** `make lint` verde; `make test` verde — daemon **769** (os 4 headless da
  webui que falharam numa rodada eram `LaunchTimeout` por saturação de CPU com builds
  paralelos: re-rodados sozinhos, 32/32 ok), shared **64**, GUI `cargo test` ok e
  `app_manifest` **7** (um teste esperava a forma antiga do `on_validation_error`, com
  parênteses; a 0.171 resolve a chamada e entrega o nome — atualizado), `glacier test`
  **505** + layout estrito **6**.
- **GUI vista rodando** num Xvfb contra um daemon de teste isolado (config completa em
  `/tmp`-scratch, HOME falsa com o servidor de teste semeado): login → Conectar →
  Deployments, Ingress (abas com o fundo azul na selecionada) e Settings (Save verde, Copy
  escuros) — o desenho é o mesmo da 0.170, como a migração de cor promete.

## O que ficou de fora

- **Componentes em `props`/`state`** (último item da Frente 9): os componentes leem dado
  de domínio que os handlers globais gravam, e o único estado de interface com prefixo
  (`env_text_open` e os pares de projeto e de job) é escrito por handlers de fora do
  componente (aplicar/carregar fecham o painel; o `stream.luau` pula a atualização com
  ele aberto). Um `state` é da instância e o handler global não o alcança. Fica para
  quando o motor tiver esse caminho, ou para a unificação dos três painéis de env.

## Atualizar um servidor em produção

**Só o app desktop muda; o daemon não.** Nenhum comando, campo do protocolo, YAML de
infra ou tabela do SQLite foi tocado, então um servidor com dados não percebe esta
versão: o daemon segue na mesma, e a GUI nova fala o mesmo protocolo da anterior. Por
isso o teste de atualização com dados (daemon antigo → novo no mesmo `db_path`) **não se
aplica** — não há daemon novo. A GUI anterior continua funcionando contra o daemon de
sempre, e a nova também. Nada foi conferido nos servidores de produção pelo MCP, porque
nada do que eles guardam é lido de outro jeito.

**Voltar de versão:** reinstalar o `.deb` anterior do app basta; a GUI não grava estado
novo (o `storage` local é o mesmo).
