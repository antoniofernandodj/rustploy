# Plano: gravação explícita nos `app_store` (`Stores.x.set { … }`)

> Estado: **implementado e publicado** (2026-12-14). glacier-ui 0.184.0 /
> glacier-cli 0.38.0; app `rustploy-gui` 0.1.128 na release v0.1.138 (daemon
> continua 0.1.103).
>
> Achado na implementação: o script não enxergava store recebido por parâmetro
> (`Helpers.seed`, `history.luau`, `routes_store.publish_*` gravavam por
> `target[campo] = v`). Três testes pegaram o `seed`; os outros foram achados
> procurando todo store passado como argumento. Para um caso novo desses, a
> atribuição agora quebra na hora com a mensagem do `set`.
>
> Achado no smoke (Xvfb, v0.1.138): o script também não reconhecia a atribuição
> composta `Stores.x.campo += 1`. Havia duas (`stream.luau`, `recover.luau`), e
> a do stream abortava todo snapshot ("Loading data…" para sempre) sem que
> nenhum teste Luau passasse por ali. Corrigidas, com testes de regressão que
> falham no código antigo. Lição: depois de uma conversão mecânica, o passeio
> pelas telas não é opcional.

## O problema

Depois da saída do `ctx`, o estado que o stream e os handlers gravam e as telas
leem mora em `app_store`, declarados em `rustploy-gui/views/scripts/infra/screen_stores.luau`.
Os 143 arquivos que importam o módulo o chamam de `Screens`, e gravam assim:

```lua
Screens.new_project_fields.new_project_message = i18n.tr("criando…")
Screens.new_project_fields.new_project_busy = true
```

Lendo a função, isso parece uma atribuição numa tabela Lua qualquer. Nada diz
que a linha muda estado do app que outras telas estão mostrando e que faz os
derivados recalcularem. São ~620 gravações em 88 arquivos. Além disso:

- **O nome `Screens` engana**: o módulo não tem telas, tem stores, e vários
  deles nem são de uma tela (`credential`, `api`, `navigation`).
- **Mudança de estado em grupo** (ocupado + mensagem + erro) aparece como 3–4
  linhas soltas no meio da lógica.
- **Há dois tipos de atribuição e só um deles grava**:
  1. `Screens.x.campo = v`: grava o campo (passa pelo `__newindex` do proxy).
  2. `Screens.x = v`: troca o store inteiro dentro do módulo e **não grava
     nada**. As telas continuam presas ao store antigo. Hoje não há nenhum
     caso desses, mas nada impede que apareça.

## A solução

### No glacier-ui (0.184.0)

O proxy devolvido por `app_store(nome, padrões)` ganha dois métodos, chamados
com ponto (não precisa de `:`):

```lua
Store.set { campo = valor, outro = valor }  -- vários campos de uma vez
Store.set("campo", valor)                   -- um campo; aceita nil (= volta ao padrão)
Store.reset()                               -- todos os campos de volta ao padrão
Store.reset("campo")                        -- só um campo
```

- O `set` confere cada campo contra os padrões declarados, como a atribuição
  já conferia.
- **A atribuição direta `Store.campo = v` passa a ser erro**, com uma mensagem
  que manda usar `set`. É isso que impede o estilo implícito de voltar.
  Mudança incompatível: por isso a versão é 0.184 (o rustploy-gui é o único
  usuário de `app_store`).
- `set` e `reset` viram **nomes reservados**: declarar um campo com um desses
  nomes dá erro.
- A leitura não muda: `Store.campo` continua rastreando a dependência nos
  computed.

**Cuidado com `nil` na forma de tabela.** Em Lua, `{ campo = nil }` não tem a
chave, então `set { campo = talvez_nil }` **não grava nada** quando o valor é
`nil`, enquanto `Store.campo = nil` voltava o campo ao padrão. Quando o valor
pode ser `nil`, use `set("campo", valor)`.

### No rustploy-gui

1. **`local Screens = require(...)` vira `local Stores = require(...)`** nos
   143 arquivos (views e testes). O arquivo `screen_stores.luau` mantém o
   nome.
2. **Toda gravação vira `set`**, convertida por script:
   - gravações seguidas no mesmo store viram um único `set { … }`, desde que
     nenhum valor leia o próprio store (a ordem de avaliação muda dentro de uma
     tabela) e o valor nunca seja `nil` (literal, `i18n.tr(…)`,
     `tostring(…)`, concatenação, comparação, `… or <literal>` etc.);
   - o resto vira `set("campo", valor)`, que se comporta exatamente como a
     atribuição antiga.
3. **Os apelidos de store** (`local Log = Screens.log_window` etc.) continuam,
   só passam a gravar com `Log.set { … }`.
4. **O módulo volta congelado** (`table.freeze(M)`): `Stores.x = v` dá erro na
   hora, em vez de quebrar uma tela em silêncio.
5. `publish_state_git` passa a usar `target.set(key, value)`.
6. O `AGENTS.md` (Convenções → estado em `app_store`) descreve a forma nova.

## Atualizar um servidor em produção

**Nada muda para quem tem dados.** A mudança mora inteira no app desktop: no
glacier-ui (o motor de interface embutido no binário do app) e nos scripts
Luau das telas. O daemon fica na 0.1.103, e não muda nada no protocolo, no
banco SQLite, no YAML de infra, nos nomes de stack, rede ou volume nem no
proxy. Por isso:

- os servidores (Chiquitos, Itemize, rustploy-dev) **não precisam ser
  atualizados** por causa desta versão, e não há nada a conferir neles pelo
  MCP: o que eles guardam não é lido nem gravado de outro jeito;
- o teste de atualização com dados (daemon antigo → novo no mesmo `db_path`)
  **não se aplica**, porque o daemon não muda;
- o app 0.1.128 fala com o daemon 0.1.103 do mesmo jeito que o 0.1.127, e o
  app antigo continua funcionando contra qualquer daemon;
- **voltar de versão** do app é seguro: os stores vivem só na memória da
  janela, e nada do que o app grava em disco (login lembrado, idioma) mudou de
  formato.

O risco real desta entrega é outro: alguma gravação num store que o script não
converteu quebraria **uma tela do app** em tempo de execução (com a mensagem do
`set`), não os dados. Por isso a verificação inclui a busca por stores passados
como argumento, os 589 testes Luau e um passeio pelas telas no Xvfb.

## Como verificar

- glacier-ui: teste novo `tests/linguagem_app_store.rs` (`set` nas duas formas,
  `reset`, erro na atribuição direta, nome reservado, derivado recalculando
  depois do `set`) + `cargo test` completo.
- rustploy-gui: `glacier test` inteiro, `tools/check-gui.sh` e
  `cargo test --test app_manifest`. Uma busca final confirma que não restou
  nenhuma gravação por atribuição: as que escapassem do script quebrariam em
  tempo de execução, e os testes só cobrem parte do caminho.
