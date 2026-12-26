# TODO

Lista corrida de pendências — coisas identificadas mas não feitas ainda,
de qualquer assunto. Sem cabeçalho de status por item (isso é para
`docs/plano-*.md`); aqui é só riscar/apagar quando resolver.

Ordenada por valor (o mais valioso primeiro). Ao acrescentar um item, encaixe-o na posição certa em vez de
colar no fim.

**Revisão de 2026-11-25:** os itens já feitos saíram, junto com as verificações "falta ver em produção" que os
servidores provaram na prática desde então (Chiquitos, Itemize e Itemize dev rodam o daemon 0.1.82 com tudo no ar).
Os planos concluídos foram para `docs/arquivo/`; o que eles ainda tinham por fazer e fazia sentido entrou aqui.
Em `docs/` ficaram só os guias de referência e os planos que ainda não terminaram.

- [ ] **Notificações: ver num ambiente de verdade** (publicado na v0.1.155, `docs/plano-notificacoes-e-lembretes.md` §10): um
  e-mail com senha e TLS chegando a uma caixa real; a notificação nativa do desktop com o app na bandeja; a do navegador com
  a permissão aceita.
- [ ] **Várias réplicas: tirar a antiga do proxy antes de parar o container.** Em `rustploy-daemon`,
  `executor/staging.rs` para e remove a réplica antiga e só depois atualiza o ingress; um pedido nesse intervalo falha ou
  espera. A troca de uma réplica só (`promote.rs`) já faz na ordem certa. Visto em `docs/plano-mac-fixo-na-troca.md`.
- [ ] **Ver em produção a troca sem o domínio mudo** (daemon 0.1.119, `docs/plano-mac-fixo-na-troca.md`): atualizar o servidor
  onde foi medido, repetir a medição de um pedido por segundo durante um deploy do site e anotar a versão do netavark.
