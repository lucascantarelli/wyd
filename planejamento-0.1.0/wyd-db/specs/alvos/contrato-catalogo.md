> Pergunta: "o que o alvo `contrato_catalogo` prova e como ele roda?"
> Público: QA / testador
> Dono: equipe do `wyd-db`
> Base: `../specs/regras/capacidades.md` §3; `../specs/regras/contrato.md`; `../../plano-migrations.md` §7; `../../docs/guia-teste/testes-de-contrato.md` §1
> Revisado em: 2026-12-03

**Estado:** aceito (2026-11-24) — alvo executado em 2026-12-03.

**Quatro níveis de afirmação convivem aqui:**

- **`V`** — o que foi medido nesta árvore em 2026-12-03: o alvo existe, roda e passa 4/4.
- **`H`** — dúvida aberta, dita e localizada em §6, com o dono que a fecha.
- **`P`** — o que ainda falta para a capacidade inteira: as 2 views não entram no catálogo.
- **sem marca** — regra de projeto (`../../docs/convencoes.md`) e comportamento do PostgreSQL
  (`../../padrao-banco.md` §13).

**Alvo escrito:** `contrato_catalogo` — arquivo `crates/wyd-db/tests/contrato/contrato_catalogo.rs`, no
`Cargo.toml` do crate; o nome do alvo é o de [../index.md](../index.md) §2.

Prova que o **documento de catálogo** e a **série** descrevem o mesmo conjunto de tabelas: as mesmas 109
tabelas, todas com schema, e a mesma página do dicionário para cada uma. As duas views de `0029` são
medidas por `sistema_sessoes`; este alvo não as duplica.

## 1. Capacidade coberta

| `CAP` | Capacidade | Cenário |
|---|---|---|
| `CAP-08` | catálogo e série descrevem as mesmas 109 tabelas e 2 views, com schema | `catalogo_vivo_bate_com_a_serie_e_com_as_paginas` |

O cenário cobre a metade das **tabelas**; as 2 views continuam na matriz como pendência declarada,
porque o catálogo publicado lista tabelas, não views. `CAP-08` não é declarada coberta por inteiro.

## 2. Cenário

| Passo | Entrada | Resultado esperado |
|---|---|---|
| 1 | `wyd-docs/docs/sistemas/wyd-db/dicionario-dados/banco-catalogo.md` | lido como texto, sem conexão |
| 2 | série viva em `crates/wyd-db/migrations/*.sql` | lista de `CREATE TABLE esquema.tabela` por arquivo |
| 3 | comparação | mesmos nomes, mesmo schema, mesmo arquivo e 109 páginas com `## Papel` |
| 4 | diferença | falha nomeando a tabela, o arquivo e a página |

O cenário não compara coluna: coluna, tipo e `CHECK` são do dicionário por tabela e da página da
migration (`CAP-06`/`CAP-07` cobrem a forma). Comparar coluna aqui seria um segundo dono da forma.

## 3. Pré-requisito

| Pré-requisito | Estado em 2026-12-03 | Efeito |
|---|---|---|
| documento de catálogo | **existe**: `banco-catalogo.md`, 109 linhas | lado esquerdo presente |
| leitor de catálogo | o alvo lê `CREATE TABLE` com schema qualificado e `CREATE TABLE` sem schema reprova | lado da série lido |
| 109 tabelas | medidas na série e no catálogo | a prova é o teste, não a contagem manual |

**Consequência declarada:** o alvo roda sem PostgreSQL e passa 4/4; a página não cita verde que não
existe.

## 4. Como interpretar a falha

- **Tabela só na série:** migration criou tabela que o dicionário não conhece — corrigir o dicionário na
  mesma entrega, ou remover a tabela.
- **Tabela só no catálogo:** documento gerado de uma série antiga, ou tabela removida sem atualizar o
  catálogo.
- **Contagem 108 ou 110:** a série divergiu do DDL fechado; comparar com `../../ddl-confirmado.md` §1.
- **Página sem `## Papel`:** a página existe, mas não declara o papel da tabela.

## 5. Tempo esperado

Medido em 2026-12-03: `cargo test --manifest-path crates/wyd-db/Cargo.toml --test contrato_catalogo
--locked` termina em menos de 1 s depois do build; não há tempo de banco.

## 6. Dúvidas abertas

| Dúvida | O que a resolve | Dono |
|---|---|---|
| as 2 views entram no catálogo publicado? | decisão de forma do dicionário; hoje `CAP-08` fica parcial e `sistema_sessoes` cobre as views | dono do `wyd-db` |
| quando uma migration nova entra, quem atualiza o catálogo? | o teste falha por tabela ausente; a correção é na mesma entrega | dono da migration |

## 7. O que este alvo não prova

- **Coluna, tipo, nulidade, `CHECK`:** dicionário por tabela e `CAP-06`/`CAP-07`.
- **Views:** `sistema_sessoes`.
- **Comportamento:** `sistema_pg`.
- **Privilégio:** `sistema_sessoes`.
- **Cobertura:** a matriz é por capacidade; este alvo cobre a metade de tabelas de `CAP-08`.
