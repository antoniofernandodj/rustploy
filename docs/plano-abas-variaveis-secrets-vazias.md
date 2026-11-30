# Abas Variáveis e Secrets do projeto vazias na GUI

> **Situação:** corrigido em 2026-11-30 (entrega autônoma). Só a GUI muda; o daemon, a
> webui e os dados não mudam.

## O problema

Na GUI, ao abrir um projeto e clicar nas abas **Variáveis** ou **Secrets**, o contador da
aba aparecia certo ("Secrets (2)", "Variáveis (8)"), mas a área abaixo das abas ficava
**vazia**: nem o texto explicativo, nem o formulário de adicionar, nem a lista. Visto pelo
dono no projeto `cci` do servidor da Itemize. As outras abas (Serviços, Jobs, Ambientes,
Bancos compartilhados) funcionavam.

Os dados estavam lá (o daemon respondia normalmente, o contador vinha deles); o defeito era
só de **desenho da tela**.

## A causa

Cada aba pesada do projeto mora num arquivo próprio (`views/shell/project_env.component.gv`
e `project_secrets.component.gv`) e é chamada pela tela do projeto
(`project_services.component.gv`) com a condição "não está carregando":

```
ProjectSecretsTab(if = @project_loading != "true")
```

Na migração das telas para a linguagem nova do `.gv` (glacier-ui 0.169, app 0.1.92, em
25/11), a mesma condição foi repetida **na raiz** dos dois componentes — o `scrollable` que
enche a área da aba:

```
scrollable(direction = vertical, class = u-fill-all, if = @project_loading != "true") { … }
```

Com a condição ali, o glacier-ui embrulha a raiz num nó que não herda a largura, e a aba
inteira fica com **largura zero**: existe, tem altura, mas não aparece. As outras abas não
têm condição na raiz, por isso funcionavam.

## A correção

Tirar a condição da raiz dos dois componentes. Ela continua valendo na chamada (em
`project_services.component.gv`), que é onde sempre esteve; enquanto o projeto carrega, a
linha "Carregando" aparece no lugar, como antes. Um comentário no topo de cada componente
avisa para não recolocar.

## Como foi verificado

- **Na tela de verdade:** daemon de teste isolado (portas e banco próprios), projeto `cci`
  com 3 variáveis e 2 secrets de teste, GUI de desenvolvimento num Xvfb, cliques pelo
  `python-xlib`. Com a correção, as duas abas mostram texto, formulário e lista. Com o
  código antigo (os dois arquivos voltados ao estado anterior), a aba Secrets fica vazia,
  igual ao print do dono.
- **Teste que pega o defeito:** `rustploy-gui/tests/layout/abas_do_projeto.test.luau`, rodado
  com o layout medido e estrito (`glacier test --layout --strict tests/layout`, ou
  `make test-gui-layout` no agregador, que agora faz parte do `make test`). No código antigo
  ele reprova exatamente Variáveis e Secrets ("largura zero"); com a correção, as 6 abas
  passam. O `glacier test` comum só avalia a árvore, sem layout, e por isso não tinha pego.
- A suíte inteira do `glacier test` continua verde.

## A webui

Conferida pelo código (`crates/daemon/webui/index.html`): as duas abas usam
`x-show="projectTab === …"`, sem a condição de carregamento na raiz. Não tem o defeito e não
muda. (A extensão do Chrome estava desconectada; a conferência foi só pelo código.)

## O que ficou de fora, e por quê

- **Avisos antigos do layout medido em outras janelas.** O `glacier test --layout` também
  acusa nós sem largura nas janelas "Novo serviço" e "Novo job" e nos itens recolhidos do
  menu lateral. Já existiam antes desta entrega. A janela "Novo serviço" foi aberta no Xvfb
  (lista de tipos e formulário de Application): aparece normal, então tratei como falso
  positivo da medição em janela de diálogo e **não mexi**. Por isso o modo estrito roda só
  em `tests/layout`, e não na suíte inteira.
- **A CI.** A CI instala o `glacier-cli` fixo na 0.7.1, anterior ao `--layout`. Trocar essa
  versão é uma mudança à parte; o teste estrito roda no `make test` local, que está no
  checklist de publish.
- **O glacier-ui.** O comportamento do `if =` na raiz de um componente (embrulho sem
  largura) é do motor. Corrigir lá exigiria publicar o glacier-ui; o caminho conservador foi
  corrigir as duas telas. Fica anotado para o glacier-ui: um `if` na raiz de componente
  importado não deveria mudar o tamanho da raiz.

## Atualizar um servidor em produção

Nada muda no servidor: a correção é só na GUI (arquivos `.gv` embutidos no app). O daemon,
o protocolo, o YAML de infra e o banco não mudam. Basta atualizar o **app** (o `.deb`/
instalador da GUI); não é preciso atualizar nem reiniciar nenhum daemon. Voltar para a
versão anterior do app só traz o defeito de volta.
