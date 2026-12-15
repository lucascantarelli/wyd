> Pergunta: "quanto do planejamento do `wyd-launcher` está escrito e o que existe do crate hoje?"
> Público: produto/gestão, arquitetura, `wyd-launcher` e quem acompanha o fechamento
> Dono: equipe do `wyd-launcher`
> Base: `docs/planos/plano-de-testes.md`; `lacunas.md`
> Revisado em: 2026-12-15; números remedidos em 2026-12-15

**Estado:** aceito (2026-12-15) — a fase `L0` foi executada; o painel abaixo foi remedido na mesma data.

# `wyd-launcher` — métrica do planejamento

Esta página mede o **planejamento e o crate**: páginas da árvore `docs/`, planos, módulos,
arquivos de teste e testes. Não mede distribuição nem atualização automática.

## 1. O que mede e o que não mede

| Mede | Não mede |
|---|---|
| páginas de `docs/` e por pasta | updater e distribuição |
| módulos `.rs` e arquivos de teste | cobertura de linha (piso no CI) |
| estado das lacunas do sistema | integridade de patch em campo |

## 2. Painel medido em 2026-12-15 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas em `wyd-docs/docs/sistemas/wyd-launcher` | **6** | `find wyd-docs/docs/sistemas/wyd-launcher -name '*.md' \| wc -l` |
| páginas em `planejamento-0.1.0/wyd-launcher/docs` | **9** | `find planejamento-0.1.0/wyd-launcher/docs -name '*.md' \| wc -l` |
| total de páginas de documentação do sistema | **15** | soma das duas linhas anteriores |
| páginas em `docs/planos/` | **4** | `find planejamento-0.1.0/wyd-launcher/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **0** — as 6 saíram em 2026-12-14 (`o corte documental` §8.17) | — |
| arquivos `.rs` em `crates/wyd-launcher/src` | **12** (inclui `bin/wyd-manifest-sign.rs`) | `find crates/wyd-launcher/src -name '*.rs' \| wc -l` |
| arquivos `.rs` em `crates/wyd-launcher/tests/` | **14** (`V`, 2026-12-15) | `find crates/wyd-launcher/tests -name '*.rs' \| wc -l` |
| testes `#[test]` em `src/` | **67** | `grep -rc '#\[test\]' crates/wyd-launcher/src` |
| testes `#[test]` em `tests/` | **56** | `grep -rc '#\[test\]' crates/wyd-launcher/tests` |
| total de testes `#[test]` | **123** | soma das duas linhas anteriores |
| alvos `[[test]]` no `Cargo.toml` | **0** (descoberta automática) | `grep -c '\[\[test\]\]' crates/wyd-launcher/Cargo.toml` |

## 3. O que a métrica não mede

- **Atualizador:** desenhado em `LLCH-04`, sem código (`V`: nenhum módulo de update em `src/`).
- **Distribuição:** congelada por `LCLI-05` (`lacunas.md` — `planejamento-0.1.0/wyd-launcher/lacunas.md`).
- **Fixture binária de `Config.bin`:** não há `.bin` versionado em `tests/fixtures`; a tabela de campos cita o valor medido do cliente 7662 e testes sintéticos (`H` para fixture versionada).
- **Cobertura:** o job `coverage` aplica piso de 85% de linha; o valor medido é do CI, não desta página.

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página.
