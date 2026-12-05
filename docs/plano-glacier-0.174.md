# App no glacier-ui 0.174: `key` nas listas, `match` nas telas, `computed` no Git

**Status:** implementado (app 0.1.105); publicação registrada no `docs/release.md`.

## O que o motor trouxe

- `each … (key = …)` passou a ser a identidade do item de verdade (a 0.173 dividia o `state`
  entre itens em `each` aninhado, e o cache da tela ficava preso à posição).
- `match @x { … }` e `computed { … }`.

## O que mudou no app

| Onde | Mudança |
|---|---|
| `shell.component.gv` | a cadeia `if @view == … / else if` virou `match @view` |
| `home/settings/git.component.gv` | `computed { is_github = … }` no lugar de dez comparações iguais |
| rotas do Ingress | `key = id` |
| domínios do serviço | `key = domain` |
| deploys do serviço | `key = id_full` |
| containers | `key = id` |
| jobs do projeto | `key = id` |
| backups de dados | `key = key` |
| volumes do serviço | `key = target` |
| contas Git | `key = id` |
| secrets (serviço, projeto, job) | `key = name` |

## Escolhas e porquês

- **Só listas com identificador único confirmado no Luau** ganharam `key`. Nos deploys a chave é
  o `id_full`: o `id` exibido são os 12 primeiros caracteres, o prefixo de tempo do ULID, que se
  repete entre deploys próximos.
- **Contadores continuam no Luau.** Os do snapshot nascem `"…"` para a tela não dizer "vazio"
  durante a carga; um `len()` na view daria `0` nesse intervalo. Os demais são lidos por testes e
  textos traduzidos: trocar não melhoraria nada que se veja.
- **Não ganharam `key`:** listas sem identificador próprio (linhas de variáveis por índice, passos,
  diferenças de release) e as grades de cartões, cujo item é a linha da grade.
- **webui:** nada muda (é outro código, e não há mudança de comportamento visível).

## Atualizar um servidor em produção

Só o app desktop muda. O daemon, o protocolo, o SQLite, o YAML de infra, volumes, redes e
domínios não são tocados, e a versão do daemon não sobe. Nada novo é gravado em disco. Por isso
não há migração, não há o que conferir nos servidores pelo MCP e o teste de atualização com dados
não se aplica. Voltar à versão anterior do app é seguro.

## Riscos

Uma lista com `key` passa a ser desenhada pela coluna com chave do iced. A defesa é conferir as
telas num Xvfb contra um daemon de teste, além dos testes de árvore e de layout.

## Verificação feita

- Xvfb contra um daemon de teste isolado, com dados: Ingress (domínios e rotas), jobs, secrets do
  projeto e do serviço, domínios, volumes e a aba Git trocando de Gitea para GitHub.
- Não conferidos na tela, só pelos testes de árvore: deploys, containers, backups, secrets de job e
  contas Git (o daemon de teste não tinha esses dados).

## Defeito antigo visto no caminho

Nas linhas das abas **Domains** e **Data** do serviço, o texto da direita (`→ 80`, `→ /cache`) sai
espremido na vertical. O app 0.1.103 instalado mostra o mesmo; não vem desta mudança e **não foi
corrigido aqui**.
