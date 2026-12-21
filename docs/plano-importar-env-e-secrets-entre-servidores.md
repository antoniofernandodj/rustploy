# Importar variáveis e secrets de outro servidor

> **Status (2026-12-21): implementado e publicado na v0.1.145** (daemon 0.1.107, app 0.2.2), com o
> aval do dono ("implementa conforme o plano, depois faz entrega autônoma"). O que mudou em relação a
> este plano está em "Como ficou", no fim.
> Contexto: rede de servidores (`docs/plano-rede-entre-servidores.md`), já publicada na v0.1.143.

## O problema

Você criou o serviço X no servidor A, com as variáveis e os secrets dele. Agora quer subir um
serviço Y no servidor B que usa as mesmas chaves. Hoje a interface só traz secrets de outro
servidor de dois jeitos, e nenhum serve aqui:

- **Exportar para cá** traz o serviço inteiro (configuração e todos os secrets que ele usa). Não dá
  para trazer só as chaves para um serviço que já existe.
- **Conectar a serviço local** traz só o endereço e a chave de API do serviço remoto.

E variável comum (texto, não secret) não tem jeito nenhum de ir de um servidor para o outro: é
copiar e colar à mão.

## O que a pessoa vai ver

Um botão **"Importar de outro servidor…"** em três lugares, sempre no servidor de destino (o B):

1. Propriedades do **projeto** → aba **Variáveis**;
2. Propriedades do **projeto** → aba **Secrets**;
3. **Serviço** → aba **Ambiente** (onde ficam as variáveis e os secrets do serviço).

O botão abre um assistente de quatro passos, com o mesmo visual dos outros diálogos do Explorador.

**Passo 1, de onde.** Escolher o servidor (os que estão na pasta Rede deste servidor), o projeto
dele e, se quiser, um serviço desse projeto. Sem serviço = as variáveis e os secrets do projeto
remoto; com serviço = os do serviço.

**Passo 2, para onde.** Já vem preenchido com o lugar em que o botão foi apertado (o projeto, ou o
serviço). Dá para trocar por outro projeto daqui ou por um serviço dele. Assim, de um serviço remoto
dá para importar para um projeto daqui, e vice-versa.

**Passo 3, o quê.** Duas listas com caixas de marcar:

- **Variáveis**: a chave e o valor (o texto, ou "secret: NOME" quando ela aponta para um secret);
- **Secrets**: só os nomes. O valor nunca aparece.

Cada linha diz se já existe no destino ("já existe aqui, com outro valor" / "igual"). Marcar uma
variável que aponta para um secret marca o secret junto, porque a variável sem ele não funciona no
deploy.

**Passo 4, se já existir.** Uma escolha só para o lote: **manter o que já está aqui** (padrão) ou
**substituir**. Substituir pede confirmação, como toda ação destrutiva, e avisa que quem usa a chave
só recebe o valor novo no próximo deploy. No fim, o resumo: o que veio, o que ficou como estava e o
que falhou, com o motivo.

O botão também entra na **webui**, nos mesmos três lugares (convenção do projeto: toda feature de
interface vai para os dois clientes).

## Como funciona por baixo

Dois comandos novos no daemon, no mesmo estilo do `RemoteLinkPlan`/`RemoteLinkSet` (prévia, depois
aplicar):

- **`RemoteEnvImportPlan { source, destination }`**: o daemon B pergunta ao A (com o token que já
  está cadastrado na Rede) as variáveis e os nomes dos secrets da origem, compara com o destino e
  devolve as duas listas já com o "já existe aqui". É o que preenche o passo 3.
- **`RemoteEnvImport { source, destination, variables, secrets, on_exists }`**: aplica. As variáveis
  são gravadas no destino; os secrets vão pelo caminho que já existe (`RemoteSecretCopy`): o A sela o
  valor para a chave pública do B, o B abre e grava, e as duas impressões digitais são conferidas.
  **O valor de um secret não passa pelo app nem pela internet em claro.**

`source` e `destination` são `{ servidor, projeto, serviço opcional }`, o mesmo formato
(`RemoteSecretLocation`) que o `RemoteSecretCopy` já usa.

Por que o trabalho fica no daemon e não no app: assim a webui e um agente (MCP) fazem a mesma coisa
com uma chamada só, e a regra de conflito fica num lugar só.

## Decisões que tomei e que você pode mudar

1. **Conflito padrão = manter.** Importar nunca troca um valor em uso sem você pedir.
2. **Variável que aponta para secret traz o secret junto** (marcado, mas dá para desmarcar).
3. **Variáveis comuns vão com o valor em texto**, porque já são texto no servidor de origem
   (qualquer um com acesso a ele as vê). Se uma delas guardar uma senha, o certo é ela virar secret
   lá; o assistente não adivinha.
