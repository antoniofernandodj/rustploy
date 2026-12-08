# Plano: jobs com a mesma interface dos serviços

> As escolhas "janela de edição mantida" e "variáveis em janela" foram revertidas na v0.1.129: veja `plano-ajustes-da-tela-do-job.md`.

> Escrito em 2026-12-07, a pedido do dono. **F0, F1 e F2 feitas na v0.1.126** (2026-12-08). **F3, F4 e F5 feitas na v0.1.128.**
> Escolhas conservadoras da v0.1.128: a aba **Geral** mostra a configuração e **✎ Editar** continua abrindo a janela de
> formulário (não duplicar o seletor Git); **Execuções** e **Logs** viraram uma aba só; a fila de pré-deploy na aba do
> serviço segue como lista ordenável (não cards), com **Abrir** em cada linha; na web UI, **Variáveis** abre a janela que
> já existia e os jobs ligados ao serviço aparecem em linhas. Renomear um job aparece como diferença na fila de
> pré-deploy ao comparar ambientes (a comparação é por nome).
> Escolhas desta entrega: o card tem **✎ Editar** (a janela de formulário) no lugar de **Abrir**, que depende da tela
> do job (F3), e ganhou **↻** (reconstruir) para não sobrar ação só no menu ⋯. O componente `job_actions` e a janela
> de ações da web UI ficaram no código sem uso, para a F3 decidir.

## Objetivo

Job e serviço são parecidos por baixo (compose ou Git, variáveis, secrets, aquecimento, logs), mas têm
interfaces diferentes: serviço é um **card** que abre uma **tela própria** com edição no lugar; job é uma
**linha de tabela** com um menu **⋯** e uma janela de formulário. Depois deste plano, quem sabe usar um
serviço sabe usar um job.

Vale para o app (GUI) **e** a web UI, em pt-BR e inglês, nos três lugares:

- **Sidebar → Jobs** (`view = schedules`)
- **Projeto → aba Jobs**
- **Serviço → aba Jobs** (nova; confirmada pelo dono em 2026-12-07, F5)

Entra junto um ajuste pequeno no cabeçalho da tela de projeto (F0).

## Como é hoje

| | Serviço | Job |
|---|---|---|
| Lista | grade de cards (`components/service_card.component.gv`) | tabela (`home/schedules.component.gv`) e linhas (`shell/project_jobs.component.gv`) |
| Ações | botões no card: Abrir, ▶, ■, ✕, ⇪ | todas dentro do **⋯** (`components/job_actions.component.gv`) |
| Tela própria | sim, com abas (`service.component.gv`) | não |
| Nome e descrição | editados no lugar, gravam sozinhos | janela de formulário (`new_job_window.screen.gv`) |
| Variáveis e secrets | aba | tela separada (`view = job_env`) |
| Histórico | aba Deployments | só o log da última execução |

Na web UI é o mesmo desenho (`index.html`: `x-data="schedules"`, aba Jobs de `projectDetail`,
`x-data="serviceDetail"`).

## F0. Cabeçalho do projeto igual ao do serviço

Hoje, na tela de projeto, "‹ Projetos" fica numa barra e o **nome fica embaixo**. Na tela de serviço o nome
fica **ao lado** do botão de voltar. O projeto passa a seguir o serviço:

```
[‹ Projetos]  Nome do projeto (editável)          [Reordenar] [Deploy] [+ Novo serviço] [Remover]
Descrição (editável)
```

- GUI: `shell/project_services.component.gv` — o `input` do título sobe para a linha do botão (mesma
  estrutura de `.service__title-row`); a descrição continua embaixo.
- Web UI: `index.html`, bloco `x-data="projectDetail"` — o mesmo, juntando `.proj-bar` e o título.
- Janela estreita: as ações quebram para a linha de baixo (já são um `flow` na GUI); botão e nome
  continuam juntos. Conferir no tamanho mínimo de janela e no celular.

Não depende de nada e pode sair sozinho.

## F1. Card de job

Componente novo `components/job_card.component.gv` (e o equivalente na web UI), com o visual do
`ServiceCard` e as mesmas classes `card__*`.

- **Cabeçalho:** nome; selos de aquecimento (quente/frio/aquecendo) e da última execução (ok, falhou,
  rodando, nunca rodou).
- **Descrição:** primeira linha, com o popover do texto inteiro, como no serviço.
- **Meio:** recorrência, próxima execução; na lista global, também projeto e serviço gatilho.
- **Botão Abrir**, e a linha de ações:

| Botão | Faz | Quando aparece |
|---|---|---|
| ▶ | Executar agora | parado |
| ■ | Cancelar execução | rodando |
| ‖ / ⏵ | Pausar / retomar o agendamento | só com recorrência |
| ◐ | Aquecer (Reconstruir fica na tela do job) | sempre |
| ≡ | Logs da última execução | já rodou |
| 🔑 | Variáveis e secrets | sempre |
| ✕ | Excluir, com confirmação | sempre |

**Pausar** hoje (`enabled`) só segura o agendamento: execução manual e pré-deploy continuam. Por isso o
botão não aparece em job manual, e a dica diz "pausar agendamento".

**Excluir** hoje também tira o job, sem avisar, da fila de pré-deploy dos serviços
(`api/handlers/jobs/job_delete.rs`). A confirmação passa a listar os serviços que perdem a verificação.

