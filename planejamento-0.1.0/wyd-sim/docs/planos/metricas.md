> Pergunta: "quanto do planejamento do `wyd-sim` está escrito e o que existe do crate hoje?"
> Público: produto/gestão, arquitetura, `wyd-sim` e quem acompanha o fechamento
> Dono: equipe do `wyd-sim`
> Base: `docs/planos/plano-de-testes.md`; `lacunas.md`
> Revisado em: 2026-12-17 (números remedidos nesta data após a `S3`)

**Estado:** vigente (2026-12-17); o planejamento foi aceito e as fases `S0`–`S5` foram aplicadas (`S3` fechou em 2026-12-17; plano de camadas concluído e nenhum item pendente executável no sim; o piso de 90% no CI não foi alterado: CI intacto).

# `wyd-sim` — métrica do planejamento

Esta página mede o **planejamento e o esqueleto do crate**: páginas da árvore `docs/`, planos, roadmap,
módulos e testes. Não mede fórmulas nem vetores.

## 1. O que mede e o que não mede

| Mede | Não mede |
|---|---|
| páginas de `docs/` e por pasta | fórmulas e vetores implementados |
| módulos `.rs` e alvos de teste | determinismo provado |
| estado das lacunas do sistema | dano, drop e economia medidos |

## 2. Painel medido em 2026-12-17 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas autorais de `docs/` | **4** | `find wyd-docs/docs/sistemas/wyd-sim -name '*.md' -not -path '*/gerado/*' \| grep -v '/proposta-' \| wc -l` |
| páginas totais em `docs/` | **4** | `find wyd-docs/docs/sistemas/wyd-sim -name '*.md' \| wc -l` |
| páginas em `docs/planos/` | **3** | `find planejamento-0.1.0/wyd-sim/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **0** — as 6 saíram em 2026-12-14 (`o corte documental` §8.14) | — |
| arquivos `.rs` em `crates/wyd-sim/src` | **36** | `find crates/wyd-sim/src -name '*.rs' \| wc -l` |
| linhas em `crates/wyd-sim/src` | **1321** | `find crates/wyd-sim/src -name '*.rs' -exec cat {} + \| wc -l` |
| arquivos `.rs` em `crates/wyd-sim/tests` | **11** | `find crates/wyd-sim/tests -name '*.rs' \| wc -l` |
| linhas em `crates/wyd-sim/tests` (`.rs`) | **1083** | `find crates/wyd-sim/tests -name '*.rs' -exec wc -l {} +` |
| módulos acima de 300 linhas em `src/` e `tests/` | **0** | guarda em `tests/qualidade/guardas.rs` |
| dependências de produção no `Cargo.toml` | **0** | guarda em `tests/qualidade/guardas.rs` |
| funções públicas de domínio | **29** | `grep -rho 'pub fn ' crates/wyd-sim/src \| wc -l` |
| alvos `[[test]]` no `Cargo.toml` | **0** | `grep -c '\[\[test\]\]' crates/wyd-sim/Cargo.toml` |
| alvos de teste `.rs` em `crates/wyd-sim/tests/` | **4** | `find crates/wyd-sim/tests -maxdepth 1 -name '*.rs' \| wc -l` |
| testes no alvo `aplicacao` | **4** | `cargo test -p wyd-sim --test aplicacao` |
| testes no alvo `contrato` | **30** | `cargo test -p wyd-sim --test contrato` |
| testes no alvo `cenario` | **1** | `cargo test -p wyd-sim --test cenario` |
| testes no alvo `propriedade` | **1** | `cargo test -p wyd-sim --test propriedade` |
| total de testes verdes no crate | **70** | `cargo test -p wyd-sim --all-targets` (34 lib, 4 aplicação, 1 cenário, 30 contrato, 1 propriedade) |
| fixture(s) JSON em `crates/wyd-sim/tests/fixtures/sim/` | **5** | `find crates/wyd-sim/tests/fixtures/sim -name '*.json' \| wc -l` |
| fixture de paridade do cenário | **1** | `crates/wyd-sim/tests/fixtures/cenario/cenario.json` |
| blocos `#[test]`/`#[tokio::test]` em `src/` | **34** | `grep -rn '#\[test\]\|#\[tokio::test\]' crates/wyd-sim/src \| wc -l` |

## 3. O que a métrica não mede

- **Fórmulas:** dano, acerto, drop, economia e movimento são puras e provadas por vetor golden no alvo
  `contrato` (8 + 7 + 9 + 7 + 8 = 39 vetores, `V`, 2026-12-17); regeneração, progressão, aritmética e
  cenário são provadas pelos alvos `contrato`, `cenario` e `propriedade` e por blocos inline (70
  testes verdes no crate: 34 lib, 4 aplicação, 1 cenário, 30 contrato, 1 propriedade). A `S1` adicionou
  zero, saturação/overflow, arredondamento, divisão por zero, curvas inválidas e fixou
  `FORMULA_VERSION = 1`, `CONTENT_VERSION = 7` e o hash do cenário de referência; a `S2` extraiu
  `modelo/` e `dominio/` puros, separou acerto de dano e criou `aplicacao/resolver_ataque`; a `S3`
  (2026-12-17) devolveu `economy` (`dominio/economia.rs::repasse`, `LSIM-08`, com `modelo/dinheiro.rs`)
  e `movement` (`dominio/movimento.rs::deslocamento`, `LSIM-09` expressão A adotada pelo dono), com
  `FORMULA_VERSION = 1`, fixtures `economy.json` e `movement.json`, fachadas `economy`/`movement` e os
  casos de uso `aplicacao/{resolver_drop,calcular_progressao}.rs` provados em `tests/aplicacao.rs`; a
  `S4` separou `cenario/{entrada,execucao,relatorio}` da fachada `scenario` e adicionou a fixture de
  paridade `tests/fixtures/cenario/cenario.json` com repetição, hash e agregação de vida em
  `tests/cenario/paridade.rs`; a `S5` adicionou `tests/qualidade/guardas.rs` e
  `tests/qualidade/guardas/regras.rs` (7 testes) com IO/dependências proibidos em `src/` e teto de 300
  em `src/` e `tests/`, reprovando pelo nome (300 aceito; 301/302 reprovados) de forma determinística;
  `cargo doc --no-deps -p wyd-sim` verde; as entradas são inteiros sem sinal. `fixtures` saiu de `src/`
  e os auxiliares de leitura vivem em `tests/comum/mod.rs`.
- **Determinismo:** a prova por vetor cobre as cinco fórmulas decididas; `LSIM-01`–`LSIM-04` estão
  fechadas e implementadas para elas (`lacunas.md` — `planejamento-0.1.0/wyd-sim/lacunas.md`).
- **Cobertura:** medida no lote do PR #335 (2026-12-04); não há piso bloqueante próprio deste crate.

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página.
