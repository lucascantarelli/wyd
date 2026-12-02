# WYDDB-023 — emitir relatório do provisionamento sem segredo

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-1.0.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** aceito (2026-12-02)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 5 — observabilidade e diagnóstico


## Contexto

O provisionamento informa o que criou ou deixou divergente; sem relatório, o operador não distingue `apply` de `check` e pode achar que um drift foi corrigido.

## Entregável

Emitir `Report` de provisionamento com passos aplicados, drift de `login` e resultado de `check`, sem imprimir SQL de senha ou DSN.

## DoD

- [x] Teste cobre `Render`, `Plan`, `Apply` e `Check` com saída distinta.
- [x] Nenhuma senha, DSN ou script inteiro aparece no relatório.
- [x] O código de saída continua sendo do binário.
- [x] Drift de `login` é listado por papel, não mascarado.

## Fora de escopo

Não criar telemetria, métrica ou dashboard; é relatório de comando.

## Risco

Relatório que imprime o script pode expor credencial; o teste de redação é obrigatório.

## Depende de

WYDDB-009, WYDDB-015.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

`V` **teste do binário** (`cargo test -p wyd-db --bins`):
`relatorios_do_provisionamento_sao_distintos_e_sem_segredo` cobre `render`, `plan`, `check` e `apply`,
prova que não há script/DSN/senha na saída e que o drift nomeia papel e atributo. `formatar_drifts` é a
apresentação por papel. O código de saída continua em `codigo_do_relatorio`/`codigo_do_plano`.

`V` **execução real** (PostgreSQL 17.12, 2026-12-02): `provision plan`/`check` limpos saíram `0`;
`check` com `wyd_game NOLOGIN` imprimiu
`drift: wyd_game login esperado true, encontrado false` e saiu `4`. Página atualizada:
`src/provision/app/runner.md`.
