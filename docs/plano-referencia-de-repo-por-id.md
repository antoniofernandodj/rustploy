# Plano: referenciar repositórios Git por ID

**Status (2026-12-22):** etapas 1 e 2 entregues na v0.1.149; a conferência automática e a etapa 3 (indicação e aviso
nas telas), na v0.1.150. Falta a atualização automática do próprio rustploy (etapa 4).

**Ordem em cada servidor:** atualizar o daemon e esperar alguns minutos: ele grava os IDs sozinho. Antes de renomear,
confirme com `sudo rustploy-cli repos check` que tudo está "por ID". **O repositório `rustploy` ainda não pode ser
renomeado.**

## O problema, em linguagem simples

Hoje um serviço guarda só o endereço do repositório (`https://github.com/dono/nome.git`). Isso é
como guardar o nome de uma pessoa em vez do documento dela: funciona até ela trocar de nome.

Depois de um rename, o GitHub redireciona o endereço antigo para o novo, e o deploy continua
funcionando. O risco aparece quando alguém cria **outro** repositório com o nome antigo: o
redirecionamento acaba, e o daemon passa a publicar o código errado sem dar erro.

O ID do repositório não muda em rename nem em transferência de dono, e um repositório novo nunca
recebe o ID de outro.

## A ideia central

O `git clone` só aceita endereço, não existe clone por ID. Então o ID não substitui a URL: ele passa
a ser a **identidade**, e a URL vira um valor derivado dele.

Antes de cada clone:

1. Perguntar ao provedor: "qual é o endereço atual do repositório de ID X?"
2. Se mudou, gravar o endereço novo no serviço e registrar a troca no log do deploy.
3. Clonar desse endereço.

- GitHub: `GET /repositories/{id}`. Conferido em 2026-12-22 com um repositório público. O GitHub não
  a destaca na documentação, mas é o destino que a própria API usa ao redirecionar um rename.
- Gitea: `GET /api/v1/repositories/{id}`. A conferir contra um Gitea real.

O nome também é conferido, e a URL atualizada, sempre que o daemon lê o repositório por outro motivo: ao
listar os repositórios de uma conta, ao listar branches e no `repos fix`. A URL nunca é removida: o clone
precisa dela, e ela é o plano B quando a API do provedor está fora do ar.

Um formulário aberto antes do rename ainda traz a URL antiga. Ao salvar, o daemon pergunta ao provedor se o
nome recebido leva ao mesmo ID; se leva, mantém a URL nova e o ID em vez de desfazer a atualização.

## O que é gravado

Um campo novo e opcional, `repo_id`, em `GitSource` (serviços) e `JobGitSource` (jobs). É texto, porque o
Luau da GUI só tem ponto flutuante, e some do YAML quando vazio: atualizar o daemon não muda a infra gravada.

**Por que junto da URL, e não numa tabela separada:** a infra em YAML é a fonte da verdade e vai para
o backup em git. Com o ID nela, um servidor reconstruído já volta com a referência forte.

O ID só vale dentro de um provedor, então é sempre interpretado junto do host da URL.

## Como não quebrar a produção

- **Sem `repo_id`, nada muda.** O clone segue exatamente o caminho de hoje.
- **Atualizar o daemon não dispara deploy** nem toca em container que está rodando.
- **App antigo não apaga o ID.** Ele devolve o serviço sem o campo que não conhece. O daemon mantém o
  ID gravado se a URL for a mesma, e o descarta e resolve de novo se a URL mudou. A trava atual de
  campos omitidos (`omitted_spec_fields`) só olha o primeiro nível do spec, então não cobre este caso:
  a regra precisa ser escrita.
- **Rollback de release** mantém o ID atual quando a URL é a mesma, como já se faz com a descrição.
- **`repo_id` fica fora do diff de releases**, para o preenchimento não parecer mudança do usuário.

### Quando a consulta por ID falha

