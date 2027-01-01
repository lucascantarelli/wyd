> Pergunta: "como o `wyd-core` prova o tick, o combate e a persistência sem inventar estado?"
> Público: QA e desenvolvedor do `wyd-core`
> Dono: equipe do wyd-core
> Base: `AGENTS.md` §8; `wyd-core-0.1.0.md` §6; `wyd-protocol/docs/planos/plano-de-testes.md` (molde, não conteúdo)
> Revisado em: 2026-12-17

**Estado:** ativo (2026-12-17); as fases `C1`, `C2`, `C3`, `C4` e `C6` foram aplicadas; o contrato C4 `CoreRepository`/`UnitOfWork` (incluindo `SaveCharacterPosition` e `OpenSessionWithHandoff` da `Q-CORE-5`) foi implementado e provado com 15 testes de dublê em `tests/unidade/sessao.rs`; `C5` está bloqueada por `LPRT-03`/captura e catálogo/curadoria do `wyd-db`; o plano de camadas está concluído e não há próximo item desbloqueado no `wyd-core`.

## Pirâmide e alvos

| Nível | Alvo | O que prova | Dado |
|---|---|---|---|
| Unitário | `tests/unidade.rs` (`classes`, `combate`, `guardas`, `portas`, `sessao`, `skills_quests`, `tick`) | catálogo de classes, alvo/alcance, cena, morte/durabilidade/IA, skills e quests, portas e relógio falsos no tick, tick determinístico, ordem fixa dos sistemas, evento `tick`, checkpoint explícito no release sem gravação por tick, falhas de checkpoint reportadas em ordem sem interromper as gravações seguintes e múltiplas falhas com os dois erros tipados; contrato C4 de sessão/personagem com repositório falso (ausência `None`, ordem/atomicidade da UoW, pré-condição sem `commit`, idempotência e `CommitUncertain` com nova leitura sem reenvio); guarda de importação, termos proibidos (drivers, I/O e SQL), dependência do `Cargo.toml` e teto de 300 por nome do módulo | dado em memória; a guarda lê `src/` e `Cargo.toml` |
| Contrato, Integração, Sistema, E2E, Propriedade | (n/a) | o crate é puro; quem compõe dois módulos é `wyd-server` | — |

Fechado em 2026-12-11: um alvo só, `unidade`, com cinco assuntos; a `C6` (2026-12-16) acrescentou o
sexto assunto, `guardas`, e o contrato C4 acrescentou o sétimo, `sessao`. Nível que não existe aqui não
vira pasta vazia — quem precisar de socket ou banco testa no sistema que compõe.

**Medido em 2026-12-17 (`V`):** `crates/wyd-core/tests/` tem 8 arquivos (o alvo `unidade.rs` e sete
assuntos em `unidade/`, 2096 linhas) e **68 testes verdes** (20 blocos inline em `src/` e 48 no alvo
`unidade`: `classes` 3, `combate` 3, `guardas` 6, `portas` 4, `sessao` 15, `skills_quests` 5, `tick` 12).
A `C6` adicionou `guardas.rs` com varredura real de `src/` e `Cargo.toml` e testes sintéticos para 300
aceito/301 reprovado pelo nome, importações entre camadas/domínio, termos proibidos (drivers, I/O e
SQL) e dependência de produção restrita a `wyd-sim`; `sessao.rs` prova o contrato C4 com repositório
falso e casos de uso de sessão; o histórico de `C0`–`C4` está em `reorganizacao-em-camadas.md` §5.
Colisão de tiles segue `H` (`LCORE-15`).

## O que cada teste precisa provar

1. **Determinismo do tick:** mesma semente → mesma sequência; sem `sleep`.
2. **Ordem e erro do lote:** `ORDEM_DOS_SISTEMAS` é a ordem real (`ordem_do_ultimo_tick`); erro de
   um sistema (`DeslocamentoInvalido`) fica registrado em `erros_do_ultimo_tick` e não interrompe os
   sistemas seguintes.
3. **Fronteira core × sim:** fórmula vem do `sim`; duplicação é defeito; mudar estado muda decisão do core, não saída do `sim`.
4. **Persistência sem SQL no core:** grep sem `sqlx`/`SELECT`/etc.; contrato com repositório falso;
   a guarda de `tests/qualidade/guardas.rs` reprova termos proibidos (drivers, `tokio`,
   I/O/ambiente/relógio e SQL), dependência de produção fora de `wyd-sim` no `Cargo.toml` e
   importações de camadas fora da regra (`C6`).
