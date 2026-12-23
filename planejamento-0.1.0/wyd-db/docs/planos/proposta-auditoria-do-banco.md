# Auditoria do banco e da nova série de migrations

> Pergunta: "o banco atual está modelado, indexado, íntegro e seguro o bastante para a 0.1.0, e como a série nova e os seeds ficam organizados?"
> Público: arquitetura, desenvolvimento, QA e operação do `wyd-db`
> Dono: equipe do `wyd-db`
> Base: [plano diretor](../../wyd-db-0.1.0.md); [`plano-migrations.md`](../../plano-migrations.md); [`migrations-checklist.md`](../../migrations-checklist.md); [`ddl-confirmado.md`](../../ddl-confirmado.md); [`plano-de-dados-e-seeds.md`](plano-de-dados-e-seeds.md); [`plano-de-qualidade-e-gates.md`](plano-de-qualidade-e-gates.md); [`convenções`](../../../../wyd-docs/docs/sistemas/wyd-db/convencoes.md)
> Revisado em: 2026-12-11

**Estado:** aceito (2026-12-12). Nenhuma migration, seed ou `dev.sql` muda antes do aceite
(`AGENTS.md` §5.1). Esta página é a análise que o pedido de auditoria do banco exige; cada entrega
aponta para a página dona e para a fase que a executa. A §12 está resolvida com padrões de
desenvolvimento; a medição da `B1` está em §4, com saída real de `EXPLAIN`.

**Execução medida em 2026-12-17 (`V`):** o aceite de 2026-12-12 destravou as fases. `B1` foi medido em 2026-12-11, `B2` entregou o índice de custódia em `0034_custodia_listing_ref.sql` (2026-12-12), `B3` renumerou a série e tirou os seeds para `crates/wyd-db/seeds/` (2026-12-12), e `B4` entregou os sete seeds (`plano-seeds-dev` aceito em 2026-12-13). `B5` não tem pendência executável no repositório: os `GRANT`s estão na série, `make doc-build` fica verde e a rotina operacional de expurgo é do `wyd-ops`; `E1`–`E3` têm padrões registrados que não bloqueiam. Em 2026-12-17 os sete seeds foram carregados na ordem do `db-init` em PostgreSQL 17 descartável depois das 39 migrations, e `cargo test -p wyd-db --test sistema` passou **71/71** (0 falhas).

**Níveis de afirmação nesta página**

| Nível | Cobre, nesta página | Fonte |
|---|---|---|
| `P` | método de auditoria, série nova, seeds, fases | esta página |
| `H` | achado não confirmado por consulta ao banco | §2, com a lacuna que o fecha |
| `V` | o que existe em `crates/wyd-db/` | comando e data, colados na afirmação |
| sem marca | comportamento do PostgreSQL | `padrao-banco.md` §13 |

---

## 1. As sete entregas e quem é dono de cada uma

| Entrega do pedido | Onde fica | Estado hoje |
|---|---|---|
| modelagem: tabelas, relações, constraints e índices | esta página §3 e §4; DDL em `ddl-confirmado.md` | 110 tabelas medidas; revisão por agregado a fazer |
| otimização de consultas e índices | esta página §4 | 6 consultas do código medidas com `EXPLAIN (ANALYZE, BUFFERS)`; 1 índice falta |
| integridade e consistência | esta página §5; DDL e trigger em `padrao-banco.md` | 433 `CHECK`, 100 `REFERENCES` e 46 triggers |
| segurança e acesso | esta página §6; papéis em `provisionamento/` | 6 papéis e `GRANT` por schema |
| boas práticas do PostgreSQL | esta página §7; `padrao-banco.md` | regra escrita, auditoria não feita |
| série nova de migrations | [`plano-migrations.md`](../../plano-migrations.md) + esta página §8 | **40 arquivos** (`0001`–`0040`), sem dado dentro da série |
| seeds completos | [`plano-de-dados-e-seeds.md`](plano-de-dados-e-seeds.md) + esta página §9 | sete seeds em `crates/wyd-db/seeds/`; carregados em PostgreSQL 17 descartável e provados por `cargo test -p wyd-db --test sistema` (71/71, 2026-12-17) |

Antes de escrever qualquer DDL novo, a página dona do assunto precisa estar `aceita`. Esta proposta não
substitui `plano-migrations.md`, `plano-de-dados-e-seeds.md` nem `ddl-confirmado.md`: ela aponta o que
muda neles.

## 2. O que existe (`V`, 2026-12-11)

