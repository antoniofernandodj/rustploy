# Índice: daemon: registry embutido e provedores git

> Gerado por `make index`; não editar à mão. Sem números de linha:
> `grep -n "nome" <dir><arquivo>` dá a linha. Cada item: `nome(params) — doc`.
> Rust: métodos indentados sob `impl Tipo`; `struct`/`enum` listam campos/variantes;
> `impl A, B for T` = impls de traits comuns (métodos omitidos).

## rustploy-daemon/crates/daemon/src/features/git_providers/

### gitea.rs — Minimal Gitea API client: OAuth2 token exchange/refresh plus the few REST endpoints the UI needs…
struct OAuthTokens { access_token, refresh_token } — Tokens returned by the OAuth token endpoint.
struct TokenResponse { access_token, refresh_token }
struct UserResponse { login, avatar_url }
struct RepoResponse { id, full_name, clone_url, default_branch, private }
struct BranchResponse { name }
fn client() -> Result<reqwest::Client>
fn base(base_url) -> &str
fn exchange_code(base_url, client_id, client_secret, code, redirect_uri) -> Result<OAuthTokens> — Exchanges an authorization `code` for access/refresh tokens.
fn refresh(base_url, client_id, client_secret, refresh_token) -> Result<OAuthTokens> — Refreshes an expired access token.
fn current_user(base_url, token) -> Result<GitAccount> — Returns the authenticated account.
fn list_repos(base_url, token) -> Result<Vec<GitRepo>> — Lists repositories accessible to the token, paginating until exhausted.
fn list_branches(base_url, token, repo_full_name) -> Result<Vec<GitBranch>> — Lists branches of `owner/repo`.
struct OAuthAppItem { id, name, redirect_uris, client_id }
fn ensure_redirect_uri(base_url, token, client_id, redirect_uri) -> Result<()> — Garante que `redirect_uri` está cadastrada no app OAuth2 identificado por `client_id`.
fn error_for_status(resp) -> Result<reqwest::Response> — Turns a non-2xx response into an error carrying the body for diagnostics.

