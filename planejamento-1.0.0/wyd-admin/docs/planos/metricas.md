> Pergunta: "quanto do planejamento do `wyd-admin` está escrito e o que existe do crate hoje?"
> Público: produto/gestão, arquitetura, `wyd-admin` e quem acompanha o fechamento
> Dono: equipe do `wyd-admin`
> Base: `docs/planos/plano-de-testes.md`; `docs/arquitetura/componentes.md`; `lacunas.md`
> Revisado em: 2026-11-29

**Estado:** proposto (2026-11-29) — primeira escrita com número medido; o aceite é do dono.

# `wyd-admin` — métrica do planejamento

Esta página mede o **planejamento e o esqueleto do crate**: páginas da árvore `docs/`, planos, roadmap,
módulos e testes. Não mede rotas implementadas nem operação.

## 1. O que mede e o que não mede

| Mede | Não mede |
|---|---|
| páginas de `docs/` e por pasta | rotas de C4 implementadas |
| módulos `.rs` e alvos de teste | cobertura de linha |
| estado das lacunas do sistema | tráfego de staff e latência |

## 2. Painel medido em 2026-11-29 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas autorais de `docs/` | **23** | `find wyd-docs/docs/sistemas/wyd-admin -name '*.md' -not -path '*/gerado/*' \| grep -v '/proposta-' \| wc -l` |
| páginas totais em `docs/` | **23** | `find wyd-docs/docs/sistemas/wyd-admin -name '*.md' \| wc -l` |
| páginas em `docs/planos/` | **2** | `find planejamento-1.0.0/wyd-admin/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **12** | `find planejamento-1.0.0/wyd-admin/docs/roadmap -name '*.md' \| wc -l` |
| arquivos `.rs` em `crates/wyd-admin/src` | **8** | `find crates/wyd-admin/src -name '*.rs' \| wc -l` |
| alvos `[[test]]` no `Cargo.toml` | **0** | `grep -c '\[\[test\]\]' crates/wyd-admin/Cargo.toml` |
| arquivos em `crates/wyd-admin/tests/` | **0** | `find crates/wyd-admin/tests -type f \| wc -l` |

O crate existe como esqueleto com `/health` e `/ready` em `src/http/mod.rs` (`V`); as 14 rotas de C4 e
a custódia não estão implementadas.

## 3. O que a métrica não mede

- **Rotas, idempotência e papéis:** planejados e sem alvo de teste
  ([`plano-de-testes.md`](plano-de-testes.md)).
- **Cobertura:** o job `esqueleto` do CI roda fmt/clippy/teste, mas nenhum job mede cobertura deste
  crate.
- **Decisão de MFA:** `A20` decidida; implementação pendente.

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página.
