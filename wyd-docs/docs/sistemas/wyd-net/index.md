> Pergunta: "o que o `wyd-net` é hoje, o que a conexão decide e o que ainda falta medir?"
> Público: Desenvolvedor novo, arquitetura e operação
> Dono: equipe do wyd-net

**Estado:** vigente (2026-12-15). F1–F4 implementadas e `N0`/`N1`/`N2` aplicadas (`reconnect`/`routing` removidos, integração cobrindo concorrência, timeout, desligamento, fila, taxa e quadro inválido e domínio puro de sessão, taxa e pressão sem Tokio); `LNET-01` segue **bloqueada como medição** de fio.

O `wyd-net` é o **transporte TCP do CPSock**: aceita a conexão, mantém o socket, entrega ao codec do
`wyd-protocol` o buffer daquela conexão e devolve ao `wyd-core` a mensagem já tipada. Ele decide o que
acontece com a **conexão** — timeout, limite, ordem e reação a erro — e não decide o que a mensagem
significa.

## 1. O que existe hoje

| Medida | Valor | Como foi medido |
|---|---:|---|
| Páginas de documentação (site + planejamento) | 9 | `find wyd-docs/docs/sistemas/wyd-net planejamento-0.1.0/wyd-net/docs -name '*.md'` (2026-12-15) |
| Arquivos `.rs` | 19 | `find crates/wyd-net/src -name '*.rs'` (2026-12-15) |
| Funções públicas | 48 | `grep -rho 'pub fn ' crates/wyd-net/src \| wc -l` (2026-12-15) |
| Alvos de teste com arquivo | 2 (`integracao`, `carga`) | `find crates/wyd-net/tests -name '*.rs'` |
| Blocos `#[test]`/`#[tokio::test]` no crate | 36 | `grep -rhoE '#\[(tokio::)?test\]' crates/wyd-net \| wc -l` (2026-12-15) |
| Requisitos propostos (`RF`/`RNF`) | 8 / 6 | `planejamento-0.1.0/wyd-net/docs/specs/requisitos.md` |
| Fatias de roadmap | 5 (`F0`–`F4`), entregues | GitHub; as páginas de fatia saíram |
| Lacunas | 4: 3 fechadas, 1 bloqueada como medição | `planejamento-0.1.0/wyd-net/lacunas.md` §1 |

Os 19 arquivos `.rs` em `src/` separam `modelo/` (identidade e limite), `dominio/` (sessão, taxa e
pressão puros, sem Tokio), `validacao/quadro` e os módulos históricos (`transport`, `session`,
`protocol_bridge`, `validation`, `backpressure`, `rate_limit`, `error`, `observability`, `probe`), com
`session`, `validation`, `backpressure` e `rate_limit` como compatibilidade por `pub use`. `reconnect` e
`routing` foram removidos na `N0` (decisão B da §8.1 do plano): a reconexão volta com a sessão de jogo
na `N4` e o roteamento pertence ao `wyd-server`. F1 entregou o transporte e a sessão; F2 os limites,
backpressure e descarte de quadro malformado; F3 as métricas; F4 fechou a suíte. A `N1` adicionou 6
testes de integração: duas sessões concorrentes da mesma conta, timeout tipado, fila fechada preservando
pendentes, desligamento com EOF, taxa excedida e quadro inválido. A `N2` extraiu o domínio puro e provou
a regra de sessão sem socket em `dominio/sessao.rs` (2 testes síncronos). Não há listener de produção
ligado ao codec real: o handshake real segue sem golden de captura (`LPRT-03`/`LPRT-06` fechadas como decisão de escopo/registro em 2026-12-16).

## 2. Decidido × aberto

**Decidido** (`V`, com data): o build-alvo **7662** é imposto no handshake, com erro tipado para build não
suportado; uma sessão viva por conta, com a segunda conexão recusada
(`LNET-03`, `R6`/`D9`); a classificação do erro é do codec e a reação é da conexão (`LPRT-13`);
mensagem cruza tipada, sem offset cru (`LPRT-18`); a política de limites é a **A** — balde por conexão,
teto por IP, teto por shard, timeouts e recusa contada por motivo (`ADR-NET-0001`); a observabilidade
expõe `/metrics` e log só de metadados. A matriz de limites atuais e os erros públicos estão em
[Componentes](arquitetura/componentes.md); a ordem FIFO por conexão é contrato do servidor/protocolo,
pois `routing` saiu do net na `N0`.

**Aberto:** os **valores** de limite, timeout ocioso e rate-limit. `LNET-01` está bloqueada como medição
e não há valor de produção congelado; o teste de carga em loopback usa apenas um teto de segurança de
2 s para 32 conexões. A tabela completa dos contratos N1–N7, com direção, garantia e dono, está na
[referência de contratos](referencia/contratos.md).

## 3. Como ler

| Se você quer… | Leia |
|---|---|
| os contratos com protocolo, core, servidor e banco | [Referência de contratos](referencia/contratos.md) |
| as unidades de código, limites e erros | [Componentes](arquitetura/componentes.md) |
| rodar o crate, provar uma conexão e medir limites | [Guia de uso e teste](guia/uso-e-teste.md) |
| a política de limites decidida | [ADR-NET-0001](arquitetura/adr/adr-net-0001-politica-de-limites.md) |
| o que o `wyd-net` não faz e quem é dono | [Referência de contratos](referencia/contratos.md) §5 |

## 4. Planejamento (fora do site)

O dashboard é `planejamento-0.1.0/wyd-net/wyd-net-0.1.0.md`; requisitos em
`planejamento-0.1.0/wyd-net/docs/specs/requisitos.md`; plano (camadas, teste e transporte) em
`planejamento-0.1.0/wyd-net/docs/planos/reorganizacao-em-camadas.md`; lacunas em
`planejamento-0.1.0/wyd-net/lacunas.md`; decisões em
`planejamento-0.1.0/wyd-net/docs/proposta-decisoes-net.md`.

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
