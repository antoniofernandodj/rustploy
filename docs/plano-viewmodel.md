# Plano: ViewModel com escopo (glacier-ui + rustploy-gui)

**Status (2026-12-06):** G0–G5 e R0–R2 feitos (glacier-ui 0.176.0, glacier-cli 0.32.0, extensão 0.38.0, publicados;
app 0.1.107 com o piloto na aba Domains). R3 medido (seção abaixo): custo resolvido no motor. O dono aprovou o R4
(migrar as demais telas); seis telas migradas, as de linhas dinâmicas e as entrelaçadas ficaram de fora (seção R4). Plano escrito para um
agente (Qwen), que fez G0–G2; o restante foi concluído depois.

> **Nota (2026-12-13):** desde a v0.1.136 o app não usa mais o `ctx` global — o estado mora em `app_store` e
> nos ViewModels (ver `docs/plano-mvvm-por-area.md`, "Entrega v0.1.136", e a seção Luau do `AGENTS.md`). As
> menções ao `ctx` abaixo descrevem o código da época deste plano.

## Medição no app real e a correção do motor (2026-12-06)

O R3 pedia medir antes de seguir. Medido em **build de release**, app real num Xvfb, daemon de teste, roteiro de cliques
idêntico, 3 rodadas por variante (tempo do motor por quadro; o quadro tem 16,7 ms):

| Tela | Sem ViewModel | ViewModel, motor 0.175 | ViewModel, motor 0.176 |
|---|---|---|---|
| Domains, digitando no campo | 0,21 ms | **3,59 ms** | **0,14 ms** |
| Domains, ao abrir a aba | 1,55 ms | 2,99 ms | 1,99 ms |
| Demais telas e abas | 1,4–2,6 ms | igual | igual |

A causa não era a passada do ViewModel (0,01 ms): o motor lia o valor do estado de uma instância no quadro de fora, o que
fazia a tela inteira depender da chave digitada, e ainda o misturava na chave do cache da instância; cada tecla
reavaliava tudo (6,8 ms). O glacier-ui 0.176.0 corrige isso (a leitura dentro da expansão registra a chave real) e
passa a **pular** a passada de cálculo de uma instância cujas leituras não mudaram. Vale para todo componente com
`state`. Detalhes no `CHANGELOG.md` do glacier-ui. Com isso o custo deixou de ser argumento contra o ViewModel.

## Atualizar um servidor em produção

- Só o **app desktop** muda. Daemon, protocolo, dados gravados e webui são os mesmos: nenhum servidor precisa ser
  atualizado, e voltar à versão anterior do app é seguro. Por isso não há teste de atualização com dados nem
  conferência nos servidores: nada do que eles guardam é lido ou escrito de outro jeito.
- O que o app manda ao daemon pela aba Domains é o mesmo `ServiceGet` → `ServiceUpdate` de antes (agora em
  `views/scripts/models/service_spec.luau`).
- A webui não muda: o R0 corrige um defeito só da GUI e o R1/R2 reorganizam o código dela.

## R3 — Relatório do piloto

**Tamanho.** `handlers/services.luau` perdeu 261 linhas líquidas; entraram `models/service_spec.luau` (202, o que fala
com a API) e `service/domains.vm.luau` (189, estado, validação e comandos); o `.gv` ficou 11 linhas maior (`props`).
No total há **mais** linhas, não menos; o ganho é de isolamento.

**Chaves globais removidas (10):** `service_form_domain`, `_port`, `_tls`, `_tcp_host_port`, `_tcp_container_port`,
`_tcp_label`, `_tcp_tls`, `error_service_form_domain`, `_tcp` e `_port` (esta nunca era escrita).

**Mudanças de comportamento (de propósito):** o erro de porta TCP aparece no campo errado em vez de no rótulo; se o
daemon recusa, o que foi digitado fica (antes o formulário TCP era limpo mesmo assim); um refetch do detalhe não apaga
mais o que está sendo digitado.

**O que ficou desconfortável:**

