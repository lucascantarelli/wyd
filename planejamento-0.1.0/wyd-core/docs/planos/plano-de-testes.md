> Pergunta: "como o `wyd-core` prova o tick, o combate e a persistência sem inventar estado?"
> Público: QA e desenvolvedor do `wyd-core`
> Dono: equipe do wyd-core
> Base: `AGENTS.md` §8; `wyd-core-0.1.0.md` §6; `wyd-protocol/docs/planos/plano-de-testes.md` (molde, não conteúdo)
> Revisado em: 2026-12-15

**Estado:** ativo (2026-12-15); as fases `C1` e `C2` foram aplicadas.

## Pirâmide e alvos

| Nível | Alvo | O que prova | Dado |
|---|---|---|---|
| Unitário | `tests/unidade.rs` (`classes`, `combate`, `portas`, `skills_quests`, `tick`) | catálogo de classes, alvo/alcance, cena, morte/durabilidade/IA, skills e quests, portas em memória e tick determinístico | dado em memória |
| Contrato, Integração, Sistema, E2E, Propriedade | (n/a) | o crate é puro; quem compõe dois módulos é `wyd-server` | — |

Fechado em 2026-12-11: um alvo só, `unidade`, com cinco assuntos. Nível que não existe aqui não vira
pasta vazia — quem precisar de socket ou banco testa no sistema que compõe.

**Medido em 2026-12-15 (`V`):** `crates/wyd-core/tests/` tem 6 arquivos (o alvo `unidade.rs` e cinco
assuntos em `unidade/`) e **40 testes verdes** (20 blocos inline em `src/` e 20 no alvo `unidade`). A
`C1` adicionou `combate.rs`, rejeições tipadas de skill e quest e cenário com semente zero; a `C2` moveu
os testes para `dominio/` por assunto e acrescentou 2 (`linhagem_comportamento` e `morte_so_em_vida_zero`),
sem mudar os caminhos públicos; colisão de tiles segue `H` (`LCORE-15`).

## O que cada teste precisa provar

1. **Determinismo do tick:** mesma semente → mesma sequência; sem `sleep`.
2. **Fronteira core × sim:** fórmula vem do `sim`; duplicação é defeito; mudar estado muda decisão do core, não saída do `sim`.
3. **Persistência sem SQL no core:** grep sem `sqlx`/`SELECT`/etc.; contrato com repositório falso.
4. **UoW atômica:** duas operações gravam ambas ou nenhuma; constraint vira `InvariantViolation`.
5. **`CommitUncertain`:** nova leitura, sem reenvio cego.
6. **Ausência é `None`:** `load_session`/`load_character` ausentes.
7. **`grep` de proibição:** `wyd-sim` sem `CoreRepository`/`UnitOfWork`/`StoreError`.

## Isolamento

- Testes Rust com `cargo test`; mundo em memória por teste; banco efêmero para sistema.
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

Todos os testes de tick, combate, persistência e contrato verdes; nenhuma lacuna de prova aberta; `grep` de proibição limpo. `LCORE-01`–`LCORE-04` já fechadas; `C1`/`C2` aplicadas em 2026-12-15 (40 testes verdes em 6 arquivos); a prova de fio continua bloqueada por `LPRT-03`.
