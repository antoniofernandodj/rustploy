# Plano: Rede entre servidores Rustploy

> **Status (2026-12-20):** etapas 1 a 5 da §11 **implementadas** no daemon, na webui e na GUI
> (branch `claude/elegant-johnson-5d2d56`); etapas 6 e 7 **não começaram**. O que entrou, o que
> mudou em relação à proposta e o que ficou de fora está na §0, logo abaixo.
> **Escopo:** daemon, GUI, webui, protocolo e índice. O nome curto da feature é
> **rede de servidores**; o vínculo entre dois serviços em hosts diferentes é um
> **remote link**.

## 0. Estado da entrega (2026-12-20)

**Entrou (etapas 1–5):**

- **Registro remoto** — `remotes.yml` no estado do daemon (só existe com algum servidor), token
  cifrado com `age` (`api_token_enc`; a auditoria de texto claro acusa um token em claro),
  `RemoteServerList/Save/Delete/Test`. Cadastrar testa antes de gravar, tenta `https` e cai para
  `http`, e recusa servidor repetido e o próprio endereço. Renomear não usa a rede.
- **Leitura remota** — `RemoteRpc{remote_server_id, command}` com allowlist exaustiva
  (`features/remote_network/allowlist.rs`): leitura, `ProjectCreate`, `ServiceCreate`,
  `ServiceUpdate`, `ServiceImport`, `ServiceExport` **sem valores**, `SecretGenerate` e os
  deploys. Apagar, revelar e restaurar ficam fora. A política exige do chamador o nível do
  comando interno.
- **Transferência de secret** — `SecretsPublicKey`, `SecretSealedExport` (proibido ao agente),
  `SecretSealedSet` (auditados) e o orquestrador `RemoteSecretCopy`, que confere as impressões
  digitais das duas pontas. O valor nunca passa por cliente.
- **Remote link** — `ServiceSpec.remote_links`, `RemoteLinkPlan` (prévia com os endereços
  possíveis e os avisos), `RemoteLinkSet`/`RemoteLinkDelete`. O deploy materializa
  `<PREFIXO>_URL/_HOST/_PORT/_API_KEY` sem falar com o remoto. Um `ServiceUpdate` que omite
  `remote_links` os mantém.
- **Ações remotas** — "Deployar lá", "Exportar para cá" (o pacote sem valores vai para a tela
  de importar e os secrets que o serviço usa vêm selados para o projeto daqui, por
  `RemoteServiceSecretsCopy`) e "Conectar a serviço local", nos dois clientes.
- **UI** — webui: menu **Rede**, Settings → **Servidores**, janela "Conectar serviço remoto" e o
  painel "Usa em outros servidores" na aba Advanced. GUI: pasta **Rede** na raiz do Explorador
  (servidor → projeto → serviço, buscados ao abrir o servidor), painel só leitura do serviço
  remoto, Settings → **Servidores** e o formulário de remote link na aba Avançado. i18n en/pt-BR.
- **Agente** — o manual (que vai nas `instructions` do MCP) e o `deploy_guide` têm as receitas
  "suba Y aqui e Z no outro servidor" e "dois apps, um em cada servidor, com senha
  compartilhada" (um servidor gera, o outro recebe a cópia selada, os dois leem da variável).
- **Testes** — dois daemons reais em `127.0.0.1` cobrem cadastro, token errado, queda para
  http, leitura remota, bloqueio de `SecretReveal`, cópia nos dois sentidos com impressões
  iguais, remote link e as variáveis no deploy, YAML sem nada em claro, remoção e os secrets do
  "Exportar para cá" (o do serviço antes do do projeto, conflito avisado, idempotente). GUI: árvore
  da Rede com dados passados pelo JSON, textos do remote link e telas que estabilizam.

**Mudou em relação à proposta:**

- O "wizard" virou um formulário de uma página (servidor → projeto → serviço → endereço →
  variáveis → prévia), na janela da webui e na aba Avançado da GUI.