- [ ] **O instalador pergunta o domínio na primeira instalação**: pronto na branch `claude/wonderful-feynman-dzobjc` deste
  repositório. Falta provar numa VPS limpa com um domínio real (o certificado do Let's Encrypt só sai lá), atualizar a
  página "Instalação rápida" do site (pt e en) e só então levar para a `main`, de onde o `curl | sh` baixa. O commit já passou
  pela `main` e foi revertido na v0.1.155: para trazê-lo, **reverta a reversão** (um merge da branch não traz nada).
- [ ] **glacier-ui: `select` com texto sobreposto ao trocar de valor sozinho.** Com desenho por software (`tiny-skia`), o valor
  antigo fica por baixo do novo até o mouse passar. Visto em Configurações → E-mail → Segurança; o valor gravado está certo.
- [ ] **Atualização do próprio rustploy por ID** (`docs/plano-referencia-de-repo-por-id.md`, etapa 4): o updater e os
  instaladores ainda procuram a release pelo nome do repositório. Até lá, **não renomear o repositório `rustploy`**.
- [ ] **Provar a consulta de repositório por ID num Gitea de verdade** (`docs/plano-referencia-de-repo-por-id.md`):
  até hoje só foi testada contra o GitHub e um servidor falso.
- [ ] **GUI: o resto do `any` (handlers e apresentação) e o `rpc` cru.** `domain/` e ViewModels estão sem `any` desde
  2026-12-14 (`docs/plano-tipagem-viewmodel-sintaxe.md`, "Entrega de 2026-12-14"); a contagem por pasta só desce
  (`tools/luau-any.baseline`). Faltam `handlers` (103), `presentation` (125), `infra` (23) e `support` (13). Caminho:
  trocar `api:rpc`/`rpc_checked` por `api:fetch` (tipado pelo `types/protocol.luau`) em cada chamador e, em
  `presentation/types.luau`, os tipos escritos à mão pelos gerados; no fim, `rpc` devolver `unknown`.
- [ ] **GUI: dividir `handlers/shell/stream.luau` (1.001 linhas) e `handlers/jobs/job_env_core.luau` (687).** Meta do
  plano de tipagem: nenhum handler acima de 600 linhas. O `stream` aplica cada seção do snapshot num store; dá para
  separar por seção (serviços, runtime, jobs, estado do git).
- [ ] **GUI: medir uma tela grande com ViewModel no renderizador de software** (F4.3 do plano de tipagem): abrir o
  serviço com muitas variáveis no Xvfb contra um daemon de teste e comparar o tempo de quadro com o de antes.
- [ ] **Rebuild do serviço igual ao Deploy.** Em `rustploy-gui/views/service/service.vm.luau`,
  `service_rebuild` e `service_deploy` chamam o mesmo `Mod.start_deploy`: o item Rebuild do menu não força a
  reconstrução sem cache. Visto em 2026-12-14 ao consertar o botão principal do Deploy
  (`docs/plano-acao-de-widget-em-componente.md`).
- [ ] **Deploy que não confere a porta: serviço quebrado vai para Live em silêncio.** Visto no chiquitos em
  2026-12-14 (`docs/plano-ingress-tcp-nodelay.md`, "Fica para depois"): o uvicorn escutava na 8000, a porta TCP do
  serviço apontava para a 8080, e com healthcheck `None` o deploy foi para Live; cada conexão era fechada sem resposta
  e o erro só aparecia como `warn` no log do daemon. No `HealthcheckPolling`, mesmo com `None`, tentar um connect TCP
  na porta do container e falhar o deploy com "o container não escuta na porta N". Junto: as duas telas avisarem
  quando a `port` do serviço e o `container_port` de uma porta TCP divergirem (trocar a `port` não muda o `tcp_ports`).
- [ ] **Podman e Docker no mesmo servidor: nenhum contêiner sai para a internet.** Visto no itemize-ms em 2026-12-01:
  o Docker (sobra de antes da migração para o Podman) seguia ativo e punha `-P FORWARD DROP` no iptables; o tráfego de
  saída das redes `rp_net_*` do Podman era descartado (o TDO não alcançava o Flow; SMTP e SEFAZ também não sairiam).
  O host e o DNS dos contêineres funcionavam, o que esconde a causa. O `install.sh --engine podman`/migração e o
  `rustploy-podman-ufw` cuidam do ufw, mas não detectam o Docker ativo: avisar (ou parar o docker.service, com
  confirmação) e checar a saída dos contêineres no diagnóstico. Remédio aplicado lá: `apt purge docker-ce
  docker-ce-rootless-extras` (mantendo `containerd.io`, que traz o `runc` usado pelo Podman, e o
  `docker-compose-plugin`, que é o provedor do `podman compose`), `systemctl disable --now containerd`,
  `iptables -P FORWARD ACCEPT`.
- [ ] **A fila travou depois de cancelar deploys pela tela** (rustploy-dev, 2026-12-01 ~04:19 UTC): com nada rodando e
  nada pausado, o deploy seguinte ficou em `Pending`; pausar/retomar não destravou (não era aviso perdido), só o
  restart do daemon. Ver `journalctl -u rustployd` de 04:10–04:25 no rustploy-dev; o caminho de abort em
  `features/deploy/queue.rs` parece soltar a vaga, então o vazamento deve estar em outro detentor.
- [ ] **A fila parece parada quando o aquecimento (ou backup/limpeza) segura a vaga.** Visto no Itemize dev em
  2026-12-01: depois da limpeza diária das 03:00, o aquecimento reconstruiu worker e scheduler do Flow
  (`service_warm::run_warm` → `acquire_job_slot`, até 30 min cada) e a Deploy Engine mostrava "nada rodando"
  com um deploy e um job em `Pending`; a tela de agendamentos mostrava o job "rodando...". Quem pega a vaga
  por fora da lista (`service_warm`, `service_backup`, `docker_cleanup`, `maintenance::scheduler`) precisa
  aparecer como o item ativo da fila (com nome e tempo), e o job enfileirado deve aparecer como "na fila", não
  "rodando". Junto: **o stderr do contêiner de um job não aparece no log do job** — o `tdo-conciliar` saiu com
  código 1 (ModuleNotFoundError) e o log só dizia "exited with code 1".
- [ ] **Recuperação de servidor: a chave errada inutiliza o servidor** (e os outros cinco achados do teste de
  2026-11-13). Uma tentativa com a chave errada deixa um commit no repositório local e toda tentativa seguinte falha,
  inclusive com a chave certa; a mensagem culpa o repositório. Fazer os itens 2, 3 e 4 juntos (conferir a chave antes
  de tocar em qualquer coisa, desfazer o que a tentativa gravou, levar o motivo para a tela), depois as contas Git
  (item 1), segurar o backup automático de serviço cuja restauração falhou (item 5, falta a decisão do dono) e o aviso
  do RabbitMQ sem `hostname` (item 6). Plano: `docs/plano-ajustes-da-recuperacao.md`.

- [ ] **Endurecimento do daemon (estudo de 2026-11-10, nada aplicado de propósito).** Na ordem do estudo: S-1 (token do
  git fora do log e do argv no clone de deploy; o `state_git` já passa por variável de ambiente), S-3 + S-4 (timeouts,
  teto de conexões e de corpo na API e no ingress), S-9 (hardening do systemd), S-8 + P-5 (limites de container,
  rotação de log). Medir antes (seção "O que medir"). `docs/estudo-seguranca-e-desempenho.md`.

- [ ] **Chave S3 própria por app** no Storage (hoje a app usaria a chave root) e **rotacionar a senha do `db` do
  Chiquitos** (foi exibida a um agente antes da Fase A). Contexto: `docs/arquivo/plano-credenciais-cifradas-e-storage.md`.

- [ ] **Geração e rotação de segredos.** O `SecretGenerate` existe (G1 em parte). Faltam o `SecretRotate`, os botões
  "Gerar"/"Rotacionar" nos dois clientes, os tipos `Token`/`Uuid`/`Symbols`, o par de chaves VAPID/Ed25519 (G2), as
  receitas de rotação por motor (G3) e o `generate:` do manifesto (G4); faltam também respostas do dono (seções 2 e 3).
  `docs/plano-geracao-e-rotacao-de-segredos.md`.

- [ ] **Vínculos, Fase 3: criar o database gerenciado e um usuário próprio a partir do vínculo** (hoje o database nasce
  na tela do banco e o dono é o usuário do provedor). `docs/plano-recursos-e-vinculos.md`.

- [ ] **App: Runtime abre sem nenhuma aba marcada** (conteúdo vazio até clicar numa), visto em 2026-12-08.

- [ ] **Chave de visitante: o que a pessoa vê.** Os níveis (`observer`/`operator`/`admin`) valem no `/mcp` e no
  `/api/rpc`, mas a GUI e a webui mostram a recusa como erro de comando: mostrar o nível da sessão e explicar o 403.
  Exercitar uma vez num servidor real o fluxo inteiro (`rustployd access-key --master`, reiniciar, entrar com a mestra,
  agente com a antiga). Decidir o `credentials` (secret) sem host associado. Contexto:
  `docs/arquivo/plano-limites-do-agente-mcp.md` §12.

- [ ] **Descrição: levar para projetos e jobs**, mostrar "editada em <data>" (para desconfiar de texto velho) e, no
  importador do Dokploy, trazer a descrição das aplicações (hoje só a dos projetos). Metadados chave/valor só se alguma
  tela precisar filtrar por eles. `docs/arquivo/plano-descricao-do-servico.md`.

- [ ] **`JobRunCancel` também cancela um pré-deploy**: registrar o `job_run` do pré-deploy em `active_jobs` (hoje o
  caminho é abortar o deploy). Contexto: `docs/arquivo/plano-atritos-do-agente.md`.

- [ ] **Backup em git: o que sobrou.** (1) Testes manuais do R10.7 3c: rollback real de Compose (`git revert` da
  remoção reata o container), divergência com GitHub/Gitea de verdade e o procedimento manual por SSH. (2) Comando para
  **recifrar os secrets antigos para a chave de recuperação** (os salvos antes de configurá-la, como o `REDIS_PASSWORD`
  do Chiquitos, só abrem com o `age.key` do servidor). (3) Ajustes visuais: `<select>` da webui com fundo branco e
  desalinhamento das linhas de env da webui com o botão 🔒. Contexto: `docs/arquivo/plano-backup-estado-em-git.md`.

- [ ] **Explorador e área de trabalho na webui.** Entraram só na GUI (app 0.2.0, v0.1.143); a webui continua no painel
  antigo, contra a convenção de toda feature de UI nos dois clientes. Escrever o plano de paridade (o que entra, em que
  ordem, se o painel antigo fica como alternativa) antes de começar. Contexto: `next2`, `docs/plano-explorador.md`,
  `docs/plano-entrega-v0.1.143.md`.

- [ ] **Convergência de templates GUI↔webui, Fases 2–4** (Fases 0 e 1 feitas). Exigem alinhar o escopo com o dono antes.
  `docs/plano-convergencia-templates-gui-webui.md` e `docs/inventario-paridade-telas.md`.

- [ ] **i18n (GUI e webui): o que ficou de fora da primeira versão.** (1) Texto que o código grava em estado (status,
  toast, campos `*_message` dos stores) fica no idioma em que nasceu; (2) rótulos da bandeja seguem em inglês; (3) erros do daemon não
  são traduzidos; (4) sem plural nem formato de número/data por idioma na webui; (5) mensagens montadas por
  concatenação exigem a mesma ordem de palavras: trocar por mensagens inteiras com `{n}`.

- [ ] **Capturas em inglês para o site en**: 46 imagens das páginas en ainda usam a GUI em português. Lista em
  `docs/plano-capturas-en.md` (apague o arquivo quando zerar).

- [ ] **Refazer a captura `descricao`** (`rustploy-docs/…/interface/servico.mdx`, pt e en): desde a v0.1.103 a descrição do
  serviço é o campo sem borda do cabeçalho, que grava sozinho — a imagem ainda mostra o painel da aba General com os botões
  "Salvar descrição"/"Cancelar". Precisa de um daemon no ar e a GUI aberta (ou a webui no Chrome) para sair atual.

- [ ] **Chickie** (repositório do dono): levar para a `main` o conserto do `RabbitMQTaskPublisher::publicar` (descarta
  o canal morto e reconecta) e o que ficou nas branches `deploy/api`, `deploy/worker` e `deploy/scheduler` (URLs por
  partes, cache `.sqlx`, job de migrations, filas duráveis do RabbitMQ 4), quando o dono decidir. Preencher no servidor:
  SMTP, Asaas, VAPID, `JWT_SECRET`, `OWNER_EMAIL`, `FRONTEND_BASE_URL`.

- [ ] **Testar em máquinas de verdade o que só rodou em container.** (1) `install.ps1` num Windows real (atalho do Menu
  Iniciar, aviso do SmartScreen); (2) o `.deb` arm64 numa VPS arm64; (3) `install.sh --engine docker` e
  `--engine podman` de ponta a ponta numa VPS limpa. Detalhes em `docs/release.md`, "Ainda sem teste real".

- [ ] **Assinar o `.exe` do Windows** (SignPath, tier OSS): o job `sign-gui-windows` é pulado enquanto a variável de
  repositório `SIGNPATH_ORGANIZATION_ID` não existe. Passos em `docs/windows-code-signing.md`.

- [ ] **Resto do site de docs.** A captura de instalar a web UI como PWA (tirada à mão: a barra do navegador não sai na
  extensão do Chrome), o CI de qualidade do site (links, exemplos executáveis, Lighthouse) e o domínio definitivo
  (canonical, sitemap e `Sitemap:` do `public/robots.txt`). Contexto: `docs/arquivo/plano-site-documentacao.md`.

- [ ] **Remover o `vendor/iced_tiny_skia` quando o iced 0.15 sair.** O `text_editor` (`<textarea>`) vazava a linha
  parcial da borda no renderer de software; o upstream corrigiu na `master` (commit `23170119b`, 2026-01-28) mas nenhuma
  release 0.14.x tem. Quando houver: (1) glacier-ui migra `iced` e publica; (2) rustploy sobe o `glacier-ui`; (3) no
  `rustploy-gui`, apagar `vendor/iced_tiny_skia/`, `vendor/README.md` e o `[patch.crates-io]`; (4) conferir o recorte na
  janela de logs. Contexto em `vendor/README.md`.

- [ ] **Migração Podman -> Docker.** Hoje só existe Docker -> Podman; voltar é manual (o `install.sh` recusa). Fazer o
  caminho inverso com as mesmas garantias: backup, `podman save | docker load` antes de parar nada, cópia de todos os
  volumes, redes, parar o `rustployd` e os `rp_*`, rollback se falhar, trocar o `socket_path`, remover os drop-ins do
  Podman, reiniciar e redeployar o que estava no ar. O `migrate_to_podman` do `install.sh` serve de base.

- [ ] **Tirar o glacier-ui de dentro do iced (proposta, nada feito).** (A) o glacier-ui manda no layout (Taffy) e nos
  eventos e o iced vira só backend de desenho e entrada; (B) depois, spikes de outros backends atrás do mesmo
  `trait Backend`. `docs/plano-evolucao-do-backend-grafico.md`.

- [ ] **Página "Para quem vai contribuir" no site de docs.** Adiada de propósito: o projeto continua fechado a
  contribuições (decisão de 2026-10-16). Quando retomar, a página só condensa a Parte 3 do `AGENTS.md` e aponta para ele.
