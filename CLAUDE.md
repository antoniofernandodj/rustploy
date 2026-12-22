# CLAUDE.md

**A referência deste projeto é o [`AGENTS.md`](AGENTS.md).** Leia-o.

Este arquivo existia em paralelo com o `AGENTS.md`, os dois descrevendo a
arquitetura por conta própria — o que garantia que um dos dois estaria
desatualizado, e por um bom tempo estiveram os dois, cada um de um jeito. Em
2026-08-28 o conteúdo foi fundido no `AGENTS.md` e este virou um ponteiro.
Não volte a documentar arquitetura aqui.

Este repo é o **agregador**: reúne por git submodules `rustploy-daemon`,
`rustploy-gui`, `rustploy-shared` e `rustploy-ui` (entre outros). Veja "Os três repos" na Parte 2 do `AGENTS.md`
(clone com `--recurse-submodules`; mudou um submodule → commit lá e depois o novo
ponteiro aqui).

O que procurar lá:

| Assunto | Onde |
|---|---|
| **Achar código gastando pouco token: `docs/indice/INDEX.md` antes de qualquer grep/leitura** | Parte 2 — Achar código |
| Os três repos, publicar o `rustploy-shared`, ponteiros dos submodules | Parte 2 — Os três repos |
| Operar um rustploy por HTTP (a API de agente) | Parte 1 — Manual de Controle por Agente |
| Conectar o Claude Code de outra máquina ao MCP de um rustploy | `docs/conectar-agente-mcp.md` |
| Mudar um componente da `rustploy-ui` e trazê-lo para a gui | Parte 2 — Convenções |
| Regra do `glacier-ui` (nunca `path`/`[patch]`, sempre publicar) | Parte 2 — Convenções |
| GUI e webui são **dois** clientes; feature de UI entra nos dois | Parte 2 — Convenções |
| Ferramental e convenções de Luau, armadilhas de `.gv`/GSS | Parte 2 — Convenções |
| **Tipografia** (sans na interface, mono só em código) e formulário em grupos | Parte 2 — Convenções → Tipografia |
| **Como nomear** chaves, handlers, variáveis e classes (por extenso, inglês, BEM) | Parte 2 — Convenções → Nomes |
| **"Publish": o checklist completo** (índice, bump, commit, push, crates.io, release, deploy das docs) | Parte 2 — "Publish" |
| Comandos de build e de teste (os pacotes **não** se chamam `daemon`/`shared`) | Parte 2 — Build & Run |
| Config (o parse é tudo-ou-nada) | Parte 2 — Configuração |
| Crates, protocolo, internos do daemon e da GUI | Parte 3 — Arquitetura |
| Máquina de estados do deploy e onde a causa de uma falha aparece | Parte 3 — Arquitetura |
| Ingress: tabela de rotas, 502 e o alvo numa stack Compose | Parte 3 — Arquitetura |
| Decisões já revertidas (SurrealDB, UDS, TUI…) e buracos conhecidos | Parte 4 — História |

Planos e relatórios por assunto ficam em `docs/`; o cabeçalho de cada um diz se
já foi implementado.
