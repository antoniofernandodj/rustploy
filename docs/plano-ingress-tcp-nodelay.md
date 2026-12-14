# Plano: respostas sem o atraso de ~50 ms no ingress (`TCP_NODELAY`)

> Estado: **implementado, publicado e medido em produção** (2026-12-14), daemon 0.1.104 (release v0.1.141). Só o daemon muda: protocolo, dados, GUI e webui
> ficam como estavam.

## O problema, visto de fora

Um teste de estresse no rustploy-chiquitos (serviço `teste`: Quart sob uvicorn, um endpoint que devolve
`{"ola": "mundo!"}`, publicado na porta TCP 20004 com HTTPS) fez 3000 requisições, uma depois da outra,
reaproveitando a mesma conexão (como fazem navegadores e apps):

| Faixa de tempo | Requisições |
|---|---|
| 10–19 ms | 2177 (73%) |
| 60–79 ms | 774 (26%) |

A faixa de baixo é praticamente o tempo de ida e volta da rede. A de cima é a mesma resposta com **~50 ms a
mais**, sempre o mesmo atraso. Nada falhou; uma em cada quatro respostas só chegava mais tarde.

## A causa

O sistema operacional, por padrão, segura um pedaço pequeno de dados enquanto o pedaço anterior ainda não
foi confirmado pelo outro lado, esperando juntar mais para mandar de uma vez (algoritmo de Nagle). Do outro
lado, quem recebe não confirma na hora: espera até 40 ms para confirmar junto com outra coisa (ACK
atrasado). As duas esperas juntas travam uma à outra.

O uvicorn manda a resposta em dois pedaços (os cabeçalhos e depois o corpo). O ingress repassa o primeiro
na hora; o segundo fica retido até o cliente confirmar o primeiro, e o cliente demora até 40 ms para
confirmar. Daí os ~50 ms.

Programas que repassam tráfego (nginx, HAProxy, Envoy) desligam essa espera em todo socket com a opção
`TCP_NODELAY`. O daemon do rustploy não desligava em nenhum: nem no proxy HTTP/HTTPS (domínios) nem no
proxy das portas TCP.

## O que muda

Uma função, `disable_nagle`, em `rustploy-daemon/crates/daemon/src/features/ingress/proxy.rs`, chamada em
cada socket que o ingress abre ou aceita:

- proxy HTTP: a conexão aceita do cliente e a conexão aberta para o backend (`forward`);
- proxy HTTPS: a conexão aceita do cliente (antes do aperto de mão TLS);
- portas TCP (com e sem TLS): a conexão aceita do cliente e a conexão aberta para o backend.

Se o sistema recusar a opção (não acontece em Linux), a conexão segue normalmente, só sem o ganho; o erro
vai para o log em `debug`.

## Como foi provado

- **Teste que pega o defeito** (`small_write_latency_tests` em `proxy.rs`): um backend que responde em dois
  pedaços com 2 ms entre eles, 40 requisições na mesma conexão, pelo proxy de porta e pelo proxy HTTP. No
  código antigo, **39 de 40** respostas passaram de 20 ms nos dois proxies; com a correção, nenhuma (o
  teste aceita menos de 1 em 4, para não falhar num CI sobrecarregado).
- **Teste de concorrência** (`concurrency_tests`, escrito durante a investigação): 30 requisições
  simultâneas contra um backend que demora 300 ms terminam em ~0,35 s. Prova que o ingress atende em
  paralelo; a suspeita inicial ("o ingress não roda requisições em paralelo") era falsa.
- **Medição real no chiquitos** depois da atualização: ver "Resultado no chiquitos" abaixo.

## O que a investigação descartou (registrado para a próxima vez)

- **"O ingress não atende em paralelo."** Atende: cada conexão é uma task, a tabela de rotas é lida sem
  lock. O teste original do agente batia numa porta onde o app não escutava (o uvicorn subia na 8000; a
  porta TCP do serviço apontava para a 8080, e o healthcheck `None` deixou o deploy ir para Live assim).
