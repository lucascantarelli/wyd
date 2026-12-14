> Pergunta: "o que o `wyd-admin` é hoje, o que o contrato exige e o que ainda não existe?"
> Público: Desenvolvedor novo, BFF do portal e operação
> Dono: equipe do wyd-admin
> Base: `crates/wyd-admin/` (medido em 2026-12-01); [contrato C4](arquitetura/contrato-c4.md); `wyd-admin-0.1.0.md` §1–§3
> Revisado em: 2026-12-01

**Estado:** proposto (2026-11-21; implementação medida em 2026-12-01). A fronteira e o contrato seguem
propostos; as 10 fatias `ADM-01`–`ADM-10` foram entregues e o crate atende todas as rotas.

O `wyd-admin` é a **API HTTP/JSON interna, server-to-server**, que o BFF do portal chama para escrever em
`game`: moderação de conta, carteira, canal, imposto, preço e custódia de item do mercado. É o único
componente autorizado a escrever em `game` (`LAC-POR-01`, 2026-11-20); não tem tela, não atende navegador
e não escreve em `portal`.

O contrato tem **14 rotas** — 11 de ação (7 de staff + 4 de custódia) e 3 utilitárias — e **todas são
atendidas** pelo crate. A forma exata de cada rota, o envelope de erro e os prazos estão em
[contrato C4](arquitetura/contrato-c4.md); a implementação e os testes medidos estão em
[componentes](arquitetura/componentes.md) e no [guia de uso e teste](guia/uso-e-teste.md).

## 1. O que existe hoje (`V`, 2026-12-01)

| Medida | Valor | Como foi medido |
|---|---:|---|
| Arquivos no crate (sem `target/`) | 41 | `find crates/wyd-admin -type f -not -path '*/target*/*'` |
| Arquivos `.rs` em `src/` | 33 | `find crates/wyd-admin/src -name '*.rs'` |
| Testes unitários da lib | 108 | `cargo test --locked --lib` |
| Alvos de integração com arquivo | 1 de 1 | `crates/wyd-admin/tests/sistema.rs` com `#[path] mod` para `tests/sistema/`; sem `[[test]]` |
| Cenários PostgreSQL | 81 | soma dos sete assuntos (23+11+10+5+16+12+4) |
| Rotas do C4 atendidas | 14 de 14 | `src/http/mod.rs` e submódulos |
| Cobertura de linha | 87,78% | job `coverage-admin` |
| Requisitos propostos (`RF`/`RN`/`RNF`) | 15 / 8 / 5 | `planejamento-0.1.0/wyd-admin/docs/specs/requisitos.md` |
| Fatias de roadmap | 10, entregues (#208–#217) | GitHub; as páginas de fatia saíram do repositório em 2026-12-14 |
| Lacunas abertas | 0 | `planejamento-0.1.0/wyd-admin/lacunas.md` §Fechadas |

O processo sobe com `WYD_DB_URL_ADMIN`, confere `current_user = 'wyd_admin'` e responde às sondas com
consulta real no `/ready`; o comando, o endereço e as respostas exatas estão no
[guia de uso e teste](guia/uso-e-teste.md) §1. O `/health` devolve a forma do C4, `{"status":"ok"}`,
coberta por teste de contrato; o C4 continua `proposto` até a aprovação de quem consome.

## 2. O que o contrato exige de toda ação

Toda mutação roda em uma transação com auditoria, é idempotente pela chave enviada, confere os campos
`expected_*`, exige papel do cabeçalho e não escreve em `portal`. As promessas e o dono de cada regra
estão na [referência de rotas](referencia/rotas.md) §4; a forma normativa é do
[contrato C4](arquitetura/contrato-c4.md) e o efeito por tabela é de
`planejamento-0.1.0/wyd-admin/docs/specs/acoes.md`.

## 3. Como ler

| Se você quer… | Leia |
|---|---|
| saber o que o sistema faz, não faz e o que quebra se cair | [Fronteira](arquitetura/fronteira.md) |
| a forma exata de rota, payload, erro e prazo | [Contrato C4](arquitetura/contrato-c4.md) |
| uma tabela de consulta por rota: ator, efeito e auditoria | [Referência de rotas](referencia/rotas.md) |
| rodar o processo, chamar as rotas e provar cada uma | [Guia de uso e teste](guia/uso-e-teste.md) |
| as duas decisões de transporte de 2026-11-22 | [Autenticação e controle](arquitetura/autenticacao-e-controle.md) |
| as unidades de código e os invariantes de cada uma | [Componentes](arquitetura/componentes.md) |
| os ADRs aceitos (hoje, o canal de controle) | [ADRs](arquitetura/adr/index.md) |

## 4. Planejamento (fora do site)

O planejamento não é publicado e continua sendo a fonte de decisão: dashboard
`planejamento-0.1.0/wyd-admin/wyd-admin-0.1.0.md`; requisitos em
`planejamento-0.1.0/wyd-admin/docs/specs/requisitos.md`; efeito no banco em
`planejamento-0.1.0/wyd-admin/docs/specs/acoes.md`; fatias em
`planejamento-0.1.0/wyd-admin/docs/planos/reorganizacao-em-camadas.md`; lacunas em
`planejamento-0.1.0/wyd-admin/lacunas.md`; plano de testes em
`planejamento-0.1.0/wyd-admin/docs/planos/plano-de-testes.md`.

## 5. Mapa de páginas

### arquitetura

- [Fronteira](arquitetura/fronteira.md)
- [Contrato C4](arquitetura/contrato-c4.md)
- [Autenticação e controle](arquitetura/autenticacao-e-controle.md)
- [Componentes](arquitetura/componentes.md)

### arquitetura/adr

- [ADRs — `wyd-admin`](arquitetura/adr/index.md)
- [ADR-ADM-0001 — Canal de controle HTTP síncrono com ack](arquitetura/adr/adr-adm-0001-canal-controle.md)

### referencia

- [Referência de rotas](referencia/rotas.md)

### guia

- [Guia de uso e teste](guia/uso-e-teste.md)
