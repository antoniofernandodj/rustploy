# Plano: completar a migração da rustploy-gui para ViewModel

**Status:** implementado (2026-12-08, app 0.1.125). O que continua no `ctx` está listado abaixo, por decisão.

> **Nota (2026-12-13):** desde a v0.1.136 o app não usa mais o `ctx` global — o estado mora em `app_store` e
> nos ViewModels (ver `docs/plano-mvvm-por-area.md`, "Entrega v0.1.136", e a seção Luau do `AGENTS.md`). As
> menções ao `ctx` abaixo descrevem o código da época deste plano.

Migrado e conferido na tela (digitado, enviado e lido no que o daemon recebeu): Migrar, ambientes (criar e
destruir), retenção do registry, bancos compartilhados (criar e editar), adotar volume, política de backup,
Settings → Web Server, Sync, Recuperar e Chave de recuperação, adicionar consumidor.
Migrado e coberto só por teste, sem clique: exportar dados, dar acesso na Infra, adicionar dependência e job
de pré-deploy (os dois últimos usam o mesmo componente do consumidor).

Na 0.1.122, conferidos na tela: novo serviço (aplicação, compose, banco, broker, storage), formulário de job
(janela "Novo job" e aba General do job), painel de vínculos e o provider da aba General (Git conferido com
clique; conta conectada, registry e zip só por teste).

Na 0.1.123, conferidos na tela: adicionar variável e secret (projeto, serviço e job), login, editor Compose,
editor de rotas do Ingress, importação de serviço e variáveis de template. Sem clique: "inserir volume existente"
no Compose, "esquecer" no login e, na General, conta conectada, registry e zip.

Duas armadilhas novas: com `on_toggle`/`on_change` o motor **não** grava o valor (o comando grava); e num
componente dentro de `each` os `vm.props` podem vir vazios nos comandos (guardar no estado no `init`). O Enter só
enviava formulários com `form_control`: corrigido no glacier-ui 0.182.3 (afetava a v0.1.132).

**Na 0.1.124** o restante passou para ViewModel: janelas isoladas, buscas e filtros, cabeçalhos
(nome/descrição), editores `.env`, nome de secret, destino do movimento, variáveis do job novo e volume do
Compose. Quando o valor é publicado pelo app, o ViewModel recebe como prop e usa `reset_on`.

**Na 0.1.125** os seletores restantes também passaram: servidor salvo no login, conta e repositório Git,
repositório e tag do registry (e o comando de atualização manual, só de leitura). Os valores iniciais vão na
semente da aba General, calculados antes de o formulário abrir.

**O que continua no `ctx`:** o texto da janela de log (o motor acrescenta linhas direto numa chave) e o estado de
abrir o menu lateral. Nenhum é campo de formulário.

Armadilha nova: componente com campo editável dentro de `each (key = …)` cuja chave é o próprio valor editado é
recriado ao gravar, e o cursor volta ao início. Não usar o valor editável como chave.

O glacier-ui 0.182 ganhou `component(scope = parent)`: um filho usa o ViewModel de quem o usa. Vale por
nível (cada intermediário precisa dele).

Continua o F4/F5 de [`plano-tipagem-viewmodel-sintaxe.md`](plano-tipagem-viewmodel-sintaxe.md).

## O problema

A GUI tem dois jeitos de fazer formulário. No antigo, o que se digita mora em chaves globais do `ctx` e
a lógica em handlers grandes (`handlers/services.luau` tem milhares de linhas). No novo, o ViewModel, o
formulário guarda o próprio estado. Só 9 arquivos usam o novo; cerca de 40 ainda têm campos no antigo.

## O que já quebrou campos (e a defesa contra cada caso)

| O que aconteceu | Onde se corrigiu | Defesa neste plano |
|---|---|---|
| `toggle`/`checkbox` ligados sem `on_toggle` não gravavam | glacier-ui 0.177.0 | clicar de verdade e conferir o que chegou ao daemon |
| Campo de senha, `select`, `radio` e `slider` sem `on_change` não gravavam | glacier-ui 0.181.1 | digitar e escolher de verdade, não `vm:set` |
| `:value = @expr` num input aparecia vazio | app 0.1.108 | em campo editável só `::value`; para exibir, `text` |
| `::value = @linha.campo` dentro de `each` vira chave literal | revertido | não migrar linhas dinâmicas antes do motor suportar |
| `select(::options = @prop)` abre **vazio** (bancos do projeto, montar volume e "usar secret") | app 0.1.120 | lista do `select` lida direto do `ctx`; o `check-gui` falha se for `prop` |
| Literal sem aspas (`kind = consumer`) não chega em `vm.props` e o botão não faz nada | app 0.1.121 | literal que o ViewModel lê vai entre aspas ou vira comando próprio; clicar |
| Estado `description` vazou para o atributo `description` do `field` e o texto se repetia sob cada campo | app, antes de publicar | nome de estado específico (`summary`, `new_name`) |
| Botão de aba num filho sem `scope = parent` não chamava o comando | app, antes de publicar | `scope = parent` em todo nível; clicar |
| Erro de campo nunca aparecia (`error_prefix`) | app 0.1.67 | conferir o erro na captura |

**Regra:** um formulário só conta como migrado depois de, num Xvfb com daemon isolado, ter sido digitado,
enviado e o valor conferido no que o daemon recebeu. `vm:set` em teste não passa pelo widget.

## Lotes (um commit por tela)

1. **Isoladas** (poucos campos, sem dividir chave com outra tela): Migrar; token do registry; novo projeto;
   exportar serviço; ambientes do projeto; retenção do registry; volumes.
2. **Settings:** Web Server, Git Sync, Recuperar, Chave de recuperação, Atualizações; login. Chave de
   recuperação lê valores do formulário do Git Sync: migrar as duas juntas.
3. **Abas do serviço:** Dados, Bancos, resto do Avançado, Jobs.
4. **Aba General** (git, Gitea, registry, zip, compose): as sub-abas dividem a porta e o `general_save`;
   migram juntas, num ViewModel pai.
5. **Janelas grandes:** novo serviço/wizard, novo job, `job_config`.
6. **Dependem do motor** (`::value` por item de `each`): rotas do Ingress e secrets. Exigem versão nova do
   glacier-ui, publicada antes.
7. **Dependem de decisão de desenho:** env do projeto e do serviço (o `stream.luau` reescreve o texto a cada
   snapshot). Escolha conservadora: continuam no `ctx` até haver comunicação entre ViewModels.

Telas só de leitura não ganham ViewModel. Sessão, navegação, seleção e dados de snapshot ficam no `ctx`.

## Pendência no motor

O glacier-ui deveria resolver `::options` ligado a uma `prop` (o `tabbar` com `::items` já funciona). Enquanto
não resolver, a lista de um `select` é lida do `ctx`. A correção no motor não entrou aqui porque mexe no
caminho mais quente da avaliação e a bateria do glacier-ui não roda nesta máquina.

## Atualizar um servidor em produção

Só o app desktop muda. Daemon, protocolo, dados gravados e webui são os mesmos: os servidores não precisam
ser atualizados, e voltar à versão anterior do app é seguro. A webui não muda porque o comportamento é o
mesmo.
