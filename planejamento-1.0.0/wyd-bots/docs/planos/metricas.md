> Pergunta: "quanto do planejamento do `wyd-bots` está escrito e o que existe do crate hoje?"
> Público: produto/gestão, arquitetura, `wyd-bots` e quem acompanha o fechamento
> Dono: equipe do `wyd-bots`
> Base: `docs/planos/plano-de-testes.md`; `lacunas.md`
> Revisado em: 2026-11-29

**Estado:** proposto (2026-11-29) — primeira escrita com número medido; o aceite é do dono.

# `wyd-bots` — métrica do planejamento

Esta página mede o **planejamento e o esqueleto do crate**: páginas da árvore `docs/`, planos, roadmap,
módulos e testes. Não mede carga nem cenário executado.

## 1. O que mede e o que não mede

| Mede | Não mede |
|---|---|
| páginas de `docs/` e por pasta | cenários e bots implementados |
| módulos `.rs` e alvos de teste | limiar de carga (`LBOT-03`) |
| estado das lacunas do sistema | conexões, latência e P99 |

## 2. Painel medido em 2026-11-29 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas autorais de `docs/` | **14** | `find wyd-docs/docs/sistemas/wyd-bots -name '*.md' -not -path '*/gerado/*' \| grep -v '/proposta-' \| wc -l` |
| páginas totais em `docs/` | **15** | `find wyd-docs/docs/sistemas/wyd-bots -name '*.md' \| wc -l` |
| páginas em `docs/planos/` | **2** | `find planejamento-1.0.0/wyd-bots/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **6** | `find planejamento-1.0.0/wyd-bots/docs/roadmap -name '*.md' \| wc -l` |
| arquivos `.rs` em `crates/wyd-bots/src` | **8** | `find crates/wyd-bots/src -name '*.rs' \| wc -l` |
| funções públicas de domínio | **0** | `grep -rho 'pub fn ' crates/wyd-bots/src \| wc -l` |
| alvos `[[test]]` no `Cargo.toml` | **0** | `grep -c '\[\[test\]\]' crates/wyd-bots/Cargo.toml` |
| arquivos em `crates/wyd-bots/tests/` | **0** | `find crates/wyd-bots/tests -type f \| wc -l` |

## 3. O que a métrica não mede

- **Cenários, runner e relatório:** sem implementação e sem alvo
  ([`plano-de-testes.md`](plano-de-testes.md)).
- **Limiar de carga:** `LBOT-03` segue bloqueada como medição
  (`lacunas.md` — `planejamento-1.0.0/wyd-bots/lacunas.md`).
- **Cobertura:** nenhum job mede cobertura deste crate.

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página.
