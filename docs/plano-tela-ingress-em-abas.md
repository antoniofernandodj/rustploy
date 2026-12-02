# Plano: tela de Ingress em abas, com a coluna TLS das portas TCP

> **Estado:** implementado (2026-12-01), entrega autônoma: abas e coluna TLS na v0.1.107; URL https
> na aba de portas na v0.1.108.

## O problema

A tela **Ingress** juntava três listas diferentes, empilhadas numa página só:

1. **Rotas próprias**: o domínio configurado fora do serviço (caminhos para vários
   serviços, redirect, senha);
2. **Domínios dos serviços**: a tabela de rotas HTTP/HTTPS de cada serviço;
3. **Portas TCP do host**: as portas que repassam direto para um container.

Com muitas rotas, a tabela de portas ficava lá embaixo, fora da vista, e o editor de
rota própria escondia a tabela de domínios enquanto estava aberto. Além disso, desde a
v0.1.106 uma porta TCP pode estar em **HTTPS** (o daemon cifra na entrada), e a tela
não mostrava isso: só a aba Domínios do serviço sabia.

## O que muda

- **Três abas**, uma por lista, cada uma com o total no nome:
  **Domínios (N)** · **Portas TCP (N)** · **Rotas próprias (N)**.
  A tela abre na aba **Domínios** (o que já aparecia primeiro antes).
- **Coluna TLS na tabela de portas**: `HTTPS` quando a porta tem a opção ligada, `—`
  quando é repasse puro.
- O editor de rota própria fica dentro da aba Rotas próprias; não esconde mais as
  outras tabelas.
- Nos **dois clientes** (GUI e webui), com a mesma ordem de abas.
- Correção pequena encontrada no caminho (webui): a lista de portas usava o nome do
  serviço como chave de linha; um serviço com duas portas repetia a chave. Agora a chave
  é serviço + porta.

## De onde vem o dado

Os dois clientes montam as tabelas a partir do **snapshot** que já recebem
(`ServiceSpec.tcp_ports[].tls`), não do comando `IngressRoutes`. Nada muda no daemon:
nem protocolo, nem banco, nem YAML de infra.

## Atualizar um servidor em produção

**Nada muda para quem já tem dados.** É só interface:

- o daemon não ganha campo, comando nem migração;
- o proxy, as portas, os domínios e os certificados não são tocados;
- portas sem o campo `tls` (todas as de produção, conferidas no plano
  `plano-porta-tcp-com-https.md`: Chiquitos 20000/20001, Itemize 20000/20003/20004,
  dev Itemize 20000/20001) aparecem com `—`, que é o que elas são.

O **teste de atualização com dados** não se aplica: a regra da entrega pede quando a
mudança toca proxy, volumes, rede ou nomes, e esta não toca nenhum dos quatro. Um app
desktop antigo continua mostrando a tela antiga (sem abas) contra um daemon novo; a
webui vem embutida no daemon e muda junto com ele.

**Voltar de versão**: nada a voltar, não há estado novo.

## URL https na aba de portas (v0.1.108)

Na aba **Portas TCP**, a coluna **TLS** passa a mostrar a URL: numa porta com HTTPS,
`https://<servidor>:<porta>`, o mesmo endereço que a aba Domínios do serviço já mostrava; no
repasse puro, `—`. Se o nome do servidor não é conhecido, mostra só `HTTPS`.

- **Uma coluna só, não duas.** A primeira versão tinha TLS e URL separadas; vista na GUI, a URL
  ficava com uns 40 px e cortava em "http" (as colunas de serviço, projeto e portas já ocupam a
  largura). Como a URL só existe quando há HTTPS, ela já diz o que a coluna TLS dizia.
- **De onde vem o nome do servidor.** No app desktop, do endereço da conexão atual (o host da
  `api_url`, sem esquema nem porta); na webui, do nome por onde ela foi aberta
  (`location.hostname`). É o mesmo critério da aba Domínios do serviço, para os dois lugares
  mostrarem a mesma URL. Na prática é o domínio da API (`[api] domain`), que tem certificado
  válido; quem conectou pelo IP vê o IP, e o navegador avisaria do nome (ver
  `plano-porta-tcp-com-https.md`).
- **Porta sem HTTPS não tem URL** (a coluna mostra `—`). Decisão conservadora: no repasse puro o daemon
  não sabe o protocolo (Postgres, Redis, RabbitMQ…), então inventar um `http://` seria errado na
  maioria das portas de produção.
- **Texto, não link.** Os dois clientes mostram a URL como texto, como a aba Domínios do serviço;
  a webui não tem padrão de link externo nas tabelas, e o app desktop não abre navegador daqui.
- O helper do app (`Util.tcp_url`) passou a ser o mesmo da aba Domínios do serviço.

**Atualizar a produção:** de novo só interface; nada muda no daemon nem no estado gravado.
Nenhuma porta de produção tem HTTPS hoje, então a coluna continua mostrando `—` nelas.