1. O piloto achou um defeito de desenho no motor, corrigido antes de publicar: a marca de "tentou enviar" era da
   instância inteira, então o formulário recém-limpo mostrava "campo vazio" e um formulário acendia o erro do outro.
   Agora é por campo, e `vm:reset("a", "b")` limpa só os enviados.
2. As 8 `props` são repetidas no ponto de uso (`service.component.gv`).
3. Listas chegam por prop como texto JSON; o comando que precisa de uma linha decodifica (`find_row`).
4. Salvar continua passando pelos handlers (toast e refetch): o ViewModel os pede com `require` **dentro** do comando,
   porque o topo dele é puro.
5. Nos testes é preciso calar o `fetch_service_detail`.
6. **Custo:** no `glacier test` (debug), avaliar a tela inteira na aba Domains passou de ~5,6 ms para ~11,6 ms no mesmo
   motor. O harness avalia duas vezes quando há ViewModel, então isso é o teto; **não** medi quanto o app real paga.
   Vale medir antes de migrar telas maiores (esta máquina desenha em software).

**Recomendação:** vale migrar telas com formulário próprio (contas Git, secrets, rotas), depois de medir o item 6 no
app; não vale para o que é só leitura de snapshot.

## Verificado

glacier: CI completa verde no ramo (`c947c61`), 4 testes do exemplo `viewmodel`. GUI: `glacier test -s` 530,
`--layout --strict` 8, `glacier check` nos 65 achados da base, `tipos-check`, `clippy -D warnings`, `cargo test`.
Num Xvfb (com `kwin_x11`, para o teclado) contra um daemon de teste isolado: captura do R0 antes/depois, erro de campo
vazio, adicionar e remover domínio e porta com confirmação, trocar de aba preserva o digitado, trocar de serviço limpa.
O "antes" da aba Data não reproduziu o texto espremido na largura testada (1280); o da aba Domains reproduziu.

---

# O plano como foi escrito

**Base:** `glacier-ui` 0.174.0 (commit `24e638a`), `rustploy-gui` 0.1.105 (commit `6ba8af4`).
Quem implementa este plano mexe **só nesta seção**; os itens da lista acima são outro assunto.

## 0. Regras para quem implementa (leia antes de tocar em código)

1. Leia `AGENTS.md` daqui (Convenções, Nomes, "Publish") e `docs/indice/INDEX.md`; no `~/Development/rust/glacier-ui`,
   leia `CLAUDE.md`, `docs/LINGUAGEM.md` e o README (seções "Comportamento em script Luau", "Componentes e composição").
2. **Não rode `cargo test` no glacier-ui nesta máquina.** Use `cargo check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo fmt --check`, e deixe a bateria para a CI. No rustploy os testes são obrigatórios.
3. O rustploy consome o glacier **só pelo crates.io**. Nunca commite `path =` nem `[patch]`.
4. **Não publique, não crie tag, não assine release, não faça deploy** sem o dono pedir.
5. No `rustploy-gui`, Rust sem comentários `//`: uma frase de doc, e o porquê vai no README.md.
6. Chaves, handlers, variáveis e classes com nome por extenso, em inglês.
7. Disco: abaixo de ~15 GB livres, `cargo clean` no que não for compilar. Use
   `TMPDIR=$HOME/Development/rust/rustploy/rustploy-daemon/target/tmp`.
8. Nunca mate `/usr/bin/rustployd`, nunca rode `rustployd` com argumentos, nunca clique em Connect sem confirmar que a
   URL é de um daemon de teste local.
9. Uma fase por commit (ou mais), só avance com os critérios de aceite da fase cumpridos. Se um ponto do plano não
   bater com o código real, **pare e registre aqui** o que encontrou; não invente um caminho paralelo.
10. Os números de linha citados são da base acima e servem de ponto de partida.

## 1. O problema

O glacier já tem View (`.gv`), binding (`@x`, `::value`) e comandos (`on_click`). Falta a fronteira do ViewModel:

