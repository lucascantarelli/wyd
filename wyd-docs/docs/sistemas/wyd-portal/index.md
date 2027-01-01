> Pergunta: "por onde começo a ler o planejamento do portal e o que cada página responde?"
> Público: Desenvolvedor novo, produto, QA e operação
> Dono: arquitetura

**Estado:** aceito; implementação revisada em 2026-12-18 (`V`).

O `wyd-portal` é a aplicação Next.js que serve o portal público e a área administrativa do WYD
`0.1.0`. Este índice é a porta de entrada do planejamento; o plano diretor mede o estado, e as
páginas abaixo respondem perguntas específicas.

## 1. Ordem de leitura

| Se você quer… | Leia |
|---|---|
| saber o escopo e o estado medido | `wyd-portal-0.1.0.md` (na raiz do sistema, fora deste site) |
| entender o limite com `wyd-db` e `wyd-admin` | `arquitetura/fronteira.md` |
| ver telas, rotas e quem pode abrir | `arquitetura/rotas-e-permissoes.md` |
| saber o que cada tela lê e escreve | `arquitetura/consumo-do-banco.md` |
| saber de onde vêm CPU/RAM/latência, logs, painéis e telemetria do launcher | `arquitetura/monitoramento.md` |
| ver requisitos com critério de aceitação | `specs/requisitos.md` |
| entender o que o prompt pediu e o que virou decisão | `specs/analise-do-prompt.md` |
| saber a ordem de construção e o DoD | `planos/index.md` |
| ver o que ainda não está decidido | `lacunas.md` (na raiz do sistema, fora deste site) |

## 2. O que este planejamento assume

- O escopo foi decidido (`M21`): portal público **e** área administrativa, com o
  administrador configurando o servidor pelo portal.
- O banco é o do `wyd-db` (`0.1.0`, 35 arquivos e 109 tabelas planejadas); este plano **não** cria
  tabela.
- O monitoramento (seis telas de staff) lê Prometheus, Loki e Grafana do `wyd-ops` por HTTP e a
  presença em `game.v_live_session`; nada de série, log ou evento vira tabela no banco.
- A autenticação do portal é a de `portal.person` (`0003`/`0004`); a sessão de jogo é outra coisa.
- O prompt recebido (`../wyd-portal-prompt.md`) é orientação de produto (`H`), lida em
  `specs/analise-do-prompt.md`.
- Em 2026-12-18 os clientes HTTP de saída do BFF (gateway público, sessões, admin e métricas) passaram
  a usar `src/adaptadores/saida/http/cliente.ts`, com prazos de conexão/recebimento/total e teto de
  corpo configuráveis (`WYD_HTTP_*`), leitura em streaming e `ErroHttp` tipificado; detalhes em
  `arquitetura/componentes.md`. Em 2026-12-18 o cliente TCP de controle de `wyd-client/tools`
  (`responder`) também foi endurecido com prazos de conexão, escrita, leitura e total e
  `ErroControle` tipificado; não há próximo candidato registrado da revisão completa.

## 3. O que **não** está aqui

| Fora | Onde está |
|---|---|
| DDL, migrations e permissões de banco | `planejamento-0.1.0/wyd-db/` |
| regra de jogo (dano, drop, progressão) | `wyd-core`/`wyd-sim` |
| API interna de staff | `wyd-admin` (fase 1 entregue; 11 rotas de ação e 3 utilitárias) |
| patch e manifesto do cliente | `wyd-launcher`/`wyd-ops` |
| site de documentação | `wyd-docs` |

## 4. Convenções

- Toda página tem cabeçalho de cinco campos e linha `**Estado:**` com data.
- Afirmação leva `V` (medido), `H` (hipótese com ID de lacuna) ou `P` (planejado); a marca cola na
  frase.
- Lacuna só existe em `lacunas.md`, com ID e dono.
- Número sem fonte e data não entra.

*Página de planejamento. O código do portal vive em `wyd-portal/` (`src/`, site Next.js), fora de
`planejamento-0.1.0/`. As 19 páginas e 23 rotas de API da implementação estão em
`arquitetura/rotas-e-permissoes.md` §7.*
## Decisão registrada

`LAC-POR-09` foi fechada: o BFF do portal fecha o leilão vencido e o `wyd-ops` agenda e
alerta. A comparação das alternativas e o comportamento em falha estão em
`Cobertura do `wyd-portal (`planejamento-0.1.0/wyd-portal/docs/proposta-decisoes-portal.md`); o estado da lacuna continua em `lacunas.md`.
O portal está em **0 abertas, 0 propostas e 10 fechadas** (`LAC-POR-10` fechou em 2026-12-06).

## Mapa de páginas

Este mapa garante que toda página de `docs/` seja alcançável a partir deste índice; a pasta dona continua sendo a fonte do conteúdo.

### arquitetura

- [componentes](arquitetura/componentes.md)
- [consumo-do-banco](arquitetura/consumo-do-banco.md)
- [fronteira](arquitetura/fronteira.md)
- [monitoramento](arquitetura/monitoramento.md)
- [rotas-e-permissoes](arquitetura/rotas-e-permissoes.md)

### arquitetura/adr

- [ADR-POR-0001 — Leilão: BFF fecha, wyd-ops agenda/alerta](arquitetura/adr/adr-por-0001-leilao-bff.md)
- [ADRs — `wyd-portal`](arquitetura/adr/index.md)

### planos

- `reorganizacao-em-camadas` (`planejamento-0.1.0/wyd-portal/docs/planos/reorganizacao-em-camadas.md`)
- `metricas` (`planejamento-0.1.0/wyd-portal/docs/planos/metricas.md`)
- `unitário + contrato + integração` (`planejamento-0.1.0/wyd-portal/docs/planos/plano-de-testes.md`)

### specs

- `analise-do-prompt` (`planejamento-0.1.0/wyd-portal/docs/specs/analise-do-prompt.md`)
- `requisitos` (`planejamento-0.1.0/wyd-portal/docs/specs/requisitos.md`)
