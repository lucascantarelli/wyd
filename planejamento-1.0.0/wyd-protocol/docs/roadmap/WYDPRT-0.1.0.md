# WYDPRT-0.1.0 — fatia 0.1.0 do fio

> Pergunta: "que issues entram na fatia 0.1.0 e como sei que ela terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-protocol`
> Base: `docs/roadmap/fases.md` §3; `wyd-protocol-1.0.0.md` §4, §9 e §9.1; `lacunas.md`
> Revisado em: 2026-12-04

**Estado:** proposto (2026-11-25)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** 0.1.0


## Contexto

A numeração `WYDPRT-nnn` de cada issue é aplicada por `wyd-protocol-1.0.0.md` §7 e não é antecipada
aqui; esta página fixa o escopo da fatia 0.1.0 e o que ela prova.

## Entregável

fio sem payload (`HEADER`, enquadramento, transformação, limites, flags), captura do handshake de `LPRT-03` e goldens do fio; nenhuma issue de família

## DoD

- [ ] Todas as issues da fatia 0.1.0 fechadas com evidência e golden datado quando houver byte novo.
- [ ] `cargo test -p wyd-protocol` e o gate do sistema verdes.
- [ ] Nenhuma linha de fio sem prova (`V`) ou hipótese marcada (`H` com o ID da lacuna).

## Fora de escopo

Famílias e versões seguintes; captura em produção (`wyd-ops`); regra de jogo (`wyd-core`/`wyd-sim`).

## Depende de

Fase anterior de `docs/roadmap/fases.md` §3; captura `LPRT-03`/`LPRT-06` quando a fatia exigir byte novo.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída de `cargo test` e `goldens/catalogo.md` atualizado no PR.

## Evidência de execução parcial (2026-12-04)

- Código de `wire`, `codec` e payloads portado de `deprecated/crates/wyd-protocol/`; `cargo test --manifest-path crates/wyd-protocol/Cargo.toml --locked` → **79 testes verdes** (57 de lib, 10 golden, 8 hardening, 4 integração).
- O lote #342–#356 (PR #358) acrescentou `FrameBuffer`, `split_frame_exact`, `inspect_exact`, `Header::decode_checked`, `ChecksumOutcome`, `WirePayload::decode_checked`, `Opcode::accepts`, `ported_opcodes` e `ErrorClass`, com o alvo `hardening_codec`.
- Goldens sintéticos em `crates/wyd-protocol/tests/fixtures/cliente/` (account_login, action, character_login, create_character, header_only) congelam bytes exatos e a ida/volta selado → claro → selado.
- **Pendência de captura:** `deprecated/crates/wyd-protocol/tests/fixtures/cliente/captura-handshake.json` tem `"conexoes": []`; não há handshake real de `LPRT-03` nesta árvore. O DoD de captura real continua aberto, então a issue #172 não fecha por esta evidência sintética.
