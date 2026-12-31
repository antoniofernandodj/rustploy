# glacier-ui 0.201: só a versão nova do motor

**Status:** concluído em 2026-12-30. Só a dependência subiu; sem release do app.

## O problema

A 0.201 traz o vídeo dentro da janela (`video`, `videoplayer`), a tela cheia, o
`visibility: hidden` no `.gss` e as funções `duration` e `percent` nas expressões. O app
acompanha a versão publicada para não acumular migrações.

## O que mudou

1. **rustploy-gui:** `glacier-ui` 0.200.0 → 0.201.0, e com ele o `glacier-markup` 0.1.1 → 0.1.2.
   São as únicas crates que mudam no `Cargo.lock`: o vídeo fica atrás da feature `video`, que o app
   não liga.
2. **CI:** `glacier-cli` 0.48.0 → 0.49.0, que acompanha o motor.

A quebra da versão (`video(…)` virou ação do motor) não atinge o app: nenhuma tela ou script usa
esse nome.

## O que ficou de fora, e por quê

- **`duration(@s)`** escreve `1:20`. O app mostra `1m 20s` (`presentation/time.luau`), e trocar
  mudaria o que a pessoa lê.
- **`percent(@v)`** arredonda para inteiro. A CPU aparece com uma casa decimal.
- **`video`, tela cheia e `filedrop`:** nenhuma tela do app precisa deles hoje.

## Escolhas

- **Sem release:** nada muda para quem usa o app. A versão nova vai na próxima entrega.
- **webui e docs do site:** nada muda.

## Atualizar um servidor em produção

Daemon, protocolo, SQLite, YAML de infra, volumes, redes e domínios não são tocados, e nenhuma
versão publicada mudou. Não há migração, nada a conferir nos servidores pelo MCP, e o teste de
atualização com dados não se aplica.

## O que foi verificado

`cargo fmt`, `clippy` e `cargo test --workspace` no app, no `shared` e no daemon; `glacier test`
(813), o layout estrito (12) e o `tools/check-gui.sh` com o `luau-lsp` 1.68.1 da CI. O 1.71.0 acusa
erros de tipo novos nos mesmos arquivos: é da ferramenta, não desta mudança.
