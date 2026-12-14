# Botão principal do Deploy sem efeito (ação de widget dentro de componente)

**Status:** corrigido no motor (glacier-ui 0.185.1) e publicado no app 0.1.131 (release v0.1.142), em
2026-12-14.

## O problema, em linguagem simples

Na tela de um serviço, o botão verde **Deploy** é um "botão dividido": a parte grande faz o deploy, e a
setinha abre um menu com Reload, Rebuild, Warm e Exportar. A parte grande **não fazia nada**; só os itens do
menu funcionavam. O mesmo acontecia com o **Run now** da tela de um job e com os botões **Copiar** das caixas
de texto com botão (URL do webhook, comando de login do registry, URL de redirecionamento do Git).

## A causa

Uma tela do app é montada com componentes (`service.component.gv`, `job.component.gv`…), e cada componente
tem o seu ViewModel, onde ficam as funções que os botões chamam (`service_deploy`, `run_now`, `copy_url`…).
Quando um botão manda uma ação, o motor (glacier-ui) precisa saber **de quem** ela é, para entregá-la ao
ViewModel certo. Ele marca isso com um prefixo: `Service::service_deploy`.

Os componentes prontos do motor (`dropdownbutton`, `inputgroup`, `toolbutton`, `buttonbox`, `alert`) são, eles
próprios, pequenos componentes. Eles recebem a ação de quem os usou e a repassam para o botão de dentro com
um `app:` na frente, que quer dizer "não é minha, é do app". Só que o `app:` jogava fora também o dono: a ação
chegava sem prefixo e ia para a **tela de fora**, que não tem `service_deploy`. O clique se perdia em silêncio.
Os itens do menu funcionavam porque são escritos direto no componente do app e nunca passam pelo repasse.

Até a v0.1.137 isso não aparecia: as funções do app eram globais, e qualquer dono as achava. Quando elas foram
para os ViewModels, o defeito do motor apareceu.

Outros componentes prontos (`roundbutton`, `commandlink`, `chip`, `wizard`) repassam de outro jeito
(`@on_click`) e tinham o defeito ao contrário: entregavam a ação ao próprio widget. O app não usa nenhum
deles dentro de componente, mas a correção vale para eles também.

## A correção (no motor)

1. Uma propriedade de ação (`on_click`, `on_action`, `on_close`…) escrita dentro de um componente leva o dono
   de quem a escreveu **no momento em que é passada** ao componente pronto.
2. Uma ação que já tem dono (`Nome::…`, `Nome@@instância::…`) não ganha outro prefixo por cima. Um `::` que
   aparece só dentro de um argumento (`abrir("a::b")`) não conta como dono.

Na raiz de uma tela nada muda: o que era da tela continua da tela. Nenhuma mudança foi preciso no app além de
subir a versão do motor.

**Muda para quem dependia do comportamento antigo:** um componente que repassasse `@on_click` querendo que a
ação voltasse para ele mesmo, usado dentro de outro componente, agora entrega para quem escreveu a ação.
O CHANGELOG do glacier-ui registra isso. O rustploy-gui não tem esse caso.

## Testes

- No motor: `test_acao_de_widget_dentro_de_componente_chega_no_componente` (dropdownbutton, menuitem,
  inputgroup e roundbutton dentro de um componente com ViewModel: as quatro ações chegam ao componente e
  nenhuma à tela) falhava antes da correção e passa depois; `test_acao_de_widget_na_tela_continua_da_tela`
  garante a raiz igual; teste unitário de `namespace_action` com dono já posto e `::` em argumento. A suíte
  inteira do glacier-ui passa.
- No app, com uma tela de verdade contra um daemon isolado (Docker): com o motor corrigido, clicar na parte
  grande do Deploy criou o deploy no daemon (0 → 1), e o Run now rodou o job ("never ran" → "ok"). Com o app
  publicado 0.1.130 (motor 0.185.0), na mesma tela, clicar no Deploy **não** criou deploy (1 → 1), e Rebuild no
  menu criou (1 → 2): o roteiro pega o defeito.
- A bancada `tools/smoke` foi rodada à mão: ela liga `RUSTPLOY_CONTAINER_ENGINE=podman`, e esta máquina só tem
  Docker; e não há Xvfb instalado, então a janela abriu no display real (`:0`) e os cliques foram com `xdotool`.

## Atualizar um servidor em produção

Nada muda no daemon, no protocolo ou nos dados: é só o app desktop. Os servidores não precisam ser
atualizados por causa desta versão. Voltar o app para a 0.1.130 é seguro (volta só o defeito do botão).
Teste de atualização com dados: não se aplica, porque nada no daemon, no proxy, nos volumes, na rede ou nos
nomes muda.

A webui não tem o defeito: é outro cliente, sem o glacier-ui.

## Fica para depois

- **Rebuild igual a Deploy:** no `service.vm.luau`, `service_rebuild` e `service_deploy` chamam a mesma
  função; o Rebuild não força a reconstrução sem cache. Fica no `TODO.md`.
- **Deploy que confere se o container escuta na porta** (pedido em andamento antes deste conserto): continua
  no `TODO.md`.