- A GUI não abre uma janela própria para o remote link: "Conectar a serviço local" leva à aba
  Avançado do serviço daqui com o remoto já escolhido.
- No "Exportar para cá" os secrets caem no escopo do **projeto** daqui (o serviço ainda não
  existe quando a cópia roda); o serviço importado os enxerga pela ordem serviço → projeto. Um
  que já exista com outro valor não é trocado: vira aviso.

**Ficou de fora:**

- **Etapa 6** — importar o projeto inteiro em ordem de dependência.
- **Etapa 7** — telemetria, diagnóstico offline mais rico e permissões finas por servidor.
- Logs e SSE remotos: o status do deploy remoto se vê abrindo o servidor de novo.
- Os testes headless da webui não rodaram no ambiente da entrega (o proxy bloqueia o CDN do
  Alpine); a webui foi conferida com `node --check` e pelos testes do daemon.


## 1. Objetivo

Transformar a lista de servidores em uma "pasta de rede" dentro do gerenciador
de projetos. A partir do Rustploy-1, a pessoa deve poder:

1. ver e abrir os daemons cujo token de conexão foi cadastrado;
2. navegar em projetos e serviços do Rustploy-2;
3. criar, importar e deployar serviços no servidor remoto;
4. vincular um serviço local a um serviço remoto;
5. copiar/generar chaves entre os dois backends **sem mostrar o valor** na GUI,
   webui, MCP, log, evento ou pacote YAML.

O caso de aceitação é o do texto: `servico-y` roda no Rustploy-1,
`servico-z` roda no Rustploy-2 e o serviço `y` recebe a chave de API de `z`
gerada e transferida pelo backend.

## 2. O que já existe e o que falta

Já existe a base necessária:

- token de conexão `base64(host:porta::token)` em
  `rustploy-daemon/crates/daemon/src/api/agent/access_key.rs`;
- servidores lembrados apenas no cliente, em
  `rustploy-gui/views/scripts/domain/saved_servers.luau`;
- API HTTP autenticada por Bearer e `Command`/`Response` versionáveis;
- export/import de serviço em `features/iac/service_export.rs` e
  `features/iac/service_import.rs`;
- geração de secret sem valor na resposta (`SecretGenerate`);
- deploy por serviço, por árvore de dependências e por projeto;
- estado de infra versionável em YAML, com secrets cifrados por `age`.

Falta:

- registro **no daemon** dos servidores remotos;
- cliente daemon → daemon;
- navegação remota na árvore do Explorador;
- transferência de secret entre daemons sem revelação;
- um `ServiceSpec.remote_links` que entregue URL/host/porta/chave ao container;
- orquestração "criar nos dois lados, copiar chave e deployar".

## 3. Modelo de dados

### 3.1 Servidor remoto registrado

Criar `RemoteServerInfra` no estado de infra, em `remotes.yml`:

```yaml
remotes:
  - id: rserver_...
    name: rustploy-2
    address: rustploy-2.example.com:9797
    scheme: https
    api_token_enc: ENC[age:...]
    daemon_version: 0.1.x
    secrets_public_key: age1...
    last_checked_at: ...
    last_status: reachable
    supports_remote_network: true
    created_at: ...
```

Regras:

- `address`, `name` e `scheme` podem ficar em texto claro; `api_token_enc` é
  cifrado com a identidade `age` do próprio daemon, como os secrets.
- Nunca devolver o token nem o token de conexão montado. A resposta mostra só
  `id`, `name`, `address`, `scheme`, status, versão, fingerprint e datas.
- O token salvo é o token da API do remoto. Se for importado de um token de
  conexão, ele é decodificado e só o token da API é cifrado.
- O mesmo endereço não pode aparecer duas vezes. Renomear não troca `id`.
- O estado entra no Git Sync, mas o valor cifrado permanece cifrado e passa pela
  auditoria de valores em claro.

