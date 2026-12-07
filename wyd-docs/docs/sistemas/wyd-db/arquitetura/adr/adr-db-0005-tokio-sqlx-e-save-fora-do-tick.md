# ADR-DB-0005 — Tokio + sqlx adotados: pool real e save fora do tick (adoção da decisão `0021`)

> Pergunta: \"por que a `0.1.0` adota `tokio` + `sqlx` na borda de persistência e mantém o save fora do tick, e como isso se verifica?\"
> Público: Arquitetura, `wyd-db` e `wyd-server`
> Dono: equipe do `wyd-db` (com aprovação de arquitetura)
> Base: `deprecated/docs/arquitetura/adr/0021-async-sqlx-adotados.md`; `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §4; `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`
> Revisado em: 2026-12-05

**Estado:** proposto (2026-12-07) — aceito em 2026-12-06; sem implementação concluída (issue #412 aberta) — **adota** a decisão do `deprecated` (`0021`, nível 4, `H`), aprovada pelo dono em 2026-12-06.
**Implementação:** [#412](https://github.com/lucascantarelli/wyd/issues/412)

## Contexto

O `deprecated` decidiu adotar **`tokio` (runtime) + `sqlx` 0.8 (driver Postgres)** na borda de
persistência, com pool dimensionado por `PoolConfig`, fila de save com coalescência e save fora do
tick (`H`: leitura do ADR `0021`). A `0.1.0` tem `sqlx`/`tokio` em `wyd-db` e `wyd-admin`, mas
**sem ADR** registrado; `wyd-core` continua sem runtime, e o save roda em tarefa separada (`V`,
2026-12-05).

Medição (`V`, 2026-12-05):

| Fato | Medição |
|---|---|
| Runtime async na borda | `crates/wyd-db/src/repo/pg.rs`, `crates/wyd-db/src/transfer/save.rs` |
| Fila de save | `crates/wyd-db/src/transfer/save.rs` |
| `wyd-core` sem runtime | `crates/wyd-core/Cargo.toml` sem `tokio`/`sqlx` |
| ADR de Tokio + sqlx na `0.1.0` | **nenhum** |
| Teste de integração real | `crates/wyd-db/tests/` (Postgres descartável) |

## Decisão

A `0.1.0` **propõe adotar `tokio` + `sqlx` na borda de persistência, com pool dimensionado por
`PoolConfig`, `default-features = false` com `runtime-tokio`/`postgres`/`tls-rustls-ring`, SQL sempre
com bind, e fila de save própria com coalescência por personagem**, mantendo `wyd-core` sem runtime e
o save fora do tick.

## Consequências

- **Positivas:** fecha a lacuna de persistência real; mantém o hot path sem `await` de banco.
- **Negativas/custos:** `Cargo.lock` cresce; build exige toolchain de C para `ring`; teste de
  integração depende de `WYD_TEST_DSN`.
- **O que muda nos outros sistemas:** `wyd-server` consome o pool/fila; `wyd-admin` reutiliza o
  padrão. Nenhum contrato de fio muda.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Portas sem adapter (como antes de `0021`) | persistência inexistente, FASE-04 só no papel |
| `query!` com banco no build | exige banco no build e macros extras |
| TLS nativo (OpenSSL) | dependência de SO no host Windows |
| Manter como está e não registrar | deixa a persistência sem dono |

## Como verificar

```bash
# 1. pool e fila existem
ls crates/wyd-db/src/repo/pg.rs crates/wyd-db/src/transfer/save.rs

# 2. core sem runtime async
grep -n 'tokio\|sqlx' crates/wyd-core/Cargo.toml || echo "sem tokio/sqlx no core"

# 3. nenhum ADR de Tokio + sqlx existe hoje (prova do estado atual)
grep -rn 'tokio.*sqlx\|sqlx.*tokio' wyd-docs/docs/sistemas/wyd-db/arquitetura/adr --include='*.md' | grep -v 'adr-db-0005'   # sem saída relevante

# 4. lacuna correspondente
grep -rn '0021\|tokio\|sqlx' planejamento-0.1.0/wyd-db/lacunas.md | head
```

A decisão entra em vigor quando existir ADR aceito e integração real contra Postgres descartável.

## Referências

- `deprecated/docs/arquitetura/adr/0021-async-sqlx-adotados.md` (nível 4, `H`).
- `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §4.
- `ADR-DB-0002` (runner de migrations próprio); `ADR-OPS-0001` (workspace Cargo único).
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.1.
