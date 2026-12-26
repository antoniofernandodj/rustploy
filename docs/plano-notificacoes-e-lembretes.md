# Plano: notificações, lembretes e e-mail

> **Status (2026-12-26): proposta, nada implementado.** As decisões que dependem do dono estão na §11, cada uma com o
> padrão que este plano assume.

## 1. O problema

Você alugou uma VPS e ela vence em um ano. Ninguém lembra de uma data dessas sozinho, e esquecer custa o servidor.

Hoje o Rustploy só avisa enquanto o app desktop está aberto: as notificações do sininho nascem **dentro do app** e ficam
gravadas no computador dele. O daemon, que é quem fica ligado o ano inteiro, não guarda nem envia aviso nenhum.

O que falta:

1. cadastrar um lembrete com data ("a VPS vence em 26/12/2027, me avise 30 dias antes");
2. na hora marcada, o **daemon** mandar o e-mail, mesmo sem ninguém conectado;
3. o app ou a web UI mostrar o aviso na mesma hora, se estiver aberto, ou assim que alguém entrar;
4. servidor de e-mail, destinatários, modelos de mensagem e variáveis cadastrados no próprio Rustploy.

### E o certificado TLS?

**Para os domínios servidos pelo Rustploy, não precisa de lembrete.** O certificado do Let's Encrypt não é anual: vale 90
dias, e o daemon já o renova sozinho por volta do 60º dia (confere a cada 12 horas).

O risco é outro: se a renovação **falhar** (DNS mudou, porta 80 fechada), hoje isso só aparece no log do daemon, e você
descobre quando o navegador recusa o site. Então o certificado entra aqui como um **aviso automático**: o daemon olha a
validade e avisa sozinho quando algo dá errado (§6). Lembrete manual só faz sentido para certificado comprado fora do
Rustploy.

## 2. Como fica para quem usa

**Uma vez só, em Settings → E-mail:** servidor, porta, segurança, usuário, senha, remetente e destinatários. O botão
**Enviar teste** manda um e-mail de verdade e, se falhar, diz em qual etapa.

**O lembrete da VPS**, na tela nova **Notificações → Lembretes**:

```
Título        Renovar a VPS
Vence em      26/12/2027   às 09:00      [ +1 mês ] [ +11 meses ] [ +1 ano ]
Repete        ( ) não   (•) todo ano   ( ) a cada [__] meses
Avisar        [x] 30 dias antes   [x] 7 dias antes   [ ] 1 dia antes   [x] no dia   [+ outro]
Por e-mail    [x] para: Eu
Modelo        Vencimento (padrão)
Link          https://painel-do-provedor.exemplo
Variáveis     provedor = …    valor = …

Você será avisado em:  26/11/2027 09:00 · 19/12/2027 09:00 · 26/12/2027 09:00     [ Ver o e-mail ]
```

A linha "Você será avisado em" é calculada pelo daemon, com a mesma função que dispara os avisos. É a conferência de que
"daqui a 11 meses" caiu no dia certo.

**Por que pedir o vencimento, e não a data do aviso?** Porque o que se sabe de cor é quando a VPS vence, e um aviso só é
frágil: um e-mail perdido e acabou. Com o vencimento, o mesmo cadastro gera vários avisos e a mensagem sabe dizer "faltam
30 dias". Quem quer **uma data exata e um aviso só** põe essa data em "Vence em" e marca apenas "no dia".

**No dia 26/11/2027, às 09:00:** o daemon registra a notificação e manda o e-mail. Com o app ou a web UI abertos, ela
aparece em até uns 30 segundos. Sem ninguém conectado, fica guardada e aparece no próximo acesso.

A notificação tem dois botões:

| Botão | O que faz |
|---|---|
| **Entendi** | tira do sininho. Os próximos avisos (7 dias, no dia) continuam |
| **Já renovei** | encerra este vencimento: cancela os avisos que faltavam. Se repete todo ano, passa a valer o de 2028 |

## 3. O que "consumir" quer dizer aqui

