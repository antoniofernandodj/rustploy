# Plano: "‹ projeto" leva ao projeto certo e o aviso de tags só sai quando alguém pede

> **Estado:** implementado no daemon 0.1.120 (v0.1.158). Só a web UI muda.

## Os problemas

1. **"‹ projeto" abria o projeto errado.** Na tela do serviço, o botão mostra o nome do projeto do serviço, mas abria o
   último projeto visitado. Quem chegava ao serviço por "Em execução" ou por um aviso caía em outro projeto, ou numa tela
   vazia se ainda não tivesse aberto nenhum.
2. **"erro ao listar tags" sem ninguém pedir.** Ao abrir um serviço de imagem, a web UI já busca as tags do repositório no
   registry embutido. Num servidor sem esse registry, ou com uma imagem de fora dele, a busca falha e o aviso de erro
   aparecia a cada serviço aberto.

## A correção

1. O botão abre o projeto **do serviço** (`spec.project_id`). Serviços da seção Infra seguem com o botão "‹ Infra".
2. A busca feita ao abrir a tela é silenciosa quando falha. Escolher um repositório continua avisando do erro.

## Os dois clientes

O app desktop não tem nenhum dos dois problemas e não muda: não há nele o botão "‹ projeto", e a falha das tags aparece como
texto no próprio campo, sem aviso por cima da tela.

## Atualizar um servidor em produção

É seguro e não pede ação manual. Mudam só HTML e JavaScript embutidos no daemon: nenhum comando, campo gravado, tabela, YAML,
rede, volume, domínio ou configuração. Por isso o teste de atualização com dados não se aplica, e não havia o que conferir nos
servidores. Voltar para a 0.1.119 não perde nada.

## Como foi provado

Dois testes no Chrome sem janela, contra os arquivos que o daemon serve (`headless_tests.rs`):
`service_screen_returns_to_its_own_project` (clica no botão, vindo de outro projeto e de nenhum) e
`opening_an_image_service_is_quiet_when_tags_fail`. Os dois falham no código da 0.1.119.
