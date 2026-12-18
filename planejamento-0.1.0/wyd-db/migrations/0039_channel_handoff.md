> Pergunta: "por que o `0039_channel_handoff.sql` cria uma tabela e como eu reverto?"
> Público: desenvolvimento do banco e do servidor
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0039_channel_handoff.sql` (lido em 2026-12-17)
> Revisado em 2026-12-17

**Estado:** aceito (2026-12-17). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0039` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0039_channel_handoff.sql` |
| Schema | `game` |
| Posição | 39 de 39 — último da série (`V`) |
| Depende de | `0007` (`game.server_channel` e `game.session`) |
| É dependência de | nada na série |
| Tabelas criadas | 1 |
| Índices criados | 1 |
| Triggers criados | 0 |

## 2. O que o `up` cria

```sql
CREATE TABLE game.channel_handoff (
    token_digest BYTEA NOT NULL,
    group_id     SMALLINT NOT NULL,
    channel      SMALLINT NOT NULL,
    expires_at   BIGINT NOT NULL,
    consumed_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT pk_channel_handoff PRIMARY KEY (token_digest),
    CONSTRAINT ck_channel_handoff_digest CHECK (octet_length(token_digest) = 32),
    CONSTRAINT ck_channel_handoff_grupo CHECK (group_id BETWEEN 0 AND 9),
    CONSTRAINT ck_channel_handoff_canal CHECK (channel BETWEEN 1 AND 10),
    CONSTRAINT ck_channel_handoff_expira CHECK (expires_at > 0)
);
CREATE INDEX ix_channel_handoff_expira ON game.channel_handoff (expires_at);
```

A tabela guarda o consumo durável do token de troca de canal (`/srv`). A chave é o digest
SHA-256 de 32 bytes do token; a linha sobrevive ao reinício do processo destino e impede replay
dentro da validade de 120 s. O servidor consome em uma única instrução SQL: um `WITH limpeza AS
(DELETE ... WHERE expires_at < EXTRACT(EPOCH FROM now())::bigint - 86400)` seguido de
`INSERT INTO game.channel_handoff (...) VALUES (...) ON CONFLICT (token_digest) DO NOTHING`.
A limpeza usa `ix_channel_handoff_expira` e só o primeiro consumo afeta uma linha; a limpeza e o
consumo são atômicos na mesma instrução. Desde 2026-12-17 o consumo e a abertura da sessão fazem
parte da mesma transação: `Operacao::OpenSessionWithHandoff` do contrato C4 chama essa instrução em
`&mut PgConnection` antes de admitir o canal (`FOR UPDATE`) e executar `session_open`; digest já
consumido devolve `HandoffAlreadyConsumed` e qualquer falha desfaz consumo e sessão juntos. O
`wyd-server` não tem mais compensação (`devolver_troca`/`devolver_token`/`TrocaNaoCompensada` foram
removidos; `lacunas.md` §21 do `wyd-server`). Em `CommitUncertain`, o estado observável é binário
(consumo + sessão existem, ou nenhum dos dois existe) e a UoW não é reenviada.

## 3. O `down`

```sql
DROP TABLE game.channel_handoff;
```

A tabela e o índice caem; nenhuma outra tabela é tocada.

## 4. Permissões

Nenhum `GRANT`/`REVOKE`: `wyd_migrator` é dono da tabela criada e `wyd_game` recebe os privilégios
padrão de tabela do schema `game` definidos por `ALTER DEFAULT PRIVILEGES` em `0001_bootstrap.sql`.

## 5. Como provar

Executado em 2026-12-17 contra PostgreSQL 17 descartável (`V`):

1. `migrate up` aplicou 39 arquivos; `SELECT count(*) FROM game.channel_handoff;` → 0 linhas.
2. `tests/sistema/core_repository.rs` cobre o novo fluxo em `abertura_com_handoff_consome_e_abre_na_mesma_transacao`
   (consumo + abertura, limpeza de expirado há mais de 1 dia, preservação do recente e replay
   recusado sem sessão extra), `falha_de_abertura_desfaz_o_consumo_do_handoff` (`AlreadyLive`, canal
   desabilitado/manutenção/lotado, rollback de UoW com falha após o consumo e retry com o mesmo token)
   e `consumo_concorrente_do_handoff_so_abre_uma_sessao` (apenas uma abertura vence; a outra devolve
   `HandoffAlreadyConsumed`).
3. `tests/sistema/troca_canal_pg.rs` provou replay recusado no mesmo processo e após reinício do
   destino, recusa de canal desabilitado/manutenção/lotado sem queimar o token e
   `processo_real_falha_de_abertura_nao_consome_token_para_nova_tentativa` (abertura recusada por
   sessão viva desfaz o consumo; o mesmo token reabre depois de liberar a sessão).
4. `down` remove a tabela; o runner de migrations volta a série até 38 e reaplica `0039`.

## 6. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| Formato, assinatura e TTL do token | `dominio/troca_canal.rs` |
| Regras de admissão do canal destino | `dominio/canal_regras.rs` e `game.server_channel` (`0007`) |
| Retenção definitiva das linhas consumidas | operação; o código remove expirados com mais de 1 dia |
| Corrida entre consumo e abertura da sessão | contrato C4: `Operacao::OpenSessionWithHandoff` consome `game.channel_handoff` e abre a sessão na mesma transação (`lacunas.md` §21 do `wyd-server`) |
| Sessão única por conta/personagem | `0007_game_session.sql` |

*Página de planejamento. O `.sql` existe e foi aplicado em PostgreSQL 17 descartável nesta rodada.*
