# Plano: sintaxe estável, tipos de ponta a ponta e ViewModel na GUI

**Status:** **F0, F1.1 e F1.2 feitas na v0.1.127** (2026-12-08); o resto não começou. Escrito em 2026-12-07.
Nesta entrega: `tools/check-gui.sh` (`make check-gui` e CI) com **lista-base** em `tools/glacier-check.baseline`, porque o
`glacier check` sai com código 0 mesmo com achados; os achados antigos (classes sem uso, cor do tema, `btn-secondary`)
ficaram na lista em vez de zerados. 64 ações na forma nova e `type = action` nas 4 props: de 62 para 40 achados.
**Base:** `glacier-ui` 0.181.0, CLI `glacier` 0.36.0, `luau-lsp` 1.68.1.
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

- [ ] Corrigir os defeitos 4, 5 e 6. (4 e 6 feitos; 5, o `btn-secondary`, está na lista-base.) Em 4, descobrir primeiro se o formulário deveria salvar algo ou se o
      `on_submit` deve sair.
- [x] Regerar `ctx.d.luau`.
- [x] CI: subir o CLI para a versão do motor; acrescentar `glacier check --tipos-check`, `glacier check` e
      `luau-lsp analyze` (sem passar os `.d.luau` como fonte, que geram centenas de erros falsos).
- [ ] Zerar os achados do `glacier check` que não dependem de F1 (20 classes sem uso, 3 de cor do tema).
- [x] Alvo `make check-gui` com os mesmos comandos.

**Aceite:** CI vermelha se alguém introduzir tipo errado, handler inexistente ou `ctx.d.luau` velho.

### F1 — Sintaxe: uma forma só

- [x] F1.1 App: `action = tab:general` → `action = tab("general")`; `action = nav_docker` → `action = nav_docker()`.
      Antes de reescrever os 62, provar num teste que a chamada com argumento atravessa uma prop e chega ao handler
      por `on_click = @action`.
- [x] F1.2 App: `type = action` nas props que recebem ação.
- [ ] F1.3 Motor: numa prop `type = action`, valor que não é chamada vira aviso e, numa versão seguinte, erro;
      `fmt --migrate` reescreve; `check` segue a chamada e confere nome, aridade e tipo.
      `Dono::acao` (`app:drawer::toggle:menu`) continua como está.
- [ ] F1.4 App: dentro de `t(…)` e demais expressões, sempre `@chave`. Motor: aviso do `check` para nome solto.
- [ ] F1.5 Motor, **política de estabilidade** (proposta, precisa do seu aval): depois de F1, forma só quebra com
      uma versão menor inteira de aviso, `fmt --migrate` pronto e nota no CHANGELOG; a gramática do
      `LINGUAGEM.md` fica congelada; a CI do motor carrega um conjunto fixo de `.gv` na sintaxe atual.

**Aceite:** zero ocorrências das formas antigas; `glacier check --strict` as recusa; os 37 achados caem para os
que só o Luau chama de verdade.

### F2 — Contratos de view: props e `ctx`

- [ ] F2.1 Tipar as 116 props. Com `type = list`/`object` o ViewModel recebe tabela, não texto: remover o ramo
      `type(list) == "string"` de `find_row` e os `json.decode` equivalentes (provar com teste).
- [ ] F2.2 Nos cartões (`service_card`, `running_card`, `job_actions`), trocar as ~20 props soltas por um objeto
      tipado, onde o markup continuar legível.
- [ ] F2.3 Motor: `ctx.d.luau` como `declare class` (defeito 1).
- [ ] F2.4 Motor: toda chave escrita entra na declaração (defeito 3); lista e objeto deixam de ser
      `{ [any]: any }`, com um arquivo de anotações (`views/scripts/types/context.luau`) que diz o tipo da chave.
- [ ] F2.5 Motor: gerar o tipo de `vm` de cada ViewModel (`state`, `props`, `computed`), e verificar também o
      ViewModel inline (extraindo para um `.luau` temporário). Até lá, ViewModel que precise de tipo fica em
      `.vm.luau`.
- [ ] F2.6 Corrigir o `AGENTS.md` ("O `ctx` é tipado e fechado").

**Aceite:** a sonda do defeito 1 falha; nenhuma prop sem tipo (aviso do `check --strict`).

### F3 — Tipos da API e fim do `any`

- [ ] F3.1 Daemon: derivar o esquema de `domain` e `protocol` (`schemars`, atrás de feature) e gerar
      `rustploy-gui/views/scripts/types/protocol.luau` com `export type`. Teste no agregador falha se estiver velho.
      Antes, provar com `ServiceSpec` e `Command` que o gerado é utilizável (enums do serde viram uniões).
- [ ] F3.2 `net/api.luau` e `models/` tipados com esses tipos; depois `format/`, ViewModels e handlers.
- [ ] F3.3 Contagem de `any` na CI que só pode descer.
- [ ] F3.4 Onde o dado é mesmo desconhecido (resposta crua, `json.decode`), usar `unknown` e estreitar.

**Meta:** zero `any` em `models/`, `net/` e ViewModels; no resto, só exceções listadas com o motivo.

### F4 — O que o motor ainda não faz e trava a migração

- [ ] F4.1 `::value = @row.field` dentro de `each` gravando no item da lista do `state`. Foi o que fez o editor de
      rotas voltar atrás; secrets têm o mesmo caso.
- [ ] F4.2 Comunicação entre ViewModels, ou a decisão de manter a chave compartilhada no `ctx` (env do projeto,
      secrets e o "usar como variável").
- [ ] F4.3 Medir no app real (renderizador de software) o custo de uma tela grande com ViewModel.

### F5 — Migração para ViewModel, começando pelos serviços

Cada item é um commit, com Model em `models/`, ViewModel, teste em `tests/viewmodel/` e clique real no Xvfb contra
um daemon de teste (teste que só chama `vm:set` não prova o widget).

Aba por aba do serviço (já feitas: Domains, healthcheck, execução, montar volume):

1. [ ] Dados (exportar e backup) — `handlers/service_backup.luau` junto
2. [ ] Bancos e Migrar
3. [ ] Resto do Avançado (releases, pré-deploy, vínculos)
4. [ ] General: git, Gitea, registry, zip, compose
5. [ ] Deployments e Logs
6. [ ] Cabeçalho (nome e descrição, com o debounce)
7. [ ] Environment e secrets (**depois de F4.1 e F4.2**)

`services.luau` fica só com abrir o serviço, buscar o detalhe e o ciclo de vida (deploy, reload, stop).
**Meta proposta:** nenhum arquivo de handler acima de 600 linhas.

Depois dos serviços:

8. [ ] `new_service` e `wizard`
9. [ ] `new_job_window`
10. [ ] Rotas do Ingress (**depois de F4.1**)
11. [ ] Settings restantes (gitsync, recover, recovery key, updates) e login
12. [ ] Registry, volumes e demais formulários

**Continuam no `ctx` global, de propósito:** sessão, conexão, navegação, seleção e dado de snapshot lido por várias
telas. Tela só de leitura não ganha ViewModel.

## 4. Riscos

- Mudar o `ctx.d.luau` para classe vai revelar muitos erros de uma vez (há 274 chaves citadas e não declaradas).
  Fazer F2.3 e F2.4 juntos.
- O app roda os `.gv` embutidos no binário e não há teste que cubra todos os cliques; reescrita mecânica de ação
  precisa de teste por componente.
- A webui é outro código: nada aqui muda comportamento, então ela não precisa acompanhar. Se algum defeito
  corrigido em F0 mudar o que o usuário vê, conferir nos dois clientes.