### 3.2 Remote link no serviço

Estender `ServiceSpec` com `remote_links: Vec<RemoteLink>`:

```rust
pub struct RemoteLink {
    pub remote_server_id: String,
    pub remote_project_id: String,
    pub remote_service_id: String,
    pub endpoint: RemoteEndpoint,
    pub env_prefix: String,
    pub env_names: BTreeMap<String, String>,
    pub secret_name: String,
    pub last_fingerprint: Option<String>,
}

pub enum RemoteEndpointKind {
    HttpsDomain,
    HttpsHostPort,
    PlainHostPort,
}
```

O endpoint é escolhido e salvo no link:

- preferir domínio HTTPS do serviço remoto;
- aceitar porta TCP do host com TLS;
- aceitar `http://host:porta` só quando a pessoa marcar que a rede entre os
  servidores é privada;
- `PlainHostPort` nasce desabilitado na UI e exige confirmação explícita.

Isto **não é rede overlay Docker**. Servidores diferentes não compartilham a
rede interna do Compose. O remote link é lógico: ele entrega ao container de
`y` o endereço alcançável de `z` mais a credencial necessária.

No deploy, o vínculo entrega, por padrão:

| Variável | Valor |
|---|---|
| `<PREFIXO>_URL` | endpoint HTTP(S) escolhido |
| `<PREFIXO>_HOST` | host do endpoint |
| `<PREFIXO>_PORT` | porta do endpoint |
| `<PREFIXO>_API_KEY` | referência ao secret local |

`env_names` permite trocar cada nome, com a mesma semântica dos links locais.
O valor do secret não entra na spec: o container recebe a referência e o daemon
resolve no deploy.

## 4. Protocolo

Novos comandos:

| Command | Para quê |
|---|---|
| `RemoteServerList` | listar remotos sem credencial |
| `RemoteServerSave` | cadastrar/atualizar token e nome |
| `RemoteServerDelete` | remover registro; não altera o servidor remoto |
| `RemoteServerTest` | conectar, ler versão/status e chave pública de secrets |
| `RemoteRpc` | executar um `Command` permitido no servidor remoto |
| `SecretsPublicKey` | chave pública `age` usada para envelope de secret |
| `SecretSealedExport` | abrir um secret no daemon de origem e devolver envelope cifrado para o destino |
| `SecretSealedSet` | receber envelope cifrado, abrir com a própria identidade e gravar como secret |
| `RemoteSecretCopy` | orquestrar origem → destino sem expor o valor |
| `RemoteLinkPlan` | mostrar endpoint, variáveis e destino do secret antes de gravar |
| `RemoteLinkSet` | gravar o remote link no serviço consumidor |

`RemoteRpc` deve receber `Box<Command>`, e não texto/arbitrário. Na primeira
etapa só passa num allowlist:

- leitura: `DaemonStatus`, `ProjectList`, `ServiceList`, `ServiceGet`,
  `ServiceExportPlan`, `ServiceConnectionInfo`, `IngressRoutes`,
  `DeployHistory`, `SecretList`;
- criação/alteração: `ProjectCreate`, `ServiceCreate`, `ServiceUpdate`,
  `ServiceImport`, `SecretGenerate`, `DeployStart`,
  `DeployWithDependencies`, `ProjectDeploy`;
- troca de chave pública: `SecretsPublicKey`.

Ficam **sempre fora** do `RemoteRpc`, mesmo em versão avançada:

`SecretReveal`, `SecretSealedExport`, restauração/backup destrutivo,
`ServiceDelete`, `ProjectDelete`, `ServiceDataImport`, `ServiceBackupRestore`,
`ServerRecover*`, `RecoveryKeyGenerate`, atualização do daemon, limpeza global
e comandos de registry que emitem token.

