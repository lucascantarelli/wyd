> Pergunta: "quanto do planejamento do `wyd-protocol` está escrito e o que existe do crate hoje?"
> Público: produto/gestão, arquitetura, `wyd-protocol` e quem acompanha o fechamento
> Dono: equipe do `wyd-protocol`
> Base: `docs/planos/plano-de-testes.md`; `lacunas.md`; `wyd-protocol-1.0.0.md` §4
> Revisado em: 2026-11-29

**Estado:** proposto (2026-11-29) — primeira escrita com número medido; o aceite é do dono.

# `wyd-protocol` — métrica do planejamento

Esta página mede o **planejamento e o esqueleto do crate**: páginas da árvore `docs/`, planos, roadmap,
módulos e testes. Não mede handshake provado nem golden.

## 1. O que mede e o que não mede

| Mede | Não mede |
|---|---|
| páginas de `docs/` e por pasta | codec e handshake implementados |
| módulos `.rs` e alvos de teste | roundtrip provado, bytes dourados |
| estado das lacunas do sistema | cobertura de linha |

## 2. Painel medido em 2026-11-30 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas autorais de `docs/` | **24** | `find wyd-docs/docs/sistemas/wyd-protocol -name '*.md' -not -path '*/gerado/*' \| grep -v '/proposta-' \| wc -l` |
| páginas totais em `docs/` | **25** | `find wyd-docs/docs/sistemas/wyd-protocol -name '*.md' \| wc -l` |
| páginas em `docs/planos/` | **2** | `find planejamento-1.0.0/wyd-protocol/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **12** | `find planejamento-1.0.0/wyd-protocol/docs/roadmap -name '*.md' \| wc -l` |
| arquivos `.rs` em `crates/wyd-protocol/src` | **6** | `find crates/wyd-protocol/src -name '*.rs' \| wc -l` |
| funções públicas de domínio | **0** | `grep -rho 'pub fn ' crates/wyd-protocol/src \| wc -l` |
| alvos `[[test]]` no `Cargo.toml` | **0** | `grep -c '\[\[test\]\]' crates/wyd-protocol/Cargo.toml` |
| arquivos em `crates/wyd-protocol/tests/` | **0** | `find crates/wyd-protocol/tests -type f \| wc -l` |

## 3. O que a métrica não mede

- **Codec, handshake e goldens:** sem implementação e sem alvo
  ([`plano-de-testes.md`](plano-de-testes.md)).
- **Prova de byte:** depende de captura; `LPRT-03` e `LPRT-06` seguem bloqueadas como prova
  (`lacunas.md` — `planejamento-1.0.0/wyd-protocol/lacunas.md`).
- **Cobertura:** nenhum job mede cobertura deste crate.

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página.