- **Conexões perdidas com 30+ simultâneas vindas de fora.** De dentro do servidor, 1000 requisições com 100
  simultâneas passaram todas; os contadores do kernel (`ListenOverflows`, `SyncookiesSent`) ficaram em
  zero e o ufw não tem regra `limit`. Os SYNs se perdem antes do servidor (borda do provedor ou rede de
  quem testa). Não é do rustploy.

## Atualizar um servidor em produção

- **O que muda para quem já tem dados:** nada no estado. Nenhum campo, tabela, nome de container, rede ou
  volume muda. Só a forma como o daemon configura os sockets do ingress.
- **Conferido nos servidores pelo MCP (só leitura):** rustploy-chiquitos (daemon 0.1.103) tem 5 domínios
  e 4 portas TCP (2 com TLS) no ingress; todos passam pelo código alterado e ganham a correção.
- **Teste de atualização com dados** (obrigatório, a mudança é no proxy), num daemon isolado com Docker:
  o daemon **publicado** 0.1.103 (do `.deb` da v0.1.140, SHA-256 conferido) com um projeto contendo um
  serviço Application com domínio, porta TCP e uma variável vinda de secret, uma stack Compose com volume e
  um arquivo gravado nele, e um job. Parado; o binário novo subiu no mesmo banco. Antes e depois foram
  **idênticos**: id e hora de início dos dois containers, tabela de rotas, resposta do domínio (301 para
  HTTPS) e da porta (200), o secret dentro do container e o conteúdo do arquivo no volume. Redeploy dos
  dois serviços com o binário novo: Live; a rota seguiu o IP novo do container; o arquivo continuou lá.
- **Voltar de versão:** seguro. O daemon 0.1.103 subiu de novo no mesmo estado e tudo respondeu igual (não
  há estado novo para ele desconhecer).

## Fica para depois

- **O deploy não confere se o app escuta na porta configurada.** Com healthcheck `None`, um serviço cuja
  porta está errada vai para Live e o erro só aparece como `warn` no log do daemon, quando alguém tenta
  acessar. Proposta: no `HealthcheckPolling`, mesmo com `None`, tentar um connect TCP na porta do container
  e falhar o deploy com "o container não escuta na porta N".
- **A tela não avisa quando a `port` do serviço e o `container_port` de uma porta TCP divergem.** Trocar a
  `port` não muda o `tcp_ports`; foi o que manteve o `teste` quebrado depois da primeira correção.
- **Pool de conexões com o backend** no proxy HTTP: hoje cada requisição abre uma conexão nova com o
  container. Custa latência em carga alta, mas não é defeito.

## Resultado no chiquitos

Medido em 2026-12-14, logo depois de o dono atualizar o chiquitos para o daemon 0.1.104, com o mesmo
roteiro e da mesma máquina da medição de antes (`https://rustploy.chiquitos.tech:20004/`, serviço `teste`):

| 3000 sequenciais, mesma conexão | 0.1.103 | 0.1.104 |
|---|---|---|
| média | 28,0 ms | **14,2 ms** |
| p50 | 14,4 ms | 13,7 ms |
| p90 | 67,2 ms | **16,1 ms** |
| p95 | 69,0 ms | **16,9 ms** |
| p99 | 73,1 ms | **19,2 ms** |
| faixa 60–79 ms | 774 (26%) | **0** |

O atraso fixo de ~50 ms sumiu. Também melhorou a conexão nova a cada requisição (TCP + TLS a cada vez, 1000
sequenciais): p50 de 144 ms para **94 ms**, p95 de 164 ms para 112 ms, porque o aperto de mão TLS também manda
pedaços pequenos seguidos. O teste paralelo (500 requisições, 50 simultâneas) continua perdendo ~30 conexões
de fora, como esperado: isso acontece antes do servidor (ver "O que a investigação descartou").
