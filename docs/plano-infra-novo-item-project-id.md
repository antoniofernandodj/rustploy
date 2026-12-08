# Correção: criar item de Infra falhava na web UI

> Pedido do dono em 2026-12-08. **Implementado** (v0.1.130, daemon 0.1.101).

**O problema.** Na web UI, "Novo item" da Infra enviava `project_id: null` quando nenhum projeto tinha sido aberto, e o
daemon recusava o comando antes de chegar ao código, que ignora esse campo.

**A correção.** O daemon aceita `project_id` ausente ou `null`; a web UI envia texto vazio; o assistente comum
(`WizardCreate`) recusa vazio com "informe o projeto do serviço". O app desktop já enviava vazio e funcionava.

**O que não muda.** O item de Infra continua guardado no projeto interno "Infra" (rede, volumes e dados dos itens
existentes dependem dele).

## Atualizar um servidor em produção

Nada gravado muda e o protocolo só aceita mais do que antes. Sem teste de atualização com dados por isso.
