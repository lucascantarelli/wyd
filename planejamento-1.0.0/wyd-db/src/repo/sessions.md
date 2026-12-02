> Pergunta: "o que a leitura de sessão devolve e o que ela não garante?"
> Público: Desenvolvedor do `wyd-core` e do `wyd-db`
> Dono: equipe do `wyd-db`
> Base: `docs/specs/fluxos/carregamento-e-save.md` §2–§3; `migrations/0007_game_session.md` §6.2; `docs/roadmap/WYDDB-016.md`
> Revisado em: 2026-12-02

**Estado:** aceito (2026-12-02); implementado em `crates/wyd-db/src/repo/sessions.rs`.

# `src/repo/sessions.rs` — leitura da sessão

## 1. Responsabilidade

Implementar `load_session`: devolver a fotografia de `game.session` por identificador, ou `None`.
É leitura pura; `SelectCharacter` e `ReleaseSession` são escrita e não estão nesta página.

## 2. API pública

```rust
pub struct SessionSnapshot {
    pub session_id: i64,
    pub account_id: i64,
    pub character_id: Option<i64>,
    pub group_id: i16,
    pub channel: i16,
    pub client_version: i32,
    pub opened_at_millis: i64,
    pub released_at_millis: Option<i64>,
    pub released_reason: Option<String>,
}

pub async fn load(pool: &sqlx::PgPool, session_id: i64)
    -> Result<Option<SessionSnapshot>, RepoError>;
```

`character_id` é anulável porque a sessão nasce sem personagem (`0007` §6.2). A leitura **não** altera
`game.session` e não faz join com o personagem.

## 3. Invariantes

| Invariante | Consequência |
|---|---|
| ausência é `None` | o core decide se é sessão inexistente |
| `released_reason` só existe com `released_at` | o `CHECK` do banco garante; o snapshot não inventa motivo |
| a leitura não abre transação longa | nenhuma escrita, nenhum `FOR UPDATE` |

## 4. Provas

- `crates/wyd-db/tests/sistema/repo_casos.rs` — `session_load_devolve_ausencia_sem_erro` (alvo `sistema_pg`).

## 5. O que esta página não decide

- Cancelamento, reaper e timeout de sessão.
- Relação entre sessão e personagem além do identificador.