| # | Falta | Sintoma no rustploy |
|---|---|---|
| 1 | Escopo: chaves do `ctx` e handlers são nomes globais da janela | `service_form_tcp_host_port`, `error_service_form_domain` |
| 2 | Estado derivado fora da view | o `computed` da 0.174 é só da view; o Luau calcula à mão |
| 3 | Comando com condição (`can`) | `disabled =` e `if` repetidos em cada botão |
| 4 | Validação ligada ao campo | o handler escreve `ctx.error_*` na mão |
| 5 | Contrato e teste por tela | `ctx.d.luau` é um tipo só; testar uma aba exige montar o app inteiro |

## 2. Objetivo e o que fica de fora

Um **ViewModel opcional por componente**: um módulo Luau com estado, derivados, validação e comandos, ligado a um
componente, isolado por instância e testável sem a tela. Tudo o que existe continua funcionando; a migração é tela
por tela.

Fora: classes no estilo .NET, injeção de dependência, ViewModel em Rust, `can` por linha com argumentos, rastreamento
fino de dependências nos derivados, webui (é outro código, sem mudança de comportamento).

## 3. Desenho

### 3.1 Como se escreve

`views/service/domains.component.gv`:

```gv
component {
  resources {
    viewmodel(src = "domains.vm.luau")
  }
  props {
    prop(name = service_id, type = string)
    prop(name = domains, type = list, default = [])
  }
  column {
    each @domains as d (key = domain) {
      row {
        text("@d.domain")
        button("✕", on_click = remove(@d.domain))
      }
    }
    field(error = @errors.domain) {
      input(::value = @domain)
    }
    button(t("domains.add_domain_2"), on_click = add())   // desabilita sozinho quando can falha
    text(@summary)
  }
}
```

No ponto de uso:

```gv
ServiceDomainsTab(if = @tab == "domains", service_id = @selected_service, domains = @service_domains)
```

`views/service/domains.vm.luau`:

```lua
--!strict
local ServiceSpec = require("../scripts/models/service_spec")

return viewmodel {
    state = { domain = "", port = "", tls = false },
    reset_on = { "service_id" },

    init = function(vm) end,

    computed = {
        summary = function(vm) return #vm.props.domains end,
    },

    validate = {
        domain = function(vm)
            if vm.domain:match("^%s*$") then return "domínio vazio" end
            return nil
        end,
    },

    commands = {
        add = {
            validate = true,
            run = function(vm)
                if ServiceSpec.add_domain(vm.props.service_id, vm.domain, vm.port, vm.tls) then
                    vm:reset()
                end
            end,
        },
        remove = function(vm, domain: string)
            if not confirm { title = domain, destructive = true } then return end
            ServiceSpec.remove_domain(vm.props.service_id, domain)
        end,
    },
}
```

### 3.2 Semântica (cada item vira teste)

**Módulo**
- Devolve `viewmodel { state, reset_on, init, computed, validate, commands }`; só `state` ou `commands` é obrigatório um
  dos dois. Chave desconhecida é erro com a linha.
- O topo do módulo é puro: só `require` e a tabela. O motor o avalia numa VM descartável no registro, para ler os
  **nomes** (estado, derivados, validadores, comandos) e os padrões do estado.
- Em execução, o módulo é carregado na **VM da tela dona** (a mesma do `script`), na primeira montagem. Assim os módulos
  de `require` (sessão da API, `state.luau`) são os mesmos dos handlers antigos. **Não** crie uma VM por ViewModel.
- `viewmodel(src = …)` só vale no `resources` de um `component` de arquivo. Um por componente. Junto de um bloco
  `state { }` no mesmo componente é erro.
- Nomes repetidos entre `state`, `computed`, `props`, `errors` e `can` são erro.

**Estado**
- Por instância, gravado em `__estado.<inst>.<nome>`, a mesma chave do `state {}` atual. Vale para `::value`,
  `::checked` e leitura `@nome`.
