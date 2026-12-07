# WYDOPS-F5 — Gate e fechamento

> Pergunta: "o que a fatia F5 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-ops`
> Base: `docs/roadmap/roadmap.md` fatia F5; `docs/specs/requisitos.md` (`RF-OPS-007` e todos); `docs/arquitetura/componentes.md`
> Revisado em: 2026-12-03

**Estado:** aceito (2026-12-02) — executado em 2026-12-03

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F5 — Gate e fechamento
**Fase:** 4


## Contexto

A fatia F5 do `wyd-ops` cobre gate verde, censos coincidem, cobertura e existe para
cumprir `RF-OPS-007` e todos sem antecipar a fatia seguinte.

## Entregável

gate verde, censos coincidem, cobertura

## DoD

- [x] `docker compose --profile gate run --rm gate` verde.
- [x] cobertura ≥ 85% onde aplicável — não há alvo de cobertura para o CLI Python; o job `coverage` do CI mede os crates Rust e não é parte deste comando.

## Fora de escopo

migrations

## Depende de

F0–F4; CI real

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `escrever-infra` |
| `skills_complementares` | `writing-plans` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Medição de 2026-12-03:

| Prova | Resultado |
|---|---|
| `docker compose --profile gate run --rm gate` (2026-12-04) | `gate: PASS (full, 17 s)`; `build` e `links` verdes; `contagens` 35/109 (saída daquele run) |
| Recontagem de 2026-12-05 | `make gate-fast` PASS; o censo de atos, páginas e fontes é do dono do número (`pendencias-de-fechamento.md` §1 e `wyd-docs-0.1.0.md` §9.1) |
| `make gate-fast` | PASS 14,2 s, 21 domínios |
| Cobertura | não aplicável ao `wyd-ops`: o `pyproject.toml` não habilita cobertura e o CI mede cobertura apenas nos crates Rust (`coverage`/`coverage-admin`) |
| Falha encontrada e corrigida | o primeiro run reprovou por `issues-open.json` na raiz; o arquivo de trabalho saiu da árvore e o run seguinte fechou verde |

A fatia F5 está concluída em `docs/roadmap/roadmap.md` (a linha é citada, o estado é desta página).
