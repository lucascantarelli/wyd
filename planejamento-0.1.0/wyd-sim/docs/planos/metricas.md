> Pergunta: "quanto do planejamento do `wyd-sim` está escrito e o que existe do crate hoje?"
> Público: produto/gestão, arquitetura, `wyd-sim` e quem acompanha o fechamento
> Dono: equipe do `wyd-sim`
> Base: `docs/planos/plano-de-testes.md`; `lacunas.md`
> Revisado em: 2026-11-29; números remedidos em 2026-12-04

**Estado:** proposto (2026-11-29) — primeira escrita com número medido; o aceite é do dono.

# `wyd-sim` — métrica do planejamento

Esta página mede o **planejamento e o esqueleto do crate**: páginas da árvore `docs/`, planos, roadmap,
módulos e testes. Não mede fórmulas nem vetores.

## 1. O que mede e o que não mede

| Mede | Não mede |
|---|---|
| páginas de `docs/` e por pasta | fórmulas e vetores implementados |
| módulos `.rs` e alvos de teste | determinismo provado |
| estado das lacunas do sistema | dano, drop e economia medidos |

## 2. Painel medido em 2026-11-29 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas autorais de `docs/` | **13** | `find wyd-docs/docs/sistemas/wyd-sim -name '*.md' -not -path '*/gerado/*' \| grep -v '/proposta-' \| wc -l` |
| páginas totais em `docs/` | **14** | `find wyd-docs/docs/sistemas/wyd-sim -name '*.md' \| wc -l` |
| páginas em `docs/planos/` | **2** | `find planejamento-0.1.0/wyd-sim/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **6** | `find planejamento-0.1.0/wyd-sim/docs/roadmap -name '*.md' \| wc -l` |
| arquivos `.rs` em `crates/wyd-sim/src` | **12** | `find crates/wyd-sim/src -name '*.rs' \| wc -l` |
| funções públicas de domínio | **21** | `grep -rho 'pub fn ' crates/wyd-sim/src \| wc -l` |
| alvos `[[test]]` no `Cargo.toml` | **0** | `grep -c '\[\[test\]\]' crates/wyd-sim/Cargo.toml` |
| arquivos em `crates/wyd-sim/tests/` | **2** | `find crates/wyd-sim/tests -type f \| wc -l` |
| blocos `#[test]`/`#[tokio::test]` em `src/` | **18** | `grep -rn '#\[test\]\|#\[tokio::test\]' crates/wyd-sim/src \| wc -l` |

## 3. O que a métrica não mede

- **Fórmulas:** dano, acerto, drop, economia, movimento, regeneração e progressão são puras e provadas
  pelos alvos `contrato` e `propriedade` (2 arquivos) e por 18 blocos inline (`V`, 2026-12-04).
- **Determinismo:** a prova por vetor é parcial; `LSIM-01`–`LSIM-03` estão decididas
  (`lacunas.md` — `planejamento-0.1.0/wyd-sim/lacunas.md`).
- **Cobertura:** medida no lote do PR #335 (2026-12-04); não há piso bloqueante próprio deste crate.

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página.
