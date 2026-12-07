# WYDDB-024 — correlacionar erro por versão e arquivo

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-0.1.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** aceito (2026-12-02)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 5 — observabilidade e diagnóstico


## Contexto

Um erro de SQL sem a versão e o arquivo obriga o operador a procurar no diretório inteiro; a taxonomia já carrega contexto, falta garantir a correlação.

## Entregável

Garantir que todo erro de aplicação carregue `Version`/`slug` e que log, `Display` e `Report` usem o mesmo identificador, sem o texto do SQL.

## DoD

- [x] Teste de erro em arquivo 3 confirma versão e slug na mensagem e no log.
- [x] O mesmo identificador aparece no resumo e na evidência da issue.
- [x] Erro de lock não é confundido com erro de arquivo.
- [x] Nenhuma mensagem inclui o conteúdo do `up`/`down`.

## Fora de escopo

Não criar correlation-id distribuído, OpenTelemetry ou coletor; a correlação é local ao runner.

## Risco

Um erro de conexão antes do arquivo não tem versão; a mensagem deve dizer que a falha é anterior à série.

## Depende de

WYDDB-008, WYDDB-022.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

`V` **teste, sem banco**: `sql_error_carries_version_and_slug` confirma
`arquivo 0012_game_session: …`, sem SQL; `log_de_erro_usa_o_mesmo_identificador_do_display` prova que o
evento de erro carrega a mesma versão/slug do `Display`. `LockBusy` tem variante e código 3 próprios,
cobertos por `wrong_role_and_busy_lock_are_rejected_before_work`.

`V` **execução real, PostgreSQL 17.12** (2026-12-02): `arquivo_que_falha_nao_commita_parcial` no alvo
`runner_pg` (**7 passed; 0 failed**) confere `slug == fixture_falha` e `0002_fixture_falha` na mensagem,
sem o conteúdo do `up`. Página atualizada: `src/migrate/error.md`.