Comandos na raiz do repositório. Medição por `grep` nos **37** arquivos de `crates/wyd-db/migrations/`.

| Fato | Medição |
|---|---|
| série aplicada | **37** arquivos `NNNN_*.sql`, do `0001_bootstrap` ao `0037_portal_consent_rotacao` |
| tabelas | 110 `CREATE TABLE` |
| views | 18 `CREATE VIEW`, incluindo as de leitura do portal |
| relações | 100 `REFERENCES` |
| validação | 433 `CHECK (` |
| índices | 117 `CREATE INDEX` e `CREATE UNIQUE INDEX` |
| automação no banco | 46 `CREATE TRIGGER` |
| dado dentro da série | `0016` (78 linhas), `0017` (3.328), `0018` (174), `0020` (15.284), `0023` (182), `0027` (73) — 19.119 linhas de conteúdo misturadas com estrutura |
| seed de desenvolvimento | `crates/wyd-db/seeds/dev.sql`, 50 linhas: 3 canais e 1 pessoa de teste |
| regra de conta | `game.account.slot` entre 1 e 5, único por pessoa (`ux_account_slot`) |
| regra de personagem | `game.character.slot` entre 0 e 3, único por conta (`ux_character_vaga`); nível entre 1 e 400 |

Três achados que mudam o plano:

1. **O dado de referência mora na série.** Na data desta proposta, `0020_seed_world.sql` tinha 15.284 linhas (o seed saiu da série em `B3`, 2026-12-12; o dado vive em `crates/wyd-db/seeds/conteudo.sql`). Reaplicar a série
   reescreve conteúdo; revisar conteúdo exige mexer em migration. A série nova separa as duas coisas.
2. **O seed de desenvolvimento não cobre o pedido.** `seeds/dev.sql` cria canais e uma pessoa; não cria
   as cinco contas de staff, nem personagens, nem itens, nem estado de mercado.
3. **As variáveis do pedido não existem no código atual.** `WYD_ADMIN_EMAIL`, `WYD_ADMIN_ACCOUNTS`,
   `WYD_ADMIN_ACCOUNTS_PASSWORD`, `WYD_ADMIN_ACCOUNTS_PIN` e `WYD_SEED_STAFF` aparecem apenas em
   `referência do jogo` (`V`: `grep -rn 'WYD_SEED_STAFF' --include='*.rs'.`); o `.env.example` não as declara.

## 3. Modelagem

Método por agregado, com a página de domínio como dona do desenho:

| Passo | O que se verifica |
|---|---|
| 1 | chave primária, chave natural e unicidade de cada tabela |
| 2 | toda relação com `FOREIGN KEY` e a ação de `ON DELETE` declarada |
| 3 | nulabilidade: coluna que pode ficar vazia tem motivo escrito |
| 4 | `CHECK` para faixa, formato e enumeração fechada |
| 5 | carimbo de tempo: `created_at`/`updated_at` com trigger, ou ausência declarada |
| 6 | exclusão lógica: `deleted_at` só onde o histórico importa |
| 7 | nome de tabela, coluna e constraint no padrão de `padrao-banco.md` |

Regras que não mudam nesta auditoria: os quatro schemas (`content`, `game`, `portal`, `ops`), o dono de
cada schema, o papel `wyd_owner` como dono dos objetos e a proibição de DDL fora da série.

O que a auditoria **não** promete: normalizar por normalizar. Coluna repetida que existe para leitura
rápida é decisão de desenho, e fica registrada na página do agregado.

## 4. Índices e consultas

A fase `B1` mediu seis consultas reais do código. Nenhum índice nasce sem esta prova.

### 4.1 Como a medição foi feita

| Item | Valor |
|---|---|
| servidor | PostgreSQL 17 em contêiner descartável, `127.0.0.1:55437`, base `b1` |
| schema | as 40 migrations aplicadas pela seção `up` de cada arquivo, em ordem |
| seed | `crates/wyd-db/seeds/dev.sql` (canais e pessoa de teste), sem alteração |
| volume sintético | 501 pessoas, 2.001 contas, 4.002 personagens, 12.006 itens, 2.001 sessões, 20.010 linhas de extrato, 4.002 custódias |
| estatística | `ANALYZE` depois da carga |
| comando | `docker exec -e PGPASSWORD=test wydg1-db psql -U wyd -d b1 -Atc "EXPLAIN (ANALYZE, BUFFERS) <consulta>"` |

O contêiner e os dados sintéticos são descartáveis e não estão no repositório. Nenhum arquivo da série,
de seed ou de `dev.sql` foi tocado nesta medição.

