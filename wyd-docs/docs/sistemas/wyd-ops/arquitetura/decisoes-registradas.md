# Decisões registradas — projeto WYD 0.1.0

> Pergunta: "quais decisões existem, em que estado e quem é o dono?"
> Público: Arquitetura, desenvolvimento e QA
> Dono: arquitetura

**Estado:** proposto.

## 1. Regra

Um fato, um dono (AGENTS.md §5, item 5). A decisão mora no documento dono; este arquivo **cita** por
ID e aponta o dono, nunca duplica o texto. Decisão estrutural (schema, fronteira, operação) vira ADR
quando aprovada (ver `adr/index.md`).

### 1.1 Ledger por sistema e chave qualificada

Este arquivo é o **índice global**, não o ledger. O estado de uma decisão de plano mora em
`<sistema>/docs/arquitetura/decisoes*.md`; o `wyd-db` já tem o seu em
[`decisoes-do-plano.md`](/sistemas/wyd-db/arquitetura/decisoes-do-plano/). A chave é
qualificada pelo sistema: `WYDDB-D-5` e `WYDOPS-D-05` são decisões diferentes e não podem ser
tratadas como o mesmo ID.

A §2 é uma lista de citação: para conferir estado e data, leia o ledger do sistema, não esta
tabela. Linhas de decisão de plano novas entram aqui apenas com ID qualificado, sistema, resumo,
dono e caminho do ledger; não acrescente uma linha de estado para `WYDDB-D-*`, nem duplique o
estado que o ledger já é dono.

## 2. Decisões aceitas/decididas (resumo)

