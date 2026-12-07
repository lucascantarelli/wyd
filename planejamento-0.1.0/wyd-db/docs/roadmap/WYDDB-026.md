# WYDDB-026 — documentar diagnóstico de lock e ledger

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-0.1.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** aceito (2026-12-02) — ensaio registrado na página de diagnóstico

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 5 — observabilidade e diagnóstico


## Contexto

O diagnóstico de migration travada e ledger divergente precisa de passos que não matem sessão nem editem o ledger; a página existe, mas o runbook ainda não foi validado.

## Entregável

Revisar `guia-administrador/diagnostico.md` contra os códigos 3/4, a chave de lock e o checksum, e registrar a evidência de um ensaio local.

## DoD

- [x] A página cita `pg_locks` e a chave `MIGRATION_LOCK_KEY` corretamente.
- [x] Um ensaio local reproduz lock ocupado e drift, com saída registrada.
- [x] A ação não recomenda `pg_terminate_backend` às cegas nem editar ledger.
- [x] O que não tem medição (pool, disco) continua declarado como lacuna.

## Fora de escopo

Não definir threshold de pool, disco ou latência; não criar dashboard.

## Risco

O ensaio pode não cobrir a sessão dona real; a evidência precisa dizer o que foi simulado.

## Depende de

WYDDB-013, WYDDB-025.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `escrever-documentacao` |
| `skills_complementares` | `writing-plans` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Ensaio registrado e diff da página de diagnóstico.

**Registrado em 2026-12-02:** `runner_pg` em banco descartável `wyd_runner` (PG 17, container
`wyd-repo-pg`), 3/3 verdes em 16,68 s — `drift_de_checksum_reprova_status_e_apply`,
`drift_de_um_byte_no_arquivo_reprova_com_codigo_4` (código 4) e
`cap37_segunda_execucao_espera_no_advisory_lock` (código 3). Saída copiada em
`guia-administrador/diagnostico.md` §2.1.