- A identidade é a do `state` atual (posição; dentro de `each (key = …)`, o item).
- `vm.nome` lê e grava essa chave **inclusive depois** de `fetch`, `confirm` ou diálogo no meio do comando.
- Atribuir campo não declarado (`vm.domian = 1`) é erro com sugestão do nome mais próximo.
- Tabelas seguem a regra do `ctx` (viram JSON); para alterar, atribua de novo.
- `vm:reset()` volta o estado ao padrão e limpa a marca de "já tentou enviar".

**Props**
- `vm.props.x` é só leitura, com o valor e o tipo que a view passou à instância. Gravar é erro.
- `reset_on = { "service_id" }`: quando uma dessas props muda de valor, o estado volta ao padrão e o `init` roda de novo.
- `ctx` continua acessível (escape para o global). `glacier check --strict` avisa escrita em `ctx` dentro de um `.vm.luau`.

**init**
- Roda uma vez por instância, **depois** da avaliação em que ela apareceu, nunca durante a avaliação. Pode usar `fetch`.
- Sair da tela e voltar não roda de novo (o estado persiste, como o `state` hoje).

**computed**
- Funções puras de `vm`. Recalculadas antes de cada avaliação para as instâncias montadas, depois de: turno de
  handler, mudança por widget ligado, mudança de prop, retomada de corrotina.
- Um derivado pode ler outro (resolva sob demanda, com detecção de ciclo: erro com o ciclo escrito).
- Escrever estado, `ctx`, ou chamar `fetch`/`confirm`/`toast` dentro de um derivado é erro.
- Gravado em `__estado.<inst>.<nome>`; a view lê `@summary`. Ligar `::value = @summary` é erro.

**commands**
- Forma curta `nome = function(vm, ...) end`; forma longa `{ run, can, validate }`.
- Na view, `on_click = add()` / `remove(@d.domain)` dentro do componente chama o comando **desta instância**.
  Argumentos chegam tipados, como hoje; o `value` de um `on_change` vem por último.
- Nome que não é comando do ViewModel cai no handler global da tela, como hoje (é o que permite migrar aos poucos).
  `app::x` continua indo ao script do app.
- `can`: nome de um derivado ou `function(vm) return boolean end`, **sem argumentos da linha**. Fica em `@can.<nome>`.
  O `button` cujo `on_click` é esse comando desabilita sozinho; `disabled =` escrito no nó vence. Chamar um comando
  com `can` falso (atalho de teclado, teste) não roda nada.
- Botão ocupado: com `app(busy_buttons = true)`, a trava é **por instância e comando**. `@busy.<nome>` fica disponível
  na view. `busy = false` e `busy = @x` seguem valendo.

**validate**
- Um validador por campo do estado: devolve `nil` ou a mensagem.
- `@errors.<campo>` é `""` até a primeira tentativa de um comando com `validate = true`; depois é recalculado ao vivo.
- Comando com `validate = true`: marca a tentativa, roda os validadores e, havendo erro, **não** chama `run`.
  `validate = { "domain" }` limita aos campos citados.
- `vm:valid(...)` devolve se os campos (ou todos) passam, sem marcar tentativa.

**Erros em tempo de execução:** os mesmos do script (`on_error`, senão toast), citando `Componente.comando`.

## 4. Alterações no glacier-ui

### G0 — Preparação
- [ ] Ramo próprio. `cargo clippy` limpo na base. Copie este plano para `docs/PLANO_VIEWMODEL.md`.
- [ ] Anote o tempo de avaliação de uma tela grande (`docs/MEDICOES.md`, `tests/perf_arvore.rs`) para comparar depois.

### G1 — Módulo, estado, props e comandos
Arquivos de partida: `src/gv.rs` (reescrita do vínculo ao estado, ~2375–2460), `src/parser.rs` (nó `viewmodel` em
`resources`), `src/lib.rs` (`register_component_inner` ~1720–1775; `route_to_owner` ~3287–3345; `semeia_estado`),
`src/eval.rs` (instância e camada de props/estado, ~3320–3450 e ~3680), `src/luau/mod.rs` (`run_inner` ~680–750,
`drive`/`instancias` ~1022–1092), `src/component.rs` (`Context`, campo `instancia` ~752).