| Resposta | O que fazer | Por quê |
|---|---|---|
| Rede, 5xx, limite de consultas (60/h por IP sem conta), 401 | Clonar pela URL gravada, com aviso no log | Uma falha passageira da API não pode impedir um deploy que hoje funciona |
| 404 | Consultar a URL gravada. Se ela responder com **outro** ID, parar o deploy; senão, seguir pela URL com aviso | Outro ID no mesmo nome é o caso perigoso. Um 404 sozinho pode ser só falta de acesso do token |

O deploy parado não derruba a versão que está no ar.

## Migração do que já está em produção

Na v0.1.149, só um comando que a pessoa roda. Desde a v0.1.150 o caso sem dúvida é automático (próxima seção), e o
comando fica para diagnóstico, para corrigir na hora e para o caso que pede uma pessoa:

- `rustploy-cli repos check`: não grava nada; lista `serviço/job → dono/nome → ID` e o que ficaria só por URL.
- `rustploy-cli repos fix`: grava os IDs da lista conferida e atualiza a URL de quem já é por ID e foi
  renomeado, depois da confirmação.

O comando fala com o daemon **pela API**, com o daemon no ar: escrever no YAML da infra por fora correria
contra o lock do daemon. **Nenhum serviço é parado:** a URL só é lida na hora do clone, e o container em
execução não depende dela. Se um deploy já estiver em andamento, ele termina com a URL que leu.

**Limite importante:** a migração confia que o nome atual ainda aponta para o repositório certo. Se
um nome já tiver sido reocupado, ela gravaria o ID errado. Por isso:

- **não renomear nenhum repositório antes de a migração terminar**;
- a lista do `repos check` precisa ser conferida antes do `repos fix`.

Serviço ou job **novo**, ou com a URL trocada, ganha o ID sozinho ao ser salvo: a pessoa acabou de escolher o
endereço.

Para apontar um serviço para outro repositório editando o **YAML** à mão, troque a `url` e apague o `repo_id`:
na edição direta do arquivo, o ID vence. Pelas telas e pela API ele é descartado sozinho.

Ficam por URL, sem ID: SSH, `file://` e hosts que não são GitHub nem um Gitea conectado.
Repositório com credencial manual (sem conta conectada) usa o próprio token na consulta; repositório
público do GitHub usa consulta anônima, limitada a 60 por hora por IP.

## Conferência automática (v0.1.150)

**Por quê:** pedir que alguém rode um comando em cada servidor deixa metade deles para trás. E um serviço pode perder
o acesso ao repositório (token trocado, repositório movido) sem ninguém saber até o próximo deploy falhar.

O daemon confere todos os repositórios meio minuto depois de subir e, depois disso, **uma vez por dia**
(`features/git_providers/repo_monitor.rs`). Serviço novo ou editado é conferido em até um minuto. O que não está
confirmado (sem acesso, só por URL, provedor fora do ar) é conferido de hora em hora, e na hora quando uma conta Git é
conectada ou alguém roda o `repos check`.

| O que o provedor responde | O que o daemon faz |
|---|---|
| Sem ID gravado, e o nome é exatamente o gravado | grava o ID |
| Com ID gravado, e o nome mudou | atualiza a URL |
| Sem ID gravado, e o nome **redireciona** | só avisa (atenção): não há ID anterior que prove que é o certo |
| 404, credencial recusada, ou o nome é de outro repositório | avisa: o próximo deploy vai falhar |
| Sem rede, erro 5xx, cota esgotada | nada: mantém o que já sabia |

- **Só acusa quando a consulta usou a mesma credencial do clone.** Com usuário e senha dentro da URL, ou um secret
  num Gitea (que pode ser senha, e não token), o 404 não prova nada e não vira aviso.
- **Risco aceito:** se um nome antigo já tiver sido ocupado por outro repositório antes da primeira conferência, o ID
  gravado é o do ocupante. Não piora nada: sem ID, o deploy já clonaria esse mesmo repositório.
