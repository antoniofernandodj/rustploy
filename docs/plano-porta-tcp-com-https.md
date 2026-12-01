# Plano: HTTPS numa porta TCP do host (sem domínio próprio)

> **Estado:** implementado (2026-12-01), entrega autônoma. Ver "O que entrou" no fim.

## O que aconteceu

Um RustFS de teste foi publicado no rust-chiquitos sem **domínio** próprio
(o termo certo é "domínio" — ou, mais preciso, **nome de host**; `teste.chiquitos.tech`
é um subdomínio de `chiquitos.tech`, e o que se cria no provedor é um
**registro DNS**, normalmente do tipo A ou CNAME). Em vez disso, abriu-se uma
**porta TCP do host** (ex. `20005`) ligada à porta do container.

Funcionou, mas em **HTTP puro**: `http://rustploy.chiquitos.tech:20005`.

## Por que veio sem HTTPS

A porta TCP do host não passa pelo proxy HTTP do ingress. Ela é um
**repasse de bytes** (`serve_port_proxy` em `features/ingress/proxy.rs`): o
daemon aceita a conexão e copia os bytes para o container, sem olhar o que
está dentro. Isso é de propósito — é o mesmo caminho do Postgres, do Redis,
do RabbitMQ, que não falam HTTP. Como ninguém no meio cifra nada, o que sai
é o que o container fala: HTTP.

## A ideia

Uma **opção por porta**: "Cifrar com TLS (HTTPS)". Ligada, o daemon faz o
aperto de mão TLS na entrada e repassa os bytes já decifrados ao container,
que continua falando HTTP sem saber de nada.

O certificado é o ponto delicado: o Let's Encrypt emite certificado para um
**nome**, não para "uma porta". A saída é reaproveitar um nome que o servidor
**já tem** certificado:

- O domínio da própria API do daemon (`[api] domain`, ex.
  `rustploy.chiquitos.tech`) já tem certificado válido, emitido pelo mesmo
  `TlsManager` do ingress.
- Então `https://rustploy.chiquitos.tech:20005` funciona com cadeado verde,
  sem criar registro DNS nenhum.
- Bônus: qualquer domínio de outro serviço que aponte para o mesmo servidor
  também serve (`https://outro-app.chiquitos.tech:20005`), porque o
  certificado é escolhido pelo nome pedido (SNI).

## O que muda

### Daemon

1. `TcpPortRoute` ganha `tls: bool` (`#[serde(default)]` → `false`). Specs e
   YAMLs antigos continuam valendo sem mudança.
2. `PortBackends`/`upsert_port_route` passam a saber se a porta é TLS.
   `serve_port_proxy`, com TLS ligado, envolve a conexão com o
   `tls_acceptor()` antes do `copy_bidirectional`. O acceptor já é
   compartilhado e atualiza o certificado na renovação sem reiniciar nada.
3. **Cliente sem nome (acesso por IP)**: hoje o `SniResolver` devolve `None`
   quando não há SNI e o aperto de mão falha. Proposta: nesse caso, cair no
   certificado do domínio da API. O navegador vai reclamar do nome (o IP não
   bate com o certificado), mas ao menos a conexão sai cifrada — é melhor que
   um erro seco. Isso só vale para as portas TCP com TLS; o proxy HTTP
   normal continua igual.
4. Ligar/desligar o TLS de uma porta já aberta: o listener precisa trocar de
   modo sem rebind. Como o `PortBackend` já é um `ArcSwap`, o flag entra
   nele e é lido a cada conexão nova.
5. ~~Validação: recusar `tls: true` sem `[api] domain`~~ — **decidido não
   recusar**: mesmo sem o domínio da API, quem acessa a porta pelo nome de
   outro serviço com certificado no mesmo servidor entra. Sem certificado
   nenhum, o aperto de mão falha e o log diz por quê.

### GUI e webui (os dois clientes)

