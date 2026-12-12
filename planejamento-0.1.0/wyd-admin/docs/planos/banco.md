# Camada de banco do `wyd-admin`

> Pergunta: "como o `wyd-admin` conecta, transaciona em 2 s e persiste as 11 ações, a idempotência e a auditoria?"
> Público: desenvolvimento, QA e operação
> Dono: equipe do `wyd-admin`
> Base: `docs/arquitetura/contrato-c4.md`; `docs/specs/acoes.md`; `docs/roadmap/WYDADM-03.md`; `docs/roadmap/WYDADM-04.md`; [`0033_ops_idempotency.md`](../../../wyd-db/migrations/0033_ops_idempotency.md); [`0032_admin_grants.md`](../../../wyd-db/migrations/0032_admin_grants.md)
> Revisado em: 2026-12-01

**Estado:** aceito (2026-12-01) e executado (2026-12-01, issues #260 e #211–#217). O módulo `banco`,
os repositórios SQL de todas as ações, o roteador assíncrono e os seis alvos PostgreSQL existem no
crate. O que mudou em relação ao planejado está marcado abaixo e resumido em §11.

## 1. O que já está pronto e o que passa a ser durável

| Peça | Antes (`V`, 2026-12-01) | Executado (`V`, 2026-12-01) | Invariante que não muda |
|---|---|---|---|
| validação do contrato | `http` valida cabeçalho, corpo e papel antes de qualquer escrita | igual | nenhuma rota toca o banco antes de validar |
| papel e token | `auth` com `Admin > Moderator > Member` e token por ambiente | igual | `RN-ADM-001`/`RN-ADM-002` |
| idempotência | `RegistroIdempotencia` em memória, por processo | `ops.idempotency_record` (`0033`), escrita e fechada na transação da ação | replay, conflito e retomada de falha |
| moderação | `RepositorioModeracao` em memória, com vetor de auditoria | `game.account_moderation` + `ops.audit_log`, na mesma transação | `blocked_at`, `blocked_by`, histórico e `audit_id` |
| rota de moderação | `http::avaliar_com_banco` é o caminho de produção; o avaliador em memória fica só para contrato | o binário serve a rota com o repositório SQL | envelope, status e códigos do C4 |
| `GET /actions/{key}` | consulta o registro em memória | consulta a tabela, sem escrever; `failed` devolve `{"state":"failed"}` | `404` para chave nunca executada ou expurgada |
| `/ready` | recebe um booleano `pronto` | pool + `SELECT` real na tabela de idempotência | `503 ADM_DB_UNAVAILABLE` quando não responde |
| testes | testes unitários verdes na medição da #260 | testes de lib e cenários PostgreSQL em seis alvos | nenhum teste antigo removido; a cobertura de linha é 87,78% |

O que **permanece em memória** é só o dublê de teste: validação pura, hash canônico e os dois
repositórios de referência. Nenhum deles é durável, e a implementação não pode ligá-los no
composition root de produção.

## 2. Conexão

| Item | Decisão (`P`, salvo marca) | Fonte |
|---|---|---|
| DSN | `WYD_DB_URL_ADMIN`, lida só pelo `wyd-admin`; ausente é erro que **nomeia a variável**, nunca `localhost` | `guia-administrador/configuracao.md` §1 |
| papel | `wyd_admin` com `LOGIN`, sem membership (`M27`); nenhum caminho usa owner, migrator ou superusuário | `0032` §1–§2 |
| pool | **um** por processo, criado no boot; **10** conexões, `acquire_timeout` 30 s, ociosa 10 min, vida 30 min | `pool-e-transacoes.md` §1–§2 |
| driver | acesso ao banco via `wyd_db::Pool` (opaco); o `wyd-admin` não importa `sqlx` em produção (`grep -rn 'sqlx::' crates/wyd-admin/src/` = 0). O driver (`sqlx` 0.9.1) é dependência do `wyd-db` e entra no `wyd-admin` apenas como `dev-dependency` para os testes PostgreSQL (`.pool().inner()`). | `crates/wyd-admin/Cargo.toml` (`V`, 2026-12-12) |
| `search_path` | fechado: toda consulta qualifica `game.`/`ops.`; nada de SQL montado com entrada | `componentes.md` §`banco` |
| segredo | a DSN é segredo pelo valor; o `Debug` do tipo de configuração é redigido | `configuracao.md` §4 |

O pool do admin já está na conta de **53 de 97** conexões do PG 17 (`pool-e-transacoes.md` §2); não
há número novo. Os 30 s de `acquire_timeout` são teto do driver, **não** o prazo da rota: sob
saturação, o pedido pode estourar os 5 s do portal antes de abrir transação. Isso é risco de
operação, não um timeout a inventar aqui.

No boot, o processo faz `SELECT current_user` e recusa subir se o papel não for `wyd_admin`; a
mesma checagem que o runner de migrations faz com `EXPECTED_ROLE`. `/health` continua sem tocar o
banco; `/ready` adquire conexão e faz `SELECT 1 FROM ops.idempotency_record LIMIT 0`, provando
tabela e privilégio de leitura.

## 3. Transação de 2 s (3,5 s no ack do controle)

Uma mutação = uma transação, com isolamento `READ COMMITTED` (o default; `acoes.md` não fixa
outro). O prazo de **2 s por transação** é o do C4 §6 e do `RNF-ADM-001`; não é número novo. As duas
rotas que esperam o `wyd-server` (`kick` e `broadcast`) mantêm a transação de idempotência aberta
durante o ack e usam deadline de processo de **3,5 s** = 2 s de transação + 1,5 s de controle; o
`statement_timeout` continua 2 s e não conta o tempo parado na rede.

| Regra | Efeito |
|---|---|
| orçamento | `BEGIN` → `COMMIT` em no máximo 2 s; o driver recebe `SET LOCAL statement_timeout = '2s'` e `SET LOCAL lock_timeout = '1500ms'` como redes de segurança |
| espera de trava | a segunda `INSERT` da mesma chave espera o `COMMIT` alheio; estourado o `lock_timeout`, `55P03` vira `409 ADM_IDEMPOTENCY_IN_PROGRESS` com `Retry-After: 1` |
| consulta patológica | `57014` (ou o deadline do processo) desfaz a transação; nada é publicado |
| rede | kick/broadcast chamam o controle **dentro** da transação, porque a chave aberta serializa replay e concorrência; a linha da sessão fica travada durante o ack e a escrita só é publicada no `COMMIT`. As demais ações não chamam rede. |
| repetição | nenhuma automática; depois de timeout, o chamador reconcilia por `GET /actions/{key}` com a mesma chave |

O `statement_timeout` global do projeto continua **0** (`configuracao.md` §3); o `SET LOCAL` vale
só para esta transação e não muda o servidor. O deadline do processo cobre o caso de a conexão
não responder; o `lock_timeout` é o que dá o `409` no caso de concorrência da chave.

**Mudou na execução:** o `lock_timeout` ficou em **1,5 s**, não 2 s. O deadline do processo
começa antes do `BEGIN`; com os dois em 2 s, o timeout do processo vencia a corrida e devolvia
`500 ADM_INTERNAL` em vez de `409 ADM_IDEMPOTENCY_IN_PROGRESS`. 1,5 s mantém a trava abaixo do
deadline e foi provado pelo cenário de concorrência (§8, #6).

**Mudou na ADM-08:** kick e broadcast não podem resolver o elo antes de abrir a escrita — o replay
precisa da chave aberta para não reenviar comando, e o kick precisa da linha travada para dois
pedidos concorrentes não gerarem dois envios. Por isso o ack acontece com a transação aberta e o
deadline externo sobe para 3,5 s; o `PRAZO_TRANSACAO` de 2 s e os timeouts SQL não mudam.

## 4. Papel `wyd_admin` e privilégios

O papel é criado fora da série, pelo provisionamento (`src/provision/spec.md` §2), e recebe
`USAGE` em `game` e `ops`; a série não cria papel. Os privilégios que esta camada usa já estão
concedidos (`V`, `0032` e `0033`):

| Tabela | Privilégio de `wyd_admin` | Uso |
|---|---|---|
| `game.account_moderation` | `SELECT`, `INSERT`, `UPDATE` | ler com `FOR UPDATE` e fazer o upsert |
| `game.account_wallet` | `SELECT`, `UPDATE` | travar a carteira e conferir `expected_coin` |
| `game.account_ledger` | `SELECT`, `INSERT` | gravar uma linha por ajuste de carteira |
| `game.server_channel` | `SELECT`, `UPDATE` | configuração de canal |
| `game.session` | `SELECT`, `UPDATE` | liberar sessão depois do ack do kick |
| `game.city` | `SELECT`, `UPDATE` | imposto da cidade |
| `game.item_price` | `SELECT`, `UPDATE` | preço de item por NPC |
| `game.character_item` | `SELECT`, `INSERT`, `DELETE` | única exceção de `DELETE`: mover o item para a custódia |
| `game.character` | `SELECT` | provar que o personagem pertence à conta |
| `game.market_escrow` | `SELECT`, `INSERT`, `UPDATE` | custodiar, entregar, devolver e cancelar |
| `ops.audit_log` | `INSERT`, `SELECT (id)` | `INSERT … RETURNING id` |
| `ops.idempotency_record` | `SELECT`, `INSERT`, `UPDATE` | reservar, fechar e consultar a chave |

Não há `DELETE` em `account_moderation`, `account_wallet`, `account_ledger`, `server_channel`,
`session`, `city`, `item_price`, `market_escrow` nem em `idempotency_record`; o único `DELETE` é o de
`character_item` na custódia, na mesma transação que cria a linha de `market_escrow`. O admin não tem
`USAGE` em `portal` nem em `content`. `42501` (privilégio ausente) e `08xxx` (conexão) saem como
`503 ADM_DB_UNAVAILABLE`, sem `SQLSTATE` na resposta.

## 5. Idempotência durável (`ops.idempotency_record`, `0033`)

A tabela e as constraints são as de [`0033`](../../../wyd-db/migrations/0033_ops_idempotency.md)
§3–§5; esta página não repete o DDL. A chave é `(caller, method, route, key)`, o corpo é
comparado por `body_sha256` e a linha nasce e fecha na **mesma** transação da ação.

### 5.1 Sequência

1. `INSERT … (state = 'in_progress')` dentro de um `SAVEPOINT`.
2. `23505` → `ROLLBACK TO SAVEPOINT`, depois `SELECT … FOR UPDATE` da linha já commitada pelo
   concorrente. O `SAVEPOINT` é obrigatório: no PostgreSQL, o erro aborta a transação inteira, e
   sem ele não dá para ler a linha que causou o conflito.
3. Linha `completed` + mesmo hash → replay de `status_code` e `response_body`.
   Hash diferente → `409 ADM_IDEMPOTENCY_KEY_REUSED`.
4. Linha `failed` → `UPDATE` de volta para `in_progress` (limpando `status_code`,
   `response_body` e `closed_at`) e executa.
5. Linha `in_progress` **não é observável**: quem chega depois espera a trava; o `409` vem do
   `lock_timeout`, não de uma leitura.
6. Sucesso da ação → `UPDATE … state = 'completed', status_code, response_body, audit_id,
   closed_at = now()` e `COMMIT`.
7. Recusa determinística de domínio (`404`/`409`) → `UPDATE … state = 'failed', closed_at =
   now()` e `COMMIT`; a linha fica como registro da tentativa e a mesma chave pode ser repetida.
8. Falha de infraestrutura, `57014`, `55P03` fora da chave ou `COMMIT` incerto → `ROLLBACK`; não
   há linha `failed` e a chave pode ser reenviada. Estado incerto se reconcilia por
   `GET /actions/{key}`.

### 5.2 Consulta de ação

`GET /actions/{key}` lê `state`, `status_code` e `response_body` por `caller` + `key`, com
`ORDER BY created_at DESC LIMIT 1`, e devolve `404` quando não há linha fechada. Linha `failed`
também é fechada e devolve `200 {"state":"failed"}`; o `caller` é constante do serviço
(`portal`) e é o prefixo da PK, então a consulta usa o índice existente; não há índice novo.
Duas rotas com a mesma chave são ambíguas no contrato — a consulta devolve a mais recente e o
ponto fica registrado em §10.

### 5.3 Limite conhecido do `JSONB`

`response_body` é `JSONB` no `0033`, então o replay é **JSON semanticamente igual**, não
byte a byte: o banco normaliza ordem de chaves e espaço. O `RegistroIdempotencia` em memória
guarda a string exata; o teste de paridade compara valores, não bytes. Se o contrato exigir
bytes idênticos, a coluna precisa ser `TEXT` — decisão de schema do `wyd-db`, não desta página.

## 6. Moderação durável

A ordem é a de `acoes.md` §1, com o corpo validado antes de abrir transação. As demais ações usam o
mesmo `abrir_transacao_padrao`, a mesma reserva de chave e o mesmo fechamento de auditoria; o SQL de
cada uma está em `acoes.md` §2–§8 e nos módulos `banco::{carteira, canal, economia, controle, mercado}`.

1. valida `blocked`/`expected_blocked`/`reason`, papel e cabeçalhos — nada toca o banco;
2. abre a transação e reserva a chave (§5.1);
3. `SELECT blocked FROM game.account_moderation WHERE account_id = $1 FOR UPDATE`; sem linha,
   o estado atual é `false`;
   - se `expected_blocked = true` e a linha não existe, um `SAVEPOINT` com `INSERT … ON CONFLICT
     DO NOTHING` prova a FK da conta sem `SELECT` em `game.account`; `23503` vira `404` antes do
     `409`, e o `ROLLBACK TO SAVEPOINT` remove a sonda;
4. `blocked` atual diferente de `expected_blocked` → `409 ADM_STATE_MISMATCH` e **nenhuma** linha
   de moderação muda;
5. `INSERT … ON CONFLICT (account_id) DO UPDATE`: bloqueando grava `reason`, `blocked_by` e
   `blocked_at = now()`; desbloqueando grava `blocked = false` e `blocked_at = NULL`, mantendo
   `reason` e `blocked_by` como histórico;
6. `INSERT INTO ops.audit_log (actor_kind, actor_id, action, target, detail) … RETURNING id`, com
   `actor_kind = 'person'`, `actor_id = staff`, `action = 'admin.account.moderate'`,
   `target = 'account:<id>'` e `detail` em texto com `before`/`after` e o `trace_id` — a tabela
   não tem coluna de trace, e o detalhe é `TEXT`, não `JSONB`;
7. fecha a idempotência como `completed` e `COMMIT`.

Detalhes que o schema impõe:

- **`404` sem `SELECT` em `game.account`.** O `0032` não concede leitura nessa tabela; a conta
  inexistente aparece como `23503` da FK de `account_moderation`. O upsert fica dentro de um
  `SAVEPOINT`, e o `ROLLBACK TO SAVEPOINT` permite fechar a chave como `failed` e responder `404`.
  O caso `expected_blocked = true` com linha ausente usa a sonda de existência descrita no passo 3
  para não trocar `404` por `409`; a sonda também roda em `SAVEPOINT` e é desfeita.
- **Desbloquear conta nunca moderada** cria a linha com `blocked = false`, `reason = ''` e
  `blocked_by`/`blocked_at` nulos; é o estado que o DDL aceita, e continua sendo um `404` quando a
  conta não existe.
- **`blocked_at` vem do `now()` do banco**, não do relógio do processo, e é formatado em UTC na
  própria consulta (`to_char(… AT TIME ZONE 'UTC', …)`) para não introduzir crate de data.
- **`ck_account_moderation_*`** continua sendo a última barreira: motivo vazio, instante incoerente
  ou autor ausente viram `422`/`500` sem vazar o nome da constraint.

## 7. Tradução de erro

| Origem | Resposta | Observação |
|---|---|---|
| `23505` na PK de idempotência | não é erro: replay/conflito de §5.1 | via `SAVEPOINT` |
| `23505` em outra constraint | `500 ADM_INTERNAL` | bug de código, nada gravado |
| `23514` | `422 ADM_RULE_VIOLATION` | validação de domínio que escapou do `http` |
| `23503` em `account_id` | `404 ADM_NOT_FOUND` | conta inexistente |
| `23503` em `blocked_by` | `400 ADM_INVALID_HEADER` | staff inexistente |
| `55P03` na chave de idempotência | `409 ADM_IDEMPOTENCY_IN_PROGRESS` | `Retry-After: 1` |
| `55P03` em outra trava | `500 ADM_INTERNAL` | nada gravado |
| `57014` / deadline | `500 ADM_INTERNAL` | nada gravado antes do `COMMIT` |
| `42501` / `08xxx` | `503 ADM_DB_UNAVAILABLE` | banco ou privilégio indisponível |

Nenhum `SQLSTATE`, nome de constraint, DSN ou PII sai na resposta (`RN-ADM-005`).

## 8. Testes

A suíte medida em 2026-12-01 tem **testes de lib** (SHA-256, `hash_canonico`, contratos em memória,
autenticação, log e cliente de controle) e **cenários PostgreSQL** em seis alvos com feature `pg` e
`required-features` (o `cargo test --locked` comum continua sem banco).

**Mudou na execução:** o teste **não** usa `wyd-db` como `dev-dependency`. O runner de migrations
do `wyd-db` exige `wyd_migrator` e recusa superusuário, enquanto o cenário precisa truncar
`portal.person`/`game.account` como `postgres`. A série é aplicada pelo mesmo
`wyd-ops/scripts/ci/apply-series.sh` do CI, e os alvos recebem dois DSNs:
`WYD_ADMIN_TEST_URL` (superusuário, fixture) e `WYD_DB_URL_ADMIN` (`wyd_admin`, runtime). O job
`pg` ganhou os modos `admin`, `admin-custodia`, `admin-canais`, `admin-economia`,
`admin-kick-broadcast` e `admin-auditoria`, que criam o papel com `db-prepare.sh admin` e rodam cada
alvo com `--features pg`; o job `coverage-admin` mede 87,78% de linha.

| # | Cenário | Prova |
|---:|---|---|
| 1 | bloquear/desbloquear | `account_moderation` com `blocked_at`, `blocked_by`, histórico e uma linha de auditoria por ação |
| 2 | `expected_blocked` divergente | `409`, nenhuma linha de moderação e nenhuma auditoria |
| 3 | conta inexistente | `404` pela FK, sem linha de moderação |
| 4 | mesma chave, mesmo corpo | uma linha de idempotência, uma de auditoria, corpo de replay |
| 5 | mesma chave, corpo diferente | `409 ADM_IDEMPOTENCY_KEY_REUSED` |
| 6 | concorrência na chave | segunda chamada recebe `409 IN_PROGRESS` sem pendurar |
| 7 | falha forçada de auditoria | `503`, `ROLLBACK` e nenhuma linha de moderação |
| 8 | papel errado | `current_user = 'wyd_admin'`; `DELETE` em moderação devolve `42501` |
| 9 | `GET /actions/{key}` | devolve o corpo gravado; depois de chave inexistente, `404` |
| 10 | paridade | os mesmos vetores em memória e em SQL produzem o mesmo status, estado e contagem de auditoria |
| 11 | retomada de `failed` | a mesma chave volta a `in_progress` e executa uma vez |
| 12 | replay HTTP | `Idempotency-Replayed: true` no cabeçalho |
| 13 | reinício do processo | o binário é morto e sobe de novo; a mesma chave devolve o corpo gravado e não duplica auditoria |

Os cenários de `integracao_pg` cobrem conta/carteira, moderação, idempotência e consulta. Os outros
alvos somam 11 de custódia, 10 de canal, 16 de economia, 12 de kick/broadcast e 4 de auditoria. O
CI executa os seis na matriz `pg`. `blocked_at` e `audit_id` são comparados por presença/ordem, não
por valor fixo (o banco é a fonte do instante). Concorrência usa transação aberta e barreira, nunca
`sleep` como sincronização (`estrategia-de-testes.md` §8).

## 9. Ordem de implementação e DoD

1. `banco`: configuração, pool, preflight de papel e deadline — **feito**.
2. `idempotencia`: repositório SQL com `begin/complete/fail/consultar`, mantendo as funções puras —
   **feito** em `banco` (o adapter SQL usa o hash e o contexto puros).
3. `acoes::moderacao`: repositório SQL com upsert e auditoria na transação — **feito** em `banco`,
   que mantém `acoes::moderacao` como domínio e dublê de teste.
4. `http`: ligar o repositório SQL no roteador de produção; `Resposta` ganha cabeçalhos para o
   `Idempotency-Replayed` — **feito** (`avaliar_com_banco_e_controle`, `servir_com_banco_e_controle`).
5. `main`: composition root com DSN, pool, `/ready` real e recusa de boot sem DSN — **feito**.
6. testes de integração e paridade; remover o caminho de produção que ainda use memória — **feito**
   para moderação/consulta; os avaliadores em memória continuam só nos testes de contrato.
7. `make gate-fast` e `make gate`; `cargo test --locked`, `fmt`, `clippy -D warnings`, `doc` —
   **executado no PR da issue #260**.

**DoD da issue de implementação:** os **cenários de `integracao_pg`** verdes contra PG 17 efêmero,
mais os outros cinco alvos (76 no total); `blocked_at`, `blocked_by` e `audit_log` conferidos por
consulta; duas chamadas com a mesma chave produzem uma linha; a segunda concorrente devolve `409` em
menos de 2 s; rollback forçado não deixa moderação nem auditoria; `wyd_admin` sem `INSERT` falha
tipado; `/ready` responde `503` com o banco parado; `make gate-fast` e `make gate` verdes.

**Cobertura das demais ações:** `custodia` (11), `canais` (10), `economia` (16), `kick_broadcast`
(12) e `auditoria` (4) usam os mesmos helpers de transação e idempotência, com fixtures próprias. A
soma com `integracao_pg` é 76.

## 10. O que não muda, o que fica fora e o que está aberto

**Não muda:** as rotas e o envelope do C4, os códigos de erro, o `hash_canonico` e o SHA-256, a
hierarquia de papéis, a proibição de `DELETE` (exceto a custódia) e a fronteira que impede escrita
em `portal`.

**Fora de escopo:** expurgo de 7 dias (rotina do `wyd-ops`), migrações (dono `wyd-db`), deploy e
produção. As ações de carteira, canal, imposto, preço, kick/broadcast e custódia usam a mesma camada e
estão implementadas; o efeito de cada uma é de `acoes.md`.

**Pontos abertos, para a issue de implementação:**

- replay de `JSONB` é semanticamente igual, não byte a byte (§5.3); se o contrato exigir bytes, a
  coluna muda no `wyd-db`;
- `GET /actions/{key}` não distingue rota; a chave deve ser única por operação no BFF, ou o C4
  fixa a rota na consulta;
- o pool de 10 não foi medido para o tráfego do admin; a saturação é risco de operação, não um
  número novo desta página;
- `lock_timeout` de 1,5 s é uma escolha de implementação para o `409` vencer o deadline; se o
  contrato exigir 2 s exatos, o deadline do processo precisa de folga maior (ou o `55P03` precisa
  de outro caminho de mapeamento).

## 11. O que saiu como planejado e o que mudou

**Saiu como planejado:** DSN `WYD_DB_URL_ADMIN`; preflight de `current_user = 'wyd_admin'`; pool
com 10 conexões e os timeouts documentados; `READ COMMITTED`; `statement_timeout` de 2 s;
`SAVEPOINT` no `INSERT` de idempotência; replay de `completed`; retry de `failed`; `ROLLBACK` em
infraestrutura; moderação + auditoria na mesma transação; `404` pela FK; `blocked_at` do `now()`
do banco; `Resposta` com cabeçalhos; `/ready` real; `main` sem DSN recusa subir; cenários do
plano mais 3 de fechamento (retomada, replay HTTP e reinício do processo).

**Mudou:** (a) `lock_timeout` 1,5 s, pelos motivos de §3; (b) o harness usa `apply-series.sh` e
dois DSNs, não `wyd-db` como `dev-dependency` (§8); (c) a sonda de existência para
`expected_blocked = true` sem linha (§6); (d) `GET /actions/{key}` devolve `failed` como
`{"state":"failed"}`; (e) `integracao_pg` ficou com mais cenários que o previsto, porque retomada, cabeçalho de
replay, reinício real do processo e as ações seguintes precisavam de prova própria; os seis alvos
somam cenários.

**Evidência (2026-12-01):** `cargo test --locked --lib` → verde; os seis alvos PostgreSQL →
23+11+10+16+12+4 = cenários contra PG 17; cobertura de linha 87,78% no job `coverage-admin`;
`cargo fmt -- --check`, `cargo clippy --features pg --all-targets -- -D warnings`, `cargo doc
--no-deps` e `make gate-fast` verdes. O CI do PR roda os seis modos `admin*` do job `pg`.