Se a notificação fosse apagada do backend no instante em que um cliente a recebesse, um aviso que piscou numa aba esquecida
teria sumido para sempre. Por isso são dois momentos separados:

- **mostrada**: o cliente exibiu o aviso. Cada cliente lembra do que já exibiu, só para não repetir o pop-up;
- **lida**: alguém clicou em "Entendi" ou "Já renovei". Só aqui ela é consumida, **no daemon**, e some de todos os
  clientes de uma vez. Leu no desktop, não aparece mais na web UI.

A leitura é por servidor, não por pessoa, porque o Rustploy não tem usuários: quem entra usa a mesma chave.

## 4. Onde guardar: YAML ou SQLite?

**Nos dois, cada coisa no seu lugar**, e o YAML separado que você imaginou é a escolha certa. O Rustploy já segue uma regra:
o que a pessoa **configura** mora no YAML da infra (vai para o git e volta numa recuperação); o que **acontece** o tempo
todo mora no SQLite (geraria um commit a cada evento).

| Dado | Onde | Por quê |
|---|---|---|
| Servidor de e-mail, destinatários, modelos, lembretes | **`notifications.yml`**, no estado da infra | se a VPS morrer, os lembretes voltam junto com a infra |
| "Já renovei até tal vencimento" | **`notifications.yml`**, no lembrete | é uma decisão da pessoa, rara; sem ela, um servidor recuperado cobraria o que já foi pago |
| Notificações geradas e se foram lidas | **SQLite** | histórico, muda sozinho |
| Fila de e-mails: tentativas, erros, próximo envio | **SQLite** | muda a cada tentativa |

**Por que não no `settings.yml`, que já existe?** Por causa do caminho de volta. Um daemon antigo que leia um `settings.yml`
com chave desconhecida a **descarta** na próxima gravação: um downgrade apagaria os lembretes em silêncio. Um arquivo que ele
não conhece fica intocado. É o mesmo arranjo do `remotes.yml`, que também só passa a existir quando há algo para guardar.

A senha do e-mail é gravada cifrada (`ENC[age:…]`), para a chave do servidor e a de recuperação, e nunca volta para a tela:
os clientes só sabem que "há uma senha gravada". Os **endereços** dos destinatários ficam em texto claro nesse arquivo, como
o e-mail do Let's Encrypt já fica no `settings.yml`; mantenha o repositório da sincronização privado.

```yaml
# notifications.yml
email:
  enabled: true
  host: smtp.exemplo.com
  port: 587
  security: starttls            # starttls | tls | none
  username: avisos@exemplo.com
  password_enc: ENC[age:…]
  from_name: Rustploy
  from_address: avisos@exemplo.com
  language: pt-BR               # idioma do modelo padrão e formato das datas
recipients:
- { id: rcp_01…, name: Eu, address: eu@exemplo.com }
templates:                      # só os criados ou alterados; o padrão vem no binário
- id: tpl_01…
  name: Cobrança
  subject: "{{title}}: {{days_left_text}}"
  body: |
    {{description}}

    Provedor: {{provedor}}
    Vencimento: {{due_date}}
reminders:
- id: rem_01…
  title: Renovar a VPS
  description: Plano anual, pagar pelo painel do provedor.
  due_at: 2027-12-26T09:00:00-03:00
  every_months: 12              # ausente = não repete
  advance_days: [30, 7, 0]      # 0 = no dia
  recipient_ids: [rcp_01…]      # vazio = só no app
  template_id: tpl_01…          # ausente = o padrão
  link: https://painel-do-provedor.exemplo
  variables: { provedor: Exemplo, valor: "R$ 480,00" }
  enabled: true
  since: 2026-12-26T12:00:00Z   # avisos anteriores ao cadastro não disparam
  # handled_through: …          # gravado pelo "Já renovei"
```