A política de visitante do local deve examinar o `Command` interno do
`RemoteRpc`; um observador local não vira admin remoto por acidente.

## 5. Transferência de secret sem revelação

Não copiar com `SecretReveal` na GUI nem com o valor em corpo visível. O fluxo é
por envelope `age`, na ordem:

1. O destino expõe `SecretsPublicKey` (chave pública da identidade que já
   cifra os secrets dele).
2. Se a chave não existe na origem, o backend usa `SecretGenerate` lá. A
   resposta continua trazendo só nome/fingerprint.
3. A origem recebe `SecretSealedExport` com a chave pública do **destino**. Ela
   decifra o secret internamente, cifra o valor para o destino e devolve apenas
   o envelope `ENC[age:...]`.
4. O destino recebe `SecretSealedSet`, decifra o envelope com a própria
   identidade e grava pelo caminho normal de secret, incluindo recipient de
   recuperação quando existir.
5. As duas respostas mostram apenas `name`, `created`, `length` e
   `fingerprint`. O `fingerprint` de 8 hex permite conferir que os dois valores
   são iguais sem mostrar o valor.

`RemoteSecretCopy` é o único comando de alto nível que a GUI, a webui e um
agente devem chamar. Os comandos de envelope são internos e proibidos ao agente;
especialmente `SecretSealedExport` não pode aceitar chave pública de destinatário
escolhida por agente.

Regras adicionais:

- nenhum valor em log, trace, evento, toast, build log, snapshot ou auditoria;
- envelope não é persistido e não entra em retry automático;
- idempotência por `on_exists`: `Fail` é padrão; `Keep` apenas confirma
  fingerprint; `Replace` exige confirmação na UI;
- se destino e origem forem daemon antigo sem suporte, o wizard falha antes de
  criar qualquer serviço ou deploy.

## 6. Experiência de UI

A feature precisa existir nos dois clientes: GUI e webui.

### 6.1 Configuração

Nova aba `Settings → Servers`, não apenas a lista local do login:

- campo único para colar o token de conexão;
- nome opcional, inferido do hostname;
- botão "Testar";
- lista com status, versão, endereço e data da última verificação;
- botão remover, com confirmação;
- opção para importar os servidores lembrados do cliente como registro do
  daemon, um por um.

Nomes de store/handler seguem o padrão descritivo:
`remote_server_name`, `remote_server_access_key`, `remote_server_status`,
`remote_server_test_error`, `remote_server_delete_pending_id`.

### 6.2 Pasta de rede

No Explorador/gerenciador de projetos, criar a raiz virtual:

```text
rp://network
├── rustploy-2
│   ├── projeto-a
│   │   ├── api
│   │   └── worker
│   └── projeto-b
└── rustploy-3
```

Comportamento:

- a raiz "Rede" fica ao lado do servidor local;
- o servidor local continua o nó raiz normal `rp://`;
- entrar num servidor remoto carrega os projetos sob demanda;
- abrir um serviço remoto mostra uma visão só-leitura primeiro;
- ações destrutivas remotas não entram na primeira entrega;
- "Exportar para cá", "Deployar lá" e "Conectar a serviço local" são ações
  explícitas, sempre com prévia/dry-run;
- offline mostra o estado em cache e bloqueia deploy/import.

Na GUI, o cliente HTTP continua apontando para o servidor local: a navegação
remota usa `RemoteRpc`. Assim o app não precisa manter sessões paralelas nem
expor o token remoto à camada de UI.

### 6.3 Wizard de remote link

Novo wizard "Conectar serviço remoto":

1. escolher serviço local consumidor;
2. escolher servidor, projeto e serviço remoto;
3. escolher endpoint: domínio HTTPS, porta TCP com TLS ou porta privada
   confirmada;
4. escolher secret de origem ou pedir geração;
5. escolher escopo e nome do secret no destino;
6. mapear os nomes de variáveis entregues;
7. mostrar prévia: origem, destino, fingerprint, endpoint e variáveis;
8. copiar secret, gravar `remote_link` e oferecer deploy dos dois serviços.

