> Pergunta: "quanto do planejamento do `wyd-protocol` está escrito e o que existe do crate hoje?"
> Público: produto/gestão, arquitetura, `wyd-protocol` e quem acompanha o fechamento
> Dono: equipe do `wyd-protocol`
> Base: `docs/planos/plano-de-testes.md`; `lacunas.md`; `wyd-protocol-0.1.0.md` §4
> Revisado em: 2026-12-16

**Estado:** aceito (2026-12-15); números remedidos em 2026-12-16 (`V`) após a seleção/entrada em cena. As fases `P0`, `P1` e `P2` foram executadas.

# `wyd-protocol` — métrica do planejamento

Esta página mede o **planejamento e o código do crate**: páginas da árvore de documentação, planos,
roadmap, módulos, alvos e testes. Não mede handshake provado nem golden de captura.

## 1. O que mede e o que não mede

| Mede | Não mede |
|---|---|
| páginas do site e do planejamento, com cabeçalho | handshake provado por captura |
| módulos `.rs`, funções públicas e alvos de teste | bytes dourados com origem de cliente |
| estado das lacunas do sistema | cobertura de linha |
| quantidade de layouts portados e de testes verdes | compatibilidade com o cliente 7662 além do que o teste sintético cobre |

## 2. Painel medido em 2026-12-16 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas publicadas em `wyd-docs/docs/sistemas/wyd-protocol` | **9** | `find wyd-docs/docs/sistemas/wyd-protocol -name '*.md' \| wc -l` |
| páginas em `planejamento-0.1.0/wyd-protocol/docs` | **5** | `find planejamento-0.1.0/wyd-protocol/docs -name '*.md' \| wc -l` |
| total de páginas de documentação do sistema | **14** | soma das duas linhas anteriores |
| páginas em `docs/planos/` | **3** | `find planejamento-0.1.0/wyd-protocol/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **0** — as 12 saíram em 2026-12-14 (`o corte documental` §8.18) | — |
| arquivos `.rs` em `crates/wyd-protocol/src` | **35** | `find crates/wyd-protocol/src -name '*.rs' \| wc -l` |
| linhas em `crates/wyd-protocol/src` | **5623** | `find crates/wyd-protocol/src -name '*.rs' -print0 \| xargs -0 wc -l \| tail -1` |
| funções públicas no crate | **44** | `grep -rho 'pub fn ' crates/wyd-protocol/src \| wc -l` |
| alvos de teste de integração | **2** | `tests/contrato.rs` e `tests/integracao.rs` (alvos descobertos pelo Cargo) |
| arquivos `.rs` em `crates/wyd-protocol/tests/` | **6** | `find crates/wyd-protocol/tests -name '*.rs' \| wc -l` |
| testes no crate | **88** | `cargo test -p wyd-protocol -- --list` (`V`, 2026-12-16) |
| opcodes no catálogo gerado | **198** | `Opcode::ALL.len()` em teste de lib |
| layouts de payload portados | **26** | `ported_opcodes().count()` no contrato de limites |

Os 88 testes incluem 64 de lib, 10 de `pacotes`, 10 de `limites` e 4 de `roundtrip`. Os 10 “golden” usam fixtures **sintéticas** versionadas em
`tests/fixtures/cliente/`; não são golden de captura e não provam o handshake. `character_login.json`
cobre 20 B e o teste de contrato de limites cobre os 26 layouts, inclusive `CharacterLoginFail`
header-only (12 B). A matriz `P0` está em
`wyd-docs/docs/sistemas/wyd-protocol/arquitetura/componentes.md`.

## 3. O que a métrica não mede

- **Handshake e prova de byte:** o codec executa o pipeline e os 26 layouts passam por roundtrip
  sintético; `LPRT-03` e `LPRT-06` fecharam em 2026-12-16 como **decisão de escopo/registro**
  (`lacunas.md` §2), com a seleção/entrada em cena implementada e provada no e2e do `wyd-server`.
  A **captura real do `WYD.exe`** segue como evidência operacional pendente.
- **Golden de captura:** o catálogo continua com 0 de 5 famílias provadas por byte de cliente
  (`goldens/catalogo.md` §1).
- **Cobertura:** nenhum job mede cobertura deste crate.
- **Gerador:** `tools/protocol/gen-protocol.mjs` existe apenas em `referência do jogo` e não está
  versionado nesta árvore; a tabela de 198 opcodes está congelada no crate.

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página; o dono é
`planejamento-0.1.0/GAP_INVENTORY.md`.
