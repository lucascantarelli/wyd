> Pergunta: "quanto do planejamento do `wyd-protocol` está escrito e o que existe do crate hoje?"
> Público: produto/gestão, arquitetura, `wyd-protocol` e quem acompanha o fechamento
> Dono: equipe do `wyd-protocol`
> Base: `docs/planos/plano-de-testes.md`; `lacunas.md`; `wyd-protocol-0.1.0.md` §4
> Revisado em: 2026-12-04

**Estado:** proposto (2026-11-29); números remedidos em 2026-12-04 (`V`). O aceite é do dono.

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

## 2. Painel medido em 2026-12-04 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas publicadas em `wyd-docs/docs/sistemas/wyd-protocol` | **9** | `find wyd-docs/docs/sistemas/wyd-protocol -name '*.md' \| wc -l` |
| páginas em `planejamento-0.1.0/wyd-protocol/docs` | **16** | `find planejamento-0.1.0/wyd-protocol/docs -name '*.md' \| wc -l` |
| total de páginas de documentação do sistema | **25** | soma das duas linhas anteriores |
| páginas com cabeçalho de 5 campos | **25** | `grep -rl '^> Pergunta:'` nas duas árvores |
| páginas em `docs/planos/` | **2** | `find planejamento-0.1.0/wyd-protocol/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **12** | `find planejamento-0.1.0/wyd-protocol/docs/roadmap -name '*.md' \| wc -l` |
| arquivos `.rs` em `crates/wyd-protocol/src` | **24** | `find crates/wyd-protocol/src -name '*.rs' \| wc -l` |
| funções públicas no crate | **35** | `grep -rho 'pub fn ' crates/wyd-protocol/src \| wc -l` |
| alvos `[[test]]` no `Cargo.toml` | **3** | `grep -c '\[\[test\]\]' crates/wyd-protocol/Cargo.toml` |
| arquivos `.rs` em `crates/wyd-protocol/tests/` | **4** | `find crates/wyd-protocol/tests -name '*.rs' \| wc -l` |
| testes verdes no crate | ver `ajustes-devops.md` §5.6 | `cargo test --manifest-path crates/wyd-protocol/Cargo.toml --locked` |
| opcodes no catálogo gerado | **198** | `Opcode::ALL.len()` em teste de lib |
| layouts de payload portados | **23** | `ported_opcodes().count()` em teste de hardening |

Os testes são de lib, 10 de `golden_pacotes`, 8 de `hardening_codec` e 4 de
`integracao_roundtrip`. Os 10 “golden” usam fixtures **sintéticas** versionadas em
`tests/fixtures/cliente/`; não são golden de captura e não provam o handshake.

## 3. O que a métrica não mede

- **Handshake e prova de byte:** o codec executa o pipeline e os 23 layouts passam por roundtrip
  sintético, mas `LPRT-03` e `LPRT-06` seguem **bloqueadas como prova** de captura
  (`lacunas.md` §2).
- **Golden de captura:** o catálogo continua com 0 de 5 famílias provadas por byte de cliente
  (`goldens/catalogo.md` §1).
- **Cobertura:** nenhum job mede cobertura deste crate.
- **Gerador:** `tools/protocol/gen-protocol.mjs` existe apenas em `deprecated/` e não está
  versionado nesta árvore; a tabela de 198 opcodes está congelada no crate.

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página; o dono é
`planejamento-0.1.0/wyd-docs/wyd-docs-0.1.0.md` §9.1.