| ID | Sistema | Resumo | Estado | Dono | Onde |
|---|---|---|---|---|---|
| `ADR-DB-0001` | wyd-db | papel fora da série | aceito | wyd-db | adr/ |
| `ADR-DB-0002` | wyd-db | runner de migrations próprio | aceito | wyd-db | adr/ |
| `ADR-NET-0001` | wyd-net | política de limites (Q-NET-1 = A) | aceito | wyd-net | adr/ |
| `ADR-CORE-0001` | wyd-core | decisão C4 | aceito | wyd-core | adr/ |
| `ADR-SRV-0001` | wyd-server | captura S7 (peer de A1) | aceito | wyd-server | adr/ |
| `ADR-ADM-0001` | wyd-admin | canal de controle HTTP síncrono com ack | aceito | wyd-admin | adr/ |
| `ADR-POR-0001` | wyd-portal | leilão: BFF fecha, wyd-ops agenda/alerta | aceito | wyd-portal | adr/ |
| `ADR-OPS-0022` | wyd-ops | mTLS no controle `admin → server`, obrigatório sem flag | aceito | wyd-ops | adr/ |
| `ADR-DOC-0001` | wyd-docs | publicação é ato à parte | aceito | wyd-docs | adr/ |
| `ADR-CLI-0001` | wyd-client | uso e distribuição (Q-IP-3..Q-IP-6) | aceito | wyd-client | adr/ |
| `ADR-OPS-0001` | wyd-ops | workspace Cargo único, toolchain e versões (D-05 = A) | aceito | wyd-ops | adr/ |
| `ADR-OPS-0002` | wyd-ops | hospedagem de produção em VPS paga com Compose (Q-OPS-2 = A) | aceito; produção a partir da 1.1.0 | wyd-ops | adr/ |
| `ADR-OPS-0012` | wyd-ops | checks obrigatórios, `main` arquivada/Pages em `develop`, política de `pull_request_target`, buildx/atestados e Compose sem build local | aceito | wyd-ops | adr/ |
| `ADR-LCH-0001` | wyd-launcher | manifesto canônico + assinatura Ed25519 | aceito | wyd-launcher | adr/ |
| `ADR-SIM-0001` | wyd-sim | aritmética inteira em bps, `f64` só em exibição | aceito | wyd-sim | adr/ |
| `ADR-PRT-0001` | wyd-protocol | build-alvo 7662 | aceito | wyd-protocol | adr/ |
| `ADR-BOT-0001` | wyd-bots | ambiente CI efêmero com seed descartável | aceito | wyd-bots | adr/ |
| `D-05` = A | wyd-ops | workspace, toolchain, Makefile, lock único e digests | | wyd-ops | dossie-d-05.md; ADR-OPS-0001 |
| `Q-OPS-2` = A | wyd-ops | VPS paga com processo persistente e Compose | | wyd-ops | proposta-decisoes-ops.md; ADR-OPS-0002 |
| `LNET-01` | wyd-net | limites (medição) | **fechada pela medição de 2026-12-17** (política decidida; valores em `medicoes-lnet-01-lbot-03.md` §4.6.2) | wyd-net | lacunas.md; proposta-decisoes-net.md |
| `LSRV-05` | wyd-server | captura (peer de A1) | decidido | wyd-server | wyd-server-0.1.0.md |
| `LPRT-03`,`LPRT-06` | wyd-protocol | captura do cliente 7662 | **fechadas em 2026-12-16 como decisão de escopo/registro**; captura real do `WYD.exe` segue evidência operacional pendente | wyd-protocol | lacunas.md |
| `LCLI-02`,`LCLI-03`,`LCLI-05` | wyd-client | uso/distribuição | `LCLI-02` fechada; `LCLI-03` fechada em 2026-12-16 como decisão de escopo/registro; `LCLI-05` fechada por decisão de uso, sem evidência documental | wyd-client | lacunas.md |
| `LBOT-03` | wyd-bots | carga (medição) | **aberta como medição** (política decidida) | wyd-bots | lacunas.md |
| `LPDOC-12` | wyd-docs | Windows |; ADR | wyd-docs | lacunas.md |
| `Q-IP-1`,`Q-IP-2` | wyd-client | pedido externo iniciado | decididos | wyd-client | lacunas.md |
| `Q-NET-1` = A | wyd-net | política de limites | decidido | wyd-net | proposta-decisoes-net.md |
| `C4` | wyd-core | | decidido | wyd-core | wyd-core-0.1.0.md |
| `LAC-ADM-03` | wyd-admin | canal de controle HTTP síncrono com ack | decidido | wyd-admin | contrato-c4.md |
| `LAC-POR-09` | wyd-portal | BFF fecha leilão; wyd-ops agenda/alerta | fechada | wyd-portal | lacunas.md |
| `LPDOC-08` | wyd-docs | publicação é ato à parte | fechada | wyd-docs | lacunas.md |
| `Q-IP-3`–`Q-IP-6` | wyd-client | uso/distribuição | decididas | wyd-client | propriedade-intelectual-e-distribuicao.md |
| `LSIM-01`–`04` | wyd-sim | todas fechadas | fechadas | wyd-sim | lacunas.md |
| `LLCH-01`–`04` | wyd-launcher | fechadas | fechadas | wyd-launcher | lacunas.md |
| `LBOT-01`,`02`,`04` | wyd-bots | fechadas | fechadas | wyd-bots | lacunas.md |
| `D-04` = A | todos | checklist de organização | fechada | todos | auditoria-de-organizacao.md |
| `D-06` = A | wyd-ops | foco no `wyd-db` depois de `D-05` | | produto | `planejamento-0.1.0/wyd-ops/docs/prioridade-do-projeto.md` §0.1 |
| `Q-SERIE-1` = B | wyd-db | 28 `down` escritos; ciclo PG17 via `psql` provado | implementada/provada | wyd-db | `planejamento-0.1.0/wyd-db/migrations/serie-e-regras.md` §9.2 |
| `Q-SEP-1` = A′ | wyd-db | 28 arquivos renomeados para `NNNN_slug_com_underscores.sql`; todos parseiam | decidida e aplicada | arquitetura + wyd-db | `planejamento-0.1.0/wyd-db/migrations/serie-e-regras.md` §9.1 |
| `Q-ALVO-1`–`Q-ALVO-3` | wyd-db | porta em `127.0.0.1`, fixture contígua e `wyd_migrator` de teste; `CAP-37` fechada | decididas e implementadas | wyd-db + arquitetura | `planejamento-0.1.0/wyd-db/specs/alvos/runner-pg.md` |
| `OPS-03.1`–`OPS-03.3` | wyd-ops | contratos O1–O3 aprovados na forma | aprovadas | arquitetura + `wyd-ops` | `planejamento-0.1.0/wyd-ops/docs/lacunas.md` §4 |
| `OPS-03.4`, `OPS-03.5` | wyd-ops | O4 em `ADR-OPS-0011` e O5 no `ADR-OPS-0007` (contrato ampliado); implementação pendente | formalizadas | arquitetura + `wyd-ops` + produto | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2 |
| `OPS-03` | wyd-ops | contratos O1–O5 aprovados; O4/O5 formalizados | fechada | arquitetura + `wyd-ops` + consumidores | `planejamento-0.1.0/wyd-ops/docs/lacunas.md` §4 |
| `OPS-04` | wyd-ops | hospedagem adiada para depois do primeiro deploy interno | adiada | produto | `planejamento-0.1.0/wyd-ops/docs/lacunas.md` §4 |
| `OPS-05` | wyd-ops | 121 issues e board de 121 itens, 5 views e campos preenchidos | | produto | `planejamento-0.1.0/wyd-ops/docs/github-mapping.md` §7 |

## 3. Decisões abertas/propostas (não bloqueiam organização)

As respostas às decisões registradas ficam indexadas na §2. `Q-SERIE-1` = B foi
implementada e provada como ciclo SQL em PG17; `Q-SEP-1` = A′ foi aplicada (28 nomes com `_`) e
`Q-ALVO-1`–`03` fecharam `CAP-37` com o alvo `runner_pg`; `OPS-05` foi
(121 issues e board de 121 itens). O restante é execução (`N3` do `wyd-net`; escada de jogo de `LBOT-03`), segunda leitura (`LCLI-03`)
ou adiamento declarado (`OPS-04`); O4/O5 foram formalizados em `ADR-OPS-0011` e no `ADR-OPS-0007`
revisado.
Pauta canônica: `checklist-aceite-donos.md`; estado e dono: `lacunas.md` §4. Esta página não
duplica a lista.

## 4. O que esta página não cobre

- **Texto integral da decisão**: mora no documento dono (citado acima).
- **ADR formal**: lista no índice `adr/index.md` §2.

## 5. Páginas de issue

As **101** páginas de issue planejadas (40 `WYDDB` + 61 por fatia dos 11 sistemas) não
são decisão: vivem em `<sistema>/docs/roadmap/` e estão indexadas no índice de roadmap de cada
sistema, com o inventário `github-mapping.md` §7.
