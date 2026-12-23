> Pergunta: "quem pode o quê e o que é auditado?"
> Público: Arquiteto de schema e operação
> Dono: equipe do wyd-db

**Estado:** proposto.

A segurança do `wyd-db` é feita de três camadas que não se substituem: **privilégio** (quem pode
tocar no quê), **hash** (o que não é reversível) e **auditoria** (o que fica registrado mesmo quando
o resto dá errado). Papel mal escolhido anula as outras duas.

## Papéis do banco

| Papel | Para que existe | Pode | Não pode |
|---|---|---|---|
| `wyd_owner` | dono dos schemas e dos objetos | nada em runtime: é `NOLOGIN` | conectar |
| `wyd_migrator` | aplicar a série | DDL no schema, escrita no ledger | servir requisição de jogo ou portal |
| `wyd_game` | servidor de jogo | escrever o estado vivo do jogo | ler dado de pessoa do portal, fazer DDL |
| `wyd_portal` | BFF do portal | ler identidade/sessão e escrever em `ops` | escrever estado vivo; conceder item direto (só via `delivery_queue`) |
| `wyd_admin` | serviço `wyd-admin` (staff) | escrever nas tabelas do C4 em `game` — inclusive `game.market_escrow` — e `INSERT` em `ops.audit_log` | escrever em `portal`/`content`, `DELETE` fora de `game.character_item`, DDL |
| `wyd_read` | operação e BI | `SELECT` nas views | escrever qualquer coisa |

Os papéis nascem **fora da série**, no provisionamento (`ADR-DB-0001`), porque criar papel exige
privilégio de cluster e a série roda como `wyd_migrator`. O runner recusa conexão que não seja
`wyd_migrator`; a única saída é `WYD_MIGRATE_ALLOW_SUPERUSER=1`, restrita a desenvolvimento e
sempre logada.

`wyd_admin` entrou quando o dono fechou `M27` na opção A + S1 + C1 + D1: a forma do
papel, o privilégio por tabela e o arquivo do `GRANT` estão na seção "Decisão — papel `wyd_admin`
(`LAC-ADM-01`)", abaixo, que registra a escolha e as alternativas recusadas.

As DSNs são **segredo** — a senha viaja dentro da string, e nunca são logadas em claro. Nome, leitor de
cada DSN e a classificação segredo × dado de instalação estão em `docs/planos/proposta-reorganizacao-em-camadas.md` §3; a regra de
credencial, em §7.

**Fora do contrato:** outros segredos do repositório — o `SESSION_SECRET` do portal é um deles —
**não** são lidos pelo `wyd-db` e não entram no contrato de ambiente
(`docs/planos/proposta-reorganizacao-em-camadas.md` §3 e §7). Com cookie opaco e só o `sha256` no banco (`A16`), a 0.1.0 pode não
precisar de segredo de assinatura nenhum; se algum sobreviver, é do portal, e esta página não é o dono
do nome.

## Nota de privacidade — `identifier_hash`

`ops.login_attempt.identifier_hash` é `sha256` do `email_fold`/`login_fold`, **sem segredo**. Isso
impede listar endereços, mas não impede **confirmar** um candidato: quem suspeita do e-mail calcula o
hash e compara. A decisão (`M32`, `Q-DP-3`) mantém `M6` como está e trata o risco por
duas vias já existentes: `wyd_game` e `wyd_portal` só têm `INSERT` na tabela, e a coluna não sai em
export nem vira consulta de BI. Trocar a derivação para `HMAC-SHA256` fecharia o ataque e exigiria
reabrir `M6` e criar segredo de hash no contrato de ambiente (`docs/planos/proposta-reorganizacao-em-camadas.md` §3 e §7).

## Decisão — papel `wyd_admin`

**Estado: decidida — A + S1 + C1 + D1.** O papel entrou em `ROLES`
(`docs/planos/proposta-reorganizacao-em-camadas.md` §2) e no golden `db/roles.sql`; o `GRANT` é o `0026_admin_grants.sql`
(`ddl-confirmado.md` §5.32, página `migrations/0026_admin_grants.md`). `M27` está fechada em
`planejamento-0.1.0/wyd-db/lacunas.md` §2.3 e `LAC-ADM-01` fechou com ela.

**O que o serviço `wyd-admin` precisa.** As rotas de ação do C4 (`wyd-admin/docs/arquitetura/contrato-c4.md`
§4) escrevem nas tabelas de `game` listadas abaixo e em `ops.audit_log`; `POST /broadcasts` (§4.5) não grava
tabela de jogo. O `USAGE` em `game` abre o schema, não a escrita: o privilégio vem de `INSERT`/`UPDATE` por
tabela. A única rota que pede `DELETE` é a custódia (§4.9), em `game.character_item`.

