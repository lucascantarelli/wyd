# WYDDB-039 — escrever 0013 a 0029 de conteúdo e views

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-0.1.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-12-03

**Estado:** aceito (2026-12-03)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 7 — migrations e evolução de schema


## Contexto

Conteúdo, regras, mapas, combate, quests e as duas views fecham o catálogo e a leitura cruzada. Os seis seeds que estavam bloqueados (`0016`, `0017`, `0018`, `0020`, `0023` e `0027`) foram escritos em 2026-12-03 a partir da fonte reconferida (`wyd_legacy`) e aplicados na série; nenhum valor foi inventado para "completar" catálogo.

## Entregável

A série `0013`–`0029` escrita e aplicável, com as duas views de `0029` e os seis seeds de conteúdo fechando `content_version = 7`.

## DoD

- [x] Os arquivos de DDL aplicam na ordem; as views de `0029` são criadas.
- [x] Os seis seeds existem, têm fonte e data registradas e foram aplicados; nenhum dado foi inventado.
- [x] Contagens de conteúdo entram com fonte e data.
- [x] O contrato passa sem FK para o futuro.

## Fora de escopo

Não extrair dado do cliente 7662, não medir contagem sem fonte e não reabrir a série já aplicada para “corrigir” comentário histórico.

## Risco

A pressão para “completar” os seeds pode inventar catálogo; a página e os seeds falham explicitamente quando a fonte não existe. O risco residual é tratar a contagem medida como catálogo funcional completo — ela é a fotografia de 2026-12-03, não a cobertura da `0.1.0`.

## Depende de

WYDDB-038 (fechada); dados de origem dos seis seeds (fechados em 2026-12-03).

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Medição de 2026-12-03 em PostgreSQL 17, container `db-test` vazio, com os papéis de `db/roles.sql`:

| Prova | Resultado |
|---|---|
| `cargo test --manifest-path crates/wyd-db/Cargo.toml --test contrato_migrations --locked` | 9 testes verdes, incluindo FK futura e contiguidade da série |
| `make db-test` | 29 testes de sistema verdes; série completa aplicada do zero |
| `cargo test ... --test sistema_sessoes -- --test-threads=1` | 5 testes verdes: views, fronteira por papel e auditoria append-only |
| `cargo test ... --test reversibilidade_pg -- --test-threads=1` | 3 testes verdes: ciclo `up → down → up` dos 35 arquivos |
| Consultas de fechamento | `content.item_catalog` = 3220; `content.skill_catalog` = 154; `content.npc_definition` = 6111; `content.quest` = 1; `content.world_event` = 3; `content.arena` = 2; `content.content_version` = 7 |
| Estrutura | 109 tabelas base nos quatro schemas; 2 views (`game.v_live_session`, `portal.v_person_identity`) |

As contagens têm como fonte os seeds aplicados e as páginas `0016`–`0027`; a série tem 35 `.sql`, dos quais `0013`–`0029` são o recorte desta issue.