### 4.2 Resultado por consulta

| # | Consulta no código | Tabela | Índice | Plano | Tempo |
|---|---|---|---|---|---|
| Q1 | `character_load` (`crates/wyd-db/src/repo/pg.rs`) | `game.character` | `pk_character` (existe) | Index Scan | 0,180 ms |
| Q2 | `session_load` (`crates/wyd-db/src/repo/pg.rs`) | `game.session` | `pk_session` (existe) | Index Scan | 0,780 ms |
| Q3 | `item_do_slot` (`crates/wyd-admin/src/banco/mercado/custodia.rs`) | `game.character_item` | `pk_character_item` (existe) | Index Scan | 1,057 ms |
| Q4 | `recusar_custodia_repetida` (`crates/wyd-admin/src/banco/mercado/custodia.rs`) | `game.market_escrow` | **falta** | Seq Scan, 3.000 linhas descartadas | 1,704 ms |
| Q5 | `persistir_ajuste` (`crates/wyd-admin/src/banco/carteira.rs`) | `game.account_wallet` | `pk_account_wallet` (existe) | Index Scan sob `LockRows` | 0,239 ms |
| Q6 | criação de conta (`crates/wyd-admin/src/banco/conta.rs`) | `game.account` | `ix_account_person` (existe) | Index Scan + filtro | 0,242 ms |

### 4.3 Saída obtida

Cada bloco traz o comando que rodou e a saída que ele devolveu, sem corte. A conexão é a mesma em todas as
seis: base `b1` no contêiner descartável, com o schema das 40 migrations e o seed de dev.

**Q1 — personagem por chave `(id, account_id)`**

```bash
docker exec -e PGPASSWORD=test wydg1-db psql -U wyd -d b1 -Atc "EXPLAIN (ANALYZE, BUFFERS) SELECT id, account_id, name, class, tier, level, exp, coin, magic, learned_skill_mask, score_bonus, special_bonus, skill_bonus, critical, save_mana, recall_x, recall_y, pos_x, pos_y, content_version, version, (extract(epoch FROM deleted_at) * 1000)::bigint AS deleted_at_millis FROM game.character WHERE id = 3001 AND account_id = 1501 AND deleted_at IS NULL;"
```

```text
Index Scan using pk_character on "character"  (cost=0.28..8.31 rows=1 width=109) (actual time=0.120..0.122 rows=1 loops=1)
  Index Cond: (id = 3001)
  Filter: ((deleted_at IS NULL) AND (account_id = 1501))
  Buffers: shared hit=6
Planning:
  Buffers: shared hit=194
Planning Time: 1.455 ms
Execution Time: 0.180 ms
```

A chave primária resolve a linha; `account_id` e `deleted_at` sobram como filtro de uma linha só. Nada a
indexar.

**Q2 — sessão por identificador**

```bash
docker exec -e PGPASSWORD=test wydg1-db psql -U wyd -d b1 -Atc "EXPLAIN (ANALYZE, BUFFERS) SELECT id, account_id, character_id, group_id, channel, client_version, (extract(epoch FROM opened_at) * 1000)::bigint AS opened_at_millis, (extract(epoch FROM released_at) * 1000)::bigint AS released_at_millis, released_reason FROM game.session WHERE id = 1500;"
```

```text
Index Scan using pk_session on session  (cost=0.28..8.31 rows=1 width=80) (actual time=0.728..0.732 rows=1 loops=1)
  Index Cond: (id = 1500)
  Buffers: shared hit=6
Planning:
  Buffers: shared hit=175
Planning Time: 1.291 ms
Execution Time: 0.780 ms
```

A chave primária basta; o custo é o mesmo de uma linha.

**Q3 — item por `(character_id, slot)`**

```bash
docker exec -e PGPASSWORD=test wydg1-db psql -U wyd -d b1 -Atc "EXPLAIN (ANALYZE, BUFFERS) SELECT item_index, qty, refine, ancient, gem_effect, gem_value, flags FROM game.character_item WHERE character_id = 3001 AND slot = 1;"
```

```text
Index Scan using pk_character_item on character_item  (cost=0.29..8.30 rows=1 width=19) (actual time=0.172..0.175 rows=1 loops=1)
  Index Cond: ((character_id = 3001) AND (slot = 1))
  Buffers: shared hit=9
Planning:
  Buffers: shared hit=121
Planning Time: 2.956 ms
Execution Time: 1.057 ms
```

