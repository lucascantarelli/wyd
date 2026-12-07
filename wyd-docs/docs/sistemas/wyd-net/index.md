> Pergunta: "o que o `wyd-net` é hoje, o que a conexão decide e o que ainda falta medir?"
> Público: Desenvolvedor novo, arquitetura e operação
> Dono: equipe do wyd-net
> Base: `crates/wyd-net/` (medido em 2026-12-04); `wyd-net-0.1.0.md` §3; `lacunas.md` §1
> Revisado em: 2026-12-04

**Estado:** proposto (2026-11-22); **F1–F4 implementadas** em 2026-12-04 (`V`, PR #335) e `LNET-01`
segue **bloqueada como medição** de fio.

O `wyd-net` é o **transporte TCP do CPSock**: aceita a conexão, mantém o socket, entrega ao codec do
`wyd-protocol` o buffer daquela conexão e devolve ao `wyd-core` a mensagem já tipada. Ele decide o que
acontece com a **conexão** — timeout, limite, ordem e reação a erro — e não decide o que a mensagem
significa.

## 1. O que existe hoje (`V`, 2026-11-30)

| Medida | Valor | Como foi medido |
|---|---:|---|
| Páginas de documentação (site + planejamento) | 17 | `find wyd-docs/docs/sistemas/wyd-net planejamento-0.1.0/wyd-net/docs -name '*.md'` |
| Páginas com cabeçalho de 5 campos | 17 | `grep -rl '^> Pergunta:'` nas duas árvores |
| Arquivos `.rs` | 11 | `find crates/wyd-net/src -name '*.rs'` |
| Funções públicas | 41 | `grep -rho 'pub fn ' crates/wyd-net/src \| wc -l` |
| Alvos de teste com arquivo | 2 (`integracao`, `carga`) | `find crates/wyd-net/tests -name '*.rs'` |
| Blocos `#[test]` | 25 | `grep -rhoE '#\[(tokio::)?test\]' crates/wyd-net` |
| Requisitos propostos (`RF`/`RNF`) | 8 / 6 | `planejamento-0.1.0/wyd-net/docs/specs/requisitos.md` |
| Fatias de roadmap | 5 (`F0`–`F4`) | `planejamento-0.1.0/wyd-net/docs/roadmap/index.md` |
| Lacunas | 4: 3 fechadas, 1 bloqueada como medição | `planejamento-0.1.0/wyd-net/lacunas.md` §1 |

Os 11 módulos têm comportamento: `transport` (Tokio), `session` (sessão única e revogação),
`protocol_bridge`, `routing`, `validation`, `backpressure`, `rate_limit`, `reconnect`, `error`,
`observability` e `lib`, além de `src/metrics`. F1 entregou o transporte e a sessão; F2 os limites,
backpressure e descarte de quadro malformado; F3 as métricas; F4 fechou a suíte. Não há listener de
produção ligado ao codec real: o handshake continua bloqueado por `LPRT-03`/`LPRT-06`.

## 2. Decidido × aberto

**Decidido** (`V`, com data): o build-alvo **7662** é imposto no handshake, com erro tipado para build não
suportado (`LNET-02` / `Q-NET-2` = A, 2026-11-23); uma sessão viva por conta, com a segunda conexão recusada
(`LNET-03`, `R6`/`D9`); ordem FIFO por conexão, sem paralelismo de despacho (`LPRT-12`); a classificação do
erro é do codec e a reação é da conexão (`LPRT-13`); `UnknownType` não derruba a conexão sozinho (`LPRT-08`);
mensagem cruza tipada, sem offset cru (`LPRT-18`); a política de limites é a **A** — balde por conexão, teto
por IP, teto por shard, timeouts e recusa contada por motivo (`ADR-NET-0001`, aceito em 2026-11-25); a
observabilidade expõe `/metrics` e log só de metadados (`LNET-04`, 2026-11-23).

**Aberto:** os **valores** de limite, timeout ocioso e rate-limit. `LNET-01` está bloqueada como medição e
não há conexão, latência ou recusa medidas — nenhuma página afirma número. A tabela completa dos contratos
N1–N7, com direção, garantia e dono, está na [referência de contratos](referencia/contratos.md).

## 3. Como ler

| Se você quer… | Leia |
|---|---|
| os contratos com protocolo, core, servidor e banco | [Referência de contratos](referencia/contratos.md) |
| as unidades de código e os invariantes de cada uma | [Componentes](arquitetura/componentes.md) |
| rodar o crate, provar uma conexão e medir limites | [Guia de uso e teste](guia/uso-e-teste.md) |
| a política de limites decidida | [ADR-NET-0001](arquitetura/adr/adr-net-0001-politica-de-limites.md) |
| o que o `wyd-net` não faz e quem é dono | [Referência de contratos](referencia/contratos.md) §5 |

## 4. Planejamento (fora do site)

O dashboard é `planejamento-0.1.0/wyd-net/wyd-net-0.1.0.md`; requisitos em
`planejamento-0.1.0/wyd-net/docs/specs/requisitos.md`; plano de testes em
`planejamento-0.1.0/wyd-net/docs/planos/plano-de-testes.md`; métrica em
`planejamento-0.1.0/wyd-net/docs/planos/metricas.md`; roadmap em
`planejamento-0.1.0/wyd-net/docs/roadmap/index.md`; lacunas em `planejamento-0.1.0/wyd-net/lacunas.md`;
decisões em `planejamento-0.1.0/wyd-net/docs/proposta-decisoes-net.md`.

## 5. Mapa de páginas

### arquitetura

- [Componentes](arquitetura/componentes.md)

### arquitetura/adr

- [ADRs — `wyd-net`](arquitetura/adr/index.md)
- [ADR-NET-0001 — Política de limites](arquitetura/adr/adr-net-0001-politica-de-limites.md)

### referencia

- [Referência de contratos](referencia/contratos.md)

### guia

- [Guia de uso e teste](guia/uso-e-teste.md)
