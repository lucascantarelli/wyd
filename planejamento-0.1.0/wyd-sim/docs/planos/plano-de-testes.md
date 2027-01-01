> Pergunta: "como o `wyd-sim` prova determinismo e aritmética sem inventar número?"
> Público: QA e desenvolvedor do `wyd-sim`
> Dono: equipe do wyd-sim
> Base: `AGENTS.md` §8; `wyd-sim-0.1.0.md` §6; `wyd-protocol/docs/planos/plano-de-testes.md` (molde, não conteúdo)
> Revisado em: 2026-12-17

**Estado:** ativo (2026-12-17); as fases `S0`–`S5` foram aplicadas e o plano de camadas do `wyd-sim` está concluído (`S3` fechou em 2026-12-17 com `economy`, `movement` e casos de uso; 70 testes verdes). O piso de 90% no CI não foi alterado (CI intacto).

## Pirâmide e alvos

| Nível | Alvo | O que prova | Dado |
|---|---|---|---|
| Contrato | `tests/contrato.rs` (`formulas`, `fixtures`) | fórmula contra vetor versionado | `tests/fixtures/sim/*.json` |
| Aplicação | `tests/aplicacao.rs` (`composicao`) | casos de uso de ataque, drop e progressão chamam as fórmulas na ordem documentada | entrada sintética |
| Qualidade | `tests/qualidade.rs` (`guardas`) | `src/` sem IO/dependência de produção; `src/` e `tests/` no teto de 300 por nome, com rejeição sintética determinística 300/301/302 | `src/`, `tests/` e `Cargo.toml` |
| Cenário | `tests/cenario.rs` (`paridade`) | repetição, hash canônico, versão e agregação de vida do cenário | `tests/fixtures/cenario/cenario.json` |
| Propriedade | `tests/propriedade.rs` | qualquer seed gera relatório estável e vida não negativa | semente sintética |
| Unitário, Integração, Sistema, E2E | (n/a) | as primitivas são internas e não têm alvo próprio | — |

Fechado em 2026-12-11: dois alvos. `fixtures_sim` deixou de ser alvo e virou assunto `fixtures` do
contrato, porque o que ele faz é ler o vetor versionado — a definição de contrato.

**Medido em 2026-12-17 (`V`):** `crates/wyd-sim/tests/` tem 4 alvos (`aplicacao`, `cenario`, `contrato` e `propriedade`), 11 arquivos `.rs` de teste (1083 linhas), auxiliares em `tests/comum/` e 5 fixtures JSON em `tests/fixtures/sim/` (accuracy, damage, drop, economy, movement; 39 vetores) mais a fixture de paridade `tests/fixtures/cenario/cenario.json`; **70 testes verdes** (34 lib, 4 aplicação, 1 cenário, 30 contrato, 1 propriedade). A `S1` adicionou casos de zero, saturação/overflow, arredondamento, erros e fixou `FORMULA_VERSION = 1`, `CONTENT_VERSION = 7` e o hash do cenário de referência; a `S2` moveu as fórmulas para `dominio/` e os tipos para `modelo/`, manteve os caminhos históricos por `pub use` e acrescentou teste de composição em `aplicacao/resolver_ataque`; a `S3` trouxe `dominio/economia.rs::repasse` (`LSIM-08`) e `dominio/movimento.rs::deslocamento` (`LSIM-09`, expressão A), com fixtures `economy.json` (7 vetores) e `movement.json` (8), casos de uso `aplicacao/{resolver_drop,calcular_progressao}.rs` e o alvo `tests/aplicacao.rs` (4 testes); a `S4` separou `cenario/{entrada,execucao,relatorio}`, manteve `scenario` como fachada e adicionou o alvo `tests/cenario.rs` com repetição, hash e ordem/agregação; a `S5` adicionou `tests/qualidade/guardas.rs` e `tests/qualidade/guardas/regras.rs` (7 testes) varrendo `src/`, `tests/` e `Cargo.toml`, com prova sintética de IO, dependência de produção e teto 300/301/302 determinística.

## O que cada teste precisa provar

1. **Determinismo:** mesma entrada → mesma saída, em todas as plataformas.
2. **Aritmética inteira:** sem `f64` em estado/economia; percentual em bps.
3. **Arredondamento:** meio-para-longe-do-zero uma vez por fórmula.
4. **Overflow verificado:** sem overflow silencioso.
5. **`formula_version`:** declarada na spec e no cabeçalho da fixture.
6. **Fixture:** entrada, saída esperada, versão de fórmula; divergência reprova.
7. **Sem número inventado:** valor sem fonte é `H` com lacuna.

## Isolamento

- Testes Rust com `cargo test`; sem I/O no caminho de cálculo (a leitura de fixture JSON fica no apoio de teste), sem relógio e sem RNG.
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

Todos os testes de fórmula e fixture verdes; `LSIM-01`–`LSIM-04` implementados; nenhuma lacuna de prova aberta; nenhum número de balanceamento inventado. `LSIM-01`–`LSIM-04` fechadas; **implementadas em 2026-12-07** para dano, acerto e drop e em **2026-12-17 (`S3`)** para economia e deslocamento, com vetores golden carregados de `tests/fixtures/sim/` (`damage` 8, `accuracy` 7, `drop` 9, `economy` 7, `movement` 8 = 39 vetores), `formula_version = 1` e `content_version = 7`. `LSIM-08` foi decidida em 2026-12-14 com parâmetro provisório; `LSIM-09` foi fechada em 2026-12-17 com a adoção da expressão A do questionário como fonte/decisão final (`economy`/`movement` em `dominio/` com fixtures e fachadas). `cargo test -p wyd-sim --all-targets`: 34 lib + 4 aplicação + 1 cenário + 30 contrato + 1 propriedade = 70 testes verdes; a `S4` adicionou a fixture de paridade do cenário (`tests/fixtures/cenario/cenario.json`, hash `cf856b3680e44e50`) e a `S5` adicionou a guarda de IO/dependências e teto de 300 em `tests/qualidade/guardas.rs` + `guardas/regras.rs` (300 aceito, 301/302 reprovados pelo nome de forma determinística). O plano de camadas do `wyd-sim` (`S0`–`S5`) está concluído e não há item pendente executável no crate.
