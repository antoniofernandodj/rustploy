# Entrega v0.1.143: Explorador, área de trabalho e rede de servidores

> **Status (2026-12-20): publicado na v0.1.143.** Daemon `rustploy` 0.1.105, app `rustploy-gui` 0.2.0,
> glacier-ui 0.191.0. Docs do site **não** entram nesta entrega (o dono vai fazer as capturas
> depois). Merge da branch `claude/explorador-etapa-1-179728929726800` na `main` nos três repos.

## O que é esta entrega

Desde a v0.1.142 (2026-12-14) juntaram-se na `main` três frentes que nunca saíram numa release:

1. **Rede de servidores** (`docs/plano-rede-entre-servidores.md`, etapas 1–5): um daemon guarda os
   tokens de outros rustploy, lê e cria coisas neles, copia secrets selados de um para o outro e liga
   um serviço daqui a um serviço de lá (remote link). Daemon, webui e GUI.
2. **Explorador de projetos e área de trabalho** (planos `docs/plano-explorador.md` e `next2`): a GUI
   ganha o explorador em árvore com abas, seleção múltipla, menus, arrastar item da Infra para dar
   acesso, e a área de trabalho em grade. É a versão 0.2.0 do app. **Só na GUI**: a webui continua
   com o painel antigo (ver "O que fica para depois").
3. **Correções desta rodada**:
   - "Infra" virou nome reservado: nenhum projeto passa a se chamar assim (criar ou renomear), e o
     projeto hospedeiro da Infra não aparece nas listas da GUI;
   - "em uso" de um item da Infra conta só quem usa de fato (vínculo, dependência, recurso entregue,
     variável ou endereço citado), não todo serviço no ar de um projeto com acesso;
   - diálogos do motor (confirmar, perguntar) com o visual do Explorador; Esc cancela; clique
     direito não atravessa um diálogo;
   - o Explorador lembra a vista de cada pasta, a barra de ferramentas, a de status e a largura da
     árvore.

## Atualizar um servidor em produção

**Resumo: a atualização é segura e não pede nenhuma ação manual.** Nada que localiza dados muda
de nome, nenhum campo gravado muda de significado, e o formato só cresce.

### O que muda para quem já tem dados

- **Formato do estado.** `ServiceSpec.remote_links` é campo novo com `serde(default)` e
  `skip_serializing_if` (some do YAML quando vazio). `remotes.yml` é um arquivo novo que só existe
  quando a pessoa cadastra um servidor. Nenhuma migração no boot; nenhuma tabela nova no SQLite.
- **Protocolo.** Só comandos novos (`RemoteServer*`, `RemoteRpc`, `Secret*Sealed*`, `RemoteLink*`,
  `RemoteServiceSecretsCopy`). Nenhum comando ou campo foi removido ou renomeado: os clientes da
  versão anterior continuam funcionando contra o daemon novo.
- **Regra do nome "Infra".** Recusa apenas **passar** a se chamar "Infra" (criar ou renomear). Um
  projeto que **já** tem esse nome continua editável, seja o hospedeiro (`infra_host`) ou não. O
  `InfraCreate` cria o hospedeiro direto no banco e não passa pela regra.
- **"Em uso".** A regra nova é mais permissiva que a antiga (só deixa de recusar casos em que
  ninguém usa o item): não bloqueia nada que antes funcionava.

### O que foi conferido nos servidores (MCP, só leitura, 2026-12-20)

`ProjectList` em `rustploy-chiquitos`, `rustploy-itemize` e `rustploy` (dev Itemize):

| Servidor | Projeto com o nome reservado | `infra_host` | Efeito da versão nova |
|---|---|---|---|
| Chiquitos | `Infra` ("Hospeda os itens da seção Infra") | **false** | continua listado e editável como hoje |
| Itemize | `infra` (pg-central) | true | some das listas da GUI; os itens seguem na seção Infra |
| dev Itemize | `Infra` | true | idem |

O caso do Chiquitos (hospedeiro criado sem a marca) foi o que pegou um defeito antes da
publicação: a primeira versão da regra recusava **qualquer** `ProjectUpdate` com o nome "Infra" num
projeto sem a marca, então trocar a descrição daquele projeto passaria a falhar. Corrigido (só recusa
mudar **para** o nome) e coberto por teste (`infra_e_nome_reservado_ao_criar_e_ao_renomear`).

### Teste de atualização com dados

Daemon isolado na versão publicada anterior (0.1.104, do `.deb` da v0.1.142) com um projeto com
serviço, volume com arquivo gravado, secret e job; parado; o binário novo sobe no mesmo `db_path`.
Resultado registrado nas notas da versão em `docs/release.md`.

### Voltar de versão

A 0.1.104 lê o estado deixado pela 0.1.105. Ela ignora `remote_links` e `remotes.yml`; se regravar
o YAML de um serviço, os remote links dele se perdem (recriar depois de voltar). Nada mais se perde.

## Decisões tomadas sem o dono (conservadoras)

- **Projeto antigo chamado "Infra" que não é o hospedeiro** (o do Chiquitos): continua visível e
  editável. Escondê-lo ou marcá-lo como hospedeiro seria mexer em dado de produção sem pedido.
- **Docs do site** ficam para depois, por pedido do dono.
- **Webui sem o Explorador**: a paridade é um trabalho grande, vai num plano próprio.

## O que fica para depois

- Explorador e área de trabalho na webui (plano de paridade a escrever).
- Etapas 6 e 7 da rede de servidores; logs e SSE remotos.
- Páginas do site (pt e en) com capturas do Explorador, da área de trabalho e da rede de servidores.