```sql
CREATE TABLE IF NOT EXISTS notification (
  id TEXT PRIMARY KEY,            -- ntf_…
  dedupe_key TEXT NOT NULL UNIQUE,-- "reminder:<id>:<vencimento>:<antecedência>"
  source TEXT NOT NULL,           -- reminder | certificate | email
  source_id TEXT,
  severity TEXT NOT NULL,         -- info | warning | critical
  title TEXT NOT NULL,
  body TEXT NOT NULL,
  link TEXT,
  due_at TEXT,
  created_at TEXT NOT NULL,
  read_at TEXT
);
CREATE TABLE IF NOT EXISTS notification_delivery (
  id TEXT PRIMARY KEY,            -- usado também no Message-ID
  notification_id TEXT NOT NULL REFERENCES notification(id) ON DELETE CASCADE,
  recipient TEXT NOT NULL,
  subject TEXT NOT NULL,          -- já montado: toda tentativa envia o mesmo texto
  body_text TEXT NOT NULL,
  body_html TEXT NOT NULL,
  status TEXT NOT NULL,           -- pending | sent | failed
  attempts INTEGER NOT NULL DEFAULT 0,
  next_attempt_at TEXT,
  last_error TEXT,
  sent_at TEXT,
  UNIQUE(notification_id, recipient)
);
```

## 5. Como o daemon dispara, sem falhar nem repetir

```
notifications.yml ──► agendador (30 s) ──► notification ──► snapshot (SSE) ──► app e web UI
                                      └──► notification_delivery ──► carteiro ──► SMTP
validade dos certificados ──► verificador ──► notification
```

**O agendador** acorda a cada 30 segundos, como o dos jobs. Ele **não** guarda "próximo disparo": recalcula, a partir do
cadastro, qual foi o aviso mais recente que já deveria ter saído e confere se ele está no banco. Se não está, grava a
notificação e os e-mails pendentes **na mesma transação**. Daí saem três garantias:

- **Não duplica:** a `dedupe_key` é única. Reiniciar o daemon no meio não gera um segundo aviso.
- **Não perde:** se o servidor estava desligado às 09:00 e voltou às 14:00, o aviso sai às 14:00.
- **Não despeja:** se ficou desligado e três avisos venceram, sai só o mais recente, com o prazo atual.

Limite: um vencimento que passou há mais de 30 dias não dispara. Sem isso, um servidor recuperado do git, que não traz o
histórico do SQLite, mandaria avisos velhos. Pelo mesmo motivo o agendador espera enquanto há uma recuperação em andamento,
como o dos backups já faz.

**Datas.** O vencimento é gravado com o fuso de quem cadastrou (`-03:00`), e não em UTC como os jobs: 09:00 é 09:00 para
você, mesmo com a VPS em outro país. A repetição é sempre contada do vencimento original, então "todo dia 31" cai em 28/02 e
volta para 31/03, sem escorregar. Limitação aceita: num país com horário de verão o aviso pode sair uma hora deslocado em
parte do ano. O Brasil não tem horário de verão desde 2019, e evitá-lo pediria embutir a base mundial de fusos.

**O carteiro** cuida da fila de e-mail:

- uma mensagem por destinatário, para um endereço errado não derrubar os outros;
- se falhar por motivo passageiro, tenta de novo em 1 min, 5 min, 15 min, 1 h, 6 h e depois a cada 12 h, por 3 dias;
- erro definitivo (senha recusada, endereço inexistente) para na hora;
- ao desistir, cria uma notificação no app: "Não consegui enviar o e-mail de *Renovar a VPS*", com o motivo.

Uma queda exatamente entre o servidor aceitar a mensagem e o daemon anotar "enviado" pode gerar um e-mail repetido. Entre
repetir e perder um aviso de vencimento, repetir é o erro certo. O `Message-ID` fixo por entrega ajuda a caixa de entrada a
reconhecer a cópia.

## 6. Avisos que o sistema cria sozinho

**Certificado TLS.** Ao fim da verificação que já roda a cada 12 horas, o daemon lê a validade **de dentro do certificado**:

- a renovação falhou e faltam 20 dias ou menos → aviso, com o domínio e o motivo da falha;
- faltam 7 dias ou menos → aviso crítico;
- renovou → o aviso pendente é marcado como lido.