- [ ] Novo módulo `src/viewmodel.rs` com as declarações (`ViewModelDecl`: estado com padrão e tipo, `reset_on`, nomes de
      derivados, validadores e comandos) e a função que as lê avaliando o `.vm.luau` numa VM descartável, via
      `AssetSource` (tem de funcionar com assets embutidos e `require` relativo).
- [ ] Parser: `viewmodel(src = …)` em `resources`; erros listados em 3.2.
- [ ] A reescrita `::value = @nome` → `__estado.{__inst}.nome` hoje usa os nomes do `state {}` no desaçucar. Separe-a
      numa função sobre a árvore para aplicá-la também com os nomes do ViewModel, depois de lê-lo.
- [ ] `eval.rs`: componente com ViewModel sempre tem instância (como `tem_estado`); o estado entra na camada e na
      assinatura do cache; a avaliação devolve a lista de **instâncias montadas**
      (`inst`, componente, props resolvidas com tipo). A avaliação continua pura: nada de Luau ali.
- [ ] `lib.rs`: guarde as instâncias montadas da última avaliação. Em `route_to_owner`, **antes** do ramo que descarta o
      prefixo de componente sem script: se o prefixo (sem `@@inst`) tem ViewModel e a ação é um comando dele, o dono é
      a tela atual e o `Context` leva componente + instância.
- [ ] Luau: prelúdio com `viewmodel{}` e o objeto `vm`, um proxy (metatable) sobre `ctx["__estado.<inst>.<nome>"]`,
      com `props`, `reset`, `valid`. Como o proxy usa a chave completa, **não** precisa da troca de chaves que o
      `drive` faz para o `state`.
- [ ] `run_inner`: com ViewModel no `Context`, carregue o módulo na VM da tela (cache por componente) e rode o comando
      como corrotina com `vm` no primeiro argumento. `after`/`every`/`sse`/`websocket` abertos pelo comando herdam a
      instância (`timer_instancia`, `stream_instancia`).
- [ ] Hot reload: mudar o `.vm.luau` recarrega declarações e módulo sem perder o estado de chaves que continuam.

Testes (`tests/linguagem_viewmodel.rs`): duas instâncias não se veem; `::value` grava na instância; comando com
argumento tipado; estado sobrevive a `confirm`/`fetch`; nome que não é comando cai no handler global; campo não
declarado erra; prop só leitura; dentro de `each (key = id)` reordenar leva o estado; assets embutidos.

### G2 — Montagem, init, reset_on e computed
- [ ] Depois de cada avaliação, compare as instâncias montadas: rode `init` das novas, aplique `reset_on`, recalcule os
      derivados das montadas; se algum valor mudou, reavalie. Limite de 8 passadas, com erro que nomeia a instância.
- [ ] Instância aninhada que só aparece depois do `init` do pai tem de funcionar (é o motivo do laço).
- [ ] O `init` com `fetch` segue o caminho de `take_init_tasks`/efeitos pendentes.
- [ ] Derivados: sob demanda, memorizados por passada, com ciclo detectado; proibições de 3.2.
- [ ] Meça de novo (G0). Meta: sem ViewModel, custo zero; com 20 instâncias, a passada extra abaixo de 1 ms.

Testes: `init` uma vez por instância; não roda ao reavaliar; `reset_on`; derivado atualiza após digitar, após comando e
após mudar prop; derivado de derivado; ciclo; escrita proibida; laço limitado.

### G3 — validate, can e ocupado por instância
- [ ] `errors` e `can` como objetos nas chaves da instância (confira `@errors.domain` pelo caminho de `ctx_path`).
- [ ] `button` com comando que tem `can` desabilita sozinho; vale também para o `type = submit` de um `form` e para
      `on_submit`.
- [ ] `busy_buttons` por instância: duas linhas com o mesmo comando não se travam. Cuide de `solta_ocupados` e
      `reentrada_proibida`, que hoje identificam pelo nome da função.