A chave primária composta cobre a consulta inteira. O índice `ix_character_item_indice` não serve aqui e
continua justificado por outra consulta (item por índice do catálogo), que ainda não foi medida.

**Q4 — custódia repetida por `listing_ref`**

```bash
docker exec -e PGPASSWORD=test wydg1-db psql -U wyd -d b1 -Atc "EXPLAIN (ANALYZE, BUFFERS) SELECT 1 FROM game.market_escrow WHERE listing_ref = 30010 AND state = 'retido' LIMIT 1;"
```

```text
Limit  (cost=0.00..118.03 rows=1 width=4) (actual time=1.622..1.624 rows=1 loops=1)
  Buffers: shared hit=44
  ->  Seq Scan on market_escrow  (cost=0.00..118.03 rows=1 width=4) (actual time=1.618..1.619 rows=1 loops=1)
        Filter: ((listing_ref = 30010) AND (state = 'retido'::text))
        Rows Removed by Filter: 3000
        Buffers: shared hit=44
Planning:
  Buffers: shared hit=128
Planning Time: 1.881 ms
Execution Time: 1.704 ms
```

**Achado:** `game.market_escrow` não tem índice em `listing_ref`. O único índice de estado é
`ix_market_escrow_estado (state, created_at)`, que não contém a coluna do filtro e, com todas as linhas no
mesmo estado, não reduz nada. A varredura leu 3.001 linhas para achar 1. Proposta para `ddl-confirmado.md`:

```sql
CREATE INDEX ix_market_escrow_listing_retido
    ON game.market_escrow (listing_ref)
 WHERE state = 'retido';
```

Cada custódia paga 1,7 ms de varredura hoje, e o custo cresce linear com o histórico de custódias, que não
tem expurgo definido.

**Q5 — saldo da carteira com trava de linha**

```bash
docker exec -e PGPASSWORD=test wydg1-db psql -U wyd -d b1 -Atc "EXPLAIN (ANALYZE, BUFFERS) SELECT coin FROM game.account_wallet WHERE account_id = 1501 FOR UPDATE;"
```

```text
LockRows  (cost=0.28..8.30 rows=1 width=14) (actual time=0.150..0.154 rows=1 loops=1)
  Buffers: shared hit=7
  ->  Index Scan using pk_account_wallet on account_wallet  (cost=0.28..8.29 rows=1 width=14) (actual time=0.104..0.105 rows=1 loops=1)
        Index Cond: (account_id = 1501)
        Buffers: shared hit=6
Planning:
  Buffers: shared hit=71
Planning Time: 0.725 ms
Execution Time: 0.239 ms
```

A chave primária da carteira é `account_id`; a trava de linha não muda o acesso.

**Q6 — contagem de contas abertas por pessoa**

```bash
docker exec -e PGPASSWORD=test wydg1-db psql -U wyd -d b1 -Atc "EXPLAIN (ANALYZE, BUFFERS) SELECT count(*) FROM game.account WHERE person_id = 77 AND status <> 'closed';"
```

```text
Aggregate  (cost=8.37..8.38 rows=1 width=8) (actual time=0.112..0.113 rows=1 loops=1)
  Buffers: shared hit=6
  ->  Index Scan using ix_account_person on account  (cost=0.28..8.36 rows=4 width=0) (actual time=0.104..0.108 rows=4 loops=1)
        Index Cond: (person_id = 77)
        Filter: (status <> 'closed'::text)
        Buffers: shared hit=6
Planning:
  Buffers: shared hit=121
Planning Time: 1.061 ms
Execution Time: 0.242 ms
```

`ix_account_person` e `ux_account_slot` têm o mesmo prefixo `person_id`; o planejador escolheu o primeiro.
Os dois existem, então `ux_account_slot` não é redundante: ele garante a unicidade da vaga, que o índice
comum não garante. Não se remove nenhum dos dois sem medir a escrita.

### 4.4 O que a medição decidiu

1. **Cinco das seis consultas usam índice existente.** Nenhum índice novo para elas.
2. **Uma falta:** `market_escrow.listing_ref` com estado `retido`. É o único candidato com prova.
3. **A ordem inverteu:** agora é medir de novo depois de cada índice, e só então escrever em
   `ddl-confirmado.md`; índice sem consulta medida continua proibido.

O que a medição **não** cobre: as consultas restantes do `wyd-admin` (das 87 do crate, quatro estão aqui) e
as leituras do portal fora destas seis. Elas entram na mesma tabela de §4.2 conforme forem medidas, na fase
`B2`.

