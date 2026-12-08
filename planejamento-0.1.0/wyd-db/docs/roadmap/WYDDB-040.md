# WYDDB-040 — fechar 0030 a 0034 e trocar a série

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-0.1.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** proposto (2026-11-22) — **registro histórico do lote `0030`–`0034`**. O head vigente da
série é **36** (`planejamento-0.1.0/wyd-db/plano-migrations.md` §3 e §6); esta página não é
expectativa de versão para teste nem para o gate.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 7 — migrations e evolução de schema


## Contexto

Os adendos finais (portal, MFA, grants, idempotência e mercado) e a troca da série são a última etapa; sem o corte vertical verde, a troca não existe.

## Entregável

Escrever `0030`–`0034`, rodar catálogo/contrato/sistema e trocar a série com `SCHEMA_VERSION = 34`, mantendo a série herdada fora do runtime.

## DoD

- [ ] `0030`–`0034` aplicam e desfazem; o catálogo lista as 109 tabelas e 2 views.
- [ ] Contrato, sistema e ciclo passam; nenhum seed bloqueado é usado.
- [ ] `SCHEMA_VERSION` é 34 e a série herdada não é lida no boot.
- [ ] A troca é registrada em `registro-de-execucao.md` com data e comando.

## Fora de escopo

Não fazer ETL da base legada, não apagar a série antiga sem decisão e não declarar produção validada.

## Risco

A troca pode deixar o runtime apontando para a série errada; o teste de boot e o registro de execução são obrigatórios.

## Depende de

WYDDB-037, WYDDB-038, WYDDB-039 e o corte vertical verde.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Série aplicada, catálogo/contagens e registro da troca.
