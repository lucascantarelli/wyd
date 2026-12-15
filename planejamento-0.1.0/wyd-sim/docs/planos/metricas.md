> Pergunta: "quanto do planejamento do `wyd-sim` está escrito e o que existe do crate hoje?"
> Público: produto/gestão, arquitetura, `wyd-sim` e quem acompanha o fechamento
> Dono: equipe do `wyd-sim`
> Base: `docs/planos/plano-de-testes.md`; `lacunas.md`
> Revisado em: 2026-12-15 (números remedidos nesta data)

**Estado:** vigente (2026-12-15); o planejamento foi aceito e as fases `S0`, `S1` e `S2` foram aplicadas (o piso de 90% no CI não foi alterado: CI intacto).

# `wyd-sim` — métrica do planejamento

Esta página mede o **planejamento e o esqueleto do crate**: páginas da árvore `docs/`, planos, roadmap,
módulos e testes. Não mede fórmulas nem vetores.

## 1. O que mede e o que não mede

| Mede | Não mede |
|---|---|
| páginas de `docs/` e por pasta | fórmulas e vetores implementados |
| módulos `.rs` e alvos de teste | determinismo provado |
| estado das lacunas do sistema | dano, drop e economia medidos |

## 2. Painel medido em 2026-12-15 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas autorais de `docs/` | **13** | `find wyd-docs/docs/sistemas/wyd-sim -name '*.md' -not -path '*/gerado/*' \| grep -v '/proposta-' \| wc -l` |
| páginas totais em `docs/` | **14** | `find wyd-docs/docs/sistemas/wyd-sim -name '*.md' \| wc -l` |
| páginas em `docs/planos/` | **2** | `find planejamento-0.1.0/wyd-sim/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **0** — as 6 saíram em 2026-12-14 (`o corte documental` §8.14) | — |
| arquivos `.rs` em `crates/wyd-sim/src` | **25** | `find crates/wyd-sim/src -name '*.rs' \| wc -l` |
| funções públicas de domínio | **24** | `grep -rho 'pub fn ' crates/wyd-sim/src \| wc -l` |
| alvos `[[test]]` no `Cargo.toml` | **0** | `grep -c '\[\[test\]\]' crates/wyd-sim/Cargo.toml` |
| alvos de teste `.rs` em `crates/wyd-sim/tests/` | **2** | `find crates/wyd-sim/tests -maxdepth 1 -name '*.rs' \| wc -l` |
| testes no alvo `contrato` | **19** | `cargo test -p wyd-sim --test contrato` |
| testes no alvo `propriedade` | **1** | `cargo test -p wyd-sim --test propriedade` |
| fixture(s) JSON em `crates/wyd-sim/tests/fixtures/sim/` | **3** | `find crates/wyd-sim/tests/fixtures/sim -name '*.json' \| wc -l` |
| blocos `#[test]`/`#[tokio::test]` em `src/` | **22** | `grep -rn '#\[test\]\|#\[tokio::test\]' crates/wyd-sim/src \| wc -l` |

## 3. O que a métrica não mede

- **Fórmulas:** dano, acerto e drop são puras e provadas por vetor golden no alvo `contrato`
  (8 + 7 + 9 vetores, `V`, 2026-12-15); regeneração, progressão, aritmética e cenário são provadas
  pelos alvos `contrato` e `propriedade` e por blocos inline (42 testes verdes no crate: 22 lib, 19
  contrato, 1 propriedade). A `S1` adicionou zero, saturação/overflow, arredondamento, divisão por zero,
  curvas inválidas e fixou `FORMULA_VERSION = 1`, `CONTENT_VERSION = 7` e o hash do cenário de
  referência; a `S2` extraiu `modelo/` e `dominio/` puros, separou acerto de dano e criou
  `aplicacao/resolver_ataque`; as entradas são inteiros sem sinal. Economia e movimento foram removidos
  do crate em 2026-12-15 (`S0`): `LSIM-08` foi decidida com parâmetro provisório e `LSIM-09` espera a
  fonte; as duas famílias ficam fora até a `S3` (decisão A, §8.1 do plano de camadas;
  `[questionario-formulas-em-aberto.md](../questionario-formulas-em-aberto.md)`). `fixtures` saiu de
  `src/` e os auxiliares de leitura vivem em `tests/comum/mod.rs`.
- **Determinismo:** a prova por vetor cobre as três fórmulas decididas; `LSIM-01`–`LSIM-04` estão
  fechadas e implementadas para elas (`lacunas.md` — `planejamento-0.1.0/wyd-sim/lacunas.md`).
- **Cobertura:** medida no lote do PR #335 (2026-12-04); não há piso bloqueante próprio deste crate.

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página.
