# wyd-core — visão geral

> Pergunta: "o que o `wyd-core` é e por onde começo a ler?"
> Público: Desenvolvedor novo, arquitetura e QA
> Dono: equipe do wyd-core

**Estado:** vigente (2026-12-17); `C0`, `C1`, `C2`, `C3`, `C4` e `C6` aplicadas; o contrato C4 `CoreRepository`/`UnitOfWork` foi implementado em 2026-12-16 e ampliado com `OpenSessionWithHandoff`/`HandoffAlreadyConsumed` em 2026-12-17 (`Q-CORE-5`, opção A); `C5` bloqueada por `LPRT-03`/captura e catálogo/curadoria do `wyd-db`; o plano de camadas está concluído e não há próximo item desbloqueado no `wyd-core`.

O `wyd-core` é a simulação do mundo em memória: tick, entidades, cena, combate e IA. Recebe a
mensagem já tipada do `wyd-net`, aplica a regra do jogo, chama o cálculo do `wyd-sim` e pede ao
`wyd-db` o que precisa ser lido ou gravado. Ele é o dono do **comportamento** — classes, skills,
combate, guerra, guilda e estados — e não do cálculo nem do fio.

## O que ele não faz

| Fora | Dono |
|---|---|
| byte, opcode, encoding | `wyd-protocol` |
| socket, timeout, ordem | `wyd-net` |
| fórmula, curva, chance, drop | `wyd-sim` |
| SQL, DDL e transação | `wyd-db` |
| processo, canal e topologia | `wyd-server` |

## Contratos que ele já herda

| Contrato | Estado | Onde foi decidido |
|---|---|---|
| recebe payload tipado e validado, nunca offset | decidido | `LPRT-18` |
| recebe em ordem por conexão | decidido | `LPRT-12` |
| comando de processo vem do `wyd-server`, com ack do admin | decidido no elo | `LAC-ADM-03` |

## O que falta

As quatro lacunas fecharam: escopo (`LCORE-01`), estado em memória × durável
(`LCORE-02`), fronteira `core` × `sim` (`LCORE-03`) e porta de persistência (`LCORE-04`). A
implementação avançou em F1–F4 e nas fases de camadas `C0`–`C4` e `C6` (2026-12-15/16), com o contrato
C4 `CoreRepository`/`UnitOfWork` (com `SaveCharacterPosition` e `OpenSessionWithHandoff` desde a `Q-CORE-5` em 2026-12-17): 57 `.rs` em `src/` (2715 linhas; maior
242), 74 funções públicas e 1 alvo de teste `unidade` (`classes`, `combate`, `guardas`, `portas`,
`sessao`, `skills_quests`, `tick`; 7 assuntos e 8 arquivos, 68 testes verdes: 20 lib + 48 unidade;
`tick.rs` 12, `portas.rs` 4, `guardas.rs` 6, `sessao.rs` 15; números em
`planejamento-0.1.0/wyd-core/docs/planos/metricas.md`). A `C0` resolveu os quatro marcadores
(eventos/persistência viraram porta + adaptador em memória; `observability` e `validation` saíram). A
`C2` extraiu `modelo/` e `dominio/` por assunto; a `C3` moveu a orquestração para `aplicacao/tick.rs` e
os seis sistemas para `sistema/*.rs`; a `C4` injetou eventos, persistência e relógio por
`Simulacao::com_portas`, com eventos/relógio no tick e persistência em `Simulacao::checkpoint`
(explícito no release, sem gravação por tick — `LCORE-02`), sem relógio real; a revisão do checkpoint
deixou `PortaDePersistencia` só com `salvar`, `RepositorioEmMemoria::carregar` no adaptador de teste e
múltiplas falhas reportadas em ordem; a `C6` fechou a guarda de importação, termos proibidos
(drivers, I/O e SQL), dependência de produção do `Cargo.toml` e teto de 300 por nome. O contrato C4
adicionou `CoreRepository` (`load_session`, `load_character`, `commit`), `UnitOfWork`
(`OpenSession`, `OpenSessionWithHandoff`, `SelectCharacter`, `ReleaseSession`, `SaveCharacterPosition`), snapshots, recibo, `StoreError`/`HandoffAlreadyConsumed` e os casos de uso
de sessão (`abrir_sessao`, `abrir_sessao_com_troca`, `selecionar_personagem`, `salvar_posicao_personagem`, `liberar_sessao`), provados por 15 testes de dublê
em `tests/unidade/sessao.rs`; o adaptador PostgreSQL foi entregue no `wyd-db` em 2026-12-16 em `adaptador/postgres/core_repository/` (13 cenários no `core_repository.rs` em 2026-12-17, incluindo handoff atômico). Colisão de tiles
segue `H`. O plano de camadas está concluído; a `C5` está bloqueada por `LPRT-03`/captura e
catálogo/curadoria do `wyd-db`, e não há próximo item desbloqueado no `wyd-core` (a fila externa segue
com `U5`/Windows, `N3` do `wyd-net` (desbloqueada pela medição `LNET-01` em 2026-12-17), `P3`/`P4`/`B4`/`B5`/captura A1 e `B2`–`B4` do
`wyd-db`/dono; a `S3`/`LSIM-09` do `wyd-sim` fechou em 2026-12-17). O que falta é catálogo funcional completo (`wyd-0.1.0.md` §1.5) e a prova de fluxo com o fio real; `LPRT-03` continua bloqueando o handshake. Nenhum
número de conteúdo foi inventado.

## Limite desta documentação

- Não afirma regra de jogo: esta abertura não decidiu classe, dano, drop nem progressão.
- Não afirma capacidade, latência ou quantas entidades cabem em memória: nada foi medido.
## Decisões registradas

As quatro perguntas estão em `Decisões do `wyd-core (`planejamento-0.1.0/wyd-core/docs/proposta-decisoes-core.md`); `LCORE-01`–`LCORE-04`
fecharam. A fronteira `core` × `sim` tem regra em `wyd-core-0.1.0.md` §3.1; a
classificação de estado e a porta C4 estão em `wyd-core-0.1.0.md` §3.2.

## Mapa de páginas

Este mapa garante que toda página de `docs/` seja alcançável a partir deste índice; a pasta dona continua sendo a fonte do conteúdo.

### raiz

- [Módulos do `wyd-core` — detalhamento](modulos.md)

### arquitetura

- [componentes](arquitetura/componentes.md)

### arquitetura/adr

- [ADR-CORE-0001 — Decisão C4 (wyd-core)](arquitetura/adr/adr-core-0001-decisao-c4.md)
- [ADRs — `wyd-core`](arquitetura/adr/index.md)

### planos

- `plano-de-testes` (`planejamento-0.1.0/wyd-core/docs/planos/plano-de-testes.md`)
- `reorganizacao-em-camadas` (`planejamento-0.1.0/wyd-core/docs/planos/reorganizacao-em-camadas.md`)

### specs

- `Catálogo funcional — sistemas de jogo` (`planejamento-0.1.0/wyd-core/docs/specs/catalogo-funcional.md`)
- `requisitos` (`planejamento-0.1.0/wyd-core/docs/specs/requisitos.md`)
- `Sistemas de jogo — mapa de planejamento` (`planejamento-0.1.0/wyd-core/docs/specs/sistemas-de-jogo.md`)
