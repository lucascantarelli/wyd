# WYDCORE-F2 — Combate

> Pergunta: "o que a fatia F2 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-core`
> Base: `docs/roadmap/roadmap.md` fatia F2; `docs/specs/requisitos.md` (`RF-CORE-005`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-11-25

**Estado:** aceito (2026-12-02)

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F2 — Combate
**Fase:** 2


## Contexto

A fatia F2 do `wyd-core` cobre cálculo de dano, alcance, durabilidade (modelo) e existe para
cumprir `RF-CORE-005` sem antecipar a fatia seguinte.

## Entregável

cálculo de dano, alcance, durabilidade (modelo)

## DoD

- [x] fórmulas reproduzem fixture determinística derivada da cadeia documentada — `crates/wyd-core/src/combat/mod.rs::formula_reexportada_e_a_do_sim` (250, mesmo exemplo do legado), consumindo `wyd_sim::damage::fixture_250()`.
- [x] nenhum número inventado (`stat_source` declarado) — `STAT_SOURCE` cita `deprecated/crates/wyd-sim/src/formula/damage.rs` e `deprecated/docs/wyd/skills.md` §5.

## Fora de escopo

feitiços, pets

## Depende de

F1; offsets de protocolo

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F2 concluída em `docs/roadmap/roadmap.md`.

## Evidência de execução (2026-12-03)

- `cargo test --manifest-path crates/wyd-core/Cargo.toml` — 11 testes verdes (6 de combate + 5 de tick).
- Cadeia de sete etapas, inteiros em bps, sem `f32`/`f64`: `attack_power → skill → buff → crítico → perfuração/defesa → resistência → absorção`.
- Alcance de Chebyshev e durabilidade saturante cobertos por teste; a fixture de 250 é derivada da fórmula documentada, não de uma captura de cliente.

## Evidência de execução (2026-12-05) — fórmula única (`LCORE-05`)

- `crates/wyd-core/Cargo.toml` declara `wyd-sim = { path = "../wyd-sim" }`; `combat/mod.rs` não tem mais
  `attack_power`, `effective_defense`, `damage_after_absorb`, `damage_chain`, `DamageInput`, `Bps` nem
  `mul_bps` próprios: reexporta os do `sim`.
- `cargo test -p wyd-core -p wyd-sim` verde; `cargo test -p wyd-core --lib` = **18 testes**.
- Mutação manual em `crates/wyd-sim/src/damage/mod.rs` (`absorb` da `fixture_250`: 19 → 39) reprova
  `combat::tests::formula_reexportada_e_a_do_sim` (230 ≠ 250), provando que o `core` usa a fórmula do `sim`.
- `cargo tree -p wyd-core` = `wyd-core → wyd-sim`, sem ciclo; `make gate-fast` PASS.
