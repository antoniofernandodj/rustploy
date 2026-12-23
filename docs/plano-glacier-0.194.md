# glacier-ui 0.194: ver um componente sem abrir o app

**Status:** concluído em 2026-12-23. Só a dependência subiu; sem release do app.

## O problema

Para ver uma mudança num componente era preciso abrir o app, conectar num servidor e chegar
até a tela. A 0.194 traz o `glacier preview`, que desenha um `.gv` num PNG com o tema e as
folhas do app, sem abrir janela. A extensão do VS Code tem o botão **Abrir prévia**, refeita
ao salvar.

## O que mudou

1. **rustploy-gui:** `glacier-ui` 0.193.1 → 0.194.0. É a única crate que muda no `Cargo.lock`.
2. **CI:** `glacier-cli` 0.42.0 → 0.43.1, que acompanha o motor.

Nenhuma tela mudou: a versão não tem quebras, e a prévia é ferramenta de desenvolvimento.

## Como usar

```bash
cd rustploy-gui
glacier preview views/components/accept_links_toggle/accept_links_toggle.component.gv \
  --prop "caption=Aceita vínculos" --state switched=true --size 400x80 -o /tmp/x.png
```

- Dados de exemplo fixos ficam em `<arquivo>.preview.json`, ao lado do `.gv`.
- Os scripts do app não rodam sem `--run`, para a prévia não conectar em nenhum servidor.
- A primeira vez compila o app inteiro (dezenas de minutos numa máquina fraca); depois, cerca
  de 1 segundo.

## Escolhas

- **Sem release:** nada muda para quem usa o app. A versão nova vai na próxima entrega.
- **webui e docs do site:** nada muda.

## Atualizar um servidor em produção

Daemon, protocolo, SQLite, YAML de infra, volumes, redes e domínios não são tocados, e nenhuma
versão publicada mudou. Não há migração, nada a conferir nos servidores pelo MCP, e o teste de
atualização com dados não se aplica.

## O que foi verificado

`cargo fmt`, `clippy`, `cargo test --workspace`, `glacier test` (783), o layout estrito (12) e
o `tools/check-gui.sh`, com o mesmo `Cargo.lock` do commit. A prévia de um componente foi
desenhada e conferida.
