> Pergunta: "quanto do planejamento do `wyd-net` está escrito e o que existe do crate hoje?"
> Público: produto/gestão, arquitetura, `wyd-net` e quem acompanha o fechamento
> Dono: equipe do `wyd-net`
> Base: `docs/planos/plano-de-testes.md`; `lacunas.md`
> Revisado em: 2026-11-29; números remedidos em 2026-12-04

**Estado:** proposto (2026-11-29) — primeira escrita com número medido; o aceite é do dono.

# `wyd-net` — métrica do planejamento

Esta página mede o **planejamento e o esqueleto do crate**: páginas da árvore `docs/`, planos, roadmap,
módulos e testes. Não mede transporte, sessão nem limites.

## 1. O que mede e o que não mede

| Mede | Não mede |
|---|---|
| páginas de `docs/` e por pasta | transporte e sessão implementados |
| módulos `.rs` e alvos de teste | limite e timeout (`LNET-01`) |
| estado das lacunas do sistema | conexões, bytes e P99 |

## 2. Painel medido em 2026-11-30 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas autorais (site + planejamento) | **16** | `find wyd-docs/docs/sistemas/wyd-net planejamento-0.1.0/wyd-net/docs -name '*.md' \| grep -v '/proposta-' \| wc -l` |
| páginas totais (site + planejamento) | **17** | `find wyd-docs/docs/sistemas/wyd-net planejamento-0.1.0/wyd-net/docs -name '*.md' \| wc -l` |
| páginas em `docs/planos/` | **2** | `find planejamento-0.1.0/wyd-net/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **7** | `find planejamento-0.1.0/wyd-net/docs/roadmap -name '*.md' \| wc -l` |
| arquivos `.rs` em `crates/wyd-net/src` | **11** | `find crates/wyd-net/src -name '*.rs' \| wc -l` |
| funções públicas de domínio | **41** | `grep -rho 'pub fn ' crates/wyd-net/src \| wc -l` |
| alvos `[[test]]` no `Cargo.toml` | **0** | `grep -c '\[\[test\]\]' crates/wyd-net/Cargo.toml` |
| arquivos em `crates/wyd-net/tests/` | **2** | `find crates/wyd-net/tests -type f \| wc -l` |
| blocos `#[test]`/`#[tokio::test]` em `src/` | **19** | `grep -rn '#\[test\]\|#\[tokio::test\]' crates/wyd-net/src \| wc -l` |

## 3. O que a métrica não mede

- **Transporte, sessão e backpressure:** implementados e provados pelos alvos `integracao` e `carga`
  (2 arquivos) e por 19 blocos inline (`V`, 2026-12-04); nenhum deles usa o fio real do cliente.
- **Limites:** `LNET-01` segue bloqueada como medição de fio
  (`lacunas.md` — `planejamento-0.1.0/wyd-net/lacunas.md`).
- **Cobertura:** medida no lote do PR #335 (2026-12-04); não há piso bloqueante próprio deste crate.

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página.
