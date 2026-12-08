# Plano: o agente orienta como subir um projeto (roteiro de deploy)

> Status: implementado em 2026-12-08, para a versão v0.1.131.

## O problema

Uma pessoa com pouca experiência subiu um frontend e o agente (MCP) avisou que já havia um banco
compartilhado. Isso aconteceu por iniciativa do agente: nada no manual mandava procurar uma instância
antes de criar outra. Também não havia orientação sobre segredos, usuário inicial, migrações, seed,
testes e lint.

## O que muda (só no daemon)

- Ferramenta MCP nova, `deploy_guide`: roteiro em `api/agent/deploy_guide.md`. Cobre leitura do
  repositório, reaproveitamento da Infra (bancos, filas, cache, storage) e volumes, segredos, API,
  frontend, worker e agendados, e jobs de lint, testes, migrações e seed com Dockerfile e compose.
- As instruções do MCP e o manual mandam ler o roteiro antes de criar qualquer coisa.
- Rede de segurança: se um agente cria banco, fila ou storage (`WizardCreate`/`InfraCreate`) e já há
  instância compartilhada do mesmo motor, a resposta traz um `aviso`. Nada é recusado nem desfeito.

## Decisões

- **O agente orienta, não faz sozinho** (pedido do dono): mostra o plano e só executa o aprovado.
- **Senhas com no mínimo 16 caracteres.** O pedido inicial falava em 8 para senhas digitadas por
  pessoas; o dono voltou atrás por reduzir a segurança. O gerador não mudou. JWT: 50.
- GUI e webui não mudam: não há tela nova.

## Atualizar um servidor em produção

Não há mudança de dados, de YAML, de tabela, de nome de recurso nem de comando do protocolo. Muda só o
texto entregue ao agente, uma ferramenta a mais e um campo `aviso` a mais numa resposta do MCP. Por isso o
teste de atualização com dados não se aplica e voltar de versão é seguro.

## Limites

O roteiro é orientação: o daemon não obriga o agente a segui-lo. Só o aviso de instância existente é
automático, e ele chega depois da criação.