Para o exemplo:

- secret remoto: `SERVICE_Z_API_KEY`;
- secret local: `SERVICE_Z_API_KEY`;
- endpoint: `https://rustploy-2.example.com`;
- serviço `y` recebe `SERVICE_Z_URL` e `SERVICE_Z_API_KEY`;
- deploy de `z` primeiro, depois `y`;
- o agente só vê ids, fingerprints e resultado do healthcheck.

### 6.4 Ações e busy

- todo botão que chama o daemon fica ocupado até o primeiro toast/resposta;
- `RemoteSecretCopy` mostra estado por passos: gerar → exportar envelope →
  gravar → conferir fingerprint;
- falha em qualquer passo não cria link nem dispara deploy;
- testes de endpoint não substituem healthcheck do deploy.

## 7. Importação e controle remoto

Primeira entrega:

- importar um serviço remoto para um projeto local, reusando o bundle atual;
- domínios não são trazidos por padrão;
- portas do host são realocadas;
- dados/volumes não são copiados;
- secrets referenciados passam por `RemoteSecretCopy` só se a pessoa escolher
  copiar;
- provider Git do pacote é remapeado para provider existente no destino.

Segunda entrega:

- criar projeto remoto pelo servidor local;
- criar/importar serviço remoto;
- deploy remoto com histórico e status por polling;
- importar projeto inteiro, em ordem de dependência, sem copiar dados.

Logs remotos e SSE remoto podem ficar para depois. A primeira versão consulta
deploy/history e mostra o resultado; não duplica stream por servidor.

## 8. Backend

### 8.1 Novo módulo

Criar `features/remote_network/` com:

- `registry.rs` — CRUD e teste do servidor remoto;
- `client.rs` — cliente HTTPS/HTTP para `POST /api/rpc` e `GET /api/version`;
- `allowlist.rs` — comandos que podem atravessar;
- `secret_transfer.rs` — envelopes e orquestração;
- `links.rs` — resolução de endpoint e materialização de envs;
- `orchestration.rs` — criar/importar/deployar em dois daemons.

Usar `reqwest` com `rustls-tls`, já presente, sem logging de Authorization nem
corpo sensível. Timeout e limite de corpo por chamada. Sem fallback silencioso
de HTTPS para HTTP: o esquema salvo manda.

### 8.2 Estado e auditoria

- adicionar `remotes` ao snapshot de infra e ao índice;
- cada `RemoteServerSave/Test/Copy` registra evento auditável sem valor;
- guardar `last_status` e erro curto, mas não corpo de resposta completo;
- nunca colocar token de conexão ou envelope em `daemon_settings` legível.

### 8.3 Redação

Estender `api/agent/redigir.rs` para:

- nunca retornar `api_token`, `access_key`, `connection_token` ou envelope;
- respostas de `RemoteRpc` passarem pela mesma redação das respostas locais;
- teste garantir que `SecretValue` nunca aparece em `RemoteRpc` de allowlist.

## 9. Migração e compatibilidade

- novo arquivo `remotes.yml` não pode quebrar YAML antigo: campo ausente vira
  lista vazia;
- `ServiceSpec.remote_links` ausente vira `vec![]` na leitura;
- daemon antigo sem `SecretsPublicKey` é marcado como não suportado no teste;
- versão mínima do par deve ser checada antes de transferir secret;
- command legado não é aceito dentro de `RemoteRpc`: o payload usa o nome atual.

## 10. Testes

Rust:

- codec e normalização do token de conexão;
- `remotes.yml` com token cifrado e sem valor em claro;
- allowlist e política de visitante;
- redação das respostas `Remote*`;
- `SecretSealedExport` → `SecretSealedSet` com fingerprints iguais;
- falha quando destino usa chave pública errada;
- materialização de `SERVICE_Z_URL`, `SERVICE_Z_HOST`, `SERVICE_Z_PORT` e
  `SERVICE_Z_API_KEY`;