> **Achado no caminho.** Hoje o daemon decide se um certificado está velho pela **data de modificação do arquivo**, não pela
> validade (`features/ingress/tls.rs::cert_file_expires_soon`). Se a pasta for restaurada ou copiada, a data vira "hoje" e um
> certificado quase vencido passa por novo: não é renovado e expira. A Fase 4 troca isso pela validade real.

**O próprio e-mail.** Este é o ponto fraco de um lembrete para daqui a 11 meses: a senha do e-mail pode ser trocada em março,
e você só descobriria em novembro, quando o aviso não chegasse. Por isso, uma vez por semana, o daemon conecta e faz login no
servidor de e-mail **sem enviar nada**. Se falhar, aparece um aviso no app, com meses de folga para consertar.

**Fora do primeiro corte:** deploy que falhou, backup que falhou, disco cheio, e outros canais (Telegram, Discord, webhook).
A tabela já nasce com `source` e a entrega já é separada da notificação, então eles entram depois sem refazer nada. É o
item 2 da prioridade 1 de `docs/comparacao-dokploy.md`.

## 7. E-mail

### Envio

Crate **`lettre`**, só com TLS em `rustls` (`default-features = false`; features `builder`, `smtp-transport`,
`tokio1-rustls`, `ring`, `webpki-roots`). A regra do daemon de usar hyper puro vale para HTTP; SMTP é outro protocolo, e
escrever à mão autenticação, acentos no assunto e mensagem em duas versões seria trocar uma peça testada por bugs nossos.

Verificado em 2026-12-26, num projeto separado, com a 0.11.26: compila no toolchain fixado (1.100.0) sem puxar OpenSSL,
codifica acento no assunto e neutraliza quebra de linha injetada nele. **Não** verificado: envio a um servidor real e o
quanto o binário cresce.

### Teste de conexão que explica

O botão **Enviar teste** diz onde parou: endereço não encontrado, porta sem resposta, TLS recusado, login recusado ou
destinatário recusado. Duas dicas aparecem junto do erro, porque são as causas mais comuns:

- **porta sem resposta:** muitos provedores de VPS bloqueiam a saída de e-mail (a 25 quase sempre; às vezes 465 e 587).
  Tentar a 587, depois a 2525 se o serviço de e-mail oferecer, ou pedir o desbloqueio ao provedor;
- **login recusado no Gmail e parecidos:** é preciso uma "senha de app", não a senha normal da conta.

`security: none` só é aceito sem usuário e senha: a senha nunca trafega sem criptografia.

### Modelos e variáveis

Um modelo tem **assunto** e **corpo**, em texto simples, com `{{variável}}`. O daemon gera as duas versões da mensagem: o
texto puro e um HTML com visual pronto (título, prazo em destaque, corpo e um botão se houver link). Você escreve o conteúdo e
não precisa mexer em HTML, que se comporta diferente em cada programa de e-mail.

| Variável | Exemplo |
|---|---|
| `{{title}}` · `{{description}}` · `{{link}}` | o que foi cadastrado no lembrete |
| `{{due_date}}` · `{{due_time}}` | `26/12/2027` · `09:00` |
| `{{days_left}}` · `{{days_left_text}}` | `30` · `faltam 30 dias` / `vence hoje` / `venceu há 2 dias` |
| `{{server_name}}` | o domínio da API, ou o nome da máquina |
| as suas (`{{provedor}}`, `{{valor}}`…) | o campo **Variáveis** do lembrete |

- Os nomes da tabela são reservados: uma variável sua não os substitui.
- Um lembrete que use um modelo com variável sem valor **não salva**, e a mensagem diz qual falta. O erro aparece hoje, e
  não daqui a 11 meses no meio do e-mail.
- Se o modelo for editado depois e ficar incompleto, o aviso sai mesmo assim, com o espaço vazio. Nunca deixa de sair.
- Todo valor é escapado no HTML. Não há condição nem laço: é substituição, não uma linguagem.
- Um modelo em uso não pode ser apagado; a tela diz quais lembretes o usam.

