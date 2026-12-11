> Pergunta: "o que o `wyd-protocol` é hoje, o que está decidido sobre o fio e o que ainda falta provar?"
> Público: Desenvolvedor novo, QA e pesquisa do cliente
> Dono: equipe do wyd-protocol
> Base: `crates/wyd-protocol/` (medido em 2026-12-04); `wyd-protocol-0.1.0.md` §1; `lacunas.md` §1
> Revisado em: 2026-12-04

**Estado:** proposto (2026-11-19); **codec, wire e payloads implementados em 2026-12-04** (`V`, 24
arquivos `.rs`, 35 funções públicas, 3 alvos e testes). **2 lacunas seguem bloqueadas como prova**
(`LPRT-03`/`LPRT-06`).

O `wyd-protocol` é o crate que transforma bytes do CPSock em tipos e tipos em bytes: `HEADER`, enquadramento
por `Size`, ofuscação por `pKeyWord`, checksum e catálogo de `Type`. Ele não abre socket, não guarda sessão
e não decide regra de jogo — a reação a um frame inválido é de `wyd-net`, e a semântica do campo é de
`wyd-core`.

O layout do fio é imposto pelo **cliente 7662**, binário externo e proprietário. Por isso a documentação
separa o que foi **decidido** do que foi **provado**: decisão do dono não é prova de byte, e afirmação de
offset, largura ou terminador sem golden continua `H`, com o `LPRT-nn` que a fecha.

## 1. O que existe hoje (`V`, 2026-12-04)

| Medida | Valor | Como foi medido |
|---|---:|---|
| Páginas de documentação (site + planejamento) | 25 | `find wyd-docs/docs/sistemas/wyd-protocol planejamento-0.1.0/wyd-protocol/docs -name '*.md'` |
| Páginas com cabeçalho de 5 campos | 25 | `grep -rl '^> Pergunta:'` nas duas árvores |
| Arquivos versionados no crate (sem `target/`) | 36 | `find crates/wyd-protocol -type f -not -path '*/target/*'` |
| Arquivos `.rs` em `src/` | 24 | `find crates/wyd-protocol/src -name '*.rs'` |
| Funções públicas | 35 | `grep -rho 'pub fn ' crates/wyd-protocol/src \| wc -l` |
| Alvos de teste `[[test]]` | 3 | `golden_pacotes`, `integracao_roundtrip`, `hardening_codec` |
| Testes verdes | ver `ajustes-devops.md` §5.6 | lib, golden, hardening e integração |
| Opcodes no catálogo | 198 | `Opcode::ALL.len()` |
| Layouts de payload portados | 23 | `ported_opcodes().count()` |
| Goldens de captura aceitos | 0 de 5 famílias | `goldens/catalogo.md` §1 |
| Requisitos propostos (`RF`/`RNF`) | 6 / 6 | `planejamento-0.1.0/wyd-protocol/docs/specs/requisitos.md` |
| Fatias de roadmap | 10 (`0.1.0`–`0.1.0`) | `planejamento-0.1.0/wyd-protocol/docs/roadmap/index.md` |
| Lacunas | 20: 18 fechadas, 2 bloqueadas como prova | `planejamento-0.1.0/wyd-protocol/lacunas.md` §1 |

## 2. Decidido × provado

As decisões que mais afetam o uso — build-alvo **7662** (`LPRT-09`, 2026-11-23), checksum estrito,
leitura explícita sem `unsafe` e payload tipado — estão detalhadas, com data e ID, no
[contrato do codec](referencia/contrato-do-codec.md) §3.

O código já executa o pipeline e cobre 23 layouts com testes sintéticos: `FrameBuffer` preserva a
fronteira de frames, `split_frame_exact`/`inspect_exact` recusam bytes excedentes, `Header::decode_checked`
e `WirePayload::decode_checked` validam tamanho e opcode, e `ErrorClass` separa erro recuperável de fatal.
Isso **não** é prova de captura: offsets e ordem do `HEADER`, origem da `KeyWord`, campos e largura de
payload e encoding/terminador continuam `H`, dependentes de `LPRT-03` e `LPRT-06` e de golden por família.
O [catálogo](goldens/catalogo.md) é o dono do que já foi provado — hoje, nada.

## 3. Como ler

| Se você quer… | Leia |
|---|---|
| a regra de leitura de qualquer página de fio | [Como ler uma página de fio](convencoes.md) |
| o contrato do codec: tipos, erros, limites e o que falta provar | [Contrato do codec](referencia/contrato-do-codec.md) |
| rodar o crate, capturar golden e provar uma família | [Guia de uso e teste](guia/uso-e-teste.md) |
| as unidades de código e os invariantes de cada uma | [Componentes](arquitetura/componentes.md) |
| o que já foi provado por byte | [Catálogo de goldens](goldens/catalogo.md) |
| como produzir a prova | [Como capturar](goldens/como-capturar.md) |
| a decisão de build-alvo | [ADR-PRT-0001](arquitetura/adr/adr-prt-0001-build-alvo-7662.md) |

## 4. Planejamento (fora do site)

O plano diretor é `planejamento-0.1.0/wyd-protocol/wyd-protocol-0.1.0.md`; requisitos em
`planejamento-0.1.0/wyd-protocol/docs/specs/requisitos.md`; plano de testes em
`planejamento-0.1.0/wyd-protocol/docs/planos/plano-de-testes.md`; métrica em
`planejamento-0.1.0/wyd-protocol/docs/planos/metricas.md`; roadmap em
`planejamento-0.1.0/wyd-protocol/docs/roadmap/index.md`; lacunas em
`planejamento-0.1.0/wyd-protocol/lacunas.md`.

## 5. Mapa de páginas

### arquitetura

- [Componentes](arquitetura/componentes.md)

### arquitetura/adr

- [ADRs — `wyd-protocol`](arquitetura/adr/index.md)
- [ADR-PRT-0001 — Build-alvo 7662](arquitetura/adr/adr-prt-0001-build-alvo-7662.md)

### goldens

- [Catálogo de goldens](goldens/catalogo.md)
- [Como capturar](goldens/como-capturar.md)

### referencia

- [Contrato do codec](referencia/contrato-do-codec.md)

### guia

- [Guia de uso e teste](guia/uso-e-teste.md)

### raiz

- [Como ler uma página de fio](convencoes.md)