4. **Não traz** domínios, volumes, nem nada fora variáveis e secrets. Para o serviço inteiro continua
   o "Exportar para cá".
5. **Ambientes** (homolog etc.) e **jobs** ficam de fora desta primeira versão. O destino é projeto
   ou serviço.

## Atualizar um servidor em produção

Só **comandos novos**; nenhum formato gravado muda, nada de migração. Um servidor que não usar a
importação não vê diferença.

O servidor de **origem** (o A) não precisa ser atualizado para servir de fonte: os comandos que o B
chama nele já existem desde a v0.1.143 (`ProjectList`, `ServiceGet`, `SecretList`,
`SecretSealedExport`). Um A mais antigo que a v0.1.143 não tem o `SecretSealedExport`: as variáveis
vêm, e cada secret volta com erro dizendo para atualizar o A.

Voltar de versão é seguro: o que foi importado são variáveis e secrets comuns, que a versão anterior
lê normalmente.

## Testes

- Daemon: a prévia e o import com dois daemons de teste na mesma máquina (A e B, o A cadastrado na
  Rede do B): projeto→projeto, serviço→serviço, serviço→projeto; conflito com manter e com
  substituir; variável que aponta para secret; A sem o secret pedido.
- GUI: testes do assistente (passos, marcações, conflito) e captura na bancada.
- webui: o mesmo roteiro pelo navegador da bancada.

## O que entra e o que fica para depois

**Entra:** os dois comandos, o assistente na GUI e na webui nos três lugares, testes, notas.
**Depois:** destino em ambiente ou job; importar de vários serviços de uma vez; renomear a chave
durante a importação.

## Como ficou (2026-12-21)

Entrou o que estava em "Entra". Três ajustes, decididos durante a entrega autônoma (escolhi o caminho
mais simples, sem mudar nada do que já existe):

1. **O assistente abre dentro da aba, não num diálogo por cima.** O botão está nas abas Variáveis e
   Secrets das Propriedades do projeto, que já são um diálogo; abrir outro por cima esconderia a
   lista que a importação muda. Então o painel abre no lugar do botão, e a lista logo abaixo se
   atualiza quando a importação termina (dá para ver a variável nova aparecer). Na aba Ambiente do
   serviço é igual.
2. **Os quatro passos viraram três telas:** "de onde e para onde" juntos (são só selects), "o quê"
   com a escolha manter/substituir no fim da lista, e o resumo. A ordem e as regras são as do plano.
3. **O projeto hospedeiro da Infra do servidor de origem não aparece na lista** de projetos de lá
   (a árvore da Rede também o esconde).

Detalhes que valem saber:

- A variável que aponta para um secret que não existe no destino (e que não foi trazido junto)
  **falha sozinha**, com o motivo; as outras entram. Num serviço, o secret pode estar no serviço ou
  no projeto daqui.
- Na prévia, os secrets de um serviço de origem são os **do serviço** e os **do projeto** que as
  variáveis dele usam; cada um vai para o mesmo nível no destino (do serviço → do serviço; do
  projeto → escopo do destino). Ver `features/remote_network/env_import.rs`.
- O comando é Operator para agentes (como o `RemoteServiceSecretsCopy`); a prévia é Observer.

O que foi verificado:

- daemon: teste com **dois daemons de verdade** (`importa_variaveis_e_secrets_de_projeto_e_de_servico`):
  prévia (igual/diferente/ausente), variável sem o secret falha sozinha, com o secret entra e o valor
  chega selado, substituir troca, serviço → serviço com o secret do serviço no escopo do serviço,
  origem que não é da Rede recusada;
- GUI: testes do módulo e do ViewModel (prévia, marcar a variável marca o secret, manter por padrão,
  substituir cancelado não manda nada, confirmado manda `Replace`) e **captura na bancada**: o
  daemon de teste cadastrado como servidor dele mesmo, importação de "loja" para "blog", a variável e
  o secret entraram;
- webui: conferida pelo código (mesmos comandos, mesmas regras, `node --check`), **sem** abrir num
  navegador.

## Atualização v0.1.147: partir da origem (2026-12-21)

**O pedido do dono:** o botão acima só existia no destino (Propriedades do projeto, aba do serviço). Quem
está navegando pela pasta **Rede** e vê o serviço ou projeto de outro servidor não tinha por onde
importar dali. Agora o gesto também parte da **origem**.

