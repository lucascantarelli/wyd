> Pergunta: "quanto do planejamento do `wyd-server` está escrito e o que existe do crate hoje?"
> Público: produto/gestão, arquitetura, `wyd-server` e quem acompanha o fechamento
> Dono: equipe do `wyd-server`
> Base: `docs/planos/plano-de-testes.md`; `docs/planos/esqueleto-de-ponta-a-ponta.md`; `lacunas.md`
> Revisado em: 2026-11-29; números remedidos em 2026-12-04

**Estado:** proposto (2026-11-29) — primeira escrita com número medido; o aceite é do dono.

# `wyd-server` — métrica do planejamento

Esta página mede o **planejamento e o esqueleto do crate**: páginas da árvore `docs/`, planos, roadmap,
módulos, rotas de saúde e testes. Não mede login, seleção, movimento nem carga.

## 1. O que mede e o que não mede

| Mede | Não mede |
|---|---|
| páginas de `docs/` e por pasta | fluxo de fio implementado |
| módulos `.rs`, rotas de saúde e alvos de teste | cobertura de linha |
| estado das lacunas do sistema | latência, jogadores e carga |

## 2. Painel medido em 2026-12-15 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas autorais de `docs/` | **15** | `find wyd-docs/docs/sistemas/wyd-server -name '*.md' -not -path '*/gerado/*' \| grep -v '/proposta-' \| wc -l` |
| páginas totais em `docs/` | **16** | `find wyd-docs/docs/sistemas/wyd-server -name '*.md' \| wc -l` |
| páginas em `docs/planos/` | **3** | `find planejamento-0.1.0/wyd-server/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **0** — as 6 saíram em 2026-12-14 (`o corte documental` §8.15) | — |
| arquivos `.rs` em `crates/wyd-server/src` | **32** | `find crates/wyd-server/src -name '*.rs' \| wc -l` |
| funções públicas | **74** | `grep -rho 'pub fn ' crates/wyd-server/src \| wc -l` |
| alvos `[[test]]` no `Cargo.toml` | **0** | `grep -c '\[\[test\]\]' crates/wyd-server/Cargo.toml` |
| arquivos em `crates/wyd-server/tests/` | **14** | `find crates/wyd-server/tests -type f \| wc -l` |
| blocos `#[test]`/`#[tokio::test]` em `src/` | **64** | `grep -rn '#\[test\]\|#\[tokio::test\]' crates/wyd-server/src \| wc -l` |

Existem o binário de composição e `/health` + `/ready` em `src/health/mod.rs`, `POST /internal/v1/control`,
`wyd-capture-endpoint`, `wyd-peer-a1`, a sonda UDP, o harness de composição e o login CPSock real
(`_MSG_AccountLogin` → `0x011C`/`0x010A`, `login/mod.rs`, `V` 2026-12-15). O listener de jogo ainda
não tem conversa de jogo; o processo sobe com `modo=eprod-passo0`.

## 3. O que a métrica não mede

- **Seleção, personagem, movimento e conversa de jogo:** sem implementação; o login CPSock já atende
  `_MSG_AccountLogin`, e a porta de jogo aceita TCP e fecha sem resposta (`V`, 2026-12-15). O roteiro
  continua em [`esqueleto-de-ponta-a-ponta.md`](esqueleto-de-ponta-a-ponta.md) §7.
- **`ECAP` e peer A1:** existem como harness de captura; a CLI `wyd-captura` foi restaurada em
  `wyd-client/tools/` (2026-12-15); a captura real não foi executada e `LPRT-03`/`LPRT-06` seguem
  bloqueadas como prova.
- **Cobertura:** medida no lote do PR #335 (2026-12-04, 87,52 % com `bin`/`main` ignorados); não há piso
  bloqueante próprio deste crate.

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página.
