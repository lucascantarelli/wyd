# WYDDB-025 — expor sinais de lock e drift

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-1.0.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** aceito (2026-12-02)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 5 — observabilidade e diagnóstico


## Contexto

O operador precisa ver lock ocupado e drift sem abrir o código; o runner já tem os estados, mas não há sinal operacional definido.

## Entregável

Expor no `Report`/log a contagem de `findings` por `DriftKind` e o tempo de espera do lock, sem criar limiar ou alerta automático.

## DoD

- [x] Teste confere contagem por tipo de drift e tempo de lock no resumo.
- [x] Nenhum limiar ou alerta é inventado; o dado é descritivo.
- [x] O sinal não inclui SQL, DSN ou PII.
- [x] `status --check` e `apply` usam o mesmo cálculo.

## Fora de escopo

Não configurar alerta, painel ou SLO; isso depende do `wyd-ops` e de medição.

## Risco

Um contador sem dono vira métrica órfã; a issue deve registrar onde o dado é consumido.

## Depende de

WYDDB-022, WYDDB-024.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

`V` **testes, sem banco**: `status_nao_espera_lock_e_conta_drift_por_tipo` confere
`DriftCounts { checksum: 1, slug: 1, missing_file: 0, total: 2 }`, `lock_wait = None` no `status` e
`Some` no `apply`; `status_e_apply_calculam_o_mesmo_drift` prova o mesmo cálculo nos dois comandos.
O dado é descritivo: nenhum limiar, alerta ou métrica é criado.

`V` **execução real, PostgreSQL 17.12** (2026-12-02): `cap37_segunda_execucao_espera_no_advisory_lock`
confere `lock_wait` no relatório após a liberação do lock (`runner_pg`: **7 passed**).