O modelo padrão, no caso da VPS:

```
Assunto:  Renovar a VPS: faltam 30 dias

  Renovar a VPS
  Faltam 30 dias · vence em 26/12/2027

  Plano anual, pagar pelo painel do provedor.

  [ Abrir link ]

  Enviado pelo Rustploy em meu-servidor
```

## 8. Protocolo e permissões

| Comando | Nível | O que faz |
|---|---|---|
| `NotificationList { unread_only, before, limit }` | Observer | caixa de entrada, com a situação de cada e-mail |
| `NotificationMarkRead { ids }` · `NotificationMarkAllRead` | Operator | consome |
| `NotificationEmailRetry { id }` | Operator | "Reenviar": devolve à fila os e-mails que falharam |
| `ReminderList` | Observer | lembretes com o próximo aviso já calculado |
| `ReminderPreview { reminder }` | Observer | datas dos avisos e o e-mail montado, sem gravar |
| `ReminderMarkHandled { id, due_at }` | Operator | "Já renovei" |
| `ReminderCreate` · `ReminderUpdate` · `ReminderDelete` | Admin | |
| `NotificationTemplateList` | Observer | |
| `NotificationTemplateSave` · `NotificationTemplateDelete` | Admin | |
| `EmailSettingsGet` | Observer | devolve `password_set`, nunca a senha |
| `EmailSettingsSet` · `EmailSettingsTest` · `EmailSettingsClear` | Admin, **proibido ao agente** | leva a senha |
| `EmailRecipientSave` · `EmailRecipientDelete` | Admin, **proibido ao agente** | ver abaixo |

- **Agente (MCP).** Pode criar um lembrete ("me lembre de renovar o domínio em março"), mas só escolhe entre destinatários
  que uma pessoa já cadastrou. Sem isso, um agente enganado poderia mandar conteúdo do servidor para qualquer endereço.
- **Entrega aos clientes.** Uma seção nova no snapshot, `notifications` (as não lidas e o total), resolve os dois casos sem
  evento novo: quem conecta recebe o snapshot inteiro, e quem já está conectado recebe a mudança em cerca de 2 segundos.
- **Quem entra com a chave de visitante** não recebe o snapshot, por desenho; a tela dele usa `NotificationList`.
- **Rede de servidores.** No `RemoteRpc` passam só `NotificationList` e `ReminderList`. A allowlist é exaustiva, então o
  compilador cobra a decisão de cada comando novo.

## 9. Telas (os dois clientes)

| Peça | App desktop | Web UI |
|---|---|---|
| **Sininho** | já existe na barra; passa a juntar os avisos do daemon com os locais | novo, na barra do topo, com contador; também no celular |
| **Aviso na hora** | notificação do sistema, inclusive recolhido na bandeja | toast. Notificação do navegador é opcional, atrás de um botão |
| **Notificações** (tela nova) | mini-app, com abas **Caixa de entrada** e **Lembretes** | item no menu lateral, mesmas abas |
| **Settings → E-mail** (aba nova) | servidor, destinatários e modelos | igual |

- **Sininho do desktop.** Os avisos atuais (deploy, git, versão nova) continuam locais nesta entrega. Os do daemon entram na
  mesma lista, e "Entendi" neles chama o daemon em vez do `storage`.
- **Caixa de entrada.** Mostra também a situação do e-mail: "enviado", "tentando de novo às 10:15" ou "falhou: login
  recusado", com **Reenviar**.
- **Sem e-mail configurado,** o lembrete pode ser criado do mesmo jeito, só com aviso no app, e a tela diz isso.
- Convenções de sempre: textos em `en` e `pt-BR`, `data-label` nas tabelas da web UI, 79 colunas em `.gv` e `.luau`, tipos
  gerados por `make luau-types`.

## 10. Fases

Cada fase é útil sozinha e termina com o critério provado.

