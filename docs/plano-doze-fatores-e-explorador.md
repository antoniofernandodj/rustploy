# Doze fatores, horário do servidor, visual novo e arraste em grupo

**Status:** implementado; publicação na v0.1.146 (daemon 0.1.108, app 0.2.3, glacier-ui 0.192.1).

## O problema

Uma revisão pelos *12 factor app* e o uso diário do app apontaram:

- a fila de deploys esquecia a **pausa** e as **dependências de um lote** num restart;
- o daemon não tratava SIGTERM: num restart ou atualização ele morria no meio das conexões;
- a versão do Rust não era fixada no repositório;
- os botões de idioma abriam sem marcação, e a escolha feita na janela de Settings se perdia;
- o relógio mostrava a hora da amostra no fuso do computador, não a do servidor;
- Settings, Runtime, Ingress e Gerenciador de tarefas destoavam do Explorador, com botões colados
  na borda;
- arrastar um de vários itens selecionados movia só um.

## O que se faz

- **Fila.** A pausa e as dependências vão para `daemon_settings` (chaves de runtime
  `deploy_queue_paused` e `deploy_waits:<dep>`) e voltam no boot (`features/deploy/queue_state.rs`).
- **Encerramento** (`platform/shutdown.rs`). No SIGTERM/SIGINT o deploy em andamento é interrompido
  (o `recovery` decide no próximo boot, como antes), os listeners param, os pedidos HTTP em curso
  têm até 10 s. O unit ganha `KillMode=mixed`, para o sinal não matar o `docker build` antes do daemon.
- **Toolchain.** `rust-toolchain.toml` (1.100.0) nos quatro repositórios.
- **Horário.** `SystemMetrics` e `DaemonStatus` ganham `server_time` (RFC 3339 com o fuso). GUI e
  webui mostram o trecho de hora, sem converter. A webui passa a ter relógio.
- **Idioma.** A marcação sai de `__locale`, no markup; a janela principal guarda a escolha.
- **Visual.** `views/styles/workspace.gss` (GUI) e um bloco no fim do `app.css` (webui), restritos a
  `.ws`.
- **Arraste em grupo.** A `surface` do glacier-ui 0.192 desenha e informa o grupo (`keys`), e a 0.192.1 deixa de repassar o clique que ela trata para o fundo da pasta (que limpava a seleção no mesmo aperto); o
  Explorador aplica o mesmo deslocamento a todos. A webui não tem Explorador, então não se aplica.

## Atualizar um servidor em produção

Nada muda de nome (stacks, redes, volumes, containers, ids) e não há migração: só chaves novas numa
tabela que já existe e campos novos em respostas. Não há passo manual.

Comportamentos que mudam:

- uma pausa feita **depois** da atualização continua valendo após um restart (antes, sumia);
- um restart leva até 10 s a mais se houver pedidos em curso, e nesse intervalo conexões novas são
  recusadas. Túneis TCP e WebSocket continuam sendo cortados, como antes;
- quem escolheu idioma na janela de Settings precisa escolher uma vez mais.

Conferido em 2026-12-21, só leitura pelo MCP: Chiquitos e Itemize-dev na 0.1.106, Itemize na 0.1.107,
as três com a fila despausada e sem deploy em andamento. Nenhuma depende do comportamento antigo.

**Clientes antigos** ignoram `server_time`. O app novo contra daemon antigo mostra a hora como antes.

**Voltar de versão:** a anterior ignora as chaves novas. Uma fila pausada volta despausada nela.

**Teste de atualização:** o `.deb` publicado da v0.1.145, com um projeto e dados num volume, atualizado
pelo `.deb` novo, num contêiner com systemd e Docker próprios. O resultado está nas notas do
`docs/release.md`.

## Fica para depois

- A webui baixa o Alpine de um CDN em versão não fixada (`3.x.x`) e não abre sem internet.
- Menu lateral de Settings e título da janela não acompanham a troca de idioma sem reabrir.
- O tamanho do rótulo do checkbox é fixo no glacier-ui.
- Levar vários itens da Infra de uma vez para um projeto.
- Documentação pública e capturas (adiadas a pedido do dono).
