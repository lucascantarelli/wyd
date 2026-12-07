# WYDCLI-F2 — Fechamento

> Pergunta: "o que a fatia F2 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-client`
> Base: `docs/roadmap/roadmap.md` fatia F2; `docs/specs/requisitos.md` (`RF-CLI-005`, `RF-CLI-006`, `RF-CLI-007`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-12-04

**Estado:** aceito (2026-12-02)

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F2 — Fechamento
**Fase:** 3


## Contexto

A fatia F2 do `wyd-client` cobre lacunas fechadas, documentação final, suíte e existe para
cumprir `RF-CLI-005`, `RF-CLI-006`, `RF-CLI-007` sem antecipar a fatia seguinte.

## Entregável

lacunas fechadas, documentação final, suíte

## DoD

- [x] `LCLI-02`/`LCLI-03`/`LCLI-05` resolvidas ou com dono+prazo — `LCLI-02` fechada em 2026-11-25 e
  `LCLI-05` fechada por decisão do dono em 2026-12-04 (`lacunas.md` §2). `LCLI-03` segue **bloqueada
  como evidência**, com dono nomeado — Lucas Cantarelli assina a segunda leitura e não é o operador —
  e prazo registrado no marco **A1** (`lacunas.md` §2): a ficha de captura nasce com a captura e não
  é antecipada aqui.
- [x] cobertura ≥ 85% onde aplicável — `cargo llvm-cov --manifest-path wyd-client/tools/Cargo.toml
  --summary-only` mede **86,41%** de linha no total em 2026-12-04 (`V`): `main.rs` 85,34%,
  `adapters.rs` 88,52% e `peer_process.rs` 90,85%. A medição anterior da mesma árvore era 72,21%; a
  diferença vem da extração de `comando_do_ecap` e `estado_da_sessao` — os dois blocos puros que
  moravam dentro de `iniciar` — e de 11 casos novos no #361 e 4 no #341 em `wyd-client/tools/src/main.rs`
  (`cargo test --manifest-path wyd-client/tools/Cargo.toml`: 31 de unidade e 1 de integração,
  verdes). O caminho que sobe processos reais não é medido por unidade; quem o cobre é o cenário de
  `tests/start_duplicado.rs` e a execução A1.

## Fora de escopo

distribuição pública

## Depende de

F0–F1; CI real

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