- **Cota:** serviços do mesmo repositório com a mesma credencial custam uma consulta só.
- **Nada disso faz deploy, para ou reinicia serviço.** Gravar o ID muda o YAML da infra e, com a sincronização com o
  Git ligada, gera um commit.
- O resultado fica só em memória. As telas o recebem na seção `repo_refs` do snapshot, e a API, no `GitRepoRefList`
  (campo `health`).
- **Nas telas:** selo "repositório inacessível" ou "conferir repositório" no serviço e no job, com o motivo;
  "por ID / só por URL" nos detalhes do serviço; uma notificação na GUI e uma faixa no topo da webui.

Sem opção para desligar: o daemon já consulta o provedor a cada deploy.

## Atualizar um servidor em produção

**v0.1.150:** quem tem repositório só por URL ganha o ID sozinho. Nada muda em nomes de container, rede, volume, stack
ou domínio, e nenhum deploy é disparado. A 0.1.111 abre a infra gravada pela nova sem perder nada, porque o formato é
o mesmo; para a 0.1.110 vale o que está abaixo.

**v0.1.149:**


- **Conferido pelo MCP em 2026-12-22, só leitura:** os três servidores estão no daemon 0.1.110. Chiquitos tem 7
  serviços com fonte Git e Itemize, 25, todos com URL `https://github.com/…`, nenhum por SSH; o servidor de
  desenvolvimento não tem nenhum. A fonte Git dos **jobs** não aparece no índice e não foi conferida: o
  `repos check` a mostra.
- **Por que é segura:** atualizar não regrava nada. O ID só entra com o `repos fix`, ou sozinho num serviço criado
  ou com a URL trocada depois. Nada muda em nomes de container, rede, volume ou stack, e nenhum deploy é disparado.
  Por isso o teste de atualização não incluiu containers nem volumes com dados: ele partiu do daemon 0.1.110
  publicado, com serviços e job Git, e os arquivos da infra ficaram idênticos depois da troca.
- **Voltar de versão:** a versão anterior abre a infra com o `repo_id` e o ignora. Se ela regravar a infra, os IDs
  se perdem; a URL fica, e basta rodar o `repos fix` de novo depois de atualizar.

## Etapas

1. **Daemon: resolver e usar o ID.** `repo_id` nos dois modelos; `id` no `GitRepo`; consulta por ID e
   por nome em `features/git_providers/{github,gitea}.rs`; uma função única de resolução usada nos
   três pontos que clonam: `features/deploy/executor/source.rs`, `features/jobs/source.rs` e
   `features/maintenance/service_warm.rs`. As regras de preservação entram em
   `features/services/update.rs` e no equivalente dos jobs.
2. **Migração:** `rustploy-cli repos check` e `repos fix`, e o comando correspondente na API.
3. **Telas (GUI e webui).** Mostrar se a referência é por ID ou só por URL. Feita na v0.1.150.
4. **O próprio rustploy.** A atualização automática também usa nome fixo, no daemon (`[update] repo`) e
   no app (`updater.rs`). Trocar pelo ID, inclusive na conferência do endereço de download em
   `update-core`. O repositório `rustploy` só pode ser renomeado depois que todos os servidores e apps
   tiverem essa versão.

Fora de escopo: o remoto do sync de estado (`state_git`) continua por URL.

## Testes

- Spec antigo, sem o campo, carrega e clona como antes.
- `ServiceUpdate` sem `repo_id`: mesma URL mantém; URL diferente descarta.
- Servidor HTTP falso: nome mudou, 404, 404 com outro ID no nome antigo, 500 e limite de consultas.
- Atualização com dados reais: subir a versão atual, criar serviços e jobs, trocar pela nova e conferir
  que nenhum container reiniciou e que os IDs foram gravados.
- Downgrade: a versão anterior precisa abrir a infra com o campo a mais.
- Rename real num repositório descartável, seguido da criação de outro com o nome antigo: o deploy
  precisa continuar pegando o repositório original.