### github.rs — Minimal GitHub API client: OAuth2 token exchange/refresh plus the few REST endpoints the UI needs…
struct OAuthTokens { access_token, refresh_token } — Tokens returned by the OAuth token endpoint.
struct TokenResponse { access_token, refresh_token, error, error_description } — Token endpoint reply.
struct UserResponse { login, avatar_url }
struct RepoResponse { id, full_name, clone_url, default_branch, private }
struct BranchResponse { name }
fn client() -> Result<reqwest::Client>
fn trim(base_url) -> &str
fn is_dotcom(base_url) -> bool — True when `base_url` points at github.com (the public host) rather than a GitHub Enterprise Server…
fn web_base(base_url) -> String — Web host, where the OAuth authorize/token endpoints live.
fn api_base(base_url) -> String — REST API host.
fn authorize_url(base_url, client_id_enc, redirect_uri_enc, state_enc) -> String — Builds the authorization URL the client opens in a browser.
fn exchange_code(base_url, client_id, client_secret, code, redirect_uri) -> Result<OAuthTokens> — Exchanges an authorization `code` for an access token.
fn refresh(base_url, client_id, client_secret, refresh_token) -> Result<OAuthTokens> — Refreshes an expired access token (only meaningful when expiring OAuth tokens are enabled; standard…
fn tokens_or_error(t) -> Result<OAuthTokens>
fn current_user(base_url, token) -> Result<GitAccount> — Returns the authenticated account.
fn list_repos(base_url, token) -> Result<Vec<GitRepo>> — Lists repositories accessible to the token, paginating until exhausted.
fn list_branches(base_url, token, repo_full_name) -> Result<Vec<GitBranch>> — Lists branches of `owner/repo`.
fn ensure_redirect_uri(_base_url, _token, _client_id, _redirect_uri) -> Result<()> — GitHub OAuth App callback URLs cannot be edited via the API (unlike Gitea), so there is nothing to…
fn get(url, token) -> Result<reqwest::Response> — GET with the standard GitHub headers.
fn error_for_status(resp) -> Result<reqwest::Response> — Turns a non-2xx response into an error carrying the body for diagnostics.

### mod.rs — Clients for hosted Git providers.
fn kind_of(p) -> GitProviderKind — Reads a stored provider's kind, defaulting to Gitea for forward-compat with rows written before a…
struct OAuthTokens { access_token, refresh_token } — OAuth tokens, unified across providers.
fn current_user(kind, base_url, token) -> Result<GitAccount>
fn list_repos(kind, base_url, token) -> Result<Vec<GitRepo>>
fn list_branches(kind, base_url, token, repo_full_name) -> Result<Vec<GitBranch>>
fn exchange_code(kind, base_url, client_id, client_secret, code, redirect_uri) -> Result<OAuthTokens>
fn ensure_redirect_uri(kind, base_url, token, client_id, redirect_uri) -> Result<()> — Ensures `redirect_uri` is registered on the provider's OAuth app when the provider supports it…
fn authorize_url(kind, base_url, client_id_enc, redirect_uri_enc, state_enc) -> String — Builds the browser authorization URL.
fn callback_path_segment(kind) -> &'static str — Path segment of the OAuth callback for a provider kind — `gitea` or `github`.
fn usable_token(secrets, p) -> Result<String> — Decrypts the access token (OAuth) or PAT a provider authenticates with.
fn https_authority(url) -> Option<(String, u16)> — Host e porta de uma URL `https://` (sem usuário/senha, em minúsculas, porta 443 por padrão).
fn without_userinfo(url) -> String — A URL sem usuário/senha embutidos: uma URL digitada como `https://user:token@host/…` não pode sair…
fn provider_authority(p) -> Option<(String, u16)> — O endereço (host e porta) a que a credencial deste provider pertence: o do `base_url`, e…
fn credential_matches_url(p, url) -> bool — A credencial deste provider pode ser enviada a `url`? Só se o host (e a porta) forem os do próprio…
fn usable_token_for_url(secrets, p, url) -> Result<String> — [`usable_token`], mas só se `url` for do provider (ver [`credential_matches_url`]).
fn refresh_access_token(db, secrets, p) -> Option<String> — Attempts to refresh an expired OAuth access token, persisting the new pair.
(4 testes)

### repo_monitor.rs — Conferência periódica dos repositórios em uso: grava o ID de quem ainda está só por URL, acompanha…
const TICK — Quanto demora, no máximo, para um serviço novo ou editado ser conferido.
const UNSETTLED_EVERY — Quem não está confirmado é conferido mais vezes, para o aviso sumir logo depois do conserto.
struct Entry { origin, row, due }
struct RepoMonitor { entries, wake } — O último resultado de cada origem Git.
impl RepoMonitor
  fn run(db, secrets)
  fn recheck_unsettled() — Uma conta foi conectada, ou alguém pediu a conferência: o que não estava confirmado é consultado de…
  fn rows(db) -> Vec<GitRepoRef> — O que as telas mostram.
  fn is_due(owner, origin) -> bool
  fn pass(db, secrets) — Confere o que venceu, uma origem por vez (ver `check_all`).
  fn settle(db, owner, origin, row) — Grava o que é seguro gravar e guarda o resultado.
const FIRST_DELAY, HEALTHY_EVERY

### repo_monitor_tests.rs
fn db_with(url, repo_id) -> Arc<Db>
fn edit(db, url, repo_id)
fn row(status, health, full_name) -> GitRepoRef
fn settle(monitor, db, row)
fn stored(db) -> (String, Option<String>)
const URL
testes: grava_o_id_so_quando_o_nome_confere, acompanha_o_rename_de_quem_ja_tem_id, aviso_some_quando_a_origem_muda_e_volta_a_ser_conferido, provedor_fora_do_ar_nao_apaga_o_que_se_sabia, github_de_verdade_uma_passada_grava_o_id

### repo_ref.rs — Referência forte a um repositório: o **ID** no provedor, e não o nome.
enum RepoOwner { Service, Job } — Quem guarda a referência.
struct RepoOrigin { url, repo_id, provider_id, credentials, project_id } — O que se sabe da origem Git na hora de resolver.
impl RepoOrigin
  fn of_service(source, project_id) -> Self
  fn of_job(source, project_id) -> Self
struct ResolvedUrl { url, notice } — A URL a clonar agora e, se houver, o que contar no log.
struct Found { id, full_name }
enum Lookup { Found, NotFound, Unauthorized, Unavailable }
struct RepoApi { kind, api_base, token } — A API do provedor que hospeda uma URL, com a credencial da própria origem (ou anônima).
impl RepoApi
  fn by_id(id) -> Lookup
  fn by_name(full_name) -> Lookup
  fn get(url) -> Lookup
fn quota_is_over(response) -> bool
fn is_segment(segment) -> bool
fn is_full_name(name) -> bool
fn full_name_of(url) -> Option<String> — `dono/nome` de uma URL `https://`: os dois últimos segmentos (um Gitea pode viver num subcaminho).
fn split_url(url) -> Option<(String, String, &'static str)> — `(prefixo até a última barra antes do dono, dono/nome, sufixo)`.
fn with_full_name(url, full_name) -> Option<String> — A mesma URL com o nome atual.
fn current_url(url, full_name) -> String — A URL a gravar para um repositório que hoje se chama `full_name`: a mesma, se o nome não mudou.
struct Access { api, provider } — O que ficou descoberto ao montar a API de uma origem.
fn access_for(db, secrets, origin) -> Option<Access> — A API que hospeda `origin.url`.
fn api_base(kind, base_url) -> String
impl Access
  fn refresh(db, secrets) -> bool — Renova o token OAuth vencido.
  fn by_id(db, secrets, id) -> Lookup
  fn by_name(db, secrets, name) -> Lookup
fn decide(url, id, by_id, by_name) -> Result<ResolvedUrl> — O que fazer com um clone, dadas as respostas do provedor.
fn resolve_for_clone(db, secrets, owner, origin) -> Result<ResolvedUrl> — A URL a clonar.
fn adopt_in_background(db, secrets, owner, origin) — Grava o ID de uma origem que **acabou de ser escolhida** (serviço/job criado, ou URL trocada).
fn origins(db) -> Vec<(RepoOwner, String, RepoOrigin)> — Todas as origens Git do servidor (serviços e jobs), com o rótulo `projeto/nome`.
struct Inspection { status, health, found, detail } — O que a consulta de uma origem revelou.
fn same_name(url, full_name) -> bool — A URL gravada já diz `full_name`?
fn describe(stored, url, lookup, by_name, conclusive) -> Inspection — Traduz as respostas do provedor.
struct LookupCache(HashMap<(String, Option<String>, String), Lookup>) — Respostas já obtidas nesta rodada: dez serviços do mesmo repositório custam uma consulta.
impl LookupCache
  fn get(db, secrets, access, wanted) -> Lookup
enum Wanted { Id, Name }
fn is_conclusive(access, origin) -> bool — A recusa do provedor vale para o clone? Não quando o clone usa uma credencial que a consulta não…
fn inspect(db, secrets, origin, cache) -> Inspection — Consulta a situação de uma origem.
fn to_row(owner, name, origin, seen) -> GitRepoRef
fn check_all(db, secrets) -> Vec<GitRepoRef> — A situação de cada origem Git, consultada agora.
fn pin_reviewed(db, secrets, pins) -> Vec<(GitRepoPin, Result<()>)> — Grava os IDs que a pessoa conferiu.
fn pin_one(db, secrets, known, pin) -> Result<()>
fn update_name(db, secrets, owner, origin, id) -> Result<()> — Atualiza a URL gravada de uma origem que já é por ID, se o repositório mudou de nome.
fn store_name(db, owner, origin, full_name) -> Result<bool> — Grava o nome atual de uma origem por ID.
fn sync_names(db, provider, repos) — O provedor acabou de listar os repositórios da conta: quem já é por ID e mudou de nome tem a URL…
fn sync_named(db, secrets, provider, full_name) — Alguém leu `full_name` no provedor: confere pelo ID se as origens que usam esse nome continuam nele.
fn is_former_address(db, secrets, stored, incoming) -> bool — A URL que chega num salvamento é só um **nome antigo** do repositório já gravado por ID (o…
const LOOKUP_TIMEOUT

### repo_ref_tests.rs
fn found(id, name) -> Lookup
fn fake(routes) -> (String, Arc<Mutex<Vec<String>>>) — Provedor de mentira: caminho → (status, corpo).
fn api(base, kind) -> RepoApi
fn db_with(url, repo_id) -> Arc<Db>
fn stored(db) -> Vec<(String, Option<String>)>
fn conta() -> StoredProvider
const URL
testes: separa_e_troca_o_nome_na_url, usuario_e_senha_nao_saem_na_listagem, decide_o_que_clonar, regravar_mantem_ou_descarta_o_id, fonte_antiga_abre_e_nao_ganha_campo, le_as_respostas_do_provedor, grava_a_referencia_sem_atropelar_uma_edicao, cliente_antigo_nao_apaga_o_id, sem_id_o_clone_e_o_de_sempre, listagem_e_gravacao_do_que_nao_tem_suporte, listar_repositorios_atualiza_os_nomes, situacao_na_listagem, so_avisa_quando_o_deploy_vai_mesmo_falhar, recusa_so_vale_com_a_credencial_do_clone, mesmo_repositorio_custa_uma_consulta, github_de_verdade_acompanha_o_nome, github_de_verdade_acha_o_repositorio_pelo_id

## rustploy-daemon/crates/daemon/src/features/registry/

### auth.rs — Basic auth do registry OCI embutido — checada em TODA rota (inclusive `GET /v2/`), sem bypass mesmo…
enum Scope { Pull, Push } — Nível de acesso exigido por uma rota — `Push` satisfaz também exigência de `Pull` (um token de…
fn scope_satisfies(token_scope, required) -> bool
fn check(req, db, required) -> Result<(), RegistryError> — Verifica `Authorization: Basic <base64(user:pass)>` contra os tokens cadastrados.

### error.rs — Envelope de erro da OCI Distribution Spec: `{"errors":[{"code","message","detail"}]}`, sempre com o…
type RegistryBody = BoxBody<Bytes, Infallible> — Body unificado das respostas do registry — mesmo padrão de `ApiBody` em `api/http/mod.rs`.
enum RegistryError { NameInvalid, NameUnknown, BlobUnknown, BlobUploadUnknown, BlobUploadInvalid, DigestInvalid, ManifestUnknown, ManifestInvalid, ManifestBlobUnknown, Unauthorized, Internal }
impl RegistryError
  fn code() -> &'static str
  fn status() -> StatusCode
  fn message() -> String
  fn into_response() -> Response<RegistryBody>
impl From<anyhow::Error>, From<std::io::Error>, From<sqlx::Error> for RegistryError

### gc.rs — Garbage collection do registry: libera do disco o que nenhuma tag alcança.
const UPLOAD_TTL — Idade mínima de um arquivo órfão em `uploads/` para o GC apagar — folga generosa para uploads…
struct GcResult { blobs_removed, bytes_freed }
fn run(db, storage) -> anyhow::Result<GcResult>
(3 testes)

### http.rs — Rotas HTTP da OCI Distribution API v2 — dispatch manual (hyper cru não tem router)…
fn run(db, storage, port) — Bind (loopback only); retorna em caso de falha (log + listener desabilitado, daemon continua)…
fn serve(listener, db, storage) — Loop de accept, separado de `run` para os testes de integração poderem bindar em `127.0.0.1:0` e…
fn route(req, db, storage) -> Response<RegistryBody>
fn dispatch(path, query, method, req, db, storage)
fn ping()
fn catalog(db)
fn tags_list(db, repo_name)
fn blob(method, storage, repo_name, digest)
fn blob_body(file) -> RegistryBody — Stream do arquivo em frames de 64KB — nunca bufferiza um blob inteiro em memória (camadas de imagem…
fn blob_upload(method, req, db, storage, repo_name, uuid, query)
fn start_or_monolithic_upload(req, db, storage, repo_name, query)
fn patch_upload(req, storage, repo_name, uuid)
fn put_upload(req, storage, db, repo_name, uuid, query)
fn delete_upload(storage, uuid)
fn storage_err(e) -> RegistryError
fn upload_accepted_response(repo_name, uuid, written) -> Response<RegistryBody>
fn created_blob_response(repo_name, digest_hex) -> Response<RegistryBody>
fn manifest(method, req, db, storage, repo_name, reference)
fn resolve_manifest_digest(db, repo_id, reference) -> Result<String, RegistryError>
fn get_manifest(db, storage, repo_name, reference, head_only)
fn put_manifest(req, db, storage, repo_name, reference) — `PUT /v2/<repo>/manifests/<ref>`: valida que os blobs referenciados existem e grava o manifest e a…
fn extract_refs(value) -> Result<Vec<String>, RegistryError> — Extrai os digests referenciados por um manifest: `manifests[].digest` para um index/manifest-list…
fn delete_manifest_route(db, repo_name, reference)
fn collect_body(req) -> Result<Bytes, RegistryError>
fn empty_body() -> RegistryBody
fn json_response(status, value)
fn query_param(query, key) -> Option<String> — Extrai `key` da query string, com percent-decoding (mesmo esquema de…
fn percent_decode(s) -> String
(8 testes)

### internal_token.rs — Token interno usado pelo próprio deploy executor pra puxar imagens do registry embutido, sem ação…
fn ensure(db) -> Result<Arc<str>>

### mod.rs — Registry Docker OCI Distribution API v2 embutido — push/pull, GC e Basic auth por token.

### name.rs — Validação de `<name>`, `<reference>` (tag) e `<digest>` da OCI Distribution Spec — implementada…
fn is_valid_name(name) -> bool — Valida `<name>` contra a gramática OCI distribution-spec.
fn is_alnum(b) -> bool
fn is_valid_component(c) -> bool
fn is_valid_tag(tag) -> bool — Valida `<reference>` quando não é um digest — regex da spec: `[a-zA-Z0-9_][a-zA-Z0-9._-]{0,127}`…
fn parse_digest(s) -> Option<&str> — Extrai os 64 hex lowercase de `sha256:<hex>`.
(4 testes)

### push_deploy.rs — Push-to-deploy: cada tag publicada no registry embutido redeploya os serviços que apontam para ela…
fn repo_and_tag(image, is_embedded) -> Option<(String, String)> — Repo e tag de uma referência de imagem do registry embutido, sem o host: de…
fn embedded_domain(db) -> Option<String> — O domínio público do registry: o configurado em `[registry]`, ou o gravado pela UI…
fn tags_in_use(services, port, domain) — Pares `(repo, tag)` do registry embutido que algum serviço de fonte `Registry` usa, com ou sem…
fn services_to_redeploy(services, push, port, domain) -> Vec<&'a Service> — Os serviços que devem redeployar com este push: opt-in ligado, fonte `Registry` apontando para o…
fn run(state, rx) — Consome os pushes até o canal fechar: publica o evento para os clientes e dispara o deploy dos…
(3 testes)

### retention.rs — Retenção de tags do registry embutido: antes de cada GC, apaga as tags mais antigas de cada…
fn load(db) -> RegistryRetentionConfig — A política gravada; ausente ou ilegível vale o padrão (desligada).
fn save(db, config) -> Result<()>
fn tags_to_delete(tags, in_use, keep_last) -> Vec<String> — Quais tags de **um** repositório saem.
fn apply(db, config, in_use) -> Result<usize> — Aplica a política a todos os repositórios.
fn apply_configured(db) -> Result<usize> — O que o job diário e o botão de GC chamam antes do GC: lê a política e, se estiver ligada, levanta…
(6 testes)

### storage.rs — CAS (content-addressable store) do registry: blobs em disco, sessões de upload em memória com hash…
struct BlobInfo { digest, size }
enum StorageError { UnknownUpload, DigestMismatch, Io }
struct UploadSession { file, tmp_path, hasher, written }
struct RegistryStorage { root, uploads, commit_lock, pushes } — Blob store content-addressable + registro de sessões de upload em voo.
struct PushedTag { repo, tag, digest } — Uma tag que acabou de ser gravada por um `PUT /v2/<repo>/manifests/<tag>`.
impl RegistryStorage
  fn new(root) -> std::io::Result<Self>
  fn subscribe_pushes() — Passa a receber cada tag publicada.
  fn notify_push(repo, tag, digest_hex) — Avisa o assinante (se houver) de uma tag nova.
  fn lock_commit() -> tokio::sync::MutexGuard<'_, ()> — Ver `commit_lock`.
  fn digest_path(digest_hex) -> PathBuf
  fn blob_exists(digest_hex) -> bool
  fn open_blob(digest_hex) -> std::io::Result<tokio::fs::File>
  fn blob_len(digest_hex) -> std::io::Result<u64>
  fn start_upload() -> std::io::Result<String> — Inicia uma sessão de upload; retorna o ID (ULID) usado na URL (`Docker-Upload-UUID` /…
  fn write_chunk(id, data) -> Result<u64, StorageError> — Append de um chunk; retorna o total de bytes já escritos (para o header `Range…
  fn finalize_upload(id, expected_digest_hex) -> Result<BlobInfo, StorageError> — Finaliza: confere digest, fsync, rename atômico para o CAS.
  fn cancel_upload(id) -> Result<(), StorageError>
  fn write_blob_direct(data) -> Result<BlobInfo, StorageError> — Escreve um blob a partir de bytes já em memória, sem sessão de upload — usado pelo `PUT` de…
  fn read_blob(digest_hex) -> std::io::Result<Vec<u8>> — Lê um blob inteiro em memória — usado para servir manifests (pequenos, já têm teto de 4 MiB no PUT)…
  fn sweep_orphan_files(live) -> std::io::Result<(u64, u64)> — Sweep do GC: remove do CAS todo arquivo cujo nome (digest) não está em `live` — cobre blobs órfãos…
  fn clean_stale_uploads(max_age) -> std::io::Result<(u64, u64)> — Remove de `uploads/` arquivos órfãos: sem sessão ativa no mapa (sobra de restart do daemon — as…
impl std::fmt::Display, std::error::Error for StorageError
(5 testes)