| Tabela | Rota do C4 | Privilégio mínimo | Por que |
|---|---|---|---|
| `game.account_moderation` | §4.1 | `SELECT`, `INSERT`, `UPDATE` | upsert do bloqueio, conferindo `expected_blocked` |
| `game.account_wallet` | §4.2 | `SELECT`, `UPDATE` | trava, confere `expected_coin` e grava o saldo |
| `game.account_ledger` | §4.2 | `SELECT`, `INSERT` | linha de lançamento com `balance_after`, devolvida no `200` |
| `game.server_channel` | §4.3 | `SELECT`, `UPDATE` | estado do canal 1–10 |
| `game.session` | §4.4 | `SELECT`, `UPDATE` | `released_at`/`released_reason` só depois do ack |
| `game.city` | §4.6 | `SELECT`, `UPDATE` | alíquota com `expected_tax_rate_bps` |
| `game.item_price` | §4.7 | `SELECT`, `INSERT`, `UPDATE` | preço global: `INSERT` na linha ausente e `UPDATE` com os dois `expected_*` |
| `game.character_item` | §4.9–§4.12 | `SELECT`, `INSERT`, `DELETE` | custódia: a instância sai da mochila (única exceção de `DELETE`) e volta na entrega/devolução |
| `game.character` | §4.9–§4.12 | `SELECT` | conferir o titular do item antes de custodiá-lo |
| `game.market_escrow` | §4.9–§4.12 | `SELECT`, `INSERT`, `UPDATE` | custódia: a linha nasce `retido` e muda para `entregue`/`devolvido` (`GRANT` em `0028_portal_market.sql`) |
| `ops.audit_log` | todas | `INSERT` + `SELECT (id)` | auditoria da ação e retorno do `audit_id` |

### Decisões registradas e alternativas (M27)

#### 1. Forma do papel

| Opção | Forma | Consequência |
|---|---|---|
| **A ** | `wyd_admin` com `LOGIN`, sem membership, senha própria por ambiente e DSN nova (`WYD_DB_URL_ADMIN`) | papel separado e atribuível; custo: mais um segredo a provisionar e rotacionar (`wyd-ops`) |
| B (não escolhida) | `wyd_admin` sem `LOGIN`, com o processo do admin fazendo `SET ROLE` a partir de uma credencial existente | economizaria uma DSN, mas o runtime passaria a carregar a credencial mais ampla e o `SET ROLE` viraria parte do contrato |
| C (recusada) | conceder a escrita em `game` a `wyd_game`, sem papel novo | ampliaria o runtime de jogo com escrita de staff e misturaria duas atribuições; contrariaria `ADR-DB-0001` e o princípio de credencial por runtime |

#### 2. Leitura nas tabelas do C4

| Opção | Forma | Consequência |
|---|---|---|
| **S1 ** | `SELECT` nas sete tabelas | cobre `expected_*`, `WHERE` e `RETURNING` sem depender de leitura em outra tabela; é o menor conjunto que faz o contrato funcionar |
| S2 (não escolhida) | `SELECT` por coluna, só nas conferidas e devolvidas | reduziria a leitura, mas cada mudança de resposta do C4 viraria mudança de `GRANT` |
| S3 (recusada) | nenhum `SELECT` | `RETURNING` e `expected_*` exigem leitura; sem ela, §4.1–§4.7 não fechariam |

#### 3. Auditoria

| Opção | Forma | Consequência |
|---|---|---|
| **C1** | `USAGE` em `ops` + `INSERT` em `ops.audit_log` + `SELECT (id)` | `USAGE` dá acesso ao schema, não às tabelas; o `SELECT (id)` permite devolver `audit_id`; nenhum DDL novo |
| C2 (não escolhida) | função `SECURITY DEFINER` em `ops`, com `EXECUTE` para `wyd_admin` e sem `USAGE` em `ops` | tiraria do papel o `INSERT` direto, mas criaria objeto novo e um caminho de escrita a mais; exigiria DDL e revisão própria |
| C3 (não escolhida) | `INSERT` sem `RETURNING` | dispensaria `SELECT` em `audit_log`, mas o `200` do C4 perderia `audit_id` — seria mudança de contrato, não de banco |

#### 4. Onde o `GRANT` mora

| Opção | Forma | Consequência |
|---|---|---|
| **D1** | arquivo novo `0026_admin_grants.sql` | não reabriu `0001`; a série passou de 31 para 32 arquivos e as citações de contagem e checks foram atualizadas na mesma entrega. O `0026` foi **emendado** depois com os `GRANT` da custódia (`character_item`, `character`); a série fechou em **34 arquivos e 109 tabelas** naquela data e hoje tem **40 arquivos e 110 tabelas** (`0040_character_last_city`) |
| D2 (não escolhida) | dentro de `0001_bootstrap.sql` | manteria a série em 31 arquivos (hoje **40**, `crates/wyd-db/migrations/`) (à época, com `0030`/`0031`), mas reabriria o DDL de `0001`, que o registro trata como congelável |
| D3 (recusada) | no `db/roles.sql` do provision | `docs/planos/proposta-reorganizacao-em-camadas.md` §1 exclui privilégio de schema da série dali; `roles.sql` cria papel e mexe em `public` |

