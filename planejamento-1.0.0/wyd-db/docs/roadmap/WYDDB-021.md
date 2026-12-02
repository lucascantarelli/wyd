# WYDDB-021 — fechar save e filas no shutdown

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-1.0.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** aceito (2026-12-02) — implementado em `crates/wyd-db/src/transfer/save.rs`; prova em
`crates/wyd-db/tests/sistema/repo_casos.rs`.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 4 — filas, save e shutdown


## Contexto

Um shutdown que mata o processo sem flush perde o último lote de save e deixa entrega de fila em estado ambíguo; o operador não sabe o que foi aplicado.

## Entregável

Implementar a sequência de shutdown: parar de aceitar trabalho, drenar o lote de save, fechar a fila no ponto seguro e só então encerrar o pool; registrar o que ficou pendente.

## DoD

- [x] `shutdown_grava_lote_em_voo` grava dois lotes; `shutdown_descarta_explicito_e_respeita_timeout` conta os descartados.
- [x] `shutdown_nao_fecha_fila_antes_da_gravacao` observa `is_accepting() == false` e `is_closed() == false` durante a escrita; o fechamento vem depois.
- [x] O prazo é parâmetro (`Duration`) do chamador; o crate não fixa número e `timed_out` marca o esgotamento.
- [x] `ShutdownReport::summary()` devolve `N lote(s) gravado(s), M descartado(s), P entrega(s) pendente(s)`; o teste confere as três contagens.

## Fora de escopo

Não definir sinal, tempo de graça ou política de kill; o ambiente operacional decide.

## Risco

Drenar sem parar de aceitar novo trabalho pode nunca terminar; a ordem de parada é o contrato.

## Depende de

WYDDB-017, WYDDB-018.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar
Teste de shutdown com trabalho em voo (`tests/sistema/repo_casos.rs`) e página `src/transfer/save.md`.
Executado em 2026-12-02.
