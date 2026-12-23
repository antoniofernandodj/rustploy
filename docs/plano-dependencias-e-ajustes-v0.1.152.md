# Mapa de dependências, pular serviços no deploy e ajustes de tela

> **Status (2026-12-22): implementado, na v0.1.152** (daemon 0.1.114, app 0.2.11).

Este plano junta oito pedidos do dono. São independentes entre si; o que têm em comum é que cada um
tira uma dúvida ou um passo manual de quem usa a interface. Tudo entra nos **dois** clientes (app
desktop e web) e nos **dois** idiomas.

## 1. "Projects" vira nome reservado

**Problema.** Na área de trabalho, "Projects" ("Projetos" em português) é uma pasta do sistema, como
"Infra". Um projeto com esse nome cria uma pasta "Projects" dentro da pasta "Projects".

**O que muda.** O daemon recusa criar ou renomear um projeto para `Infra`, `Projects` ou `Projetos`
(sem diferenciar maiúsculas nem espaços em volta). "Projetos" entra porque é o mesmo nome da mesma
pasta com a interface em português. Os clientes avisam antes de enviar.

**O que não muda.** Um projeto que **já** tem um desses nomes continua editável: guardar a descrição
dele manda o mesmo nome, e isso é aceito. Só não pode trocar um nome reservado por outro.

## 2. Limpar o cache de build no Runtime

**Problema.** O cache de build costuma ser o que mais ocupa disco, e a tela Runtime limpa containers,
imagens, volumes e redes, mas não ele. O daemon já tem o comando (`PruneBuildCache`); faltava o botão.

**O que muda.** Botão "Limpar cache de build" na aba Imagens. Fica ali porque o cache é feito das
camadas das imagens, e é onde a pessoa vai quando falta disco. Pede confirmação e explica a
consequência: os próximos builds começam do zero e demoram mais; nenhuma imagem nem container em uso é
tocado. No fim, a tela diz quanto espaço foi liberado.

## 3. Repositório com filtro, branch em lista

**Problema.** Em Settings → Sincronização, a branch era digitada. Um erro de digitação só aparecia
depois, na sincronização.

**O modelo.** Três passos, sempre na mesma ordem: a **conta** conectada, o **repositório** (digita-se
parte do nome e a lista vai filtrando), a **branch** (lista normal, com as que existem). Escolher o
repositório já seleciona a branch padrão dele. O mesmo padrão vale para:

- Settings → Sincronização;
- a aba da conta conectada de um serviço;
- o formulário de job (novo e edição).

**O que já está gravado não se perde.** O repositório e a branch atuais aparecem escolhidos mesmo se a
conta não os listar (token sem acesso, branch apagada, conta fora do ar). Abrir a tela e salvar sem
mexer grava o mesmo que estava.

**Onde continua digitado, e por quê.** Na aba "Git" de um serviço (uma URL qualquer, sem conta) e em
"Recuperar" num servidor novo: nos dois não há conta conectada, então o daemon não tem a quem
perguntar quais branches existem.

**Diferença na Sincronização.** A tela deixou de aceitar uma URL colada: só repositórios da conta
conectada, que é também a credencial usada no push. Um endereço já gravado fora da lista continua
valendo, e a API segue aceitando qualquer `https://`.

## 4. A tela percebe sozinha que o daemon atualizou

**Problema.** Depois de "Atualizar", a tela continuava com a versão velha até alguém clicar em
"Procurar atualizações". O motivo: o daemon novo nasce sem ter consultado o GitHub, então não manda
nada sobre versões, e a tela guardava a última resposta, que era do daemon velho.

**O que muda.** Assim que a atualização é aceita, a tela pergunta ao daemon **a cada 5 segundos** como
está. Enquanto ele reinicia, a falta de resposta é esperada e a tela diz "reiniciando". Quando a versão
nova responde, a tela atualiza os números, avisa "Daemon atualizado" e para de perguntar. Também para
se a atualização falhar ou for revertida (mostrando a causa) e depois de 5 minutos sem resposta. O app
deixa de voltar para o login: reconecta sozinho.

## 5. Settings abre vazio, ou direto no alvo

**Problema.** Settings abria em "Web Server" e, quando vinha do ícone da bandeja, trocava para
"Sincronização" depois de carregar: a tela piscava.

**O que muda.** Settings abre com o menu à esquerda e, no meio, um convite a escolher uma seção. Quem
chega por um atalho (o ícone do git na bandeja, os avisos) vai **direto** ao alvo: ele é escolhido
antes do primeiro desenho, e não depois das consultas à rede.

