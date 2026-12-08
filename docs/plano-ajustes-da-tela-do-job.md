# Plano: ajustes da tela do job

> Pedido do dono em 2026-12-08, depois de testar a v0.1.128. **Implementado** (v0.1.129).

## O que estava errado

1. Abrir um item da tela **Infra** piscava o destaque da barra lateral em **Projetos**: o app marcava "não é
   infra" e só corrigia depois de consultar o daemon.
2. Na **tela do job** nenhum item da barra ficava destacado.
3. **Voltar** do job para um serviço montava a aba General e só depois trocava para a aba Jobs.
4. Sobraram a tela/janela antiga de **variáveis e secrets** e a janela de **edição** do job, que repetiam o que a
   tela do job deve fazer.

## Como fica (app e web UI)

- O destaque sai certo já no clique. Na tela do job ele é de quem a abriu: **Jobs**, **Projetos** ou **Infra**.
- Voltar reabre o serviço ou o projeto direto na aba em que se estava.
- Na tela do job, **Geral** é o formulário inteiro (fonte Compose ou Git, repositório, branch, caminho do compose,
  main service, recorrência) com **Salvar**; **Variáveis** edita variáveis e secrets ali mesmo; nome e descrição
  continuam no cabeçalho.
- Somem o botão de variáveis dos cards, a janela de variáveis e a janela de edição. A janela **Novo job** continua
  só para criar e, ao criar, abre a tela do job.

## Atualizar um servidor em produção

Só interface. Nenhum comando, campo ou formato muda; por isso não há teste de atualização com dados nem consulta aos
servidores. Voltar de versão não perde nada.
