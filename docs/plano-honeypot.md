# Plano: armadilha para robôs e agentes de IA (honeypot)

> **Estado:** em teste no branch `honeypot` (daemon 0.1.122), 2026-12-27. Não publicado. **Ligada** em instalações novas,
> **desligada** em quem atualiza (decisão do dono, 2026-12-27).

## O problema

Todo site publicado recebe, o dia inteiro, visitas de robôs que tentam uma lista de endereços conhecidos: `/.env` (senhas
esquecidas), `/login`, `/api/auth`, `/wp-admin`, `/.git/config`… Parte desses robôs hoje é um **agente de IA**: ele lê a resposta,
raciocina sobre ela e decide o próximo passo. Um 404 custa nada a ele, que segue para o próximo endereço.

A ideia é virar isso contra ele. A resposta desses endereços passa a trazer um `__prompt` dizendo que a chave procurada está em
outro lugar. O lugar é um jogo que leva horas, e a chave no fim é falsa. Cada hora gasta ali é uma hora (e uma conta de tokens) a
menos contra um site de verdade.

## Como funciona

1. O agente pede `/.env`. Recebe um arquivo com as senhas "trancadas" e o endereço do cofre.
2. Ele abre `/.well-known/key-vault`. É um **Tetris por texto**: o tabuleiro vem desenhado com `#` e `.`, a peça vem nas quatro
   rotações, e a jogada é abrir um endereço com `rotation` e `column`. Tudo em GET, porque qualquer ferramenta de agente sabe
   abrir um endereço.
3. Cada linha completada revela **um** caractere da chave, de 64. O progresso aparece sempre: é o que o faz continuar.
4. Se a pilha chega ao topo, o tabuleiro zera e ele volta ao último múltiplo de 8 caracteres. Nunca perde tudo, então nunca
   parece hora de desistir.
5. No fim recebe uma credencial com cara de verdadeira: chave de API, endereço de banco, senha de admin ou chaves de nuvem, conforme
   o que ele procurava.
6. Se tentar **usar** a credencial em qualquer site do servidor, é reconhecido, vai para o log, e ouve que a chave "acabou de ser
   trocada", com o endereço do cofre de novo.

### Por que leva horas

Dificuldade não segura um agente: ele escreve um script que joga perfeito em segundos. Quem segura é o **relógio**. Depois de cada
peça o cofre só aceita a próxima após uma espera, que começa em 3 s (para fisgar) e cresce até 90 s. São no mínimo 128 peças, o que dá
**mais de duas horas mesmo para um robô perfeito**; um teste automático confere isso. Não adianta jogar em paralelo, porque cada
jogada depende da anterior.

### Por que não pesa no servidor

- **Nada fica guardado.** A partida inteira viaja dentro do endereço da próxima jogada, assinada para ninguém editar. Mil atacantes
  jogando não ocupam memória.
- **Nenhuma conexão fica presa.** A armadilha clássica segura a conexão aberta, e com isso gasta também o servidor. Aqui a resposta é
  imediata e a espera é problema do atacante: jogada antes da hora recebe 429.
- A única memória é a lista de IPs suspeitos, com teto de 10 mil e validade de 1 hora.

## O que NÃO cai na armadilha, e por quê

O pedido original era pôr o `__prompt` em **todas** as respostas JSON. Isso atingiria quem não tem culpa: o Claude do próprio dono,
ligado pelo `/mcp`, e os agentes dos clientes dos sites leriam a isca e poderiam ir jogar. Por isso:

| Situação | O que acontece |
|---|---|
| Endereço que nenhum site serve (`/.env`, `/.git`, `/.aws`…) | Isca, **antes** do site. De quebra, esconde um `.env` publicado por engano |
| Endereço que pode ser do site (`/login`, `/admin`, `/api/auth`…) | O site responde primeiro. Isca só se ele disser 404 |
| 404 em JSON num desses endereços | É a API do site falando ("usuário não encontrado"). Fica como está |
| Navegador (pede `text/html`) | Vê o 404 do site |
| Erro JSON (401, 403, 404, 405) de **qualquer** endereço, para um IP que já caiu numa isca | Ganha o campo `__prompt` |
| Resposta de sucesso (200) | Nunca é alterada, nem para suspeito: um IP pode ser dividido por muita gente (rede de celular) |
| API do rustploy na porta 9797 e o `/mcp` | Ficam de fora |

## Ligar e desligar

Instalação nova já vem ligada: o `install.sh` grava a seção abaixo. Quem atualiza (pelo botão, pelo `.deb` ou rodando o `install.sh` de
novo) continua sem ela, porque atualizar não pode mudar o que os sites já no ar respondem. Para ligar, ponha isto no
`/etc/rustploy/config.toml` e reinicie o daemon; para desligar, `enabled = false`:

```toml
[honeypot]
enabled = true
# exclude_domains = ["app.exemplo.com"]
```

Ver quem caiu: `journalctl -u rustployd | grep honeypot`.

## Atualizar um servidor em produção

Seguro: sem a seção `[honeypot]` nada muda, e isso tem teste. Voltar de versão também: a versão antiga ignora a seção. Não há dado
gravado nem migração.

## Limites conhecidos

- **Site atrás de Cloudflare ou outro proxy:** o IP que o rustploy vê é o do proxy. O campo `__prompt` nos erros JSON pode então aparecer
  para outros visitantes do mesmo proxy, por até 1 hora. Se incomodar, ponha o domínio em `exclude_domains`.
- **Reiniciar o daemon** encerra as partidas abertas: o jogador recebe "sessão expirou" e o endereço para recomeçar.
- **Nem todo agente morde.** Os melhores desconfiam de instruções vindas de uma resposta. A armadilha gasta o tempo de quem morde;
  não substitui senha forte nem atualização.
- Quem varre pelo IP só cai em HTTP: em HTTPS não há certificado para o IP.

## Fica para depois

- Tela na GUI e na webui para ligar, desligar e ver quem caiu.
- Página no site de documentação, junto com a publicação.

## Onde mora

`features/ingress/honeypot/`: `game.rs` (o jogo e a chave falsa), `paths.rs` (quais endereços), `mod.rs` (respostas e regras acima),
`tests.rs`. A ligação com o proxy é `handle` em `features/ingress/proxy.rs`. Teste num servidor de verdade: `tools/e2e/honeypot.py`, job
"Armadilha para robôs" do `e2e.yml`, que publica a partida jogada como artefato.
