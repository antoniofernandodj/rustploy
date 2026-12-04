# Settings responsivo: menu vertical na janela larga, abas na estreita

**Status:** implementado e verificado nos dois clientes; publicação registrada no `docs/release.md`.

## O problema

Desde a v0.1.77 a tela **Settings** do app desktop é como o "Settings" de um IDE: a lista das
seções (Web Server, Git, Manutenção, Sincronização, Backups, Chave de recuperação, Recuperar,
Atualizações, Idioma) fica num menu vertical de 220px à esquerda, e a seção aberta à direita.

Isso funciona com a janela larga. Quando ela estreita, o menu continua com os mesmos 220px e
quem paga é o formulário. Com a barra lateral do app aberta (264px), o padding da página e o menu,
uma janela de ~930px deixava uns 350px para os campos: a URL pública quebrava em duas linhas,
cada texto de ajuda virava uma coluna estreita de cinco ou seis linhas, e a tela parecia
esmagada (captura do dono, 2026-12-04).

A webui não tinha o problema, mas também não tinha o menu: lá Settings sempre foi uma barra de
abas acima da seção. Os dois clientes estavam diferentes na janela larga.

## O que muda

Um limiar de largura de janela, **1100px**, igual nos dois clientes:

- **acima de 1100px:** menu vertical à esquerda, seção à direita (como já era na GUI);
- **até 1100px:** o menu some e as seções viram **abas acima do conteúdo**, que passa a usar a
  largura toda. Se as nove abas não cabem, a barra rola na horizontal.

Na webui isso traz o menu vertical para a janela larga (antes ela só tinha as abas).

### Por que 1100px

Com a barra lateral aberta (264px) e o padding do `.content`, uma janela de 1100px deixa ~530px
para o formulário ao lado do menu de 220px, que é mais ou menos o mínimo em que os campos e as
ajudas não quebram de um jeito feio. O `@media` só enxerga a largura da janela, não se a barra
lateral está aberta; com ela fechada a troca acontece um pouco antes do necessário, o que não
atrapalha. 1100 também já era o ponto em que a barra do topo esconde o status do servidor, então
a tela não ganha mais um limiar arbitrário.

### Por que abas, e não uma lista de seleção

Foi a sugestão do dono e a melhor das alternativas. Uma lista de seleção ("Seção: Web Server ▾")
ocuparia uma linha só, mas esconde as nove seções atrás de um clique, e o ponto vermelho de
aviso (Sincronização, Chave de recuperação, Atualizações na webui) deixaria de ser visto. Abas com
rolagem mostram quase todas de uma vez.

## Como ficou em cada cliente

### GUI (`rustploy-gui/views/home/settings.component.gv`)

O glacier-ui não troca `row` por `column` via `@media`. Então a tela tem **as duas navegações**:
a barra de abas (`scroll(direction = horizontal)` com os `tabs__tab` de sempre, a mesma das
janelas de job e de token do registry) acima, e o menu vertical ao lado da seção, abaixo. O
`@media (max-width: 1100)` esconde uma ou outra. É o mesmo truque das ações da tela de serviço
(`service__actions--full` / `--compact`). A seção em si é renderizada uma vez só.

### Webui (`rustploy-daemon/crates/daemon/webui/index.html`, `app.css`)

O navegador troca a direção de um flex no `@media`, então basta **uma** navegação: os botões
`settings__nav-item` ficam numa coluna de 220px ao lado da seção, e em ≤1100px o `.settings` vira
coluna e o `.settings__nav` vira uma linha com `overflow-x: auto` e o visual do `tabs__tab`
antigo. Cuidado que custou um teste: a regra do fundo das abas inativas vem depois e apagaria o
azul da ativa; ela é restrita a `:not(.settings__nav-item--active)`.

O diff do `index.html` é grande porque a seção ganhou um nível de indentação; com `git diff -w`
sobra só a troca da barra pelo menu e o invólucro.

## Testes

- **GUI:** `test_configuracoes_abas_quando_estreito` (`tests/tela/render.test.luau`): em 1400px
  o menu vertical aparece e a barra de abas está oculta; em 980px o contrário, com uma aba ativa,
  e o clique troca a seção. O `display: none` do `@media` chega ao nó como `hidden`.
- **Webui:** `settings_menu_becomes_tabs_when_narrow` (headless): mede pelo `getBoundingClientRect`
  que o menu fica ao lado da seção em 1400px e acima dela (uma faixa baixa) em 980px, e que a aba
  ativa continua azul. O teste antigo que procurava `.tabs__tab` em Settings (aba "Infra as Code"
  removida) passou a procurar `.settings__nav-item`; sem isso ele passaria sem conferir nada.

## Atualizar um servidor em produção

Só interface. Nenhum comando, campo do protocolo, tabela do SQLite, YAML de infra, volume, rede,
nome de stack ou rota do proxy é tocado; o daemon sobe de versão só porque a webui é embutida
nele. A aba escolhida continua na mesma chave de estado (`settings_tab` na GUI,
`store.settingsTab` na webui), que não é gravada em disco.

Por isso **não houve consulta aos servidores de produção** pelo MCP nem teste de atualização com
dados: não há nada gravado que a versão nova leia de outro jeito. Voltar de versão é seguro: não
existe estado novo.

O app desktop da versão anterior continua funcionando contra o daemon novo (o protocolo é o
mesmo), e o app novo contra o daemon anterior também.

## Fica para depois

- Na webui, com a janela em ~980px, a barra do topo aperta: o botão "Stop All" quebra em duas
  linhas e a busca fica estreita. Vem de antes desta mudança; não mexi.
