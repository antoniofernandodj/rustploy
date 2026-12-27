# Plano: o domínio não fica mudo depois de um deploy (mesmo MAC na troca)

> **Estado:** implementado no daemon 0.1.119 e confirmado em produção em 2026-12-26 (0 de 200 pedidos presos em dois deploys).

## O problema

Num servidor com Podman, logo depois de cada deploy de uma Application o domínio ficava cerca de 40 segundos sem
responder. O deploy terminava verde, o container novo estava saudável e respondia de dentro da rede do projeto, mas
quem abria o site esperava. Ninguém recebia erro: os pedidos ficavam parados e saíam todos juntos no fim.

Medido em produção, com um pedido por segundo durante o deploy do site: o travamento começa no segundo em que o
container antigo sai e dura 40 s. As esperas são de 1, 2, 3, 4, 5, 7, 11, 19, 35 e 67 s, a sequência com que o Linux
repete um SYN sem resposta. Outro serviço do mesmo servidor, que não foi trocado, seguiu respondendo em menos de 0,1 s.

## A causa

1. O healthcheck fala com o container novo, e o host grava no cache ARP que aquele IP fica naquele MAC.
2. `attach_network_alias` desconecta e reconecta o container para dar a ele o alias `rp_<nome>`. Pedia o mesmo IP, mas
   não o mesmo MAC, e o container voltava com um MAC novo.
3. O ingress passa a mandar tráfego para esse IP, e o host usa o MAC antigo até o cache expirar.

O netavark (a rede do Podman) avisa a troca de MAC (`arp_notify`) só a partir da 1.9. O Ubuntu 24.04 traz a 1.4. A
versão do servidor onde o problema foi medido ainda não foi conferida.

**Por que nem sempre aparece.** A bridge da rede costuma usar o menor MAC entre os containers ligados a ela. Se esse MAC
muda durante a troca, o Linux limpa o cache ARP e o defeito some. Com dois ou três containers isso acontece quase sempre;
com muitos, quase nunca. Para reproduzir numa máquina de teste, fixe o MAC da bridge (`ip link set dev <bridge> address …`).

## A correção

A reconexão pede o mesmo IP **e o mesmo MAC**. Se o engine recusar, tenta só com o IP (o comportamento da 0.1.117) e,
por último, sem endereço fixo: o deploy não falha por causa disso. A troca em rolling (várias réplicas) usa a mesma
função. Não há mudança de tela, de protocolo nem de configuração, então GUI e webui não mudam.

O Podman aceita o MAC na reconexão pela API compatível com Docker (conferido no código da 4.3, da 4.9 e da 5.4).

## Como foi provado

Bancada: Podman 5.7 com o netavark 1.4.0 do Ubuntu 24.04, daemon de verdade, HTTPS pelo proxy, um pedido novo a cada
100 ms, bridge com MAC fixo.

| Versão | Trocas | Trocas com pedidos parados |
|---|---|---|
| 0.1.117 publicada | 8 | 8 |
| código novo, antes de juntar a 0.1.118 | 17 | 0 |
| 0.1.119, `.deb` do CI | 9 | 0 |

- Na 0.1.117, o cache do host tinha o MAC antigo marcado como `REACHABLE` enquanto o container já usava outro.
- Uma 18ª troca com o código novo, logo depois de o daemon subir, teve os 75 pedidos recusados na hora. O log do daemon não
  tem nenhuma falha nesse intervalo, e a mesma sequência repetida quatro vezes não falhou. **Causa não encontrada.**
- Atualização com dados (Application com domínio, Compose com volume, secret e job): 0.1.117 → nova → 0.1.117, com os
  mesmos containers, dados e segredos, e redeploy funcionando nas duas direções.

## Fora desta entrega

Com **várias réplicas**, `executor/staging.rs` para e remove a réplica antiga antes de tirar o IP dela do proxy. Um pedido
que chegue nesse intervalo pode falhar ou esperar (visto 1 em 375 na bancada). Já era assim; ver `TODO.md`.

## Atualizar um servidor em produção

- **Nada gravado muda.** Nenhum campo do banco ou do YAML, nenhum nome de rede, volume ou container.
- O efeito aparece no próximo deploy de cada serviço. Os containers que já estão no ar não são tocados.
- Voltar para a 0.1.117 é seguro: o estado é o mesmo.
- **Um servidor travado no momento da atualização** continua mudo até o cache expirar (menos de 1 minuto): a correção vale
  para as trocas feitas pela versão nova.
- Servidores conferidos pelo MCP em 2026-12-26: Chiquitos e os dois da Itemize na 0.1.117.