Testes: erro invisível antes da tentativa; visível e ao vivo depois; `run` não chamado com erro; `reset` limpa; `can`
desabilita e bloqueia o despacho; ocupado isolado por instância.

### G4 — Testes de ViewModel, `check`, tipos e editor
- [ ] `src/luau/testing.rs` (ver `install_component`, ~1245): global `viewmodel_test(path, props)` com
      `:set`, `:get`, `:set_prop`, `:call(cmd, ...)`, `:can(cmd)`, `:errors()`, `:answer`, `:toasts()`, mesmos simuladores
      de `fetch` do `component()`. (O nome não pode ser `viewmodel`, que é o do construtor.)
- [ ] No teste de tela, `tela:vm("NomeDoComponente", indice?)` devolve a instância montada com a mesma interface.
- [ ] `glacier check` (`src/ferramentas.rs`): `.vm.luau` ausente ou inválido; ação que não é comando nem handler;
      aridade e tipo dos argumentos; `@nome` do componente que não é estado/derivado/prop; `::value` em derivado.
- [ ] `glacier check --tipos`: tipos `ViewModel`/`vm` em `glacier.d.luau`, e `luau-lsp analyze` limpo no exemplo.
- [ ] Extensão VS Code (`editors/vscode-gv`): `viewmodel` como nó; ir à definição e hover de `@nome` e `comando()` para
      o `.vm.luau`. Corrija junto a lacuna conhecida: não há ir-à-definição em `text(@x)` posicional nem em `if @x`.
- [ ] `examples/viewmodel/` (e `[[example]]` no `Cargo.toml`), `docs/LINGUAGEM.md`, README, template `AGENTS.md`,
      `CHANGELOG.md`.

### G5 — Publicar (**só com o dono pedindo**)
- [ ] `glacier-ui` 0.175.0, `glacier-cli` e a extensão com versão nova; siga a skill de entrega do repo e espere a CI verde.

## 5. Alterações no rustploy-gui

Só começam com o glacier publicado. Enquanto não, dá para fazer R0 e R1.

### R0 — Defeito de layout já existente (independente do resto)
- [ ] Nas abas **Domains** e **Data** do serviço, o texto à direita das linhas sai espremido na vertical (`→ 80`,
      `→ /cache`). O app 0.1.103 já mostra isso. Corrigir no `.gss`/`.gv` (largura do `kv-list__val--compact` e das
      linhas de volume) e provar com captura num Xvfb antes e depois, mais um teste em `tests/layout`.

### R1 — Separar o Model dos handlers
- [ ] Criar `views/scripts/models/service_spec.luau`: sai de `handlers/services.luau` o que fala com a API e transforma o
      spec (`with_spec` ~580, `materialize_domains`, `materialize_tcp_ports`, `parse_port`, e o miolo de `domain_*` e
      `tcp_port_*`). O Model **não** escreve no `ctx`, não abre toast nem diálogo: devolve `ok, mensagem`.
- [ ] Quem chama (hoje o handler, depois o comando) faz toast, mensagem e `fetch_service_detail`.
- [ ] Atenção ao que já está documentado ali: o `/api/rpc` recusa um update que omite campo gravado, e o `host_port`
      legado fica como espelho. Mova os comentários junto.
- [ ] Teste unitário do Model em `tests/models/service_spec.test.luau` (domínio novo, repetido, remoção, legado
      `domain`/`tls_enabled`, portas válidas e inválidas). Comportamento idêntico ao de antes.

### R2 — Piloto: aba Domains
- [ ] Subir `glacier-ui` no `Cargo.toml`, `cargo update -p glacier-ui`.
- [ ] `views/service/domains.vm.luau` cobrindo domínios **e** portas TCP (`tcp_port_add`, `tcp_port_delete`,
      `tcp_port_tls_toggle`, `tcp_port_suggest`, `tcp_port_pick`).
