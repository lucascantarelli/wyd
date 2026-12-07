> Pergunta: "onde mora o SQL do repositório e o que pode existir neste arquivo?"
> Público: Desenvolvedor de `crates/wyd-db` que for escrever consulta de repositório
> Dono: equipe do `wyd-db`
> Base: `docs/roadmap/WYDDB-016.md`; `wyd-docs/docs/sistemas/wyd-db/guia-desenvolvedor/mapa-do-crate.md` §1–§2
> Revisado em: 2026-12-02

**Estado:** aceito (2026-12-02); implementado em `crates/wyd-db/src/repo/pg.rs` na mesma data, com prova
em `crates/wyd-db/tests/sistema/repo_casos.rs`.

# `src/repo/pg.rs` — ponto único de SQL do repositório

## 1. Responsabilidade

Concentrar **todo** `sqlx::query` das operações de repositório: leitura de sessão e personagem, save em
lote, fila de entrega e grants. Nenhum outro arquivo de `repo/` ou `transfer/` monta SQL. Economia não
está aqui: a carteira é do contrato C4 do `wyd-admin` (`WYDDB-020` fechada por verificação).

**Não é:** porta, domínio, transação de negócio ou validação. O arquivo recebe uma conexão já aberta,
executa instrução parametrizada e devolve linha ou contagem. Quem decide commit, rollback, ordem e
regra é o módulo dono da operação.

## 2. Contrato

| Item | Regra |
|---|---|
| Entrada | `&mut sqlx::PgConnection` e tipos de linha do próprio arquivo |
| Saída | linha(s) tipada(s), `u64` de linhas afetadas ou `sqlx::Error` |
| SQL | sempre parametrizado (`$1`, `$2`…); sem `format!` de valor |
| Transação | não abre e não fecha; `begin`/`commit` ficam no chamador |
| Erro | não traduz para erro de domínio; o chamador mapeia SQLSTATE e constraint |
| PII | nenhuma mensagem de erro copia nome, login, e-mail ou coordenada |

As funções são `pub(crate)`: a superfície pública é a do módulo dono (`characters`, `sessions`,
`grants`, `delivery`, `transfer::save`).

## 3. Funções (por agregado)

| Agregado | Funções |
|---|---|
| personagem | `character_load`, `character_version`, `character_apply_save`, `character_status_update`, `character_scores_update`, `character_special_update`, `character_short_skill_update` |
| sessão | `session_load` |
| entrega | `delivery_enqueue`, `delivery_lock_by_key`, `delivery_claim_by_key`, `delivery_claim_next`, `delivery_mark_applied`, `delivery_mark_failed`, `delivery_pending_count` |
| efeito de grant | `character_destination`, `account_destination`, `free_item_slot`, `character_item_insert`, `character_level_add`, `wallet_credit`, `ledger_append` |

## 4. Invariantes

| Invariante | Prova |
|---|---|
| `sqlx::query` fora de `pg.rs` reprova a issue | `grep -rn sqlx::query crates/wyd-db/src` mostra `repo/pg.rs` (23), `migrate/adapter/pg.rs` (10) e `provision/adapter/pg.rs` (1) |
| nenhuma instrução toca `portal` no caminho do jogo | revisão do arquivo; o dreno só lê `ops` e `game` |
| CAS de personagem devolve `None` quando a versão não bate | `characters::save` distingue ausência de conflito por leitura seguinte |
| upsert de carteira devolve `None` quando o teto de 32 bits seria passado | `grants` traduz para `BalanceOverflow`, sem escrita |

## 5. O que esta página não decide

- Contrato de cada operação: fica na página do módulo dono.
- Pool, DSN e política de conexão: `src/migrate/config.md` e `docs/guia-desenvolvedor/pool-e-transacoes.md`.
- Novas operações sem contrato: não entram aqui.