### Decisão registrada

**Decidido pelo dono: A + S1 + C1 + D1.** Um papel `wyd_admin` com `LOGIN`, `USAGE` em `game` e em `ops`, `SELECT` e
`INSERT`/`UPDATE` nas tabelas do C4, sem `DELETE` fora de `game.character_item`, mais `INSERT` e `SELECT (id)` em
`ops.audit_log`; o `GRANT` entrou no arquivo novo `0026`. Isso mantém a escrita de staff separada da do jogo e do portal, não
reabre DDL aprovado e não cria tabela.

**Emenda (`M31`):** a custódia de item do mercado (`ADM-10`, C4 §4.9–§4.13) escreve
`game.character_item` e lê `game.character`; sem os dois privilégios o contrato aprovado não executava.
O `DELETE` existe **só** na mochila, porque tirar o item do inventário é a operação, e continua fora de
todas as outras tabelas. `game.market_escrow` é escrita por `wyd_admin` e lida (nunca escrita) por
`wyd_game` (`ddl-confirmado.md` §5.34).

**Emenda de preço global (`P`, decidida em 2026-12-22):** a `0041_item_price_global` troca
`game.item_price` para PK `item_index` e concede `INSERT` a `wyd_admin` além do `SELECT`/`UPDATE` de
`0026`, porque a rota §4.7 cria a primeira linha de override; `DELETE` continua negado. A série
segue em 40 arquivos até a execução; o `up` está em `planejamento-0.1.0/wyd-db/lacunas.md` §9.1.1 e o plano em §9.1.2.

**Estado atual:** `ROLES` e o golden `db/roles.sql` (`docs/planos/proposta-reorganizacao-em-camadas.md`) incluem `wyd_admin`, a DSN nova é `WYD_DB_URL_ADMIN` e o `0026` tem os `GRANT` do papel. O `INSERT` em `game.item_price` entra na `0041` (pendente). O papel não altera tabela, coluna nem índice.

A "API interna" nomeia o serviço `wyd-admin`. As quatro tabelas de `portal` de conteúdo são escritas pelo BFF do portal com `wyd_portal`; o `wyd-admin` não as escreve e, para `game` e `ops.audit_log`, usa o papel `wyd_admin` (`0026`), nunca `wyd_portal` para `game`. O DDL não mudou.

### Tabela criada depois da troca não herda o `GRANT`

**Pergunta:** o `0026` precisa de `ALTER DEFAULT PRIVILEGES` para que uma tabela criada depois dele
herde os privilégios do `wyd_admin`? **Decisão: não** — nem precisa, nem deve.

O privilégio do `wyd_admin` é **por rota do C4**, não por schema: `INSERT` aparece em cinco das dez
tabelas de `game` e `UPDATE` em sete (matriz acima), e `ops.audit_log` tem `INSERT` de tabela com
`SELECT` de uma coluna só. `ALTER DEFAULT PRIVILEGES` é uniforme por schema e não conhece coluna, então qualquer
default que cubra as rotas futuras concede a mais nas tabelas em que a rota não pede aquele verbo.

| Opção | Forma | Consequência | Medição |
|---|---|---|---|
| **A** | sem `ALTER DEFAULT PRIVILEGES`; cada tabela nova traz o seu `GRANT` no arquivo que a cria | tabela nova sem `GRANT` responde `42501` ao `wyd_admin`: falha fechada, visível antes do tráfego | tabela criada por `wyd_migrator` sem `GRANT` — `SELECT`, `INSERT`, `UPDATE`, `DELETE` = `f` |
| B (recusada) | default `SELECT, INSERT, UPDATE` em `game` e `INSERT` em `ops` | toda tabela futura nasce gravável pelo staff, inclusive as que nenhuma rota do C4 alcança; o default não distingue `account_wallet` (sem `INSERT`) de `account_moderation` (com) | tabela nova com o default — `sel`/`ins`/`upd` = `t`/`t`/`t` em `game`, `f`/`t`/`f` em `ops` |
| C (recusada) | default amplo + `REVOKE` no arquivo que cria cada tabela | volta a exigir trabalho por tabela e deixa uma janela em que o privilégio a mais existe; não economiza `GRANT`, só o inverte | — |

**Por que B também não serviria para `ops.audit_log`:** `SELECT (id)` é privilégio de coluna, e
`ALTER DEFAULT PRIVILEGES` não aceita coluna — o comando responde `0LP01 default privileges cannot be
set for columns`. Um default de auditoria só poderia ser `SELECT` de tabela, que é exatamente o que C1
recusou.

