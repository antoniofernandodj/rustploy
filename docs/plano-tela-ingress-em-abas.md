# Plano: tela de Ingress em abas, com a coluna TLS das portas TCP

> **Estado:** implementado (2026-12-01), entrega autônoma.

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

## Fica para depois

- Mostrar a URL `https://…:porta` clicável na aba de portas (já aparece na aba
  Domínios do serviço).
