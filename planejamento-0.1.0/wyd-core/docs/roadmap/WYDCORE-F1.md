# WYDCORE-F1 — Tick e ECS

> Pergunta: "o que a fatia F1 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-core`
> Base: `docs/roadmap/roadmap.md` fatia F1; `docs/specs/requisitos.md` (`RF-CORE-003`, `RF-CORE-004`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-12-02

**Estado:** aceito (2026-12-02)
**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F1 — Tick e ECS
**Fase:** 2


## Contexto

A fatia F1 do `wyd-core` cobre loop de tick determinístico, ECS mínimo, cena e existe para
cumprir `RF-CORE-003`, `RF-CORE-004` sem antecipar a fatia seguinte.

## Entregável

loop de tick determinístico (`src/tick/mod.rs`), ECS mínimo (`src/entities/mod.rs`) e cena como
contêiner de limites (`src/scene/mod.rs`), com teste em `crates/wyd-core/tests/unidade/tick.rs`. Mapa em
tiles, colisão e combate **não** entram nesta fatia: dependem do catálogo de mapas (`wyd-db` com
seeds bloqueados) e da fórmula do `wyd-sim`, e ficam declarados como pendência.

## DoD

- [x] mesmo seed produz mesmo resultado em N execuções —
  `tests/unidade/tick.rs::mesmo_seed_produz_o_mesmo_resumo_em_n_execucoes` (3 execuções de 50 ticks com o
  mesmo resumo) e `sementes_diferentes_mudam_o_resumo`.
- [x] teste de regressão de tick verde — `tests/unidade/tick.rs::regressao_de_tick` congela
  `tick=3;sorteio=142435135655313518;mundo=1:5,9:1,2;2:19,19:4,4;3:0,0:-3,-3;`.

## Fora de escopo

combate, IA

## Depende de

F0

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Prova do aceite (2026-12-02)

`cargo test --manifest-path crates/wyd-core/Cargo.toml` → **testes verdes** (`tick.rs`),
`cargo fmt --check` e `cargo clippy --all-targets -- -D warnings` exit 0, `make gate-fast` PASS.

**Determinismo:** o `BTreeMap` por `EntityId` fixa a ordem de iteração e o sorteio xorshift64* parte
da semente; o resumo inclui tick, estado do sorteio e mundo. Nenhuma regra de jogo consome o valor
sorteado nesta fatia — inventar efeito de sorteio seria regra sem página aceita (`LCORE-03`).

**O que continua fora:** colisão/tiles (`RF-CORE-003`) e combate (`RF-CORE-004`, fatia F2).

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F1 concluída em `docs/roadmap/roadmap.md`.
