# glacier-ui 0.173: a tela principal em arquivo e o `style { }`

**Status:** implementado; publicação registrada no `docs/release.md`.

## O problema

O `views/app.gv` listava as janelas auxiliares por `screen(src = …)`, mas escrevia a tela
principal inteira dentro dele. A separação quebrava os testes: o `component("views/app.gv")`
do `glacier test` não achava o script de uma tela que mora em outro arquivo (162 dos 507).
E o CSS local ia numa string (`style """ … """`), fora do jeito do resto do `.gv`.

## O que mudou

1. **glacier-ui 0.173.0:** `component()` de um `app(...)` carrega o script da tela inicial que
   vem por `src`; `style { … }` substitui `style """`, que virou erro de parse.
2. **rustploy-gui:** a tela principal saiu para `views/main_window.screen.gv`, importada como as
   outras; todos os `style` passaram para o bloco (`glacier fmt --migrate`, que também reindentou
   o CSS). Nome da tela (`app`), script e conteúdo não mudaram.

## Escolhas

- O nome do arquivo é `main_window.screen.gv`, para não confundir com o manifesto `app.gv`.
- Os testes Luau seguem apontando para `views/app.gv`: é ele que traz o tema e o `app.gss`.
- **webui:** nada muda (é outro código, e nada visível mudou). **Docs do site:** idem.

## Atualizar um servidor em produção

Só o app desktop muda. Daemon, protocolo, SQLite, YAML de infra, volumes, redes e domínios não
são tocados, e a versão do daemon não sobe. Não há dado gravado que mude de formato, então não há
migração, nada a conferir nos servidores pelo MCP, e o teste de atualização com dados não se
aplica. Voltar à versão anterior do app é seguro.

## Riscos

Um arquivo novo precisa ir no pacote: o `.deb` e o zip copiam `views/` inteira e o binário de
release embute a pasta, o que a conferência da release e o app instalado confirmam.