- [ ] Estado: `domain`, `port`, `tls`, `tcp_host_port`, `tcp_container_port`, `tcp_label`, `tcp_tls`.
      Props: `service_id`, `domains`, `domains_count`, `tcp_ports`, `tcp_ports_count`, `suggestions`,
      `suggestions_count`, `action_message`. `reset_on = { "service_id" }`.
- [ ] Apagar de `handlers/services.luau` os handlers e as chaves `service_form_domain/port/tls/tcp_*` e
      `error_service_form_*` correspondentes (inclusive as sementes ~438–447). Confira com `grep` que nada mais as lê.
- [ ] Remoções continuam com confirmação. Textos continuam por `i18n`, nos dois idiomas.
- [ ] Atualizar `tests/tela/render.test.luau` (~1190–1240) e criar `tests/viewmodel/domains.test.luau`.
- [ ] Regerar `ctx.d.luau` (`glacier check --tipos`).

Aceite: nenhuma chave `service_form_*` de domínio ou porta no `ctx`; `glacier test -s`, `--layout --strict`,
`glacier check` (não passar dos 65 achados da base), `glacier fmt --check views`, `cargo clippy`, `cargo test`,
`make lint` e `make test` verdes; num Xvfb contra um daemon de teste isolado: adicionar e remover domínio e porta,
erro de campo vazio, trocar de serviço limpa o formulário, trocar de aba preserva o que foi digitado.

### R3 — Avaliar antes de continuar (**parar e perguntar ao dono**)
- [ ] Relatar: linhas antes e depois, chaves globais removidas, o que ficou desconfortável no desenho, tempo de
      avaliação. Só seguir com o aval dele.

### R4 — Demais telas, uma por commit

**Andamento (2026-12-06, o dono mandou migrar "todas as outras").** Cada tela abaixo ganhou um Model em
`views/scripts/models/`, um `.vm.luau`, testes em `tests/viewmodel/` e um commit próprio:

- [x] contas Git — `home/settings/git.vm.luau` + `models/git_provider.luau`. Saíram 10 chaves globais `git_provider_*`
      (inclusive o `computed is_github` e a semeadura em `nav_settings`/`connection`) e dois handlers.
- [x] healthcheck — `service/healthcheck.vm.luau` + `models/healthcheck.luau`. O formulário parte do healthcheck
      gravado (prop `saved`, em JSON) e volta a ele ao trocar de serviço ou quando o gravado muda.
- [x] destino S3 dos backups — `home/settings/backups.vm.luau` + `models/backup_destination.luau`. O VM lê o destino
      gravado no `init`; `handlers/data_backup.luau` deixou de existir.
- [x] bancos compartilhados do projeto — `shell/project_databases.vm.luau` + `models/managed_database.luau`. A lista
      continua carregada por `handlers/project_databases.luau` e chega por prop.
- [x] formulário de execução da aba Avançado (réplicas, comando, autostart, auto-deploy do registry) —
      `service/runtime.component.gv` (extraído de `advanced.component.gv`) + `runtime.vm.luau` + `models/service_runtime.luau`.
- [x] montar volume na aba Data — `service/volume_attach.component.gv` + `.vm.luau` + `models/service_volume.luau`.

- [x] variáveis de ambiente editáveis no lugar (serviço, projeto e job) — `components/env_row.component.gv` +
      `.vm.luau`: uma instância por linha, com o próprio estado e OK/✕; o handler `env_row_save` grava.
- [x] Manutenção (limpeza do Docker) — `home/settings/maintenance.vm.luau` + `models/docker_cleanup.luau`; o formulário
      parte da config gravada (prop `saved`) e `stream.luau` continua escrevendo `docker_cleanup_form`.

**Achado do smoke visual (v0.1.108): `toggle`/`checkbox` com `::checked = @x` e sem `on_toggle` não gravavam ao clicar.**
Os testes escreviam a chave direto e não pegavam; num ViewModel o interruptor simplesmente não mexia. Corrigido no motor
(glacier-ui 0.177.0: sem `on_toggle` o widget grava na própria chave). Regra: teste de ViewModel que só chama `vm:set`
não prova o widget — prove também no app (Xvfb) ou com o clique real. O mesmo smoke achou `input(:value = @expr)` de
leitura (Redirect URI de Git), que mostrava vazio: `:value` em input é vínculo por NOME de chave; para só exibir use `text`.

