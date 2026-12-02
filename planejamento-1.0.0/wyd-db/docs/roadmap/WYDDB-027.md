# WYDDB-027 — testar tipos puros de migration

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-1.0.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** aceito (2026-12-02)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 6 — testes de lacuna e harness


## Contexto

Os tipos puros são a primeira barreira contra SQL inválido e versão zero; sem testes de tabela, o parser aceita o que o banco vai recusar depois.

## Entregável

Criar testes unitários para `Version`, `Slug`, `Checksum`, `Sql` e `plan`, com tabela de válidos/inválidos e normalização `CRLF`→`LF`.

## DoD

- [x] Tabela cobre vazio, zero, nome com acento, `COMMIT`, marcador interno e checksum de um byte.
- [x] `plan` cobre `UpToDate`, `Apply` e cada `DriftKind`.
- [x] Nenhum teste lê arquivo, ambiente ou relógio.
- [x] Os testes rodam sem PostgreSQL.

## Fora de escopo

Não criar fixture de banco, não testar adapter e não medir cobertura percentual.

## Risco

Um teste de tabela grande pode virar lista de casos sem intenção; cada linha precisa dizer o que recusa.

## Depende de

WYDDB-002, WYDDB-006.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

`V` **`cargo test -p wyd-db --lib`: 97 passed; 0 failed** (2026-12-02), sem PostgreSQL, sem arquivo,
sem ambiente e sem relógio. Casos de borda nomeados: `tabela_de_casos_limite_do_contrato` (vazio, zero,
nome com acento), `version_rejects_invalid_text`, `slug_rejects_each_rule`, `crlf_equals_lf`,
`trailing_newline_ignored_once`, `empty_is_not_a_panic`, `display_is_64_lowercase`,
`accepts_plain_ddl`, `accepts_set_local_and_commit_in_string`,
`rejects_marker_in_block_comment_but_allows_line_and_dollar_quote`, `rejects_indented_marker_and_sql_in_header`,
`checksum_slug_and_missing_file_are_all_reported`, `full_ledger_is_up_to_date` e
`partial_applies_only_missing`.