- Na linha de cada porta TCP, uma caixinha "HTTPS (usa o certificado do
  servidor)".
- A URL exibida da porta passa a mostrar `https://<domínio da API>:<porta>`
  quando ligada.

### Manual do agente e docs

- `ServiceUpdate` documentando o campo novo.
- Página de portas TCP no site explicando quando usar (HTTP sem domínio) e
  quando **não** usar (Postgres/Redis/etc.: eles não esperam TLS cru na
  conexão e quebrariam).

## O que fica de fora (e por quê)

- **Certificado para o IP** (`https://1.2.3.4:20005` sem aviso): o Let's
  Encrypt passou a emitir certificados de IP, mas só de vida curta (dias) e
  por um perfil à parte. Dá para fazer depois, em cima desta mesma opção.
- **Certificado coringa** (`*.chiquitos.tech`): exige desafio DNS-01, ou seja,
  credencial do provedor de DNS. Outro assunto.
- **Autoassinado**: sempre dá aviso no navegador e o `aws`/SDKs S3 recusam
  sem `--no-verify-ssl`. Não vale o atrito quando o certificado da API já existe.

## Riscos

- Um cliente que já usava aquela porta em HTTP quebra ao ligar a opção — por
  isso é opção por porta e desligada por padrão.
- RustFS/S3 assina as requisições com o `Host`; como o repasse não reescreve
  nada, `rustploy.chiquitos.tech:20005` chega igual ao container. Sem risco aí.

## Decisões tomadas durante a entrega (sem o dono)

- **`tls` é `Option<bool>`, não `bool`.** `None` = "não informado". Um app
  desktop de antes desta versão não conhece o campo e manda a porta sem ele ao
  salvar qualquer coisa do serviço; com `bool`, isso desligaria o HTTPS em
  silêncio. Com `None`, o daemon mantém o que estava gravado para a mesma porta
  do host (`merge_tcp_tls` em `features/services/update.rs`). Quem manda
  `false` desliga de verdade.
- **Reserva de certificado só nas portas TCP.** O proxy HTTPS normal (443)
  continua sem reserva: um cliente sem nome ali segue falhando como antes.
- **Sem ALPN nas portas com TLS**: o que passa por dentro pode não ser HTTP/1.1.
- **Ligar e desligar pede confirmação** nos dois clientes: troca o modo de
  quem já conecta na porta.
- A tela de **Ingress** (lista de rotas vivas) ainda não mostra a coluna TLS
  das portas; o dado já vem na resposta (`IngressPortRoute.tls`). Fica para depois.

## Atualizar um servidor em produção

**O que muda para quem já tem dados: nada, até alguém ligar a opção.**

- O campo novo é opcional e ausente em tudo que já existe; ausente = repasse
  puro, exatamente o código de antes (`copy_bidirectional` sem TLS).
- Nada muda de nome: portas, listeners, firewall, containers, volumes.
- O YAML de infra só ganha `tls:` em portas onde alguém ligou a opção
  (`skip_serializing_if`).
- A resposta de `IngressRoutes` ganha `tls` nas portas (campo a mais; clientes
  antigos ignoram).
- **Conferido em 2026-12-01 (MCP, só leitura, `ingress_routes`):**
  - rustploy-chiquitos: portas 20000 (Postgres 5432) e 20001 (RabbitMQ 5672);
  - rustploy-itemize: 20000 e 20003 (Postgres), 20004 (HTTP 8080);
  - rustploy (dev Itemize): 20000 (MySQL), 20001 (MongoDB).
  Todas continuam repasse puro depois da atualização.
- **Teste de atualização com dados**: a mudança toca o proxy de portas, então o
  roteiro da skill pede o teste. O que foi feito está nas notas da versão
  (`docs/release.md`).
- **Voltar de versão**: um daemon anterior lê o spec sem problema (ignora o
  campo `tls`), mas a porta volta a ser repasse puro, e se ele regravar o YAML
  o campo some. Nenhum dado se perde.
