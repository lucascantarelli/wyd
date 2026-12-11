> Pergunta: "quanto do planejamento do `wyd-launcher` está escrito e o que existe do crate hoje?"
> Público: produto/gestão, arquitetura, `wyd-launcher` e quem acompanha o fechamento
> Dono: equipe do `wyd-launcher`
> Base: `docs/planos/plano-de-testes.md`; `lacunas.md`
> Revisado em: 2026-11-29; números remedidos em 2026-12-04

**Estado:** proposto (2026-11-29) — primeira escrita com número medido; o aceite é do dono.

# `wyd-launcher` — métrica do planejamento

Esta página mede o **planejamento e o crate**: páginas da árvore `docs/`, planos, roadmap, módulos,
arquivos de teste e testes. Não mede distribuição nem atualização automática.

## 1. O que mede e o que não mede

| Mede | Não mede |
|---|---|
| páginas de `docs/` e por pasta | updater e distribuição |
| módulos `.rs` e arquivos de teste | cobertura de linha (piso no CI) |
| estado das lacunas do sistema | integridade de patch em campo |

## 2. Painel medido em 2026-11-29 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas autorais de `docs/` | **14** | `find wyd-docs/docs/sistemas/wyd-launcher -name '*.md' -not -path '*/gerado/*' \| grep -v '/proposta-' \| wc -l` |
| páginas totais em `docs/` | **15** | `find wyd-docs/docs/sistemas/wyd-launcher -name '*.md' \| wc -l` |
| páginas em `docs/planos/` | **2** | `find planejamento-0.1.0/wyd-launcher/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **6** | `find planejamento-0.1.0/wyd-launcher/docs/roadmap -name '*.md' \| wc -l` |
| arquivos `.rs` em `crates/wyd-launcher/src` | **5** | `find crates/wyd-launcher/src -name '*.rs' \| wc -l` |
| arquivos `.rs` em `crates/wyd-launcher/tests/` | **10** (2026-12-04) | `find crates/wyd-launcher/tests -name '*.rs' \| wc -l` |
| testes `#[test]` nos alvos | ver `ajustes-devops.md` §5.6 | `grep -rho '#\[test\]' crates/wyd-launcher/tests \| wc -l` |
| testes `#[test]` em `src/` | ver `ajustes-devops.md` §5.6 | `grep -rho '#\[test\]' crates/wyd-launcher/src \| wc -l` |
| alvos `[[test]]` no `Cargo.toml` | **0** (descoberta automática) | `grep -c '\[\[test\]\]' crates/wyd-launcher/Cargo.toml` |

## 3. O que a métrica não mede

- **Atualizador:** desenhado em `LLCH-04`, sem código (`V`: nenhum módulo de update em `src/`).
- **Distribuição:** congelada por `LCLI-05` (`lacunas.md` — `planejamento-0.1.0/wyd-launcher/lacunas.md`).
- **Cobertura:** o job `coverage` aplica piso de 85% de linha; o valor medido é do CI, não desta página.

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página.