Regra dura: índice sem consulta medida é custo de escrita e espaço, não otimização.

## 5. Integridade e consistência

| Invariante | Como é garantida hoje | O que a auditoria faz |
|---|---|---|
| carteira = soma do extrato | cálculo no `wyd-admin` | vira consulta de reconciliação de operação: `CHECK` não lê outra tabela e não pode provar a soma |
| custódia de item | `game.market_escrow` com estado e `CHECK` | revisar a máquina de estado (guardar, entregar, devolver, cancelar) |
| idempotência de ação | `ops.idempotency_record` com PK composta | confirmar retenção e expurgo |
| entrega de item, ouro e nível | `ops.delivery_queue` | confirmar unicidade da chave e fechamento |
| canal e sessão | `game.server_channel`, `game.session` | confirmar faixa e estado |
| auditoria | `ops.audit_log` | confirmar que toda escrita administrativa grava um evento |

Regra decidida: trigger só para carimbo de tempo e derivação simples, que já existe em
`ops.fn_set_updated_at`; regra de negócio fica no código, com `CHECK` como rede. Invariante que precisa
ler outra tabela (carteira contra extrato) vira consulta de reconciliação de operação, nunca trigger.

## 6. Segurança

| Item | Hoje | O que falta |
|---|---|---|
| papéis | seis (`wyd_owner`, `wyd_migrator`, `wyd_game`, `wyd_portal`, `wyd_admin`, `wyd_read`), sem membership | revisar `GRANT` por schema e por objeto depois da série nova |
| escrita do portal | `INSERT` em `portal`, sem `USAGE` em `game` | provado por `42501` no E2E |
| leitura do admin | `SELECT` em `portal`/`content` pela `0039` | documentar a `0039` na série |
| segredo | DSN e token por ambiente, `Debug` redigido | nenhum segredo em seed; hash argon2id no lugar de senha |
| transporte | TLS no link interno | fora do banco |
| criptografia em repouso | depende do provedor de hospedagem | exigida como disco cifrado gerenciado pelo provedor; a `0.1.0` não opera disco próprio |
| monitoramento | métricas e `/ready` | alerta de acesso negado repetido e de `GRANT` alterado |
| dado pessoal | e-mail, hash de senha, PIN | retenção e expurgo em `proposta-retencao-pendente.md` |

O que não muda: o banco não guarda senha em texto plano, e o seed de desenvolvimento não versiona
segredo real.

## 7. Boas práticas

| Prática | Regra que a auditoria aplica |
|---|---|
| normalização | 3NF por padrão; desnormalização só com consulta medida e página que a justifique |
| tipo | `BIGINT` para id, `TIMESTAMPTZ` para instante, `TEXT` com `CHECK` em vez de `VARCHAR(n)` |
| enumeração | `CHECK` com lista fechada ou tabela de domínio; nunca texto livre para estado |
| índice | nome `ix_`/`ux_`, coluna na ordem do filtro, parcial quando o filtro é fixo |
| constraint | nome `pk_`, `fk_`, `ck_`, `ux_`, com o assunto no nome |
| JSONB | só para payload de contrato; campo consultável é coluna |
| migration | um assunto por arquivo, `up` e `down`, sem dado de negócio |
| seed | fora da série, idempotente, sem segredo, com chave natural no `ON CONFLICT` |

## 8. Série nova

A decisão é reescrever a série do zero, porque não há banco em produção (`V`: nada no ar, `AGENTS.md`
§4). Forma proposta:

| Item | Forma |
|---|---|
| numeração | `0001` em diante, por domínio: base, `ops`, `portal`, `game`, `content`, views e `GRANT` |
| dado | fora da série, em `seeds/`; a série só cria e altera estrutura |
| versão | `SCHEMA_VERSION` do crate igual ao maior número da série |
| ledger | `schema_migrations` com checksum, como hoje |
| reset | `down` até vazio, depois `up`; o teste de reversibilidade continua obrigatório |
| ordem | dependência de schema antes de `FOREIGN KEY`; view depois da tabela |
| conteúdo | catálogo e mundo entram por seed versionado, com `ON CONFLICT` por chave natural |
| compatibilidade | nenhuma: a 0.1.0 não tem cliente antigo em produção |

O que a série nova **não** faz: copiar DDL do `acervo de referência do jogo`. Cada tabela entra com página aceita e DDL
confirmado; a referência é referência de comportamento, não fonte de estrutura.

## 9. Seeds

### 9.1 Partição proposta