**Fase 1, lembrete com aviso no app.** `notifications.yml`, tabelas, agendador, comandos, seção do snapshot, sininho e aba
Lembretes nos dois clientes.
*Pronto quando:* um lembrete para daqui a 2 minutos aparece nos dois clientes abertos; um que vence com tudo fechado aparece
ao entrar; ler num deles some do outro.

**Fase 2, e-mail.** `lettre`, Settings → E-mail, destinatários, modelo padrão, fila com novas tentativas e teste explicado.
*Pronto quando:* o e-mail chega a uma caixa real; com o servidor SMTP desligado na hora do aviso e religado depois, chega um
e só um.

**Fase 3, modelos e variáveis.** Editor com prévia ao lado e campo Variáveis no lembrete.
*Pronto quando:* o que a prévia mostra é byte a byte o que é enviado.

**Fase 4, avisos do sistema.** Certificados (com a correção da validade) e a conferência semanal do e-mail.
*Pronto quando:* um certificado de teste perto de vencer gera aviso, e uma pasta com data adulterada não engana mais a
renovação.

**Fase 5, acabamento.** Botão "Adicionar ao calendário" (arquivo `.ics`), manual do agente, página nas docs (pt e en).

As fases 1 e 2 já resolvem o caso da VPS. Recomendo publicar as duas juntas.

### Por que o `.ics` está na lista

O lembrete mora no servidor cujo vencimento ele avisa. Se a VPS sair do ar por outro motivo, o aviso não sai. Uma cópia no
calendário do celular não depende do servidor, e custa um arquivo de dez linhas.

### Onde mexe

| Lugar | O quê |
|---|---|
| `domain/notification.rs` | tipos e o **cálculo das datas**, função pura que recebe `now` |
| `store/infra/model.rs` | `notifications.yml`: ler, gravar, validar, `is_state_file` |
| `store/infra/repo.rs` | `apply_files` apaga o arquivo que sumiu do git (hoje só `projects/` e `remotes.yml`) |
| `store/infra/audit.rs` | acusar `password_enc` em claro |
| `store/notifications.rs`, `store/mod.rs` | as duas tabelas |
| `features/notifications/` | `scheduler`, `delivery`, `template`, `certificates`, `context` |
| `platform/smtp.rs` | o envio com `lettre` e a tradução dos erros |
| `features/state_git/` | `restore_if_virgin` considera limpo um servidor sem projetos: passar a olhar os lembretes também, para o git não sobrescrevê-los |
| `bootstrap/workers.rs` | ligar o agendador e o carteiro |
| `api/handlers/notifications/`, `api/agent/`, `features/remote_network/allowlist.rs`, `api/http/snapshot.rs` | comandos, permissões, snapshot |
| `webui/`, `rustploy-gui/views/` | §9 |

### Testes

- **Datas, sem esperar 11 meses:** o cálculo recebe `now`, então o teste "anda" no tempo. Casos: o exemplo da VPS, dia 31,
  29 de fevereiro, daemon desligado na hora, três avisos atrasados, cadastro com antecedência já passada, "Já renovei" antes
  do vencimento, edição da data.
- **E-mail:** um servidor SMTP falso no próprio teste (aceita, recusa login, cai no meio, rejeita o destinatário) e uma
  rodada manual com o Mailpit em container, para ver o HTML.
- **Atualização:** um servidor com dados não ganha `notifications.yml` nem diff no git até alguém cadastrar algo.
- **Volta à versão anterior:** o daemon antigo abre o mesmo estado e não apaga o arquivo, com a sincronização git ligada.
- **Recuperação:** servidor novo restaurado do git tem os lembretes, abre a senha e não repete avisos velhos.

## 11. Decisões do dono

1. **Só e-mail na primeira entrega?** O plano assume que sim. Telegram, Discord e webhook ficam para depois.
2. **Pedir o vencimento e a antecedência**, em vez da data do aviso? O plano assume que sim, pelo motivo da §2.
3. **O e-mail repete até alguém clicar em "Já renovei"?** O plano assume que não: saem só os avisos marcados. Insistir todo
   dia treina a pessoa a ignorar.
