# Índice: rustploy-ui: componentes .gv genéricos (props, slots) que a gui importa como @rustploy-ui/…

> Gerado por `make index`; não editar à mão. Sem números de linha:
> `grep -n "nome" <dir><arquivo>` dá a linha. Cada item: `nome(params) — doc`.
> `.gv`: `<app>`/`<screen>`/`<component>`, `props`, `imports` (`link(rel = import)`), `usa` (componentes instanciados), `script`, `telas` (as `screen(name = …)` do app), `views` (valores de `@view ==`), `abas` (valores de `@tab`/`@*_tab`), `handlers` (`on_*` e `action`, funções Luau) e `motor` (ações do glacier: `window.close`…).

## rustploy-ui/components/

### badge.gv — Ponto e rótulo na cor que o app manda.
<component>
props: color, label

### loading_row.gv — Um spinner e "Carregando dados…", ou o texto de `note`.
<component>
props: note

### picker_row.gv — Linha de escolha: título e subtítulo à esquerda, um botão à direita.
<component>
props: title, subtitle, button_label, action

### stat_card.gv — Um número com o rótulo em cima.
<component>
props: label, value, accent

### state_cell.gv — Estado numa tabela: ponto e rótulo na cor de `kind` (ok, bad, info, warn ou muted).
<component>
props: kind, label

### tab_button.gv — Uma aba, acesa quando `current` é `target`.
<component>
props: label, current, target, action

### window_frame.gv — Moldura de uma janela sem decoração: as bordas e os cantos redimensionam, e o conteúdo vai no meio.
<component>
motor: window.resize

## rustploy-ui/styles/

### colors.gss — As cores padrão.