```text
crates/wyd-db/seeds/
├── dev.sql                 canal, sessão e o mínimo para subir
├── staff.sql               as cinco pessoas de staff e as contas de jogo delas
├── personagens.sql         personagem, atributos, status, skills e equipamento
├── conteudo.sql            catálogo, mundo e quests (hoje dentro da série)
├── mercado.sql             anúncio, custódia, lance e carteira
├── portal.sql              notícia, guia, launcher e recompensa diária
└── admin.sql               fila, idempotência e auditoria de exemplo
```

Cada arquivo é idempotente por chave natural, roda em ordem e não depende de id mágico. `dev.sql`
carrega os outros ou o `db-init` carrega um a um — decisão de operação, não de schema.

### 9.2 Personagens do pedido

O pedido lista cinco pessoas de staff, uma conta de jogo cada e um personagem no primeiro espaço. A
regra do schema permite 5 contas de jogo por pessoa e 4 personagens por conta.

| Pessoa | Conta de jogo | Personagem | Classe (slug) | Skill pedida | Linhagem |
|---|---|---|---|---|---|
| Admin 1 | `admin1` | `[GM] Dolorestec` | `transknight` | Trans | `special_magic` |
| Admin 2 | `admin2` | `[GM] Vanessa` | `foema` | Magia negra | `black_magic` |
| Admin 3 | `admin3` | `[GM] Dolores` | `huntress` | Sobrevivência | `nature` |
| Admin 4 | `admin4` | `[GM] Sofia` | `beastmaster` | Evocação | `evocation` |
| Admin 5 | `admin5` | `[GM] Lucas` | `transknight` | Espada mágica | `magic_sword` |

Os dois nomes que não são linhagem do catálogo foram mapeados em §12 (linha 8): “Trans” é o grupo de
skill de `special_magic` do `transknight`, e “Sobrevivência” é `nature`, a linhagem de resistência da
`huntress`. A decisão não cria linhagem nova, porque `content.skill_lineage` tem 9 valores fechados.

Nível **400** (`ck_character_nivel`), `exp = 0`, `tier = 'nightmare'` (o topo da lista de `ck_character_tier`),
ouro **1.000.000** na carteira e no personagem. Kit de §12 (linhas 9 e 10): arma de grau 8 da classe com
refino 11, conjunto de grau 4 com refino 11, `Brinco_de_Athena` (591) com refino 10, `Asa_Draconiana(Anct)`
como capa e três consumíveis. Montaria e familiar não entram: `content.item_catalog` não tem `kind_slug`
para eles (`V`, consulta `select distinct kind_slug from content.item_catalog`).

### 9.3 O que falta para cobrir todos os sistemas

| Sistema | Dado que o seed precisa | Existe hoje? |
|---|---|---|
| conta e portal | pessoa, papel, conta de jogo, sessão | 1 pessoa de teste |
| personagem | atributos, status, skills, atalhos, inventário | não |
| armaria | itens equipados com índice do catálogo | não |
| mercado | anúncio, custódia, lance, transação, avaliação | não |
| loja e economia | preço por NPC, imposto de cidade, donate | catálogo e preço, sem cenário |
| conteúdo | notícia, guia, launcher, recompensa diária | não |
| staff | fila, idempotência e auditoria de exemplo | não |

## 10. Variáveis de ambiente e `dev.sql`

O pedido traz um bloco de variáveis com nomes que o código atual **não lê** e com dois erros de
digitação:

| Nome no pedido | Problema | Nome provável |
|---|---|---|
| `WYD_ADMIN_EMAI` | falta o `L` | `WYD_ADMIN_EMAIL` |
| `WYD_ADMIN_ACCOUNTS` | `UU` duplicado | `WYD_ADMIN_ACCOUNTS` |
| `WYD_ADMIN_ACCOUNTS_PASSWORD` | idem | `WYD_ADMIN_ACCOUNTS_PASSWORD` |
| `WYD_ADMIN_ACCOUNTS_PIN` | idem | `WYD_ADMIN_ACCOUNTS_PIN` |
| `WYD_SEED_STAFF=True` | booleano em texto; a referência usava `1`/`0` | `WYD_SEED_STAFF=1` |

Proposta: o contrato de variável nasce em `.env.example`, com tipo, padrão e quem lê; o seed roda no
`db-init`, usa o padrão de §12 quando a variável não existe e recusa subir em produção sem valor
explícito. Senha e PIN entram como hash argon2id gerado no momento do seed, nunca em texto no arquivo
versionado.

