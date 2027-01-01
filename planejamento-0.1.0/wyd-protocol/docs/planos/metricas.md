> Pergunta: "quanto do planejamento do `wyd-protocol` está escrito e o que existe do crate hoje?"
> Público: produto/gestão, arquitetura, `wyd-protocol` e quem acompanha o fechamento
> Dono: equipe do `wyd-protocol`
> Base: `docs/planos/plano-de-testes.md`; `lacunas.md`; `wyd-protocol-0.1.0.md` §4
> Revisado em: 2026-12-18

**Estado:** aceito (2026-12-15); números remedidos em 2026-12-18 (`V`) após a `P3` (codec e payloads em português, incluindo o rename `error.rs` → `erro.rs`), a `P4` (`gerado/` isolado), a `P5` (propriedade e guardas) e o gerador versionado `LPRT-16`. As fases `P0`–`P5` foram executadas e o plano está concluído; o gerador próprio tem comando, entrada versionada e teste de diff, e a paridade real em golden depende apenas da captura A1, sem dados inventados.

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

## 2. Painel medido em 2026-12-18 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas publicadas em `wyd-docs/docs/sistemas/wyd-protocol` | **9** | `find wyd-docs/docs/sistemas/wyd-protocol -name '*.md' \| wc -l` |
| páginas em `planejamento-0.1.0/wyd-protocol/docs` | **5** | `find planejamento-0.1.0/wyd-protocol/docs -name '*.md' \| wc -l` |
| total de páginas de documentação do sistema | **14** | soma das duas linhas anteriores |
| páginas em `docs/planos/` | **3** | `find planejamento-0.1.0/wyd-protocol/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **0** — as 12 saíram em 2026-12-14 (`o corte documental` §8.18) | — |
| arquivos `.rs` em `crates/wyd-protocol/src` | **40** (37 da biblioteca e 3 do comando `wyd-protocol-gerar`) | `find crates/wyd-protocol/src -name '*.rs' \| wc -l` |
| linhas em `crates/wyd-protocol/src` | **6440** | `find crates/wyd-protocol/src -name '*.rs' -print0 \| xargs -0 wc -l \| tail -1` |
| funções públicas no crate | **49** | `grep -rho 'pub fn ' crates/wyd-protocol/src \| wc -l` |
| alvos de teste de integração | **3** | `tests/contrato.rs`, `tests/integracao.rs` e `tests/propriedade.rs` (alvos descobertos pelo Cargo) |
| arquivos `.rs` em `crates/wyd-protocol/tests/` | **10** | `find crates/wyd-protocol/tests -name '*.rs' \| wc -l` |
| testes no crate | **111** | `cargo test -p wyd-protocol -- --list` (`V`, 2026-12-18) |
| entrada versionada do gerador | **2** | `entrada/7662/opcodes.tsv` (198 opcodes) e `entrada/7662/palavras.txt` (512 bytes) |
| opcodes no catálogo gerado | **198** | `Opcode::ALL.len()` em teste de lib |
| layouts de payload portados | **28** | `ported_opcodes().count()` no contrato de limites |

Os 111 testes incluem 68 de lib, 11 de `pacotes`, 10 de `limites`, 5 de `gerado`, 8 de `guardas`, 6 de `roundtrip` e 3 de `propriedade`; a guarda `modulo_de_erro_usa_nome_em_portugues` fecha o rename `error.rs` → `erro.rs` em 2026-12-18. A `P3` adicionou `modulos_em_portugues_preservam_os_bytes_das_fixtures` ao contrato para provar que a migração de codec/payloads manteve os bytes das fixtures sintéticas; a `P4` adicionou o contrato `gerado` (digest FNV-1a e isolamento das tabelas) e `tabelas_geradas_em_gerado_alimentam_o_fio` no roundtrip; a `P5` adicionou `tests/propriedade.rs` e `tests/qualidade/guardas.rs` (IO/dependências em `src/` e teto de 300 com `src/gerado/` dispensado) e manteve o roundtrip dos 28 layouts; o gerador versionado `LPRT-16` acrescentou dois testes de diff em `tests/contrato/gerado.rs` e um teste de dispensa restrita da pureza em `tests/qualidade/guardas.rs`. Os “golden” usam fixtures **sintéticas** versionadas em
`tests/fixtures/cliente/`; não são golden de captura e não provam o handshake. `character_login.json`
cobre 20 B e o teste de contrato de limites cobre os 28 layouts, inclusive `CharacterLoginFail`
header-only (12 B). A matriz `P0` está em
`wyd-docs/docs/sistemas/wyd-protocol/arquitetura/componentes.md`.

## 3. O que a métrica não mede

- **Handshake e prova de byte:** o codec executa o pipeline e os 28 layouts passam por roundtrip
  sintético; `LPRT-03` e `LPRT-06` fecharam em 2026-12-16 como **decisão de escopo/registro**
  (`lacunas.md` §2), com a seleção/entrada em cena implementada e provada no e2e do `wyd-server`.
  As **capturas reais do `WYD.exe`** foram executadas em 2026-12-20/21 (34 sessões com bruto, 6
  completas, 0 aceitas), mas a aceitação segue pendente de segunda leitura independente e anonimização
  (`registro-do-cliente.md` §7.3).
- **Golden de captura:** o catálogo continua com 0 de 5 famílias provadas por byte de cliente
  (`goldens/catalogo.md` §1), apesar das capturas reais de 2026-12-20/21 (nenhuma aceita).
- **Cobertura:** nenhum job mede cobertura deste crate; medição local em 2026-12-18 com `cargo llvm-cov -p wyd-protocol --all-targets --ignore-filename-regex 'gerado' --summary-only --fail-under-lines 85` = **96,57% de linhas / 95,95% de regiões / 94,31% de funções** (2533 linhas, 87 perdidas; 3481 regiões, 141 perdidas), acima do piso de 85%.
- **Gerador:** o comando Rust `wyd-protocol-gerar` (`src/bin/gerar/`) lê a entrada versionada de
  `entrada/7662/` (`opcodes.tsv` e `palavras.txt`, versão 7662), gera `src/gerado/` de forma
  determinística e tem `--verificar` para diff; a guarda de pureza dispensa apenas `src/bin/gerar/` e
  o teto de 300 continua valendo para o comando. O gerador histórico
  (`deprecated/tools/protocol/gen-protocol.mjs`) ficou fora da árvore. `tests/contrato/gerado.rs`
  executa o diff, fixa o digest FNV-1a e recusa mudança de bytes sem atualização declarada; a
  cobertura usa `--ignore-filename-regex 'gerado'`.
- **P5 e insumos externos:** a `P5` verificou propriedade/fuzz de tamanho e guardas de IO/dependências
  e de 300 linhas; a paridade com o cliente 7662 e a promoção de goldens dependem da aceitação da
  captura A1 (0 de 5 famílias aceitas; segunda leitura independente e anonimização pendentes), sem dados
  inventados.

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página; o dono é
`planejamento-0.1.0/GAP_INVENTORY.md`.