## F2. As duas listas em cards

- **Sidebar → Jobs:** a tabela vira a grade de cards (mesmas colunas responsivas da grade de serviços),
  mantendo o contador, **+ Novo job** e a busca. A ordenação por coluna da tabela se perde: ordenar por
  projeto e nome.
- **Projeto → aba Jobs:** a mesma grade, sem o nome do projeto no card.
- O menu **⋯** (`job_actions`) é apagado quando as duas listas e a tela do job cobrirem todas as ações.

## F3. Tela do job

Tela nova, com a estrutura de `service.component.gv`:

```
[‹ Jobs ou ‹ Projeto]  Nome (editável)                 [Executar ▾] [Cancelar] [Pausar]
selos: última execução · quente/frio · próxima execução
Descrição (editável, grava sozinha)
Geral | Variáveis | Execuções | Logs | Avançado
```

- **Executar ▾:** Executar, Aquecer, Reconstruir (sem cache). Como o split button do deploy.
- **Geral:** fonte (compose colado ou Git), main service, serviço gatilho, recorrência. Salvar explícito,
  como a aba General do serviço.
- **Variáveis:** o `job_env_panel` que já existe; a `view = job_env` separada é apagada.
- **Execuções:** histórico por `JobRunHistory` (início, duração, resultado, código de saída, ver log).
- **Logs:** log da execução escolhida, abrindo a mesma janela de log de hoje.
- **Avançado:** excluir o job.
- **Voltar** respeita de onde se veio (lista global ou projeto).
- **Criar job** continua pela janela atual; depois de criar, abre a tela do job. A janela deixa de servir
  para editar.

## F4. Edição de nome e descrição

- **Descrição:** `JobDescriptionSet` já existe (daemon 0.1.92). Gravar 0,5 s depois da última tecla, como
  `handlers/service_description.luau`.
- **Nome:** hoje só dá para renomear com `JobUpdate`, que reenvia o job inteiro e pode sobrescrever o que
  outra pessoa mudou. Criar **`JobRename { job_id, name }`**, análogo ao `JobDescriptionSet`.
  - O pré-deploy aponta para o job por id, então renomear não quebra a fila.
  - `features/environments.rs` troca id por **nome** ao comparar configurações entre ambientes: conferir o
    que um rename faz aparecer ali antes de publicar.
- App novo com daemon antigo: o nome fica só leitura quando o daemon não conhece `JobRename`.

## F5. Aba Jobs dentro do serviço

A tela do serviço ganha a aba **Jobs (N)**, com os mesmos cards de F1, para os jobs ligados a ele, em dois
grupos:

- **Pré-deploy:** os de `pre_deploy_job_ids`, **na ordem em que rodam**, numerados. A fila passa a ser
  montada aqui (adicionar um job do projeto, reordenar, tirar da fila), e o bloco "Fila de pré-deploy" sai
  da aba Avançado.
- **Ligados a este serviço:** os que o têm como serviço gatilho (`trigger_service_id`) e não estão na fila.

Um job que é as duas coisas aparece só em Pré-deploy.

- O card é o de F1, com um botão a mais nos de pré-deploy: **tirar da fila** (não exclui o job). O ✕ continua
  excluindo, com a confirmação que lista os serviços afetados.
- **+ Novo job** nesta aba já vem com o projeto e o serviço gatilho preenchidos.
- **Abrir** leva à tela do job, e o voltar de lá retorna ao serviço.
- GUI: arquivo novo `service/jobs.component.gv`, incluído em `service.component.gv`; web UI: aba nova em
  `x-data="serviceDetail"`. Os comandos que gravam a fila hoje continuam os mesmos: nada novo no daemon.

## Ordem e entregas

1. **F0** (pequeno, sozinho).
2. **F1 + F2**: cards nas duas listas, com o ⋯ ainda disponível para o que não couber.
3. **F3 + F4**: tela do job, `JobRename`, fim do ⋯ e da `view = job_env`.
4. **F5**: aba Jobs no serviço, com a fila de pré-deploy saindo de Avançado.

Cada entrega leva GUI e web UI juntas, textos nos dois idiomas, docs em `rustploy-docs`
(`interface/schedules.mdx` e, na F5, `interface/servico-configuracao.mdx`, pt e en, com capturas novas) e o manual dos agentes quando houver comando novo.

Antes de F2/F3, olhar `docs/plano-tipagem-viewmodel-sintaxe.md`: telas novas já devem nascer no padrão de
ViewModel, para não migrar duas vezes.

## Atualizar um servidor em produção

Só `JobRename` é novo no daemon, e é um comando a mais: nada muda no que está gravado. O resto é interface.

## Como conferir

- Daemon isolado com jobs manual, agendado, rodando, falhado e usado em pré-deploy.
- Cada ação do card e da tela nas duas interfaces, em janela mínima e no celular.
- Excluir um job do pré-deploy mostra os serviços afetados.
- Montar, reordenar e esvaziar a fila pela aba do serviço e conferir que o deploy roda na ordem mostrada.
- `make lint`, `make test`, `glacier test`.

## Atualizar um servidor em produção (F0–F2)

Só interface (app e web UI): nada no estado nem no protocolo muda, por isso não houve teste de atualização com dados.
