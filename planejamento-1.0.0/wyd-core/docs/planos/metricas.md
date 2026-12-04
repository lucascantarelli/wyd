> Pergunta: "quanto do planejamento do `wyd-core` está escrito e o que existe do crate hoje?"
> Público: produto/gestão, arquitetura, `wyd-core` e quem acompanha o fechamento
> Dono: equipe do `wyd-core`
> Base: `docs/planos/plano-de-testes.md`; `lacunas.md`; `proposta-decisoes-core.md`
> Revisado em: 2026-11-29; números remedidos em 2026-12-04

**Estado:** proposto (2026-11-29) — primeira escrita com número medido; o aceite é do dono.

# `wyd-core` — métrica do planejamento

Esta página mede o **planejamento e o esqueleto do crate**: páginas da árvore `docs/`, planos, roadmap,
módulos e testes. Não mede tick, combate nem persistência.

## 1. O que mede e o que não mede

| Mede | Não mede |
|---|---|
| páginas de `docs/` e por pasta | tick e regras de jogo implementados |
| módulos `.rs` e alvos de teste | cobertura de linha |
| estado das lacunas do sistema | catálogo funcional de habilidades |

## 2. Painel medido em 2026-11-29 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas autorais de `docs/` | **17** | `find wyd-docs/docs/sistemas/wyd-core -name '*.md' -not -path '*/gerado/*' \| grep -v '/proposta-' \| wc -l` |
| páginas totais em `docs/` | **18** | `find wyd-docs/docs/sistemas/wyd-core -name '*.md' \| wc -l` |
| páginas em `docs/planos/` | **2** | `find planejamento-1.0.0/wyd-core/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **7** | `find planejamento-1.0.0/wyd-core/docs/roadmap -name '*.md' \| wc -l` |
| arquivos `.rs` em `crates/wyd-core/src` | **13** | `find crates/wyd-core/src -name '*.rs' \| wc -l` |
| funções públicas de domínio | **52** | `grep -rho 'pub fn ' crates/wyd-core/src \| wc -l` |
| alvos `[[test]]` no `Cargo.toml` | **0** | `grep -c '\[\[test\]\]' crates/wyd-core/Cargo.toml` |
| arquivos em `crates/wyd-core/tests/` | **3** | `find crates/wyd-core/tests -type f \| wc -l` |
| blocos `#[test]`/`#[tokio::test]` em `src/` | **20** | `grep -rn '#\[test\]\|#\[tokio::test\]' crates/wyd-core/src \| wc -l` |

## 3. O que a métrica não mede

- **Tick, combate, classes, skills e quests:** implementados como regra pura e provados pelos alvos
  `tick`, `classes` e `skills_quests` (3 arquivos) e por 20 blocos inline (`V`, 2026-12-04). **Cena** tem
  48 linhas e **persistência** segue reserva de 1 linha: o tick não grava.
- **Catálogo funcional:** o mapa de fronteira existe em `sistemas-de-jogo.md`; a cobertura funcional
  medida (`V` da `1.0.0` §1.5) continua pendente.
- **Cobertura:** medida no lote do PR #335 (2026-12-04); não há piso bloqueante próprio deste crate.

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página.