## 6. Mapa de dependências

**Problema.** Para saber quem depende de quem é preciso abrir projeto por projeto.

**Por que uma janela própria.** A pergunta é sobre o servidor inteiro, então não cabe dentro de um
projeto nem de Infra. Num sistema com menu iniciar e janelas, ela é um programa: **Dependências**, no
menu iniciar, na busca e na barra de tarefas, como Monitoring ou Runtime.

**O desenho.** Um cartão por projeto, em colunas: à esquerda, os projetos de que os outros precisam;
à direita, quem depende deles. Uma linha liga dois projetos, com a seta em quem é usado. Por projeto, e
não por serviço, porque um servidor real tem dezenas de serviços e as linhas viram um novelo. O
detalhe por serviço aparece ao escolher um cartão:

- o projeto escolhido fica em destaque, os ligados a ele continuam vivos e o resto esmaece;
- um painel ao lado diz, em texto, **de quem ele depende** e **quem depende dele**, serviço por
  serviço, com o motivo ("vínculo", "dependência declarada", "usa a Infra", "tem acesso"), e as
  dependências entre os serviços do próprio projeto;
- dali se abre o projeto no Explorador.

O texto do painel é também a versão acessível: nada depende só da cor nem da linha. Projetos sem
ligação nenhuma ficam numa lista à parte, para não ocupar o desenho.

**De onde vêm as ligações.** Do daemon, num comando novo só de leitura (`DependencyGraph`), porque só
ele consegue saber se uma variável secreta aponta para um banco compartilhado. A regra é a que já
decide "em uso" na Infra: ter acesso não é usar. Um projeto com acesso e sem uso aparece com linha
tracejada. Nenhum valor de variável sai do daemon.

Ciclo entre projetos (A usa B, B usa A por outro serviço) é válido e não pode travar o desenho: os dois
ficam em colunas vizinhas e as duas linhas aparecem.

## 7. Pular serviços num deploy com dependências

**Problema.** O diálogo só oferecia a ordem inteira ou só o serviço.

**O que muda.** Ao lado de cada serviço há uma caixa **"Pular"**, desmarcada. As marcadas ficam de fora
e o resto segue a mesma ordem. Os botões continuam: Rejeitar, Só este serviço, Aceitar. Com tudo
marcado, Aceitar não faz nada e a tela avisa. Vale para o deploy de um serviço, do projeto inteiro e de
vários itens escolhidos no Explorador.

Quem depende de um serviço pulado **não espera** por ele: usa o que já estiver no ar. É o que o daemon
já faz com o que pula por conta própria ("já está no ar").

**O cuidado com um daemon antigo.** `DeployWithDependencies` e `ProjectDeploy` ganham o campo `skip`.
Um daemon anterior ignoraria o campo em silêncio e faria deploy justamente do que se mandou pular. Por
isso o cliente, quando há algo marcado, pede de novo o **plano** já com `skip` e confere se o daemon o
respeitou; se não, não dispara nada e pede para atualizar o daemon.

## 8. Idiomas

Cada texto novo entra em inglês e em português nos dois clientes, e as telas tocadas são revistas.

## Atualizar um servidor em produção

**É seguro e não pede ação manual.** Nenhum campo gravado muda, não há migração, nada que localiza
dados muda de nome. O protocolo só cresce: um comando novo e um campo opcional (`skip`, vazio por
padrão) em quatro comandos.

Conferido pelo MCP, só leitura, em 2026-12-22, com `ProjectList` nos três servidores registrados: nenhum
projeto se chama "Projects" nem "Projetos". Os que se chamam "Infra" são os hospedeiros da própria
seção e continuam editáveis.

**Clientes da versão anterior** continuam funcionando com o daemon novo. **Voltar de versão** não perde
nada: nada novo é gravado.

**Teste de atualização com dados.** A entrega não mexe em proxy, volumes, rede, nomes nem no formato
gravado. Mesmo assim, o daemon publicado anterior e o novo sobem no mesmo banco, com um projeto,
serviço e secret; o resultado vai para as notas em `docs/release.md`.

## Fica para depois

- Arrastar cartões no mapa e guardar a posição.
- Desenhar no mapa as ligações com **outros servidores** (remote links): dependem de cada servidor
  responder na hora, e um que não responda deixaria o mapa incompleto sem aviso.
- Listar branches de uma URL sem conta conectada.
