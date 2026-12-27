> Pergunta: "o que o arquivo `0040_character_last_city.sql` acrescenta ao personagem e como eu reverto?"
> Público: desenvolvimento do servidor e do banco
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0040_character_last_city.sql` (lido em 2026-12-23)
> Revisado em: 2026-12-25

**Estado:** aceito (2026-12-23), decisão do dono `D1=A` do pacote
[`decisoes-spawn-ultima-cidade.md`](../../wyd-server/docs/decisoes-spawn-ultima-cidade.md).
Página gerada do `.sql` real, com o mesmo nome do arquivo.

**Revisão (2026-12-25):** a coluna e o `CHECK 0..4` continuam iguais; o servidor passa a gravar
só `0..=3` (cidades de nascimento) e ignora `4` (Noatum, castelo) como spawn/retorno. Dados
legados com `last_city=4` continuam aceitos pelo banco, mas não são usados como ponto de
nascimento.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0040` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0040_character_last_city.sql` |
| Schema | `game` (altera `game.character`) |
| Posição | 40 de 40 — último da série (`V`) |
| Depende de | `0006` (`game.character`) e `0029` (`pos_x`/`pos_y`) |
| É dependência de | nada na série |
| Tabelas criadas | 0 |
| Colunas acrescentadas | 1 (`last_city`) |
| Restrições acrescentadas | 1 (`ck_character_last_city`) |

## 2. O que o `up` acrescenta

```sql
ALTER TABLE game.character
    ADD COLUMN last_city SMALLINT,
    ADD CONSTRAINT ck_character_last_city CHECK (
        last_city IS NULL OR last_city BETWEEN 0 AND 4
    );
```

| Coluna | Tipo | Papel |
|---|---|---|
| `last_city` | `SMALLINT NULL` | última cidade de nascimento observada pelo servidor (0 Armia, 1 Azran, 2 Erion, 3 Nippleheim; 4 Noatum legado, ignorado como spawn/retorno); usada para escolher o spawn da entrada e do `Restart` |

Restrição:

- `ck_character_last_city`: `last_city IS NULL OR last_city BETWEEN 0 AND 4`.

`NULL` preserva o comportamento anterior de `pos_x`/`pos_y` na entrada e no `Restart`, até o
primeiro passo ou teleporte aceito dentro de um `CityLimit` (`D5=T1`). `pos_x`/`pos_y` (posição
atual) e `recall_x`/`recall_y` (Gema Estelar, `0006` §6.1) não mudam. A leitura/escrita passa pela
porta C4 (`SaveCharacterPosition` aceita `last_city` opcional) e por `PersonagemResumo`.

## 3. O `down`

```sql
ALTER TABLE game.character
    DROP CONSTRAINT ck_character_last_city,
    DROP COLUMN last_city;