**Obrigação que a decisão cria.** Tabela nova que ganhe rota do C4 entra com o `GRANT` explícito na
mesma migration, com o privilégio mínimo daquela rota; o teste de ACL confere a matriz. Sem o `GRANT`,
a rota falha no primeiro `INSERT`/`UPDATE` com `42501`, não em produção.

**O que a decisão não muda.** `P-18` continua valendo para os runtimes: o default por schema segue
dando os quatro verbos a `wyd_game` em `game` e a `wyd_portal` em `portal`, e `SELECT` a `wyd_read` em
`ops` e `content` (`0001` §4). A exceção é o papel de staff, cujo privilégio é por tabela.

**Como verificar:** `has_table_privilege('wyd_admin', '<schema.tabela>', '<verbo>')` na tabela nova,
tendo a matriz da seção "Decisão — papel `wyd_admin`" como lista fechada do que pode ser `true`.

**Registrada:** `M29` em `planejamento-0.1.0/wyd-db/lacunas.md` §2.3; o escopo do `0026` fica em
`migrations/0026_admin_grants.md` §2 e a nota de DDL em `ddl-confirmado.md` §5.32.

## O que é hash e com que algoritmo

| Dado | Forma | Regra |
|---|---|---|
| senha do portal (`portal.person`) | `argon2id`, com sal por linha | nunca reversível, nunca comparada em claro |
| PIN de conta de jogo | `argon2id`, com sal por linha | PIN curto não muda o algoritmo: o custo vem do parâmetro, não do tamanho |
| token de sessão do portal | hash do token | o valor em claro existe só no cookie do cliente |
| idempotência de crédito | chave UUID única gerada pelo BFF, janela de 24 h | impede crédito duplicado por reenvio (`M17`, `0011`/`0012`) |

Parâmetro de custo é decisão de instalação, documentada; baixar o custo para "ficar rápido" é
regressão de segurança, não ajuste de performance.

## Política de credencial

- **PIN de conta de jogo:** 4–6 dígitos, 5 falhas consecutivas bloqueiam por 10 minutos, desbloqueio
  só por tempo; `game.account.pin_failure_count` e `pin_locked_until` são os contadores.
- **Login do portal:** o mesmo limiar — 5 falhas/10 min, desbloqueio por tempo, sem intervenção de
  staff; os contadores de `portal.person` passam a ser movidos no login.
- **Senha do portal:** 15–128 caracteres, sem regra de composição, sem expiração periódica, com
  blocklist e `argon2id` (`M9`).

## O que nunca é gravado

- Senha, PIN ou token em claro — nem em coluna "temporária", nem em log de erro.
- DSN, chave de assinatura de cookie ou token em log, em `Debug`/`Display` de struct, em artefato gerado ou no git.
- IP público do jogador: a coluna de IP existe para operação e limite de conexão, não para perfil.
- Destinatário de reset de PIN dentro de `game` (`M2`): o dado de contato fica no portal.
- IP privado em seed (`192.168.x.x`): dado de instalação não entra na série (`AGENTS` §7).

## O que é auditado e onde

| Evento | Onde fica | Quem escreve |
|---|---|---|
| ação administrativa (ban, grant, ajuste) | `ops.audit_log`, append-only | serviço que executou, com ator derivado da sessão |
| pedido de concessão vindo da web | `ops.delivery_queue`, com autor na linha | portal |
| mudança de configuração | `ops.config_revision` / `config_change` | quem editou, com valor anterior |
| sessão encerrada | `game.session.released_at` | reaper do jogo |

Auditoria não tem `CASCADE` e não é apagada por exclusão de conta: o registro sobrevive ao objeto
que ele descreve (`padrao-banco.md` §8; `M18-A`, com o DDL em `ddl-confirmado.md` §5.3).

## Ameaça considerada × controle

| Ameaça | Controle |
|---|---|
| superusuário em runtime "resolve" um bug | preflight de papel no runner + DSN por papel: runtime não tem a credencial que faz DDL |
| portal escreve estado vivo direto | fronteira testada (`permission denied`) e `delivery_queue` como ponte única (`padrao-banco.md` §2 e §8) |
| reenvio de grant dobra item ou crédito | chave de idempotência com unique (`M17`) |
| dump de `game` vaza e-mail | PII fora de `game`; teste que varre o dump (`M2`) |
| segredo em log de erro de conexão | DSN descrita por nome de variável, nunca impressa |
| conta fechada com personagem vivo | `RESTRICT` na FK; fechamento é transição explícita, não `DELETE` (`P-15`, `P-20`; `padrao-banco.md` §5, item 1) |

Parâmetros de configuração, defaults e onde cada um é lido ficam em
`guia-administrador/configuracao.md`; esta página só diz o que é segredo e por quê.