- endpoint offline não reescreve link e falha com erro claro.

Integração:

- dois daemons em `127.0.0.1` com portas diferentes;
- criar projeto/serviço nos dois;
- gerar secret remoto e copiar para local;
- conferir que valor não aparece em nenhum log/corpo capturado;
- deploy remoto e local;
- chamada HTTP do serviço local autenticando com o secret no serviço remoto.

GUI:

- `luau-lsp analyze` em todos os arquivos novos/editados;
- `cargo test` no `rustploy-gui`;
- `tests/columns.rs`, `tests/layers.rs`, `tests/locales.rs` e manifest;
- texto novo em `en.json` e `pt-BR.json`;
- sem sigla e com prefixo de tela nos campos.

Webui:

- `cargo test -p rustploy web_ui`;
- paridade das telas Settings → Servers, pasta Rede e wizard;
- busy em todos os botões que fazem requisição;
- catálogos `en.js` e `pt-BR.js`.

Depois de criar símbolos novos:

```bash
make index
```

`docs/indice/` entra no mesmo commit.

## 11. Ordem de implementação

1. **Registro remoto** — estado, comandos Settings e teste de conexão.
2. **Leitura remota** — `RemoteRpc` só-leitura e pasta Rede navegável.
3. **Transferência de secret** — chave pública, envelopes, fingerprints,
   auditoria e redação.
4. **Remote link** — endpoint, envs, prévia e gravação no `ServiceSpec`.
5. **Ações remotas** — criar/importar/deployar serviço no remoto.
6. **Projeto completo** — importar projeto em ordem de dependência.
7. **Polimento** — telemetria, diagnóstico offline, permissões e documentação.

## 12. Decisões fechadas para começar

- o cadastro de servidores fica no **daemon**, não só no login do app;
- o token remoto é cifrado e nunca volta à UI;
- o segredo viaja como envelope `age`, não como texto claro;
- a UI chama `RemoteSecretCopy`, não os comandos de envelope;
- a comunicação entre serviços usa endpoint HTTP(S)/porta alcançável, não overlay;
- nenhuma ação destrutiva remota entra na primeira entrega;
- GUI e webui recebem a mesma feature.

## Apêndice: o pedido original

> tive um certo problema, q era oq, precisei subir dois apps, um em cada servidor rustploy, e comunicar eles via rede. para isso, um precisava de uma chave de api do outro. mas fazer isso manualmente era monotono e trabalhoso, envolvia localizar o secret correto, copiar, cadastrar no outro servidor, apontar as env vars para os serviços adequados e deployar
>
> para uma solução disso eu pensei numa solução. o sistema na gui deve ter agora no gerenciador de projetos uma parte dedicada à rede, como é hoje no windows ou linux, onde tem a pasta de rede no explorador de arquivos / meu computador. ao entrar nessa pasta deve ser possivel ver todos os servidores cujo token de conexão foi cadastrado na parte de configuração, em alguma seção existente ou nova.
>
> com esta nova possibilidade, o outro servidor pode ser completamente controlado a partir do servidor 1, deployado, ter projetos e serviços importados, pode ter suas chaves e evs importados de forma inclusive a resolver completamente o primeiro problema apresentado:
>
> através do servidor rustploy-1 suba uma o serviço-y no host alvo, suba o serviço-z no servidor rustploy-2 e
> comunique o rustploy-1/serviço-y com o rustploy-2/serviço-z através de uma chave de api gerada no backend
>
> e com este mesmo prompt um agente deveria ser capaz de entender que deveria configurar um service 1 no server 1, depois configurar um service 2 em um server 2 e depois copiar as chaves geradas automaticamente a partir de comando de backend no server 1 para o server 2 sem nem ver as senhas