**Como ficou** (GUI e webui, nenhuma mudança no daemon: são os mesmos `RemoteEnvImportPlan` e
`RemoteEnvImport`):

- **Projeto de outro servidor** (Rede → servidor → projeto): botão **"Importar variáveis e secrets
  para…"** no alto da pasta. **Serviço de outro servidor:** cartão "Variáveis e secrets" com o mesmo botão.
- O painel mostra a origem já dada ("servidor › projeto › serviço") e pede só **para onde** (um projeto
  daqui e, se quiser, um serviço dele). Depois é igual ao assistente de antes: prévia com as caixas de
  marcar (variável que usa secret marca o secret), manter/substituir (substituir pede confirmação) e o
  resumo.
- Na webui, o painel fica na tela Rede, em qualquer projeto ou serviço aberto, e fecha sozinho ao trocar
  de projeto/serviço.
- O botão antigo (no destino) continua onde estava.
- **Escolha que tomei:** a pessoa escolhe o destino **antes** de marcar o que trazer, porque a prévia
  precisa do destino para dizer "já existe aqui". Marcar as chaves já na origem e só depois o destino
  exigiria buscar a lista da origem sem a comparação; deixei como está.

**O agente (MCP) faz tudo isso:** não há comando novo. A ferramenta `rpc` aceita `RemoteEnvImportPlan`
(Observer) e `RemoteEnvImport` (Operator); o `status` devolve o `server_time` do `DaemonStatus`; a pausa da
fila persiste. O manual do agente (`api/agent/manual.md`) agora cita o `server_time`, a pausa persistente e
a parada graciosa, e traz um exemplo de importação. Verificado pelo `/mcp` de um daemon de teste.

**Correção junto:** o menu de botão direito no fundo de uma pasta de sistema (Rustploy, Rede…) abria com
um separador sozinho no topo (o grupo "Novo/Colar" vem vazio ali). O separador só aparece se houver item
acima.

**Atualizar um servidor em produção:** sem mudança de dados nem de protocolo; só UI e texto do manual.
Seguro.

## Atualização v0.1.148: a importação sai das abas e vira Propriedades + Arquivo → Importar (2026-12-21)

**O pedido do dono:** o botão dentro das abas Variáveis/Secrets (destino) e o que pus na pasta/painel da
Rede (v0.1.147) não agradaram. Dois lugares, com cara de Explorador:

1. **Propriedades de um projeto ou serviço de outro servidor** (Rede → … → botão direito → Propriedades, ou
   Arquivo → Propriedades): um diálogo parecido com o de um projeto daqui, com as abas **Geral** (resumo),
   **Variáveis** e **Secrets**, só leitura, cada item com caixa de marcar e o botão **"Importar variáveis e
   secrets para…"**. O valor de um secret nunca aparece (só o nome). O botão abre o assistente já com a
   origem e o que foi marcado, no passo "Para onde".
2. **Arquivo → "Importar de outro servidor…"** (Explorador): abre o assistente do começo, em quatro passos
   com indicador no alto: **De onde** (servidor da Rede, projeto, serviço opcional) → **Para onde** (projeto
   daqui, serviço opcional) → **O quê** (variáveis e secrets, com "já existe aqui" e a escolha manter /
   substituir; variável que usa secret marca o secret junto) → **Resumo**.

**Webui:** não tem menu Arquivo; o equivalente é o botão **"Importar de outro servidor…"** no cabeçalho da
tela Rede (abre o assistente em modal) e, ao abrir um projeto ou serviço de outro servidor, a lista de
variáveis e secrets com caixas e o botão "Importar variáveis e secrets para…".

**Saíram** os botões antigos (abas do destino, pasta do projeto remoto, cartão do serviço remoto): o
assistente é um só, nos dois lugares acima. Nenhum comando mudou (`RemoteEnvImportPlan` e `RemoteEnvImport`).

**Junto, a Infra de outro servidor na Rede** (pergunta do dono): o projeto hospedeiro da Infra de lá
(marcado `infra_host`, ou o antigo que só tem itens da Infra) **não aparece mais como projeto** e vira a
pasta de sistema **Infra**, com as categorias, só leitura (nome, produto, estado); com qualquer serviço comum
dentro, o projeto continua à vista. Isso precisou liberar o `InfraList` (só leitura, sem valores) na
lista do `RemoteRpc`: **o servidor que aponta para os outros precisa ser 0.1.110+** para ver a pasta; o de
origem não precisa mudar.

**Atualizar um servidor em produção:** sem formato gravado novo; só UI, a lista permitida do `RemoteRpc`
(mais permissiva em uma leitura) e o texto do manual do agente. Seguro; voltar de versão também.
