> Pergunta: "o que a leitura de personagem devolve, com que chave e o que ela recusa?"
> Público: Desenvolvedor do `wyd-core` e do `wyd-db`
> Dono: equipe do `wyd-db`
> Base: `docs/specs/fluxos/carregamento-e-save.md` §2–§3; `migrations/0006_game_character.md`; `migrations/0035_game_character_save.md`; `docs/roadmap/WYDDB-016.md`
> Revisado em: 2026-12-02

**Estado:** aceito (2026-12-02); implementado em `crates/wyd-db/src/repo/characters.rs`.

# `src/repo/characters.rs` — leitura do personagem pela conta

## 1. Responsabilidade

Implementar `load_character`: ler a fotografia do personagem **escopada à conta** e devolver `None`
quando o personagem não existe, é de outra conta ou está excluído. Também é o dono do tipo
`CharacterSnapshot`, usado pelo save para comparar versão.

**Não é:** operação de seleção (`SelectCharacter` é de `sessions`), carregamento de inventário,
regra de negócio ou cache.

## 2. API pública

```rust
pub struct CharacterSnapshot {
    pub character_id: i64,
    pub account_id: i64,
    pub name: String,
    pub class: i16,
    pub tier: String,
    pub level: i32,
    pub exp: i64,
    pub coin: i64,
    pub magic: i32,
    pub learned_skill_mask: i64,
    pub score_bonus: i32,
    pub special_bonus: i32,
    pub skill_bonus: i32,
    pub critical: i16,
    pub save_mana: i16,
    pub recall_x: Option<i16>,
    pub recall_y: Option<i16>,
    pub pos_x: Option<i16>,
    pub pos_y: Option<i16>,
    pub content_version: i16,
    pub version: i64,
    pub deleted_at_millis: Option<i64>,   // sempre None: excluído é ausência
}

pub async fn load(
    pool: &sqlx::PgPool,
    character_id: i64,
    account_id: i64,
) -> Result<Option<CharacterSnapshot>, RepoError>;
```

A conta é **parte da chave**, não filtro opcional. Personagem de outra conta é `None`, não erro.

## 3. Invariantes

| Invariante | Consequência |
|---|---|
| `deleted_at IS NOT NULL` é ausência | o core não recebe personagem excluído |
| timestamps viram milissegundos inteiros | o crate não adiciona dependência de data só para a borda |
| `version` vem do banco | o save compara a versão lida, nunca inventa zero |
| nenhum erro copia nome ou login | `RepoError::Unavailable` carrega só o diagnóstico do driver, com DSN redigida |

## 4. Provas

- `crates/wyd-db/tests/sistema/repo_casos.rs` — `character_load_escopa_a_conta` (alvo `sistema_pg`).
- O snapshot não inclui inventário: `carregamento-e-save.md` §6.

## 5. O que esta página não decide

- Campos que a regra do primeiro domínio exigir além dos listados.
- Comportamento quando `content_version` diverge do catálogo.