```

O `down` é exato: remove a restrição e depois a coluna; nenhuma outra coluna ou tabela é tocada.

## 4. Permissões

Nenhum `GRANT`/`REVOKE`: `wyd_migrator` é dono da tabela existente e `wyd_game` mantém os
privilégios que `0006` já define.

## 5. Como provar

A migration foi aplicada no banco temporário de captura `wyd_captura` (schema 40) durante a prova
do `Restart` e, em 2026-12-23, no banco dev `wyd` pelo runner real (`wyd-db migrate up`):
`migrate: 1 aplicada(s), 39 pulada(s), 0 pendente(s)`, ledger `(40, 40)` e linha `40 character_last_city`;
`game.character` ficou com `last_city SMALLINT NULL`, `ck_character_last_city` e os 38 personagens com
`last_city NULL`.

Em 2026-12-23, os testes PostgreSQL rodaram nos alvos abaixo (resultados da regra anterior; em
2026-12-25 a regra passou a ignorar Noatum como spawn/retorno e os testes foram ajustados):

| Alvo | Ambiente | Comando | Resultado |
|---|---|---|---|
| `wyd-server`, alvo `sistema` (`--features pg`), `sessao_processo_pg::processo_real_recupera_ultima_cidade_persistida_no_relogin` | banco dev `wyd`, schema 40 com a `0040` aplicada | `WYD_SERVER_TEST_URL=... cargo test -p wyd-server --features pg --test sistema sessao_processo_pg::processo_real_recupera_ultima_cidade_persistida_no_relogin -- --exact --nocapture` | `1 passed; 0 failed` (2,44 s); `last_city=4` e posição salva `2104,2080` → login e relogin em `1050,1706`; release persistiu `last_city=4` e a posição, `version` 5→6 |
| `wyd-server`, alvo `sistema` (`--features pg`), `sessao_processo_pg::processo_real_recupera_sessao_checkpoint_e_posicao_no_relogin` | mesmo dev `wyd`, schema 40 | `WYD_SERVER_TEST_URL=... cargo test -p wyd-server --features pg --test sistema sessao_processo_pg::processo_real_recupera_sessao_checkpoint_e_posicao_no_relogin -- --exact --test-threads=1 --nocapture` | `1 passed; 0 failed` (2,42 s) |
| `wyd-db`, alvo `sistema` completo | container PostgreSQL 17 descartável `wyd-db-sistema-0040`, 40 migrations pelo runner e sete seeds | `WYD_DB_TEST_URL=... WYD_DB_TEST_DSN=... cargo test --manifest-path crates/wyd-db/Cargo.toml --test sistema -- --test-threads=1` | `77 passed; 0 failed; 0 ignored` (33,14 s) |
| `wyd-server`, alvo `sistema` (`--features pg`), `sessao_processo_pg::processo_real_action_para_cidade_persiste_ultima_cidade_posicao_e_relogin` | container PostgreSQL 17 descartável com 40 migrations e sete seeds | `WYD_SERVER_TEST_URL=... cargo test -p wyd-server --features pg --test sistema sessao_processo_pg::processo_real_action_para_cidade_persiste_ultima_cidade_posicao_e_relogin -- --exact --nocapture` | `1 passed; 0 failed` (2,04 s); `last_city=NULL` e `1076,1730` fora da cidade 4; `Action` para `1020,1730` retornou `1072,1730`; release persistiu `last_city=4`, posição e `version=5`; relogin entrou em `1050,1706`; release final manteve `last_city=4` em `version=6`; container removido |

O container descartável foi criado com `postgres:17` em porta TCP efêmera de loopback, recebeu os
papéis `wyd_*`, as 40 migrations aplicadas por `target/debug/wyd-db migrate up` como `wyd_migrator`
(`40 aplicada(s), 0 pulada(s), 0 pendente(s)`) e os sete seeds (`conteudo`, `dev`, `staff`, `portal`,
`personagens`, `mercado`, `admin`, com hashes de fixture; `content_version = 8` e
`content.item_catalog = 3220`). O container foi removido ao final e o dev `wyd` ficou em schema 40,
com 38 personagens e `last_city NULL`. O alvo `tests/runner/runner_pg.rs` não foi reexecutado em
2026-12-23.

O que o repositório verifica sem `pg`:

1. `crates/wyd-db/tests/contrato/contrato_migrations.rs` exige série contígua `0001`–`0040` e
   `SCHEMA_VERSION = 40`.
2. `crates/wyd-db/tests/runner/runner_pg.rs` (alvo PostgreSQL) espera 40 arquivos, ledger 40, e
   reverte/aplica a `0040` de volta; depende de `WYD_DB_TEST_CONTAINER`/DSN.
3. `crates/wyd-db/tests/sistema/core_repository.rs` cobre `last_city` no round-trip C4 e o `CHECK`
   fora de 0–4/NULL; `tests/sistema/personagem_criacao.rs` cobre a leitura em `PersonagemResumo`.
4. No servidor, `dominio/cidade.rs` e `bootstrap/presenca.rs` cobrem o uso de `last_city` na entrada
   e no retorno; `adaptador/saida/postgres/checkpoint.rs` cobre a persistência no release. A prova real
   de processo contra o dev está na tabela acima e em
   [`decisoes-spawn-ultima-cidade.md`](../../wyd-server/docs/decisoes-spawn-ultima-cidade.md) §9.

## 6. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| Tabela fixa das 5 cidades, limites e spawns | `wyd-server/src/dominio/cidade.rs` (`D2=A`) |
| Jitter do spawn | fora desta fatia (`D3=A`: ponto-base sem aleatoriedade) |
| Gatilho de atualização de `last_city` | passo/teleporte aceito em `CityLimit`, D5=T1 (`PresencaDoCanal`/`CheckpointPostgres`) |
| `Restart` (`0x0289`) e `Action Effect=1` | `cpsock/restart.rs`, `SessaoPersistida::reiniciar_personagem` (`D4=A`) |
| `ChangeCity` (`0x0291`) | continua apenas log; `parm` não é fonte de cidade |

*Página de planejamento. O `.sql` existe e foi aplicado no banco temporário de captura e no banco dev `wyd`; sem commit/push.*
