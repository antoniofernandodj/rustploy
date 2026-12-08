# Campos de entrada do app: colar, copiar, `Tab` e o que a revisão achou

**Status:** feito na v0.1.125 (2026-12-08).

## O que foi pedido
O item do TODO: depois do conserto dos campos de senha (v0.1.123), conferir colar (`Ctrl+V`), copiar/selecionar e a
ordem do `Tab`.

## O que foi conferido (teclado de verdade, Xvfb + kwin, daemon isolado)
Login, Settings → Web Server e Variáveis do projeto (linha chave/valor e a `textarea` do `.env`): selecionar tudo,
copiar, colar e `Tab`/foco funcionam. As outras telas usam os mesmos widgets e a ordem do `Tab` é a da árvore; elas
**não** foram percorridas uma a uma.

## Defeitos achados e corrigidos
1. **Login:** `Enter` no campo do token não fazia nada (o motor só liga o `Enter` a campo com `form_control`).
2. **Settings → Web Server → Salvar** não fazia nada: o formulário chamava `settings_save`, que não existia.
   Agora grava (`SetDaemonSettings`). Campo vazio apaga o valor no daemon, então limpar um valor gravado pede
   confirmação, e sem a leitura inicial nada é enviado. A web UI ganhou a mesma proteção.
3. A barra lateral lia `service_is_infra` antes de existir (11 testes de tela vermelhos desde a v0.1.124).

## Decisão tomada no lugar do dono
`Enter` continua sem submeter nos demais formulários (wizard, serviço, conta Git): ligar passaria a criar ou gravar
onde hoje a tecla não faz nada.

## Atualizar um servidor em produção
Só interface; nada no estado nem no protocolo muda, por isso não houve teste de atualização com dados. Voltar de
versão só perde os consertos.
