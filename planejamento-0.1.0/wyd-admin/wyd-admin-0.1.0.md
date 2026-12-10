> Pergunta: "qual é o estado medido do planejamento do `wyd-admin` e o que falta para o fim da fase 1?"
> Público: Produto, arquitetura e equipe do wyd-admin
> Dono: equipe do wyd-admin
> Base: árvore em `planejamento-0.1.0/wyd-admin/`; `crates/wyd-admin/` (medido em 2026-12-01); `wyd-portal/docs/arquitetura/fronteira.md` §3; `AGENTS.md` §6
> Revisado em: 2026-12-01
>
> Estado do conjunto: [`status-planejamento.md`](../status-planejamento.md) · decisões do dono:
> [`pauta-de-decisoes-pendentes.md`](../wyd-ops/docs/pauta-de-decisoes-pendentes.md) · inventário de
> issues: [`github-mapping.md`](../wyd-ops/docs/github-mapping.md) · lacunas: [`lacunas.md`](lacunas.md)
> (`V`, 2026-12-01).

**Estado:** proposto (2026-11-21; código de 2026-12-01). O planejamento das 10 fatias está fechado e
`ADM-01`–`ADM-10` foram entregues nas issues #208–#217 (a última, #217, em 2026-12-01). O crate
`crates/wyd-admin` tem as 11 rotas de ação, as três utilitárias, 108 testes de lib e 76 cenários
PostgreSQL. A forma do C4 continua `proposto` até a aprovação formal de quem consome.

## 1. Escopo da `0.1.0`

API HTTP/JSON interna, server-to-server, que o BFF do portal chama para **escrever em `game`**: moderação
de conta, carteira, canal, imposto, preço e **custódia de item do mercado global** (`custodiar`,
`entregar`, `devolver`, `cancelar`). Kick e broadcast entram na fatia `ADM-08`, com o elo de `LAC-ADM-03`
**decidido em 2026-11-22** (HTTP interno síncrono com ack). O admin não tem tela, não atende navegador e
não escreve em `portal`.

A direção está decidida (`LAC-POR-01`, 2026-11-20); a **forma** do contrato é proposta desta árvore:
7 rotas de ação de staff, 4 de custódia e 3 utilitárias, com `Idempotency-Key`, erro tipado e prazos.

## 2. Métricas do planejamento e do crate

| Medida | Valor | Fonte (`V`, 2026-12-01) |
|---|---:|---|
| Páginas de documentação do sistema (site + planejamento) | 28 | `find wyd-docs/docs/sistemas/wyd-admin planejamento-0.1.0/wyd-admin -name '*.md' \| wc -l` |
| Páginas com cabeçalho de 5 campos | 26 | `grep -rl '^> Pergunta:' wyd-docs/docs/sistemas/wyd-admin planejamento-0.1.0/wyd-admin/docs \| wc -l` |
| Requisitos funcionais | 15 | `docs/specs/requisitos.md` (11 de 2026-11-21 + 4 de custódia) |
| Regras de negócio | 8 | idem |
| Requisitos não funcionais | 5 | idem |
| Rotas no contrato | 14 | 7 de ação de staff + 4 de custódia + `health`, `ready`, `actions/{key}` |
| Fatias de roadmap | 10 | `docs/roadmap/roadmap.md` e as 10 páginas `WYDADM-nn` |
| Lacunas abertas | 0 | `lacunas.md` §Fechadas: as sete fecharam (`01` e `05` em 2026-11-21; `02`, `03`, `04`, `06` e `07` em 2026-11-22) |
| Arquivos `.rs` em `src/` | 33 | `find crates/wyd-admin/src -name '*.rs' \| wc -l` |
| Testes unitários da lib | 108 | `cargo test --locked --lib` |
| Cenários PostgreSQL | 76 | soma dos seis alvos `[[test]]` |
| Cobertura de linha | 87,78% | job `coverage-admin`, 2026-12-01 |
| Issues no GitHub | 10 fechadas | `gh issue list --label area/wyd-admin --state all`; #208–#217 |

Os números de página e de teste têm comando; a tabela não copia contagem do censo global.

## 3. O que está pronto para revisão

