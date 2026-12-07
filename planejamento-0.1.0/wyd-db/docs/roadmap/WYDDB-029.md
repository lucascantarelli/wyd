# WYDDB-029 — testar contrato catálogo ↔ série

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-0.1.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-12-03

**Estado:** aceito (2026-12-03)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 6 — testes de lacuna e harness


## Contexto

O catálogo e a série podiam divergir sem ninguém notar. O catálogo `banco-catalogo.md` foi produzido em 2026-12-03 a partir dos 109 `CREATE TABLE` da série e das 109 páginas do dicionário; esta issue entrega o alvo que lê as duas fontes como texto e reprova a divergência sem abrir PostgreSQL.

## Entregável

O alvo `contrato_catalogo` compara o catálogo com os `CREATE TABLE` da série e com a nota (`## Papel`) de cada página do dicionário.

## DoD

- [x] Teste reprova tabela ausente, schema divergente e tabela sem nota.
- [x] O alvo lê a série viva e o catálogo como texto.
- [x] A saída aponta a tabela e a página do dicionário.
- [x] O teste roda sem PostgreSQL.

## Fora de escopo

Não gerar o catálogo dentro do alvo e não medir cobertura. O catálogo é artefato de documentação; o alvo apenas o confere.

## Risco

O catálogo pode envelhecer se uma migration nova não ganhar página; o teste falha por tabela ausente ou página sem nota, em vez de passar por ausência.

## Depende de

WYDDB-028 (fechada); catálogo `banco-catalogo.md` (produzido em 2026-12-03).

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Medição de 2026-12-03:

| Prova | Resultado |
|---|---|
| `cargo test --manifest-path crates/wyd-db/Cargo.toml --test contrato_catalogo --locked` | 4/4 verdes |
| `catalogo_vivo_bate_com_a_serie_e_com_as_paginas` | 109 tabelas da série = 109 linhas do catálogo; 109 páginas com `## Papel` |
| Casos negativos | tabela ausente, schema divergente e página sem nota reprovam com tabela e página na mensagem |
| Catálogo | `wyd-docs/docs/sistemas/wyd-db/dicionario-dados/banco-catalogo.md` |
| Alvo | `crates/wyd-db/tests/contrato/contrato_catalogo.rs` |
