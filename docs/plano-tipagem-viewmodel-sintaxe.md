# Plano: sintaxe estável, tipos de ponta a ponta e ViewModel na GUI

**Status:** **concluído em 2026-12-14** (F0, F1.1 e F1.2 na v0.1.127; o resto nesta entrega — ver "Entrega de
2026-12-14" no fim). Ficaram de fora, com o motivo lá: a medição F4.3, os dois handlers acima de 600 linhas e os
`any` fora de `domain/` e dos ViewModels (exceções listadas). Escrito em 2026-12-07.
**Base:** `glacier-ui` 0.181.0, CLI `glacier` 0.36.0, `luau-lsp` 1.68.1. **Entregue com** `glacier-ui` 0.185.0 e CLI 0.39.0.
**Continua** o R4 de [`plano-viewmodel.md`](plano-viewmodel.md); a semântica do ViewModel segue valendo a de lá.

> **Nota (2026-12-13):** desde a v0.1.136 o app não usa mais o `ctx` global — o estado mora em `app_store` e
> nos ViewModels (ver `docs/plano-mvvm-por-area.md`, "Entrega v0.1.136", e a seção Luau do `AGENTS.md`). As
> menções ao `ctx` abaixo descrevem o código da época deste plano.

Valem as regras da seção 0 daquele plano (não rodar `cargo test` no glacier-ui nesta máquina, consumir o motor só
pelo crates.io, não publicar sem o dono pedir, uma fase por commit).

## 1. O que foi medido

| Assunto | Medida |
|---|---|
| Ações na forma antiga | 51 `action = nome:arg` e 11 `action = nome` solto (`shell.component.gv`), todas em props |
| Props sem `type =` | 116 de 129 (as maiores: `service_card` 20, `running_card` 19, `job_actions` 12) |
| `any` escrito à mão | cerca de 416 (`handlers/services.luau` 61, `format/service_detail.luau` 40, `format/dashboard.luau` 32) |
| Chaves de `ctx` | 621 citadas, 590 escritas, **379 declaradas** em `ctx.d.luau` (392 regerando) |
| ViewModel | 9 componentes, de 81 arquivos `.gv` |
| `handlers/services.luau` | 3.499 linhas, 184 chaves distintas, 307 escritas no `ctx` |

## 2. Defeitos que a verificação achou

1. **O contrato do `ctx` não é fechado**, apesar do que diz o `AGENTS.md`. Sonda: `ctx.definitely_not_declared_key = 1`
   passa sem erro, e `local x: number = ctx.api_url` também. Declarado como `declare class AppContext … end;
   declare ctx: AppContext`, o `luau-lsp` acusa os dois (testado numa cópia).
2. **`ctx.d.luau` está desatualizado**: `glacier check --tipos-check` falha (13 chaves `route_*` fora).
3. **O gerador omite chave escrita com valor de tipo não inferido** (`ctx.api_url = base`).
4. `home/settings/web.component.gv:6` chama `on_submit = settings_save()`, que **não existe** em script nenhum.
5. `home/settings/gitsync.component.gv:41` usa a classe `btn-secondary`, que não existe.
6. `luau-lsp analyze`: 11 avisos reais (8 em `format/docker_cleanup.luau`, 1 em `handlers/recovery_key.luau:56`,
   2 imports sem uso).
7. **A CI não roda `glacier check` nem `luau-lsp`**, e fixa o CLI `glacier` em 0.7.1 (o atual é 0.36.0).
8. O `glacier check` dá 62 achados. 37 são "handler não é chamado por nenhum `.gv`", e parte deles é chamada pelas
   formas antigas, que o verificador não segue: nesses, nome, aridade e tipo ficam sem conferência.
9. **ViewModel inline não passa pelo `luau-lsp`**, que só lê `.luau`.

**Correção da avaliação anterior:** `service_domains_count = domains_count` não é erro. Está dentro de `t(…)`, onde
nome solto é uma expressão válida (lê a chave). É só inconsistência de estilo (item F1.4).

## 3. Fases

Ordem: F0 → F1 → F2 → F3 → F4 → F5. F2 e F3 podem andar em paralelo. F4 precisa vir antes das telas com linhas
dinâmicas em F5, não antes das demais.

### F0 — Rede de segurança (só app e CI)

- [x] Corrigir os defeitos 4, 5 e 6. (5: `.btn-secondary` ganhou regra em `app.gss`.) Em 4, descobrir primeiro se o formulário deveria salvar algo ou se o
      `on_submit` deve sair.
- [x] Regerar `ctx.d.luau`.
- [x] CI: subir o CLI para a versão do motor; acrescentar `glacier check --tipos-check`, `glacier check` e
      `luau-lsp analyze` (sem passar os `.d.luau` como fonte, que geram centenas de erros falsos).
- [x] Zerar os achados do `glacier check` que não dependem de F1 (classes sem uso comentadas com data; fundo de
      propósito marcado com `/* glacier: fundo-proposital */`). Lista-base vazia.
- [x] Alvo `make check-gui` com os mesmos comandos.

**Aceite:** CI vermelha se alguém introduzir tipo errado, handler inexistente ou `ctx.d.luau` velho.

### F1 — Sintaxe: uma forma só

- [x] F1.1 App: `action = tab:general` → `action = tab("general")`; `action = nav_docker` → `action = nav_docker()`.
      Antes de reescrever os 62, provar num teste que a chamada com argumento atravessa uma prop e chega ao handler
      por `on_click = @action`.
- [x] F1.2 App: `type = action` nas props que recebem ação.
- [x] F1.3 Motor: numa prop `type = action`, valor que não é chamada vira aviso e, numa versão seguinte, erro;
      `fmt --migrate` reescreve; `check` segue a chamada e confere nome, aridade e tipo.
      `Dono::acao` (`app:drawer::toggle:menu`) continua como está.
- [x] F1.4 App: dentro de `t(…)` e demais expressões, sempre `@chave`. Motor: aviso do `check` para nome solto.
- [x] F1.5 Motor, **política de estabilidade** (proposta, precisa do seu aval): depois de F1, forma só quebra com
      uma versão menor inteira de aviso, `fmt --migrate` pronto e nota no CHANGELOG; a gramática do
      `LINGUAGEM.md` fica congelada; a CI do motor carrega um conjunto fixo de `.gv` na sintaxe atual.

**Aceite:** zero ocorrências das formas antigas; `glacier check --strict` as recusa; os 37 achados caem para os
que só o Luau chama de verdade.

### F2 — Contratos de view: props e `ctx`

- [x] F2.1 Tipar as 116 props. (Eram 205 ao começar: todas tipadas.) Com `type = list`/`object` o ViewModel recebe tabela, não texto: remover o ramo
      `type(list) == "string"` de `find_row` e os `json.decode` equivalentes (provar com teste).
- [x] F2.2 (decidido: não fazer) Nos cartões (`service_card`, `running_card`, `job_actions`), trocar as ~20 props soltas por um objeto
      tipado, onde o markup continuar legível.
- [x] F2.3 (superado) Motor: `ctx.d.luau` como `declare class` (defeito 1). O `ctx` saiu do app.
- [x] F2.4 (superado pelo `Store<T>`) Motor: toda chave escrita entra na declaração (defeito 3); lista e objeto deixam de ser
      `{ [any]: any }`, com um arquivo de anotações (`views/scripts/types/context.luau`) que diz o tipo da chave.
- [x] F2.5 Motor: gerar o tipo de `vm` de cada ViewModel (`state`, `props`, `computed`), e verificar também o
      ViewModel inline (extraindo para um `.luau` temporário). Até lá, ViewModel que precise de tipo fica em
      `.vm.luau`.
- [x] F2.6 Corrigir o `AGENTS.md` ("O `ctx` é tipado e fechado").

**Aceite:** a sonda do defeito 1 falha; nenhuma prop sem tipo (aviso do `check --strict`).

### F3 — Tipos da API e fim do `any`

- [x] F3.1 Daemon: derivar o esquema de `domain` e `protocol` (`schemars`, atrás de feature) e gerar
      `rustploy-gui/views/scripts/types/protocol.luau` com `export type`. Teste no agregador falha se estiver velho.
      Antes, provar com `ServiceSpec` e `Command` que o gerado é utilizável (enums do serde viram uniões).
- [x] F3.2 `net/api.luau` e `models/` tipados com esses tipos; depois `format/`, ViewModels e handlers.
- [x] F3.3 Contagem de `any` na CI que só pode descer.
- [x] F3.4 Onde o dado é mesmo desconhecido (resposta crua, `json.decode`), usar `unknown` e estreitar.

**Meta:** zero `any` em `models/`, `net/` e ViewModels; no resto, só exceções listadas com o motivo.

### F4 — O que o motor ainda não faz e trava a migração

- [x] F4.1 `::value = @row.field` dentro de `each` gravando no item da lista do `state`. Foi o que fez o editor de
      rotas voltar atrás; secrets têm o mesmo caso.
- [x] F4.2 (decidido: chave compartilhada no store) Comunicação entre ViewModels, ou a decisão de manter a chave compartilhada no `ctx` (env do projeto,
      secrets e o "usar como variável").
- [ ] F4.3 Medir no app real (renderizador de software) o custo de uma tela grande com ViewModel.

### F5 — Migração para ViewModel, começando pelos serviços

Cada item é um commit, com Model em `models/`, ViewModel, teste em `tests/viewmodel/` e clique real no Xvfb contra
um daemon de teste (teste que só chama `vm:set` não prova o widget).

Aba por aba do serviço (já feitas: Domains, healthcheck, execução, montar volume):

1. [x] Dados (exportar e backup) — `handlers/service_backup.luau` junto
2. [x] Bancos e Migrar
3. [x] Resto do Avançado (releases, pré-deploy, vínculos)
4. [x] General: git, Gitea, registry, zip, compose
5. [x] Deployments e Logs
6. [x] Cabeçalho (nome e descrição, com o debounce)
7. [x] Environment e secrets (**depois de F4.1 e F4.2**)

`services.luau` fica só com abrir o serviço, buscar o detalhe e o ciclo de vida (deploy, reload, stop).
**Meta proposta:** nenhum arquivo de handler acima de 600 linhas.

Depois dos serviços:

8. [x] `new_service` e `wizard`
9. [x] `new_job_window`
10. [x] Rotas do Ingress (**depois de F4.1**)
11. [x] Settings restantes (gitsync, recover, recovery key, updates) e login
12. [x] Registry, volumes e demais formulários

**Continuam no `ctx` global, de propósito:** sessão, conexão, navegação, seleção e dado de snapshot lido por várias
telas. Tela só de leitura não ganha ViewModel.

## 4. Riscos

- Mudar o `ctx.d.luau` para classe vai revelar muitos erros de uma vez (há 274 chaves citadas e não declaradas).
  Fazer F2.3 e F2.4 juntos.
- O app roda os `.gv` embutidos no binário e não há teste que cubra todos os cliques; reescrita mecânica de ação
  precisa de teste por componente.
- A webui é outro código: nada aqui muda comportamento, então ela não precisa acompanhar. Se algum defeito
  corrigido em F0 mudar o que o usuário vê, conferir nos dois clientes.

## Entrega de 2026-12-14

**Motor (`glacier-ui` 0.185.0, CLI 0.39.0, no crates.io).**

- F4.1: vínculo dentro de `each` (`::value = @row.campo`) grava no item da lista do `state`
  (`__estado.<instância>.<lista>`), com teste no exemplo `viewmodel/linhas`.
- F1.3/F1.4: o `check` avisa valor que não é chamada numa prop `type = action` e nome solto em expressão;
  `fmt --migrate` reescreve. F1.5: seção "Estabilidade da sintaxe (0.185)" no `docs/LINGUAGEM.md` e
  `tests/sintaxe_estavel/` (um conjunto fixo de `.gv` que a CI do motor tem de continuar lendo).
- F2.5: `glacier check --tipos` gera `export type <Caminho>Vm` por ViewModel no `ctx.d.luau`; `--vm-inline <pasta>`
  extrai os ViewModels escritos dentro do `.gv` para o `luau-lsp` conferir.

**App (`rustploy-gui`).**

- F0/F1.4: classes mortas comentadas, `btn-secondary` com regra, `@chave` nas expressões; `glacier check` com 0
  achados e `tools/glacier-check.baseline` vazia.
- F2.1: 205 props tipadas (string 155, number 17, bool 16, object 10, list 7). Com `object`/`list` o ViewModel
  recebe tabela; o que resta é o "" da primeira passada, tratado num lugar por ViewModel
  (`ServiceSpec.from_prop`, `saved(vm)` que devolve o `Form` do domínio ou `nil`).
- F2.2, decidido **não fazer**: o spread `{...@x}` já dá contrato por campo (cada prop do cartão tem `type =`), e
  trocar por um objeto só esconderia os campos no markup sem ganhar verificação.
- F2.3 e F2.4, **superados**: o `ctx` saiu do app na v0.1.136. O contrato agora é `Store<T>` (`glacier.d.luau`: tipo
  dos padrões de cada `app_store`, `set`/`reset`, campo inexistente é erro) e o tipo de cada ViewModel.
- F3: o daemon gera `views/scripts/types/protocol.luau` (feature `schema`, `make luau-types`; o teste
  `luau_types_are_fresh` falha se estiver velho e roda na CI do agregador). Enum do lado da leitura vira tabela de
  campos opcionais (`source.Git`), porque o solver do Luau não lê campo em união de tabelas; `Command` fica união
  estrita (comando com nome ou campo errado é erro de tipo). `types/snapshot.luau` monta o snapshot com eles.
  `api:fetch(command)` devolve `(ResponseFields?, problema?)`; os `*_api` e os stores de domínio usam esse caminho.
- F3.3: `tools/luau-any.baseline`, por pasta, só desce (`tools/check-gui.sh`). De ~750 para: `domain` 0,
  ViewModels 0, `infra` 23, `handlers` 103, `presentation` 125, `support` 13.
- F3.4: onde o dado chega cru (prop, `json.decode`), `unknown` e estreitamento.
- A tipagem achou um defeito: `infra_store.is_infra` comparava `item.service`, campo que o `InfraItem` não tem; o
  primeiro laço nunca casava (só o fallback pelo snapshot respondia). Corrigido para `service_id`.

**Exceções ao "zero `any`" (com o motivo).**

- `infra/net/api.luau`: `rpc`/`rpc_checked` devolvem a resposta crua e ainda têm ~100 chamadores em `handlers/` e
  `presentation/`; o caminho tipado é `fetch`. `failure_text`, `probe` e o `client` são o `http()` do glacier: tipar
  com `HttpClient` quebra o `typeof(setmetatable…)` do `Client` no solver antigo (tentado e revertido).
- `infra/net/legacy.luau`: traduz quadros de daemon antigo, JSON sem forma fixa; sai quando não houver servidor
  antigo.
- `infra/state.luau`: `last_pairs` e as listas cruas do snapshot ainda usam os tipos à mão de
  `presentation/types.luau`; migram junto com `presentation/`.
- `handlers/` e `presentation/`: a contagem só desce; são o próximo passo.

**F4.2, decidido:** as chaves lidas por mais de um ViewModel (env do projeto, secrets, "usar como variável") ficam
num `app_store` compartilhado — é o que o app já faz desde a v0.1.136, e não pede recurso novo no motor.

**F5:** feito pelo `docs/plano-mvvm-por-area.md` (113 ViewModels em 129 componentes; telas só de leitura sem
ViewModel, de propósito). **Meta de 600 linhas por handler não cumprida** em dois arquivos:
`handlers/shell/stream.luau` (1.001 linhas: aplica o snapshot e os eventos do SSE em todos os stores, não é uma tela)
e `handlers/jobs/job_env_core.luau` (687). Ficam no `TODO.md`.

**F4.3, não medido:** o custo de uma tela grande com ViewModel no renderizador de software exige a GUI rodando
contra um daemon de teste (receita em `docs/`/memória do Xvfb); não coube nesta entrega e fica no `TODO.md`.

