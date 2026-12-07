# WYDLCH-F3 — Suíte, E2E e anti-skip

> Pergunta: "o que a fatia F3 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-launcher`
> Base: `docs/roadmap/roadmap.md` fatia F3; `docs/specs/requisitos.md` (todos os `RF-LCH`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-11-25

**Estado:** aceito (2026-12-02)

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F3 — Suíte, E2E e anti-skip
**Fase:** 3


## Contexto

A fatia F3 do `wyd-launcher` cobre unitário, E2E (Playwright/Tauri), anti-skip e existe para
cumprir todos os `RF-LCH` sem antecipar a fatia seguinte.

## Entregável

unitário, E2E (Playwright/Tauri), anti-skip

## DoD

- [x] alvos de `plano-de-testes.md` §2 sem `SKIP`.
- [x] cobertura ≥ 85%.

## Fora de escopo

upload de binário (wyd-ops)

## Depende de

F0–F2; CI real

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `escrever-infra` |
| `skills_complementares` | `writing-plans` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F3 concluída em `docs/roadmap/roadmap.md`.

Medido em 2026-12-03, cliente 7662 local e `develop` com o merge do PR:

- `cargo test --manifest-path crates/wyd-launcher/Cargo.toml --locked --all-targets` → **86** testes,
  **0** `#[ignore]` (10 arquivos em `tests/` somam 46 casos; os módulos de `src/` somam 40).
- `cargo llvm-cov --manifest-path crates/wyd-launcher/Cargo.toml --fail-under-lines 85` → **89,70%**
  de linha (981 linhas, 101 não cobertas).
- `cargo test --test serverlist_golden` → fixture dourada de 7040 B gerada pelo encoder do
  `deprecated`, com 2 casos verdes no CI (sem conteúdo do cliente no repositório).
- `cargo run --example paridade_cliente` → `serverlist.bin` com 7040 B e 3 células, mais
  `NUI/ServerList.wyt` (287x280 32bpp), `NUI/ccmode.wyt` (64x64 24bpp) e `UI/PCK_Background.wyt`
  (800x600 24bpp) decodificados; sem `#[ignore]`, a paridade com o dado real virou ferramenta.
- `make gate-fast` → PASS, com o domínio `antiskip` reprovando `#[ignore]` em qualquer crate
  (`crates/**/*.rs` fora de `crates/wyd-db/tests`).