**Voltou atrás — editor de rota do Ingress.** Foi migrado e depois **revertido**: as linhas de caminho (`::value =
@rule.path_prefix`) viram uma chave literal `rule.path_prefix`, não o item da lista do estado; o vínculo por campo de
item de `each` não existe no motor. Fica como estava (chaves `route_rule_<n>_*`), junto com os secrets.

**Ficaram de fora, de propósito** (cada um pede uma decisão de desenho, não só mover chaves):

- **Linhas dinâmicas com campo por linha** — regras das rotas do Ingress (`handlers/routes.luau`) e secrets
  (`secret_rows`; renomear usa temporizador). As variáveis de ambiente se resolveram com uma instância por linha. Hoje cada linha lê uma chave própria do `ctx`
  (`route_rule_<n>_path`, `bind_*`); num ViewModel a linha seria um item de lista em `state`, e o vínculo `::value =
  @linha.campo` dentro de `each` precisa ser provado no motor antes de apostar nele. É a próxima fase.
- **Env do projeto e secrets** — `stream.luau` reescreve `project_env_text` a cada snapshot e o atalho "usar como
  variável" salta de uma aba para a outra; precisam de um desenho de comunicação entre ViewModels.
- **Aba General do serviço e as janelas próprias (`new_job_window`, `new_service_window`)** — as maiores; ficaram para
  quando as linhas dinâmicas estiverem resolvidas.

Ficam no `ctx` global, de propósito: sessão e conexão, navegação (`screen`, `view`, `tab`), seleção
(`selected_service`), dados do snapshot que várias telas leem.

**ViewModel inline (glacier-ui 0.179.0/0.180.0, 2026-12-06, sem release do app ainda).** O ViewModel passou a poder morar no
próprio `.gv` (`viewmodel { return { … } }`, no nível do `component` — na 0.180 saiu do `resources`, que é só de recursos —: Luau normal entre chaves, sem `return viewmodel` repetido; a forma
com aspas triplas da 0.178 foi removida). Convenção adotada: inline até umas 60 linhas, `.vm.luau` com
`src` para os grandes (editor de rotas, Manutenção, backups, bancos, domínios, env_row, git). Migrados para inline:
healthcheck, runtime e volume_attach (sem mudança de comportamento; 564 testes, `glacier check` com os mesmos 62 achados).

### R5 — Documentar e entregar
- [ ] `AGENTS.md`: convenção (quando usar ViewModel, onde mora o Model, nomes `*.vm.luau`), e `make index`
      (confira se o indexador em `tools/indexer` reconhece `.vm.luau`; se não, ensine-o).
- [ ] Publicar o app **só com o dono pedindo**, pela skill `entrega-autonoma`. Atualizar servidor em produção: só o app
      desktop muda; daemon, protocolo e dados não são tocados; voltar de versão é seguro.

## 6. Riscos

| Risco | Defesa |
|---|---|
| Passadas extras de avaliação deixam a tela lenta ou em laço | custo zero sem ViewModel; limite de 8; medição em G0/G2 |
| Instância muda de identidade quando a árvore muda em volta, e o formulário zera | teste com `if` irmão aparecendo antes; se falhar, derivar a identidade do componente, não só da posição |
| Comando suspenso e instância que sumiu | a escrita cai na chave órfã, sem erro; testar |
| Dois jeitos de fazer a mesma coisa por muito tempo | R3 é o ponto de decisão; `ctx` global fica só para a lista de R4 |
| Estado de instância se acumula na memória | aceito agora (o `state` já é assim); medir numa sessão longa |

## 7. Ordem e dependências

`G0 → G1 → G2 → G3 → G4 → G5 (dono) → R2 → R3 (dono) → R4 → R5`. R0 e R1 podem ser feitos a qualquer momento.
