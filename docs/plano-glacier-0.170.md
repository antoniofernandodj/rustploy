# Plano — o rustploy-gui no glacier-ui 0.170

**Status:** migração concluída e commitada em 2026-12-03 contra o **glacier-ui 0.170.1** do
crates.io (app ainda em 0.1.99 — ver *O que fica para a próxima entrega*). Publicado como
`glacier-ui 0.170.1` / `glacier-cli 0.30.1` na esteira da própria 0.170, porque o smoke dos
presets achou regras que o migrador não sabia aplicar e as corrigiu no motor.

> **Nota (2026-12-13):** desde a v0.1.136 o app não usa mais o `ctx` global — o estado mora em `app_store` e
> nos ViewModels (ver `docs/plano-mvvm-por-area.md`, "Entrega v0.1.136", e a seção Luau do `AGENTS.md`). As
> menções ao `ctx` abaixo descrevem o código da época deste plano.

## O problema

O glacier-ui 0.170 trouxe para o motor o que o `rustploy-gui` fazia à mão: o botão que
trava enquanto a requisição está no ar (o `busy.luau` daqui, com a lista
`busy_actions.luau` mantida por um script Python), o vínculo de campo numa forma só (o
trio `form_control` + `:value` + `on_change = field:x`), a ação sempre chamada
(`on_click = salvar()`), o `ctx` tipado para o editor e as ferramentas que conferem
handler, aridade e tipo. O motor ter o recurso e o maior app em cima dele continuar com
a solução caseira é justamente o que o plano do glacier (`TODO.md`, Frente 9) quer evitar.

## O que foi trocado

- **Botão ocupado do motor.** `app(busy_buttons = true, busy_release = toast)` no
  `views/app.gv`. O comportamento é o de antes: o botão trava no clique e libera no
  **primeiro `toast`** da própria ação (a resposta chegou), não no fim do handler — a
  ressalva que segurava a troca na 0.169 (o motor só liberava no fim) não existe mais.
  O `button(type = submit)` é travado pelo `on_submit` do `form`, e o segundo clique na
  mesma ação é descartado. Saíram `views/scripts/busy.luau`, `busy_actions.luau`, os
  `require("busy").install(…)` das sete janelas, `tools/busy_actions.py`, os testes
  `tests/lib/busy*.test.luau` (os casos foram portados para os testes do motor) e os 275
  `disabled = @busy_*` dos `.gv`.
- **A escrita da 0.170** em todas as 77 views, pelo `glacier fmt --migrate`: ação chamada,
  `::value = @x` no lugar do trio (o `form_control` fica onde há `rules`), `:attr = expr`,
  `class = [a, b]`, os imports que cada arquivo usava de carona, `style(global = true)`
  onde o estilo é usado por outro arquivo. `glacier fmt --check` limpo e `glacier check`
  sem forma depreciada (de 1805 achados para 168, nenhum de forma antiga).
- **Listas para a view sem `json.encode`** (oito: `json.array(t)` direto no `ctx`). As
  nove que ficaram vão para janela, rede ou um leitor com `json.decode`.
- **`ctx` tipado e fechado.** `views/scripts/ctx.d.luau` gerado por `glacier check
  --tipos`, sem a reserva `[string]: any`; o `ctx` saiu dos `globals` do `.luaurc` (que o
  tornava `any`) e o `declare ctx` do `glacier.d.luau` saiu. `luau-lsp analyze` em todos os
  scripts: zero erros, com um controle provando que o tipo chega (uma chave inexistente e
  um `number` recebendo texto são acusados).
- **Corrigido de carona:** os botões **Compartilhar** e **Desligar** da aba Conexão de um
  serviço de banco não faziam nada desde o app 0.1.96 — os handlers `shared_enable` e
  `shared_disable` tinham sido apagados numa refatoração. Voltaram. Achado pelo `glacier
  check` (handler inexistente).

## O que ficou de fora, e por quê

- **Os 153 `== "true"` nos `.gv`.** A troca por bool muda o tipo das chaves nos scripts
  (`ctx.x = "true"` → `true`) e nos testes Luau que leem e escrevem texto; é uma entrega
  própria. Até lá vale a regra textual de verdade (`truthy = typed` desligado).
- **`gss_color = css`** — pede conferir cada tela em janela antes e depois.
- **Componentes extraídos para `props`/`state`** e o **import local**
  (`app(imports = local)`): o registro de nomes continua global; nenhum arquivo depende
  mais dele, mas ligar a marca fica para quando isso for revisto.

## Atualizar um servidor em produção

Nada muda no daemon nem no protocolo: a entrega é só do app desktop (`rustploy-gui`), e o
daemon continua na versão em que está. Não há dado gravado, campo, rede, volume ou nome
envolvido; a versão nova do app fala com o daemon atual como a 0.1.99 falava, e a 0.1.99 segue
funcionando contra qualquer daemon. Por isso não houve conferência de produção pelo MCP
nem teste de atualização com dados: não há o que o servidor leia de diferente. Voltar de
versão do app também é seguro (o app não grava estado próprio que mudou de formato).

## Verificado

Contra o **motor publicado** (0.170.1 do crates.io, não o checkout): `cargo check`,
`cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, `glacier check` nas
views, `glacier test`, `glacier fmt --check`. Antes, contra o checkout, a migração inteira já
tinha passado por `cargo test` (41/0), `glacier test` (505/505) e `luau-lsp analyze` com o
`ctx` fechado (zero erros, com controle provando que o tipo chega).

## O que fica para a próxima entrega

Registrado porque é decisão, não esquecimento:

- **Bump do app (0.1.99 → 0.1.100), tag, release assinada e instalação nesta máquina.** A
  migração é interna: nenhuma tela ganhou ou perdeu recurso, o comportamento do botão ocupado
  é o mesmo que o `busy.luau` dava (libera no primeiro `toast`), e a regra do `AGENTS.md`
  permite commitar/pushar sem release quando não há efeito visível. Fica faltando o que a
  release exige e não dá para fazer sem o dono: o **smoke visual em Xvfb com captura** das
  telas tocadas (75 views mudaram de escrita — a sintaxe é outra, o desenho não deveria).
- Os 153 `== "true"`, o `gss_color = css` e os componentes extraídos para `props`/`state`.
- `chrono` declarado no `Cargo.toml` sem uso em `src/` (aviso que já estava na `main`, alheio
  a esta entrega).
