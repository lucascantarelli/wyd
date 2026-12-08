> Pergunta: "quanto do planejamento do `wyd-client` está escrito e o que existe da árvore local hoje?"
> Público: produto/gestão, arquitetura, `wyd-client` e quem acompanha o fechamento
> Dono: equipe do `wyd-client`
> Base: `docs/planos/plano-de-testes.md`; `lacunas.md`; `registro-do-cliente.md`
> Revisado em: 2026-11-29

**Estado:** proposto (2026-11-29) — primeira escrita com número medido; o aceite é do dono.

# `wyd-client` — métrica do planejamento

Esta página mede o **planejamento e o que existe do cliente**: páginas da árvore `docs/`, planos,
roadmap, arquivos versionados e a árvore local ignorada. Não mede captura, CLI nem distribuição.

## 1. O que mede e o que não mede

| Mede | não mede |
|---|---|
| páginas de `docs/` e por pasta | captura A1, `ECAP` e CLI |
| arquivos versionados e árvore local | integridade do binário além do hash registrado |
| estado das lacunas do sistema | direitos de redistribuição (`LCLI-05`) |

## 2. Painel medido em 2026-11-29 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas autorais de `docs/` | **20** | `find wyd-docs/docs/sistemas/wyd-client -name '*.md' -not -path '*/gerado/*' \| grep -v '/proposta-' \| wc -l` |
| páginas totais em `docs/` | **21** | `find wyd-docs/docs/sistemas/wyd-client -name '*.md' \| wc -l` |
| páginas em `docs/planos/` | **2** | `find planejamento-0.1.0/wyd-client/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **6** | `find planejamento-0.1.0/wyd-client/docs/roadmap -name '*.md' \| wc -l` |
| arquivos versionados de `wyd-client/` | **6** (`tools/`: `Cargo.toml`, 3 em `src/`, 1 em `tests/` e `.gitkeep`) | `git ls-files wyd-client \| wc -l` |
| arquivos na árvore local | **7147** | `find wyd-client/files -type f \| wc -l` |
| crate `crates/wyd-client` | **não existe** | `test -d crates/wyd-client` |

### 2.1 Recontagem de 2026-12-04 (`V`)

O painel de §2 é o retrato de 2026-11-29 e não foi reescrito. Desde então entraram
`roteiro-manual-de-captura-a1.md`, `programa-de-captura.md` e `guias-de-captura.md`; a linha de
`docs/planos/` passou de 2 para **5** páginas, medido com
`find planejamento-0.1.0/wyd-client/docs/planos -name '*.md' | wc -l`. As demais linhas de §2 não
foram remedidas nesta data.

## 3. O que a métrica não mede

- **Captura, `ECAP` e CLI:** ECAP e CLI implementados em 2026-12-03 (50 testes no `wyd-server`, 18 na CLI); a captura real do cliente 7662 e a segunda leitura continuam pendentes
  ([`plano-de-testes.md`](plano-de-testes.md)).
- **Direito de uso:** `LCLI-05` decide o escopo; presença de arquivo local não comprova direito
  (`lacunas.md` — `planejamento-0.1.0/wyd-client/lacunas.md`).
- **Site e censo editorial:** não são desta página.

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore.
