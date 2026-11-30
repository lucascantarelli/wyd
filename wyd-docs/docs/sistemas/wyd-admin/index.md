> Pergunta: "o que o `wyd-admin` é hoje, o que o contrato exige e o que ainda não existe?"
> Público: Desenvolvedor novo, BFF do portal e operação
> Dono: equipe do wyd-admin
> Base: `crates/wyd-admin/` (medido em 2026-11-30); [contrato C4](arquitetura/contrato-c4.md); `wyd-admin-1.0.0.md` §1–§3
> Revisado em: 2026-11-30

**Estado:** proposto (2026-11-21); fronteira e contrato propostos; o crate é **esqueleto** com duas sondas
(`V`, 2026-11-30).

O `wyd-admin` é a **API HTTP/JSON interna, server-to-server**, que o BFF do portal chama para escrever em
`game`: moderação de conta, carteira, canal, imposto, preço e custódia de item do mercado. É o único
componente autorizado a escrever em `game` (`LAC-POR-01`, 2026-11-20); não tem tela, não atende navegador
e não escreve em `portal`.

O contrato tem **14 rotas propostas** — 11 de ação (7 de staff + 4 de custódia) e 3 utilitárias — e
**nenhuma delas é atendida hoje**. O que existe no crate é o processo com `GET /health` e `GET /ready`.
A forma exata de cada rota, o envelope de erro e os prazos estão em [contrato C4](arquitetura/contrato-c4.md).

## 1. O que existe hoje (`V`, 2026-11-30)

| Medida | Valor | Como foi medido |
|---|---:|---|
| Arquivos no crate (sem `target/`) | 10 | `find crates/wyd-admin -type f -not -path '*/target/*'` |
| Arquivos `.rs` | 8 | `find crates/wyd-admin/src -name '*.rs'` |
| Módulos com comportamento | 1 (`http`) | `crates/wyd-admin/src/http/mod.rs` |
| Testes unitários no módulo `http` | 4 | `#[cfg(test)] mod testes` no mesmo arquivo |
| Alvos de integração com arquivo | 0 de 5 | `crates/wyd-admin/tests/` ausente; `Cargo.toml` sem `[[test]]` |
| Rotas do C4 atendidas | 0 de 14 | nenhum roteamento além das sondas |
| Requisitos propostos (`RF`/`RN`/`RNF`) | 15 / 8 / 5 | `planejamento-1.0.0/wyd-admin/docs/specs/requisitos.md` |
| Fatias de roadmap | 10 | `planejamento-1.0.0/wyd-admin/docs/roadmap/index.md` |
| Lacunas abertas | 0 | `planejamento-1.0.0/wyd-admin/lacunas.md` §Fechadas |

O processo sobe e responde às duas sondas; o comando, o endereço e as respostas exatas estão no
[guia de uso e teste](guia/uso-e-teste.md) §1. O binário sobe com `pronto = true`, então `/ready` não
consulta banco: a resposta `503` existe no código e nos testes unitários, mas não é produzida hoje.

> [!WARNING] As sondas respondem, mas fora da forma do C4
> Responder não é estar conforme: `/health` devolve `{"ok":true}` e não `{"status":"ok"}`; `/ready`
> devolve `{"pronto":true}`/`{"pronto":false}` e nunca `ADM_DB_UNAVAILABLE`, porque não consulta banco;
> `GET /actions/{key}` não existe. O contrato de saúde e reconciliação ([C4](arquitetura/contrato-c4.md)
> §5) tem **0 de 3** rotas conformes, e as 11 de ação continuam ausentes.

## 2. O que o contrato exige de toda ação

Toda mutação roda em uma transação com auditoria, é idempotente pela chave enviada, confere os campos
`expected_*`, exige papel do cabeçalho e não escreve em `portal`. As promessas e o dono de cada regra
estão na [referência de rotas](referencia/rotas.md) §4; a forma normativa é do
[contrato C4](arquitetura/contrato-c4.md) e o efeito por tabela é de
`planejamento-1.0.0/wyd-admin/docs/specs/acoes.md`.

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
`planejamento-1.0.0/wyd-admin/wyd-admin-1.0.0.md`; requisitos em
`planejamento-1.0.0/wyd-admin/docs/specs/requisitos.md`; efeito no banco em
`planejamento-1.0.0/wyd-admin/docs/specs/acoes.md`; fatias em
`planejamento-1.0.0/wyd-admin/docs/roadmap/roadmap.md`; lacunas em
`planejamento-1.0.0/wyd-admin/lacunas.md`; plano de testes em
`planejamento-1.0.0/wyd-admin/docs/planos/plano-de-testes.md`.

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
