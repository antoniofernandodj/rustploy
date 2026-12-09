# Bancada de smoke visual da GUI

Sobe a GUI de dev (`rustploy-gui/target/debug/rustploy-gui`, build com `cargo build` no `rustploy-gui`) num Xvfb
**sem gerenciador de janelas**, contra um daemon de teste **isolado** (portas 29797/28080, banco em `$SMOKE_DIR`),
semeado com um projeto (`smoke`) e um job (`backup`). O login lembrado é falso e aponta para o daemon de teste: a
bancada nunca toca num servidor real.

```sh
tools/smoke/up.sh                              # Xvfb + daemon + GUI (a janela leva ~10–20 s)
python3 tools/smoke/ui.py click 640 516        # Connect; depois navegue por clique
python3 tools/smoke/ui.py shot /tmp/x.png      # captura (leia a imagem)
tools/smoke/gui.sh                             # reinicia só a GUI depois de editar um .gv/.luau
tools/smoke/down.sh                            # derruba só o que a bancada subiu
```

`SMOKE_DIR` (padrão `/tmp/rustploy-smoke`) guarda banco, logs e o `HOME` falso da GUI; `RUSTPLOYD` troca o binário do
daemon (padrão `/usr/bin/rustployd`) e `SMOKE_ENGINE_SOCK` o socket do Podman/Docker.

Limites conhecidos: Xvfb sem WM não entrega **teclado** à GUI (só clique e roda do mouse; para digitar use o
Xephyr+kwin da memória do projeto); janelas filhas abrem no canto superior esquerdo, sem moldura do WM; o `ui.py`
usa coordenadas de tela (1400×900), então confira por captura antes de clicar. `down.sh`/`gui.sh` casam o `argv[0]`
exato: não use `pkill -f` aqui, ele casa o próprio shell.

O que um smoke achou que o `glacier test` não acha (2026-12-09, migração de jobs): comando de ViewModel chamado
`open` não despacha (use outro nome); um componente de filha que recebe `action = comando()` precisa de
`component(scope = parent)`; e o motor de testes só monta ViewModels que o `ctx` mostra, não os de dentro de um
`if` guiado por estado de ViewModel.
