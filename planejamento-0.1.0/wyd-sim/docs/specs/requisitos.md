> Pergunta: "quais requisitos o `wyd-sim` precisa cumprir na `0.1.0` e como saber que cada um está atendido?"
> Público: Desenvolvedor novo, produto e QA
> Dono: produto
> Base: `wyd-sim-0.1.0.md` §1, §3, §6; `wyd-portal/docs/specs/requisitos.md` (molde, não conteúdo)
> Revisado em: 2026-12-17

**Estado:** proposto (2026-11-25); `LSIM-01`–`LSIM-04` fechadas e implementadas para dano, acerto,
drop, economia e deslocamento (2026-12-07 e `S3` em 2026-12-17, com fixture), e `S4`/`S5`/`S3`
aplicadas em 2026-12-17 com `tests/cenario/paridade.rs`, `tests/fixtures/cenario/cenario.json`,
`tests/qualidade/guardas.rs` + `guardas/regras.rs` e `tests/aplicacao.rs` (70 testes verdes; `src/`
sem IO/dependência de produção e `src/`/`tests/` no teto de 300 por nome). `LSIM-08`/`LSIM-09`
fechadas; o plano de camadas do `wyd-sim` está concluído.

Requisito sem critério de aceitação é intenção. Numeração `RF-SIM-nnn` (funcional) e `RNF-SIM-nnn` (não funcional).

## Requisitos funcionais

### RF-SIM-001 — Calcular dano físico/mágico
- **Entrada:** valores tipados.
- **Saída:** dano resultante.
- **Aceitação:** função pura; aritmética inteira; `formula_version` declarada.
- **Contrato:** `LSIM-01`, `LSIM-04`.

### RF-SIM-002 — Calcular chance de acerto
- **Entrada:** valores tipados.
- **Saída:** probabilidade em bps.
- **Aceitação:** pura; percentual em bps; sem RNG no sim.
- **Contrato:** `LSIM-01`, `LSIM-04`.

### RF-SIM-003 — Calcular drop
- **Entrada:** valores tipados.
- **Saída:** limiar/probabilidade.
- **Aceitação:** pura; sorteio fica no core.
- **Contrato:** `LSIM-01`.

### RF-SIM-004 — Calcular economia
- **Entrada:** valores tipados.
- **Saída:** quantia em unidades menores.
- **Aceitação:** dinheiro inteiro; arredondamento meio-para-longe-do-zero.
- **Contrato:** `LSIM-01`, `LSIM-04`, `P-07`.

### RF-SIM-005 — Calcular deslocamento puro
- **Entrada:** valores tipados.
- **Saída:** delta de posição.
- **Aceitação:** pura; sem colisão.
- **Contrato:** `LSIM-01`, passo 6.

### RF-SIM-006 — Declarar versão da fórmula
- **Entrada:** fórmula.
- **Saída:** `formula_version` + `content_version` usado.
- **Aceitação:** mudança de código incrementa versão; mudança de conteúdo mantém.
- **Contrato:** `LSIM-02`, `Q-SIM-2` = A.

### RF-SIM-007 — Provar determinismo por fixture
- **Entrada:** fixture JSON versionada.
- **Saída:** pass/fail.
- **Aceitação:** entrada, saída esperada, versão de fórmula; divergência reprova; o cenário de paridade fixa entrada, texto, hash, versão e agregação em `tests/fixtures/cenario/cenario.json`.
- **Contrato:** `LSIM-03`, `Q-SIM-3` = A.

## Requisitos não funcionais

| ID | Requisito | Critério verificável |
|---|---|---|
| RNF-SIM-001 | Determinismo em todas as plataformas | mesmo vetor → mesma saída |
| RNF-SIM-002 | Aritmética inteira | sem f64 em estado/economia |
| RNF-SIM-003 | Overflow verificado | teste de overflow |
| RNF-SIM-004 | Sem I/O/estado/RNG/relógio | guarda automática em `tests/qualidade/guardas.rs` (22 termos proibidos em `src/`, comentários e `#[cfg(test)]` ignorados, `Cargo.toml` sem dependência de produção) |
| RNF-SIM-005 | Cobertura mínima de 85% por capacidade | verificação de cobertura |
| RNF-SIM-006 | Sem número inventado | valor sem fonte é `H` |

*Página de planejamento. `RF-SIM-001`–`005` e `RF-SIM-006`–`007` têm implementação e vetor em
`crates/wyd-sim/tests/contrato/fixtures.rs` (dano 8, acerto 7, drop 9, economia 7, movimento 8 — 39
vetores); `RF-SIM-004`/`RF-SIM-005` entraram na `S3` (2026-12-17: `dominio/economia.rs::repasse` e
`dominio/movimento.rs::deslocamento`, com casos de uso em `tests/aplicacao.rs`); `RF-SIM-007` também é
provado no alvo `tests/cenario.rs` contra `tests/fixtures/cenario/cenario.json` (`S4`, 2026-12-17); a
`S5` adicionou `tests/qualidade/guardas.rs` + `tests/qualidade/guardas/regras.rs` (7 testes:
IO/dependências em `src/` e teto de 300 em `src/` e `tests/`, reprovando pelo nome em 300/301/302
determinístico), com `cargo test -p wyd-sim --all-targets`: 70 testes verdes (34 lib, 4 aplicação, 1
cenário, 30 contrato, 1 propriedade) e `cargo doc --no-deps -p wyd-sim` verde.*