`dev.sql` cria canais e uma pessoa; a atualização para as cinco contas de staff, personagens e itens
foi entregue na fase `B4` (`seeds/staff.sql`, `seeds/personagens.sql`, `seeds/portal.sql`,
`seeds/mercado.sql`, `seeds/admin.sql`; `plano-seeds-dev.md` aceito em 2026-12-13).

## 11. ADRs, documentação e limpeza

| Frente | Escopo medido | Onde |
|---|---|---|
| revisar ADRs | 33 aceitas e 16 propostas no índice global (`V`, 2026-12-11) | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` |
| atualizar documentação | site com 307 páginas montadas; `planejamento-0.1.0/wyd-db` com 267 páginas | `wyd-docs/` e `planejamento-0.1.0/wyd-db/` |
| remover obsoleto | página de `src/migrate/*` e `src/provision/*` substituída pela ADR-DB-0006; módulos mortos do admin | plano de cada sistema |

Essas três frentes são entregas separadas: cada uma tem dono e fase própria. Esta página só fixa o
escopo e a ordem.

## 12. Resolução dos campos do seed

Cada linha é uma decisão tomada por padrão de desenvolvimento, com valor, razão em uma linha e o que
muda se o dono quiser outro valor. Nenhuma linha é pergunta em aberto: o seed consegue rodar com esta
tabela. O que depende de produção ou de política de produto está em §12.1, e também com padrão definido.

| # | Campo | Valor decidido | Razão | Impacto se o dono mudar |
|---|---|---|---|---|
| 1 | e-mail do staff | `admin@admin.com.br` para as cinco pessoas, conta de jogo `admin1`–`admin5` | é o valor do pedido; o seed é de dev e nenhum e-mail é enviado | uma linha por pessoa em `seeds/staff.sql`; a unicidade de `portal.person.email` continua |
| 2 | senha do staff | variável `WYD_SEED_STAFF_PASSWORD`, padrão `dev-staff-2026`; `argon2id` calculado no seed | o arquivo versionado nunca guarda hash nem texto de senha | trocar a variável local, sem tocar em arquivo; o `CHECK` de `$argon2id$` continua válido |
| 3 | PIN do staff | variável `WYD_SEED_STAFF_PIN`, padrão `1234`; mesmo hash no seed | PIN de 4 dígitos basta para dev e não existe hoje leitor de PIN no código | trocar a variável; a página registra que `1234` não vai para produção |
| 4 | papel no portal | `admin` (enum de `ck_person_role`), conta de jogo com papel `player` | o enum tem só `member`, `moderator` e `admin`; staff precisa do topo | `moderator` numa linha por pessoa em `seeds/staff.sql`; o acesso do admin não muda |
| 5 | nível “max” | `400` | é o teto de `ck_character_nivel` e o valor do pedido | qualquer nível de 1 a 400; nenhuma outra linha depende dele |
| 6 | `exp` no nível 400 | `0` | acima do teto o `exp` não é consumido pelo jogo; `CHECK` só exige `>= 0` | valor da tabela do `wyd-sim` quando ela existir; é uma coluna |
| 7 | máscara de skills | `4294967295` (32 bits ligados, teto de `ck_character_skill_mask`) | personagem “pronto”: toda skill da classe disponível para teste | máscara da classe vinda de `content.skill_catalog`; é uma coluna |
| 8 | “Trans” e “Sobrevivência” | `special_magic` e `nature` | são os grupos de skill de `transknight` e `huntress`; o catálogo tem 9 linhagens fechadas | outra linhagem do catálogo; uma linha por personagem em `seeds/personagens.sql` |
| 9 | conjunto +11 e brinco +10 | arma de grau 8 (`Anct`) e conjunto de grau 4 (`Aço`/`Dourada`) com `refine = 11`; `Brinco_de_Athena` (591) com `refine = 10` | 11 é o valor do pedido e cabe em `refine <= 15`; o brinco segue `content.accessory_refine_rule` | refino menor numa coluna; o `CHECK` de gema exige `refine >= 10` quando há gema |
| 10 | montaria, familiar e item inicial | sem montaria e sem familiar; três consumíveis de vida/mana por personagem | `content.item_catalog` não tem `kind_slug` de montaria nem de familiar (medido) | nova tabela de conteúdo antes do seed; hoje não há onde gravar |
| 11 | ouro inicial | `1.000.000` em `game.account_wallet.coin` e no mesmo valor em `game.character.coin` | dá para testar loja, mercado e ajuste de carteira sem estourar `bigint` | qualquer valor; duas colunas por conta |
| 12 | 5 pessoas ou 1 com 5 contas | 5 pessoas, 1 conta de jogo cada (`slot = 1`), 1 personagem cada (`slot = 0`) | é a lista Admin 1–5 do pedido e cabe no limite de 5 contas por pessoa | 1 pessoa com 5 contas: muda `person_id` nas 5 linhas de `game.account`; `ux_account_slot` continua |
| 13 | quests executadas | nenhuma; personagem sem `content.quest` concluída | o seed de personagem não deve depender da ordem de passos de quest | uma cadeia concluída exige linha de progresso por passo; é um bloco novo em `seeds/personagens.sql` |
| 14 | notícia e guia do portal | 1 notícia e 1 guia, datados, com texto curto | o portal precisa de conteúdo para a lista não nascer vazia | texto novo em `seeds/portal.sql`; nenhuma estrutura muda |
| 15 | tier | `nightmare` | é o topo de `ck_character_tier` e combina com nível 400 | outro valor da lista; uma coluna |
| 16 | sessão, fila e auditoria de exemplo | sem sessão viva; 1 item na fila e 1 evento de auditoria por GM | dá para testar `ops.delivery_queue` e `ops.audit_log` sem inventar login | amplitude do bloco em `seeds/admin.sql` |

### 12.1 Os três itens que só o dono decide

Estes três mudam dado de produção ou política de produto. Cada um já tem o padrão que a fase seguinte usa;
a resposta muda o padrão, não bloqueia o trabalho.

| # | Assunto | Padrão que eu usaria | Por que escala |
|---|---|---|---|
| E1 | domínio de e-mail do staff em produção | `admin@admin.com.br` no seed de dev; em produção, caixa real por pessoa | e-mail real recebe mensagem e pode vazar; hoje nada envia e-mail |
| E2 | retenção de `ops.delivery_queue` e `ops.audit_log` | 90 dias para item entregue, 180 dias para auditoria; expurgo por job | é dado de produção e a política de retenção é do dono |
| E3 | papel `admin` no portal para as cinco contas | `admin` só nas cinco contas de staff | é política de acesso; `moderator` reduz o alcance sem mudar o seed |

Nenhuma dessas três impede o seed de dev: E1 e E3 já estão no valor padrão, e E2 só vale quando houver
produção.

## 13. Fases

| Fase | Entrega | Critério de saída |
|---|---|---|
| `B0` aceite | esta página aceita; §12 já resolvida, §12.1 com padrões | página `aceito` |
| `B1` medição de consulta | `EXPLAIN` das consultas do admin e do portal sobre base semeada | **feita em 2026-12-11**: 6 consultas medidas (§4), 1 índice ausente |
| `B2` modelagem e integridade | revisão por agregado, `CHECK`/`FK`/trigger que faltam, DDL confirmado | **entregue (2026-12-12):** `ix_market_escrow_listing_retido` em `0034_custodia_listing_ref.sql`; `ddl-confirmado.md` atualizado |
| `B3` série nova | `0001`–`00NN` só de estrutura, dado fora | **entregue (2026-12-12):** série renumerada, seis seeds fora para `crates/wyd-db/seeds/`; o topo da série era 39 na época (hoje 40 com a `0040`) |
| `B4` seeds | partição de §9.1, staff, personagens, mercado, conteúdo | **entregue (2026-12-13/14):** sete seeds em `crates/wyd-db/seeds/`; `plano-seeds-dev.md` aceito em 2026-12-13 |
| `B5` segurança e docs | `GRANT` por schema, retenção, páginas e ADRs | **sem pendência executável no `wyd-db` (2026-12-17):** `GRANT`s na série e `make doc-build` verde; a rotina operacional de expurgo é do `wyd-ops` |

## 14. O que falta para fechar

1. **“Sim” do dono** — dado em 2026-12-12; a formulação que condicionava `B2`–`B4` ao aceite está superada.
2. **`E1`–`E3`** — continuam com os padrões de §12.1; nenhum bloqueia o trabalho.
3. **`0039_channel_handoff.sql`** — está na série e documentada em `migrations/0039_channel_handoff.md`.
4. **Índice de custódia** — entregue em `0034_custodia_listing_ref.sql` (2026-12-12).
5. **`B5`** — `GRANT`s e páginas estão no repositório; a rotina de expurgo é operação do `wyd-ops` (fora do `wyd-db`).
6. **Ordem das fases** — `B1`–`B4` executadas na ordem registrada; não há fase pendente executável no `wyd-db`.
