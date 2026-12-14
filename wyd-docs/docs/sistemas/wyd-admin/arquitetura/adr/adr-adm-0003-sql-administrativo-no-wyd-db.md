# ADR-ADM-0003 — SQL administrativo mora no `wyd-db`

> Pergunta: "quem é dono do SQL que o `wyd-admin` escreve, e como isso se verifica?"
> Público: Arquitetura, `wyd-admin` e `wyd-db`
> Dono: equipe do `wyd-admin` (com aprovação de arquitetura e do `wyd-db`)
> Base: `planejamento-0.1.0/wyd-admin/docs/planos/banco.md` (página apagada em 2026-12-14; fica no git); [`proposta-reorganizacao-em-camadas.md`](../../../../../../planejamento-0.1.0/wyd-admin/docs/planos/reorganizacao-em-camadas.md); [`ADR-DB-0006`](../../../wyd-db/arquitetura/adr/adr-db-0006-camadas-e-nomes-em-portugues.md)
> Revisado em: 2026-12-11

**Estado:** aceito (2026-12-11) — aprovado pelo dono em 2026-12-11.

**Implementação:** concluída em 2026-12-12 (`P4`): `sqlx` removido das dependências de produção do `wyd-admin`; acesso ao banco encapsulado em `wyd_db::Pool` (`pool()` retorna `&wyd_db::Pool`, portas do `wyd-db` consomem `.inner()`); `grep -rn 'sqlx::' crates/wyd-admin/src/` retorna zero resultados. Issue vinculada: pendente (autorização para abrir no GitHub não confirmada; duas contas conectadas).

**Cópia:** nenhuma. Esta página é a única. A cópia de leitura que vivia em
`planejamento-0.1.0/wyd-admin/docs/arquitetura/adr/` foi removida em 2026-12-14: duas cópias
divergentes do mesmo ADR violam "um fato, um dono".

## Contexto

O `wyd-admin` escreve SQL direto. A medição de 2026-12-11 mostra 87 chamadas `sqlx::query*` em 16
módulos de `src/` (`V`: `grep -rn 'sqlx::query' crates/wyd-admin/src`), e o crate **não** depende de
`wyd-db` (`V`: `grep -n 'wyd-db' crates/wyd-admin/Cargo.toml` sem resultado). O pool, a transação, o
`SET LOCAL` de prazo e o registro de idempotência moram no próprio admin.

O mesmo crate guarda as tabelas que o admin escreve: a série e o DDL são do `wyd-db`, e os cenários
PostgreSQL do admin testam contra elas. O resultado é uma fronteira invertida: o dono do schema não é
dono do SQL que escreve no schema.

A página `banco.md` (aceita em
2026-12-01, registra o desenho atual: repositórios SQL, pool e transação no admin. Esta ADR muda esse
desenho e, se aceita, obriga a página a ser revisada ou substituída.

## Decisão

O SQL que escreve em `game`, `ops` e `portal` pertence ao `wyd-db`. O `wyd-db` expõe porta por
agregado, adaptador PostgreSQL e `UnidadeDeTrabalho`; o `wyd-admin` consome a porta, abre uma unidade
por mutação e não importa `sqlx`.

A árvore que realiza a decisão está na
[`proposta-reorganizacao-em-camadas.md`](../../../../../../planejamento-0.1.0/wyd-admin/docs/planos/reorganizacao-em-camadas.md)
§4, e o desenho do lado do `wyd-db` está na
[`proposta de reorganização do wyd-db`](../../../../../../planejamento-0.1.0/wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md).

## Consequências

- **Positivas:** um dono para o SQL; prazo de transação e idempotência definidos em um lugar; o admin
  perde uma dependência de driver; o teste PG do admin prova o mesmo contrato que o `wyd-db` publica.
- **Negativas/custos:** o admin passa a depender de `wyd-db` por `path`; 87 consultas mudam de crate,
  um agregado por entrega; a feature `pg` deixa de gatear código de produção; `banco.md` precisa de
  revisão ou substituição na mesma entrega.
- **O que muda nos outros sistemas:** o `wyd-server` e o `wyd-portal` não mudam de contrato. O
  `wyd-db` ganha nove agregados (conta, moderação, carteira, canal, economia, sessão, mercado,
  idempotência e conteúdo) e a `UnidadeDeTrabalho` que o admin passa a usar.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| A: manter o admin como dono do SQL | repete a fronteira invertida: quem não é dono do schema escreve nele, e cada crate prova o mesmo SQL por conta própria |
| B: crate intermediário `wyd-adm-db` | cria terceiro dono para o mesmo fato; a porta ficaria longe do schema que ela protege |
| C: SQL nos dois crates com prova dupla | duplica consulta e regra; divergência é questão de tempo |

## Como verificar

| Prova | Comando |
|---|---|
| o admin não importa driver | `grep -rn 'sqlx::' crates/wyd-admin/src` sem resultado |
| o admin não depende do driver em produção | `cargo tree -p wyd-admin --edges normal` sem `sqlx` |
| uma transação por mutação, com prazo do `wyd-db` | cenário de concorrência do alvo `sistema` verde |
| o SQL não mudou de texto ao mudar de dono | `git diff --stat -- 'crates/wyd-db/migrations'` vazio na entrega de cada agregado |
| o admin consome porta, não tabela | teste de contrato do admin que troca o adaptador por dublê |

## Referências

- Decisão: `D1` da proposta do `wyd-admin`, respondida em 2026-12-11.
- Página que perde a decisão: `planejamento-0.1.0/wyd-admin/docs/planos/banco.md` (aceita em 2026-12-01;
  apagada em 2026-12-14 — `LIMPEZA-2026-12-14.md` §8.11; o texto fica no git).
- ADR irmã: `ADR-DB-0006` (camadas e nomes do `wyd-db`).
- Série: `crates/wyd-db/migrations/0033_gateway_read_grants.sql` (`V`, 2026-12-11), ainda sem página na série.
