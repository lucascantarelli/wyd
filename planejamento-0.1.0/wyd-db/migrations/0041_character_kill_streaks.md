> Pergunta: "o que o arquivo `0041_character_kill_streaks.sql` acrescenta ao chaos do personagem e como eu reverto?"
> Público: desenvolvimento do servidor e do banco
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0041_character_kill_streaks.sql` (lido em 2026-12-28)
> Revisado em: 2026-12-28

**Estado:** aceito (2026-12-28), regra `G-03` da referência OpenWYD (`pvpkilled.go`):
`CurKill` (`0..=200`) e `TotKill` (`0..=32767`) persistidos junto de `cp`. Página gerada do `.sql`
real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0041` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0041_character_kill_streaks.sql` |
| Schema | `game` (altera `game.character_chaos`) |
| Posição | 41 de 43 (`V`; atualizado em 2026-12-31) |
| Depende de | `0008` (`game.character_chaos`) |
| É dependência de | nada na série |
| Tabelas criadas | 0 |
| Colunas acrescentadas | 2 (`cur_kill`, `tot_kill`) |
| Restrições acrescentadas | 2 (`ck_character_chaos_cur_kill`, `ck_character_chaos_tot_kill`) |

## 2. O que o `up` acrescenta

```sql
ALTER TABLE game.character_chaos
    ADD COLUMN cur_kill SMALLINT NOT NULL DEFAULT 0,
    ADD COLUMN tot_kill INTEGER NOT NULL DEFAULT 0,
    ADD CONSTRAINT ck_character_chaos_cur_kill CHECK (cur_kill BETWEEN 0 AND 200),
    ADD CONSTRAINT ck_character_chaos_tot_kill CHECK (tot_kill BETWEEN 0 AND 32767);
```

| Coluna | Tipo | Papel |
|---|---|---|
| `cur_kill` | `SMALLINT NOT NULL DEFAULT 0` | `CurKill`: abates PvP consecutivos do personagem, usado por `MobName[13]` e pelo cálculo de EXP PvP (`SameClan`); teto 200 |
| `tot_kill` | `INTEGER NOT NULL DEFAULT 0` | `TotKill`: total de abates PvP, usado por `MobName[14..15]` little-endian; teto 32767 |

Restrições:

- `ck_character_chaos_cur_kill`: `cur_kill BETWEEN 0 AND 200`.
- `ck_character_chaos_tot_kill`: `tot_kill BETWEEN 0 AND 32767`.

O registro 1:1 continua opcional: personagem sem linha em `character_chaos` lê `cp=0`,
`cur_kill=0`, `tot_kill=0` pelo `LEFT JOIN` de `personagem/lista.rs`. A gravação atômica de
`SaveCharacterReward` (C4) faz `SELECT ... FOR UPDATE` da linha de chaos (ou trata ausência como
zeros) para CAS de `cp`/`cur_kill`/`tot_kill` e `INSERT ... ON CONFLICT DO UPDATE`; a linha é
travada depois de `game.character` na mesma transação.

## 3. O `down`

```sql
ALTER TABLE game.character_chaos
    DROP CONSTRAINT ck_character_chaos_tot_kill,
    DROP CONSTRAINT ck_character_chaos_cur_kill,
    DROP COLUMN tot_kill,
    DROP COLUMN cur_kill;
```

O `down` descarta os streaks e mantém `cp` e `character_chaos` como em `0008`.

## 4. Verificação

- `cargo test -p wyd-db --test contrato` (série viva contígua de `0001` a `0041`,
  `SCHEMA_VERSION=41`).
- `cargo test -p wyd-db --features pg --test sistema` (runner aplica 41 migrations, reverte a
  `0041` e reaplica; PostgreSQL 17 descartável).
- `restart_carrega_cp_do_character_chaos_no_postgres_real_e_aplica_penalidade` em
  `crates/wyd-server/tests/sistema/restart_pg.rs` prova `MobName[13..15]`, gravação e CAS de
  CP/streaks na morte PvP.
