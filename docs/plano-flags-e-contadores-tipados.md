# Flags e contadores com tipo na GUI

**Status:** implementado e verificado; publicação registrada no `docs/release.md`.

> **Nota (2026-12-13):** desde a v0.1.136 o app não usa mais o `ctx` global — o estado mora em `app_store` e
> nos ViewModels (ver `docs/plano-mvvm-por-area.md`, "Entrega v0.1.136", e a seção Luau do `AGENTS.md`). As
> menções ao `ctx` abaixo descrevem o código da época deste plano.

## O problema

A GUI guardava flags como o texto `"1"`/`"0"` e contadores como `tostring(#lista)`, e as views
comparavam texto com texto (`if = @route_editor_open == "1"`). Funcionava, mas:

- a leitura fica pior: quem vê `!= "1"` precisa decodificar que é "não está aberto";
- o `ctx.d.luau` tipava essas chaves como `string`, então o editor não pegava erro;
- no Luau a string `"0"` é verdadeira, uma armadilha para quem ler a flag num `if`.

O glacier-ui 0.171 já resolve tudo (`app(truthy = typed)`, `prop(type = bool)`, comparação
numérica). Não houve mudança no motor: só no app.

## O que mudou

1. **Views:** `@x == "1"` → `@x`; `@x != "1"` e `@linha.x == "0"` → `!@x`; contadores
   `== "0"` → `== 0`, `!= "0"` → `!= 0`.
2. **Luau:** as flags nascem booleanas; os contadores do `ctx` nascem número.
3. **Props:** `accent`, `filler`, `can_delete` e `description_truncated` são `type = bool`.
4. **`ctx.d.luau`** regerado; testes ajustados e um teste novo do Ingress (piloto).

## Escolhas e porquês

- **Contador vazio se testa com `== 0`, nunca `!@x_count` nem `is empty`.** Os contadores do
  snapshot nascem `"…"` para a tela não afirmar "vazio" durante a carga; `== 0` continua falso
  nesse intervalo. Os outros dois dariam verdadeiro antes de a chave existir.
- **Ficaram como texto:** contagens que só aparecem numa linha de lista (`service_count`,
  `running_count`, `tag_count`), valores de formulário (`weekday = "0"`, retenção de job) e ids
  de opção (dia da semana). Não são flags nem são comparados nas views.
- **Contadores com `"…"`** aparecem no `ctx.d.luau` como `any` (texto antes, número depois).
- **webui:** nada muda. É outro código (Alpine.js), que já usa booleanos do JavaScript, e
  nenhum comportamento visível mudou.

## Atualizar um servidor em produção

Só o app desktop muda. O daemon, o protocolo, o SQLite, o YAML de infra, volumes, redes e
domínios **não são tocados**, e a versão do daemon não sobe. Nenhuma flag aqui é gravada em
disco nem enviada ao daemon: vive no contexto da janela. Por isso não há migração, não há o que
conferir nos servidores pelo MCP, e o teste de atualização com dados não se aplica. Voltar à
versão anterior do app é seguro.

## Riscos

O erro típico desta mudança é silencioso: Luau gravando `true` enquanto uma view ainda compara
com `"1"` faz o elemento sumir. A defesa foi varrer as duas pontas (zero comparações com
`"0"`/`"1"` restantes em `views/`), o `luau-lsp analyze` com o `ctx` tipado, os testes de tela e
o app rodando num Xvfb contra um daemon de teste.