| Página | Responde |
|---|---|
| [Fronteira](docs/arquitetura/fronteira.md) | o que faz, o que não faz, quem consome, o que quebra |
| [Contrato C4](docs/arquitetura/contrato-c4.md) | rotas, payload, idempotência, erros, prazos, auth |
| [Ações](docs/specs/acoes.md) | tabela, transação, constraint e auditoria de cada ação |
| [Requisitos](docs/specs/requisitos.md) | `RF`/`RN`/`RNF` com critério de aceitação |
| [Componentes](docs/arquitetura/componentes.md) | unidades, invariantes, árvore de `src/` e `tests/` |
| [Autenticação e controle](docs/arquitetura/autenticacao-e-controle.md) | as duas decisões de transporte de 2026-11-22: token de serviço portal → admin e canal de controle com o `wyd-server` |
| [Plano de testes](docs/planos/plano-de-testes.md) | alvos, isolamento, comandos, 85% |
| [Métrica](docs/planos/metricas.md) | páginas, módulos, testes e cobertura medidos |
| [Banco](docs/planos/banco.md) | pool, transação, idempotência, auditoria e testes |
| [Roadmap](docs/roadmap/roadmap.md) e [índice](docs/roadmap/index.md) | 10 fatias com DoD e estado de entrega |

## 4. Gates

```bash
cargo fmt --manifest-path crates/wyd-admin/Cargo.toml -- --check
cargo clippy --manifest-path crates/wyd-admin/Cargo.toml --locked --features pg --all-targets -- -D warnings
cargo test --manifest-path crates/wyd-admin/Cargo.toml --locked --lib
cargo test --manifest-path crates/wyd-admin/Cargo.toml --locked --features pg --test integracao_pg -- --test-threads=1
cargo test --manifest-path crates/wyd-admin/Cargo.toml --locked --features pg --test custodia -- --test-threads=1
cargo test --manifest-path crates/wyd-admin/Cargo.toml --locked --features pg --test canais -- --test-threads=1
cargo test --manifest-path crates/wyd-admin/Cargo.toml --locked --features pg --test economia -- --test-threads=1
cargo test --manifest-path crates/wyd-admin/Cargo.toml --locked --features pg --test kick_broadcast -- --test-threads=1
cargo test --manifest-path crates/wyd-admin/Cargo.toml --locked --features pg --test auditoria -- --test-threads=1
cargo doc --manifest-path crates/wyd-admin/Cargo.toml --no-deps --locked
make gate-fast
make gate
```

O gate do site inclui o `wyd-admin` no `SISTEMAS`; link relativo quebrado reprova. Os alvos PG exigem
`WYD_ADMIN_TEST_URL` e `WYD_DB_URL_ADMIN`; falta de variável reprova, não pula.

## 5. Bloqueios e pendências

**Nenhum bloqueio de implementação.** As duas últimas lacunas fecharam em 2026-11-22, com o "sim" do
dono às opções recomendadas de [autenticação e controle](docs/arquitetura/autenticacao-e-controle.md):
token de serviço por ambiente com dois valores na rotação (`LAC-ADM-04`, §2) e HTTP interno síncrono com
ack (`LAC-ADM-03`, §3).

O histórico dos sete bloqueios, para não ser reaberto: `LAC-ADM-01` fechou em 2026-11-21 (papel
`wyd_admin` e `GRANT` no `0032`), `LAC-ADM-05` em 2026-11-21 (a escrita de `game.account_moderation` é
deste sistema), `LAC-ADM-02` e `LAC-ADM-06` em 2026-11-22 (`ops.idempotency_record`, `0033`, retenção de
7 dias), `LAC-ADM-07` em 2026-11-22 (`game.market_escrow` e as dez `portal.market_*`, `0034`) e
`LAC-ADM-03`/`LAC-ADM-04` em 2026-11-22. Nenhuma tabela nasceu das decisões de transporte: a série segue
em **38 arquivos e 109 tabelas** (eram 34 em 2026-11-22; o `0035` de 2026-12-02, o `0036` de
2026-12-06 e os `0037`/`0038` de views não criam tabela).

**Pendências que não são código deste crate:**

- aprovação formal do C4 pelo BFF do portal; a página segue `proposto` e o código implementa a forma
  descrita;
- endpoint real de controle no `wyd-server`; o cliente do admin é provado com dublê e servidor local;
- coletor externo do log; hoje o evento sai no `stdout`;
- capacidade real do pool de 10 conexões, que não foi medida sob carga.

## 6. Próximo passo

A próxima pendência da fase 1 é a consolidação documental da
[#262](https://github.com/lucascantarelli/wyd/issues/262): corrigir README, navegação, métricas,
componentes, C4, `status-planejamento.md`, `wyd-0.1.0.md`, guia, rotas, banco e plano de testes contra o
estado medido. Nenhuma fatia de código `ADM` está aberta; não há issue nova sem pedido explícito.
