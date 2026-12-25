# Web UI no celular

> **Status (2026-12-25): implementado e publicado na v0.1.154** (daemon 0.1.116, app 0.2.13).

## O problema

A web UI abria no celular, mas não cabia. Medido em 360px de largura, com um projeto de nomes compridos:

- a barra lateral ocupava 64px fixos, só com ícones, e sobravam 296px para o conteúdo;
- a tela do serviço pedia 876px dentro desses 296px: tudo rolava para o lado;
- as tabelas só encolhiam as colunas, e a coluna "Início" sumia;
- o nome do projeto virava um campo de 12px, e o valor de uma variável, de 10px;
- a busca, a CPU e a memória do servidor desapareciam.

## O modelo

Até **760px** de largura vale o desenho de celular. Acima disso nada muda no desktop. O bloco inteiro fica no fim do
`app.css` ("Celular"), e a mesma largura aparece em `app.js` (`phoneQuery`) e em `wm.js`.

| Peça | Como fica no celular | Por quê |
|---|---|---|
| **Menu** | gaveta por cima da tela, com os nomes; abre no ☰, fecha ao escolher, tocar fora ou Esc | o conteúdo ganha a largura toda |
| **Barra do topo** | ☰ e a busca; "Stop All", "Disconnect", versão e horário vão para o fim da gaveta | não cabiam, e a busca filtra as listas |
| **Tabelas** | cada linha é um cartão, com o nome da coluna ao lado do valor | nenhuma informação some |
| **Abas** | uma linha que rola para o lado | o serviço tem até 12 |
| **Formulários e variáveis** | uma coluna; chave, valor e botões em linhas separadas | dá para ler e editar o valor |
| **Rolagem** | só a tela rola (os logs ao vivo mantêm a deles) | caixa que rola dentro de caixa prende o dedo |
| **Toque** | botões de 40px; campos com letra de 16px | abaixo de 16px o iOS dá zoom ao focar |

O nome da coluna vem do atributo `data-label` da célula (com `x-t:data-label` para traduzir). **Tabela nova na web UI:
ponha `data-label` nas células**, com o mesmo texto do cabeçalho.

O painel lateral do serviço continua escondido até 1240px: status, contagem de serviços e o atalho dos logs já
existem em outros lugares da tela.

No tablet (761 a 900px) a barra de ícones continua, com um conserto: cada item só respondia ao toque em 14px de largura.

## Os dois clientes

Só a web UI muda. O app desktop não roda em celular. Ele sobe de versão nesta entrega por causa do `glacier-ui` 0.194.0
(`docs/plano-glacier-0.194.md`), que ficou para a próxima release.

## Atualizar um servidor em produção

Só HTML, CSS e JavaScript mudaram, embutidos no daemon. Nenhum comando, campo gravado, tabela, YAML, rede, volume, domínio ou
configuração foi tocado. Por isso o teste de atualização com dados não se aplica, e não havia o que conferir nos servidores.
Voltar para a 0.1.115 não perde nada.

## Fora desta entrega

- **MCP na 443 e firewall do Podman:** trabalho separado, guardado fora desta versão a pedido do dono.
- **Reordenar a fila arrastando com o dedo:** o arrastar do navegador não funciona no toque. "↑ topo" faz o caso comum.
- **Mapa e grafo de dependências:** rolam dentro da própria caixa; no celular a aba Árvore se lê melhor.
