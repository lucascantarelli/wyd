> Pergunta: "como o `wyd-sim` prova determinismo e aritmética sem inventar número?"
> Público: QA e desenvolvedor do `wyd-sim`
> Dono: equipe do wyd-sim
> Base: `AGENTS.md` §8; `wyd-sim-0.1.0.md` §6; `wyd-protocol/docs/planos/plano-de-testes.md` (molde, não conteúdo)
> Revisado em: 2026-12-15

**Estado:** ativo (2026-12-15); as fases `S1` e `S2` foram aplicadas. O piso de 90% no CI não foi alterado (CI intacto).

## Pirâmide e alvos

| Nível | Alvo | O que prova | Dado |
|---|---|---|---|
| Contrato | `tests/contrato.rs` (`formulas`, `fixtures`) | fórmula contra vetor versionado | `tests/fixtures/sim/*.json` |
| Propriedade | `tests/propriedade.rs` | qualquer seed gera relatório estável e vida não negativa | semente sintética |
| Unitário, Integração, Sistema, E2E | (n/a) | as primitivas são internas e não têm alvo próprio | — |

Fechado em 2026-12-11: dois alvos. `fixtures_sim` deixou de ser alvo e virou assunto `fixtures` do
contrato, porque o que ele faz é ler o vetor versionado — a definição de contrato.

**Medido em 2026-12-15 (`V`):** `crates/wyd-sim/tests/` tem 2 alvos (`contrato` e `propriedade`), auxiliares em `tests/comum/` e 3 fixtures JSON; **42 testes verdes** (22 lib, 19 contrato, 1 propriedade). A `S1` adicionou casos de zero, saturação/overflow, arredondamento, erros e fixou `FORMULA_VERSION = 1`, `CONTENT_VERSION = 7` e o hash do cenário de referência; a `S2` moveu as fórmulas para `dominio/` e os tipos para `modelo/`, manteve os caminhos históricos por `pub use` e acrescentou teste de composição em `aplicacao/resolver_ataque`.

## O que cada teste precisa provar

1. **Determinismo:** mesma entrada → mesma saída, em todas as plataformas.
2. **Aritmética inteira:** sem `f64` em estado/economia; percentual em bps.
3. **Arredondamento:** meio-para-longe-do-zero uma vez por fórmula.
4. **Overflow verificado:** sem overflow silencioso.
5. **`formula_version`:** declarada na spec e no cabeçalho da fixture.
6. **Fixture:** entrada, saída esperada, versão de fórmula; divergência reprova.
7. **Sem número inventado:** valor sem fonte é `H` com lacuna.

## Isolamento

- Testes Rust com `cargo test`; sem I/O, sem relógio, sem RNG.
- Fixtures por arquivo JSON versionado.
- Proibido `sleep`.
- Cobertura mínima de 85% por capacidade.

## Comandos

```bash
cargo test -p wyd-sim --all-targets
cargo llvm-cov -p wyd-sim --fail-under-lines 85
```

## CI, cobertura e monitoramento

- **CI:** o job `esqueleto` de `.github/workflows/ci.yml` roda, para cada crate da matriz, `cargo fmt --check`, `clippy --all-targets -- -D warnings` e `cargo test --locked` (action `testes-rust`); o `cargo deny check` roda no job `audit e deny`.
- **Cobertura:** o alvo é 85% por capacidade, medido na verificação do sistema; nenhum job mede cobertura deste crate — o job `coverage-db` cobre `wyd-db` com PostgreSQL 17 e piso de 85% de linha (desde 2026-12-07) e o `cobertura` cobre `wyd-launcher` com o mesmo piso (medido em 2026-11-29). Cobertura de linha não substitui os comportamentos listados acima; `#[ignore]` exige issue dona e prazo.
- **Monitoramento:** Deriva de fixture, `formula_version` e `content_version` usados, além da cobertura por fórmula. O crate é puro e não tem runtime; a prova é o job de CI com vetores determinísticos.
- **Critério verificável:** o comando de teste e a verificação de documentação exit 0; nenhuma falha é mascarada por `| tail`, `--no-fail-fast` ou `SKIP` silencioso.

## Critério de saída da `0.1.0`

Todos os testes de fórmula e fixture verdes; `LSIM-01`–`LSIM-04` implementados; nenhuma lacuna de prova aberta; nenhum número de balanceamento inventado. `LSIM-01`–`LSIM-04` fechadas; **implementadas em 2026-12-07** para dano, acerto e drop, com vetores golden carregados de `tests/fixtures/sim/` (`damage` 8, `accuracy` 7, `drop` 9), `formula_version = 1` e `content_version = 7`. Economia e deslocamento continuam sem fórmula: `LSIM-08` foi decidida em 2026-12-14 com parâmetro provisório e `LSIM-09` espera a fonte (decisão de 2026-12-14); as duas famílias ficam fora do crate até a `S3` (decisão A, §8.1 do plano de camadas) (`cargo test -p wyd-sim`: 22 lib + 19 contrato + 1 propriedade = 42 testes verdes).