5. **UoW atômica:** duas operações gravam ambas ou nenhuma; constraint vira `InvariantViolation`.
6. **`CommitUncertain`:** nova leitura, sem reenvio cego.
7. **Ausência é `None`:** `load_session`/`load_character` ausentes.
8. **`grep` de proibição:** `wyd-sim` sem `CoreRepository`/`UnitOfWork`/`StoreError`.
9. **Portas, relógio e checkpoint (`C4`):** `Simulacao::com_portas` com dublês prova leitura única do
   relógio, evento `tick` FIFO, tick sem gravação de persistência, checkpoint explícito gravando
   entidades em ordem determinística no release, devolvendo todas as falhas em ordem sem parar as
   gravações seguintes e no-op em mundo vazio (`LCORE-02`); `PortaDePersistencia` exige só `salvar` e
   `RepositorioEmMemoria::carregar` é a leitura do adaptador de teste; nenhum teste usa relógio real.
10. **Guardas de camada, termos, dependência e teto (`C6`):** `tests/qualidade/guardas.rs` varre `src/`
    e `Cargo.toml` (sem violação) e prova em árvore/manifesto sintéticos que 300 linhas passam, 301
    reprovam pelo nome do módulo, uma importação proibida (`dominio` → `porta`, `modelo` →
    `dominio`, `porta` → `adaptador`, `aplicacao` → `adaptador` fora de `memoria`,
    `sqlx`/`tokio`/`std::net`), um comando SQL (`SELECT`) e uma dependência extra/driver no
    `Cargo.toml` reprovam pelo arquivo/linha.

Os itens 5–8 descrevem o contrato de sessão/personagem da §3.2 de `wyd-core-0.1.0.md` e estão
implementados desde 2026-12-16 em `modelo/sessao.rs`, `porta/core_repository.rs`, `aplicacao/sessao.rs`
e `tests/unidade/sessao.rs` (15 testes com repositório falso: ausência `None`, ordem/atomicidade da UoW,
recusa de pré-condição sem `commit`, gravação/recusa de posição, idempotência da liberação,
`CommitUncertain` com nova leitura sem reenvio e handoff atômico com replay/rollback sem retry). A `C4`
mantém a porta de entidades (`PortaDePersistencia`, só `salvar`) injetada e grava no checkpoint explícito
do release (`LCORE-02`), não no tick; o adaptador PostgreSQL do contrato C4 foi entregue no `wyd-db` em
2026-12-16 em `adaptador/postgres/core_repository/` (13 cenários no `core_repository.rs` em 2026-12-17,
incluindo consumo e abertura atômicos do handoff).

## Isolamento

- Testes Rust com `cargo test`; mundo em memória por teste; a guarda `C6` lê `src/` e `Cargo.toml` com `std::fs`; banco efêmero para sistema.
- Fixtures por factory; nenhum id mágico.
- Proibido `sleep` como sincronização.
- Cobertura mínima de 85% por capacidade.

## Comandos

```bash
cargo test -p wyd-core --all-targets
cargo llvm-cov -p wyd-core --fail-under-lines 85
```

## CI, cobertura e monitoramento

- **CI:** o job `esqueleto` de `.github/workflows/ci.yml` roda, para cada crate da matriz, `cargo fmt --check`, `clippy --all-targets -- -D warnings` e `cargo test --locked` (action `testes-rust`); o `cargo deny check` roda no job `audit e deny`.
- **Cobertura:** o alvo é 85% por capacidade, medido na verificação do sistema; nenhum job mede cobertura deste crate — o job `coverage-db` cobre `wyd-db` com PostgreSQL 17 e piso de 85% de linha (desde 2026-12-07) e o `cobertura` cobre `wyd-launcher` com o mesmo piso (medido em 2026-11-29). Cobertura de linha não substitui os comportamentos listados acima; `#[ignore]` exige issue dona e prazo.
- **Monitoramento:** Duração do tick, entidades ativas, fila de eventos e erros por tipo. Log só de metadados; alerta de tick acima do orçamento entra quando o orçamento for medido, não por estimativa.
- **Critério verificável:** o comando de teste e a verificação de documentação exit 0; nenhuma falha é mascarada por `| tail`, `--no-fail-fast` ou `SKIP` silencioso.

## Critério de saída da `0.1.0`

Todos os testes de tick, combate, persistência e contrato verdes; nenhuma lacuna de prova aberta; `grep` de proibição limpo. `LCORE-01`–`LCORE-04` já fechadas e `LCORE-22` fechada em 2026-12-17 (`Q-CORE-5`, opção A); `C1`/`C2` aplicadas em 2026-12-15 e `C3`/`C4`/`C6` aplicadas em 2026-12-16 (68 testes verdes em 8 arquivos; 20 inline + 48 unidade; `tick.rs` com 12, `portas.rs` com 4, `guardas.rs` com 6 e `sessao.rs` com 15); o contrato C4 `CoreRepository`/`UnitOfWork` foi implementado em 2026-12-16 e ampliado com `OpenSessionWithHandoff` em 2026-12-17; a prova de fio em golden depende da captura A1 (`LPRT-03` fechada como escopo/registro em 2026-12-16); `C5` bloqueada por captura A1 e catálogo/curadoria do `wyd-db`. O plano de camadas está concluído; não há próximo item desbloqueado no `wyd-core`.
