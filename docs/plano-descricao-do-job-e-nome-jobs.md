# Descrição do job e o nome "Jobs" na interface

Status: implementado em 2026-12-07 (entrega autônoma).

## O problema

1. Um job só tinha nome e compose. Para saber o que `reset-all` faz era preciso ler o compose (ou o
   repositório dele). Um agente, ou uma pessoa, podia rodar um job que apaga dados sem saber.
2. A mesma coisa tinha dois nomes: "Schedules" na barra lateral e "Jobs" na aba do projeto, no botão
   "Novo job" e em todo o protocolo (`JobCreate`, `JobRunNow`…).

## Decisão sobre o nome

Fica **Jobs** em todo lugar que a pessoa lê. Motivos: o protocolo, a API e os agentes já falam "job";
agendamento é opcional (job manual e job de pré-deploy não têm), então "Schedules" descreve só uma parte;
e trocar o sentido inverso exigiria renomear comandos, o que quebraria clientes.

Os identificadores internos (`view = "schedules"`, `schedules.component.gv`, `screens/schedules.js` e as
chaves de tradução `schedules.*`) continuam como estão: ninguém os vê e renomear só criaria risco.

## O modelo

Igual à descrição do serviço (v0.1.99):

- `Job.description: Option<String>`, até 4000 caracteres, aparada; vazia = sem descrição.
- `JobCreate.description` opcional.
- `JobUpdate.description`: **ausente mantém** a gravada, `""` apaga. É o que protege a descrição quando um
  app antigo pausa um job ou edita as variáveis dele (o `JobUpdate` reenvia o job inteiro).
- `JobDescriptionSet {job_id, description}` (nível operador): grava só ela.
- Ferramenta MCP nova, `list_jobs`: id, nome, projeto, gatilho, agendamento, última execução e a primeira
  linha da descrição, sem compose nem variáveis. O manual do agente manda ler antes de `JobRunNow`.

## A tela (GUI e webui)

- Janela de criar/editar job: campo "Descrição".
- Lista de jobs (tela global e aba do projeto): primeira linha abaixo do nome.
- Painel "Ações do job": o texto, antes do botão de rodar.

## Atualizar um servidor em produção

Nada a fazer. O campo é opcional no YAML de infra e só é gravado quando preenchido; um servidor que
atualiza continua com os mesmos jobs, agendamentos e arquivos. Nenhum campo existente muda de nome ou de
sentido. Os três servidores consultados (Chiquitos, Itemize e o local) estavam na 0.1.91.

**Voltar de versão:** o daemon anterior lê o YAML (ignora o campo), mas ao regravar o projeto perde as
descrições. O resto fica intacto.

**App antigo com daemon novo:** funciona; não mostra a descrição e não a apaga.

## Fica para depois

- Descrição de projeto no `list_jobs` e "editada em".
