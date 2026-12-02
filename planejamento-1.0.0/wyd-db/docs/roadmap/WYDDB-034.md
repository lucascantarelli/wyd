# WYDDB-034 — fechar gate anti-skip e matriz CAP

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-1.0.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-12-02

**Estado:** aceito (2026-12-02) — domínio `antiskip` do `wyd-ops gate`, com nove fixtures de violação e
rota local sem CI.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 6 — testes de lacuna e harness


## Contexto

Um `SKIP` silencioso faz a suíte parecer verde; a matriz de capacidade é o que impede cobertura por intuição.

## Entregável

Implementar o gate anti-skip descrito em `gates-e-anti-skip.md`: varrer `#[ignore]`/`SKIP`, exigir DSN nomeada e comparar alvos do `Cargo.toml` com a matriz `CAP-nn`.

## DoD

- [x] O gate reprova `#[ignore]` novo no caminho de aceite.
- [x] Ausência de `WYD_DB_TEST_URL` falha nomeando a variável; não pula.
- [x] Um alvo sem capacidade e uma capacidade sem alvo reprovam.
- [x] O gate roda localmente sem CI real.

## Fora de escopo

Não criar workflow de CI, não definir cobertura percentual e não impor threshold de tempo.

## Risco

O gate pode virar grep frágil; o teste do próprio gate precisa de fixtures de violação.

## Depende de

WYDDB-032, WYDDB-033.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `escrever-infra` |
| `skills_complementares` | `writing-plans` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

**Medido em 2026-12-02**, sem banco e sem CI:

```text
$ uv run --project wyd-ops pytest wyd-ops/tests/gate/checks/test_antiskip.py -q
.........                                                                [100%]
$ uv run --project wyd-ops wyd-ops gate check antiskip --root .
✅  gate: PASS (check, 0.7s)
   antiskip    PASS   0.6s  13 fonte(s) do aceite varrido(s); 39 linha(s) `CAP-nn`; 7 alvo(s) no índice
```

As nove fixtures de violação estão em `wyd-ops/tests/gate/fixtures_antiskip.py`: `#[ignore]`, marcador
`SKIP`, guarda de ambiente que devolve sucesso, leitura de `DATABASE_URL`, linha `CAP` sem alvo, alvo do
índice sem linha de `CAP`, isenção declarada na página dona e matriz ausente. A DSN nomeada continua
provada em runtime por `CAP-22` (`sistema_stack_caps`), que falha nomeando `WYD_DB_TEST_DSN` — o gate
não a substitui, ele impede que a violação chegue ao aceite.
