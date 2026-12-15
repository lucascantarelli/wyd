> Pergunta: "quanto do planejamento do `wyd-core` está escrito e o que existe do crate hoje?"
> Público: produto/gestão, arquitetura, `wyd-core` e quem acompanha o fechamento
> Dono: equipe do `wyd-core`
> Base: `docs/planos/plano-de-testes.md`; `lacunas.md`; `proposta-decisoes-core.md`
> Revisado em: 2026-12-15 (números remedidos nesta data)

**Estado:** vigente (2026-12-15); o planejamento foi aceito e as fases `C0`, `C1` e `C2` foram aplicadas.

# `wyd-core` — métrica do planejamento

Esta página mede o **planejamento e o esqueleto do crate**: páginas da árvore `docs/`, planos, roadmap,
módulos e testes. Não mede tick, combate nem persistência.

## 1. O que mede e o que não mede

| Mede | Não mede |
|---|---|
| páginas de `docs/` e por pasta | tick e regras de jogo implementados |
| módulos `.rs` e alvos de teste | cobertura de linha |
| estado das lacunas do sistema | catálogo funcional de habilidades |

## 2. Painel medido em 2026-12-15 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas autorais de `docs/` | **17** | `find wyd-docs/docs/sistemas/wyd-core -name '*.md' -not -path '*/gerado/*' \| grep -v '/proposta-' \| wc -l` |
| páginas totais em `docs/` | **18** | `find wyd-docs/docs/sistemas/wyd-core -name '*.md' \| wc -l` |
| páginas em `docs/planos/` | **2** | `find planejamento-0.1.0/wyd-core/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **0** — as 7 saíram na poda de 2026-12-14 (`o corte documental` §8.21) | — |
| arquivos `.rs` em `crates/wyd-core/src` | **41** | `find crates/wyd-core/src -name '*.rs' \| wc -l` |
| funções públicas de domínio | **46** | `grep -rho 'pub fn ' crates/wyd-core/src \| wc -l` |
| alvos `[[test]]` no `Cargo.toml` | **0** | `grep -c '\[\[test\]\]' crates/wyd-core/Cargo.toml` |
| arquivos em `crates/wyd-core/tests/` | **6** | `find crates/wyd-core/tests -type f \| wc -l` |
| testes no alvo `unidade` | **20** | `cargo test -p wyd-core --test unidade` |
| blocos `#[test]`/`#[tokio::test]` em `src/` | **20** | `grep -rn '#\[test\]\|#\[tokio::test\]' crates/wyd-core/src \| wc -l` |

## 3. O que a métrica não mede

- **Tick, combate, classes, skills e quests:** implementados como regra pura e provados pelos assuntos em `tests/unidade/` (`classes`, `combate`, `portas`, `skills_quests`, `tick`) e por blocos inline (`V`, 2026-12-15; 40 testes verdes no crate). A `C1` adicionou `tests/unidade/combate.rs` (alvo/alcance Chebyshev, limites da cena, morte/durabilidade/IA), rejeições tipadas de skill e quest e cenário com semente zero; a `C2` extraiu `modelo/` e `dominio/` por assunto, separou habilidade de classe, deixou `dominio/` sem porta/adaptador e acrescentou 2 testes (`linhagem_comportamento` e `morte_so_em_vida_zero`), todos abaixo de 300 linhas; colisão de tiles segue `H` (depende do catálogo de mapas no `wyd-db`). **Cena** vive em `dominio/cena/area.rs`; **persistência** e **eventos** têm porta + adaptador em memória desde a `C0`, testados em `tests/unidade/portas.rs`; o tick ainda não grava.
- **Catálogo funcional:** o mapa de fronteira existe em `sistemas-de-jogo.md`; a cobertura funcional
  medida (`V` da `0.1.0` §1.5) continua pendente.
- **Cobertura:** medida no lote do PR #335 (2026-12-04); não há piso bloqueante próprio deste crate.

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página.
