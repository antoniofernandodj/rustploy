# Dependências em três exibições: plana, árvore e grafo

> **Status (2026-12-23): implementado e publicado na v0.1.153** (daemon 0.1.115, app 0.2.12).
> Continua o mapa da v0.1.152 (`docs/plano-dependencias-e-ajustes-v0.1.152.md`, seção 6).

## O problema

O mapa mostra um cartão por **projeto**. Quando `web` depende de `api` e de `db`, e `api` também
depende de `db`, os três no mesmo projeto, nada disso aparece no desenho: só no painel, em texto.

## O modelo

A mesma tela ganha três abas, sobre os mesmos dados (`DependencyGraph`, que já traz cada ligação entre
serviços; o protocolo não muda):

| Aba | Cada item é | Responde |
|---|---|---|
| **Plana** | um projeto (como era) | que projeto depende de qual |
| **Árvore** | um serviço, dentro da pasta do projeto | descendo a partir de um serviço, de que ele precisa |
| **Grafo** | um serviço, desenhado uma vez só | quem aponta para quem |

A Plana continua sendo a primeira, e o projeto escolhido nela filtra as outras duas.

### Árvore

Como a do Explorador: pastas dos projetos, com seta para abrir e fechar. Dentro da pasta ficam os
serviços que nenhum outro do projeto usa (as raízes), e embaixo de cada um, os que ele usa.

Uma árvore não tem como mostrar que dois ramos chegam ao mesmo lugar, então o serviço se repete. No
exemplo, `db` aparece embaixo de `api` e também embaixo de `web`, onde a linha diz "também via api":
a ligação direta foi declarada e não pode sumir, mas fica claro que o caminho mais longo já passa por
ela. Os filhos com a cadeia mais comprida vêm primeiro, por isso se lê `web → api → db`.

Um ramo repetido que tem filhos nasce fechado (senão a árvore cresce sem limite), e um ciclo para na
volta, com o aviso "ciclo".

### Grafo

De cima para baixo: quem ninguém usa em cima, o que é mais usado embaixo, e a seta aponta para o
serviço usado. Uma ligação que pula uma camada ganha um corredor próprio, para não passar por trás de
um cartão. Grupos sem ligação entre si são desenhados lado a lado.

**Por que não um PNG gerado na hora.** Uma imagem não dá para clicar, borra ao ampliar, não segue o
idioma e exigiria um programa de desenho (como o Graphviz) no servidor ou no app. O desenho nativo usa
o que a Plana já usa, e cada cartão é um botão.

O painel à direita mostra o serviço escolhido: de que depende, quem o usa e o motivo de cada ligação.

Os serviços sem ligação nenhuma não entram na árvore nem no grafo; a tela diz quantos são.

## Atualizar um servidor em produção

**É seguro e não pede ação manual.** A mudança é só de tela: nenhum comando, campo gravado, rede ou
volume muda. O daemon sobe de versão porque a web UI vai embutida nele. Por isso o teste de atualização
com dados não se aplica, e voltar para a versão anterior não tem efeito colateral. O app novo funciona
com um daemon 0.1.114, que já responde `DependencyGraph`.

## Fica para depois

- Árvore ao contrário (a partir de um banco, quem o usa); hoje isso está no painel e no grafo.
- Lembrar a aba escolhida depois de fechar o app.
