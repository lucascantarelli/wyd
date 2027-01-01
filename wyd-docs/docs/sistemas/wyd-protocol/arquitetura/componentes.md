> Pergunta: "quais unidades de código o `wyd-protocol` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-protocol`
> Dono: equipe do wyd-protocol

**Estado:** vigente (2026-12-18); `P0`–`P5` executados, plano de camadas concluído e gerador versionado `LPRT-16` entregue. Modelo, quadro, codec, payloads, erros, hardening, comando gerador e `gerado/` implementados (`V`: 40 `.rs` em `src/` — 37 da biblioteca e 3 do comando `wyd-protocol-gerar` —, 49 funções públicas, 4 alvos de teste, 11 arquivos `.rs` de teste e 124 testes: 80 lib, 27 contrato, 8 qualidade, 6 integração e 3 propriedade). O módulo de erro foi renomeado de `error.rs` para `erro.rs` em 2026-12-18, com `lib.rs` reexportando `erro::{ErrorClass, ProtocolError}` e a guarda de contrato `modulo_de_erro_usa_nome_em_portugues` reprovando a volta de `error.rs`. Os 35 layouts incluem os payloads de seleção/entrada em cena (`CNFAccountLogin`, `CNFCharacterLogin`, `CharacterLoginFail`) e de troca de canal (`MessageWhisper`, `DBCNFServerChange`); `P3` renomeou codec/payloads por assunto em português e preservou os bytes das fixtures sintéticas; `P4` isolou as tabelas em `src/gerado/` e fixou a integridade; `P5` adicionou `tests/propriedade.rs` e as guardas de IO/dependências e de 300 linhas; o gerador versionado (`LPRT-16`) lê `entrada/7662/` e tem teste de diff. `LPRT-03`/`LPRT-06` fecharam em 2026-12-16 como decisão de escopo/registro; as capturas reais do `WYD.exe` foram executadas e 29 sessões têm segunda leitura `concorda`; 21 frames anonimizados viraram goldens em `tests/golden/` (`goldens/catalogo.md` §1–§3: 3 de 5 famílias), sem dados inventados.

## `modelo`

- **Responsabilidade:** tipos de valor do fio — `HEADER` de 12 bytes, catálogo de opcodes e limites — sem IO e sem conhecer payload.
- **API:** `modelo::{cabecalho,limites,opcode}`; `Header { size, key_word, checksum, message_type, id, client_tick }`, `Header::decode`, `Header::encode`, `Header::frame_len`, `Header::decode_checked`; `Opcode::{wire, const_name, flows, from_wire, accepts}`, `Flow`, `Opcode::ALL` (198); `HEADER_SIZE`, `MIN_MESSAGE_SIZE`, `MAX_MESSAGE_SIZE`, `INITCODE`, `APP_VERSION`, `SKIPCHECKTICK`.
- **Invariantes:** `HEADER_SIZE = 12` congelado; `Size` em `[12, 8192]`; `repr(C)` conferido por offset; leitura explícita little-endian, sem `unsafe`.
- **Depende de:** `gerado/opcodes.rs` (tabela congelada) e nenhum módulo de payload ou de quadro.
- **Testes:** `modelo::cabecalho`, `modelo::opcode` na lib; limites em `limites` e `quadro::validacao`.
- **Risco de alteração:** alto — mudar offset ou valor de opcode quebra o fio inteiro.

## `quadro`

- **Responsabilidade:** ler, escrever e validar um quadro CPSock completo; a leitura de bytes fica separada da validação de contrato e o contrato comum de payload fica fora de `payload/mod.rs`.
- **API:** `quadro::{leitura,escrita,validacao}` (com `campos` interno); `split_frame`, `split_frame_exact`, `FrameBuffer::{new, with_capacity, extend, next_frame, buffered, is_empty, clear}`; `write_frame(&Header, &[u8], &mut [u8]) -> Result<usize, FrameError>`; `validate_size`, `ValidFrame { header, opcode }`, `inspect`, `inspect_exact`, `FrameError`; `WirePayload` (`OPCODE`, `WIRE_LEN`, `decode`, `encode_into`, `decode_checked`), `WireField`, `PayloadError`, `nul_trimmed`, `write_fixed_string`, `fixed_string`.
- **Invariantes:** frame parcial é estado, não panic; `split_frame_exact` e `inspect_exact` recusam `TrailingBytes`; `FrameBuffer::next_frame` não drena bytes quando o `Size` é inválido; `write_frame` recusa `SizeMismatch`, `BufferTooShort` e `SizeOutOfRange`; payload não lê socket nem faz IO; `campos.rs` reexporta `WireField` de `codec::numero`.
- **Depende de:** `modelo`, `erro`, `codec::numero` (reexportação de `WireField`).
- **Testes:** `quadro::{leitura,escrita,validacao}` na lib; `pacotes`, `limites` e `roundtrip` nos alvos de integração.
- **Risco de alteração:** alto — mudar enquadramento ou contrato de payload quebra o fio inteiro.

## `wire` (compatibilidade)

- **Responsabilidade:** manter os caminhos públicos históricos `wyd_protocol::wire::{header,opcode,frame,stream}` por reexportação de `modelo` e `quadro`.
- **API:** reexports de `Header`, `HeaderError`, `Opcode`, `Flow`, constantes e flags, `split_frame`, `split_frame_exact`, `inspect`, `inspect_exact`, `validate_size`, `FrameError`, `ValidFrame`, `FrameBuffer` e `INITCODE`.
- **Invariantes:** nenhuma regra própria; a implementação mora em `modelo/` e `quadro/`.
- **Depende de:** `modelo`, `quadro`.
- **Testes:** indiretos pelos alvos `pacotes`, `limites`, `roundtrip` e lib.
- **Risco de alteração:** médio — caminho antigo usado por `wyd-server`; não recebe lógica nova.

## `codec`

- **Responsabilidade:** transformar bytes em frame e frame em bytes: ofuscação, checksum, decodificação de `Type` e primitivas numéricas little-endian.
- **API:** `codec::{ofuscacao,checksum,numero}`; `decode_in_place(&mut [u8]) -> Result<u8, TransformError>`, `encode_in_place(&mut [u8], u8) -> Result<u8, TransformError>`, `check_checksum`/`verify_checksum`, `ChecksumPolicy`, `ChecksumOutcome`; `WireField` (scalar/arrays little-endian, reexportado por `quadro::campos`).
- **Invariantes:** checksum divergente é recusado em `Strict` e observável em `Tolerant` (`LPRT-02`); codec é stateless; sem I/O; sem `unsafe`; erro tipado, nunca panic.
- **Depende de:** `modelo`, `quadro`, `erro`, `gerado`.
- **Testes:** roundtrip, checksum inválido, 256 `KeyWord` e recusa de `Size` inválido/truncado em `limites`, com os módulos `ofuscacao`/`checksum`/`numero`.
- **Risco:** alto — é onde o fio é provado.

## `payload`

- **Responsabilidade:** decodificar e codificar o payload de cada mensagem por assunto em português, com faixa e nulidade.
- **API:** `WirePayload` (`OPCODE`, `WIRE_LEN`, `decode`, `encode_into`, `decode_checked`) e helpers definidos em `quadro::campos`, expostos por `quadro::validacao` e reexportados por `payload`; 28 tipos portados; `require_ported`, `is_ported`, `ported_opcodes`, `declared_len`; `payload/mod.rs` com 188 linhas. Módulos por assunto: `autenticacao`, `personagem` (`StructItem`/`StructScore`), `combate`, `comercio`, `inventario`, `movimento`, `quest`, `cena`, `interface`, `estado_personagem` (`StructMob`), `entrada_em_cena` (`CNFCharacterLogin`), `selecao` (`SelChar`/`CNFAccountLogin`/`CharacterLoginFail`) e `troca_de_canal`.
- **Invariantes:** payload tipado e validado; bytes crus não saem do crate (`LPRT-18`); campo sem proveniência reprova; string é bytes de tamanho fixo, sem transcodificação (`LPRT-06`); `write_fixed_string` não copia parcialmente em erro; nenhum payload lê socket nem faz IO; arquivos manuais ≤300 linhas.
- **Depende de:** `modelo`, `quadro`, `erro`, `codec::numero` (via `quadro::campos`).
- **Testes:** `roundtrip` cobre os 28 layouts; `limites` cobre string fixa, `decode_checked` e o contrato de erro/tamanho de todos os 28 payloads (inclusive `CharacterLoginFail` header-only); `pacotes::modulos_em_portugues_preservam_os_bytes_das_fixtures` prova os mesmos bytes sintéticos após a `P3`; `contrato::goldens` consome os 21 frames anonimizados de `tests/golden/`.
- **Risco:** alto — cada família é uma superfície de compatibilidade.

## `erro`

- **Responsabilidade:** taxonomia de erro (`HeaderError`, `FrameError`, `TransformError`, `PayloadError`) e classificação recuperável/fatal; arquivo `src/erro.rs` (rename de `src/error.rs` em 2026-12-18).
- **API:** `ProtocolError` com `From` de cada fronteira; `ErrorClass::{Recoverable, Fatal}` via `ProtocolError::class`.
- **Invariantes:** codec classifica, `wyd-net` decide a reação; `UnknownType` não causa queda por si só; buffer curto/incompleto e layout `Unported` são recuperáveis; tamanho, opcode, checksum e corpo inválidos são fatais.
- **Depende de:** nenhum módulo de negócio.
- **Testes:** mapeamento de cada variante e classe recuperável/fatal na lib e em `limites`; `guardas::modulo_de_erro_usa_nome_em_portugues` reprova a volta de `error.rs`.
- **Risco:** médio — duplicar taxonomia cria duas políticas.

## `gerado`

- **Responsabilidade:** tabelas congeladas (`Opcode`, `KEY_TABLE`) e sua origem, isoladas em `src/gerado/`.
- **API:** `gerado::{opcodes,palavras}`; `Opcode` (198 variantes), `Flow`, `KEY_TABLE` (512 bytes).
- **Gerador, versão e comando:** o comando Rust `wyd-protocol-gerar` (`src/bin/gerar/`) lê a entrada versionada `entrada/7662/opcodes.tsv` e `entrada/7662/palavras.txt` (versão 7662; `Basedef.h` e `CPSock.cpp`) e gera `src/gerado/{opcodes,palavras}.rs`; `cargo run -p wyd-protocol --bin wyd-protocol-gerar -- --verificar` faz o diff e `cargo test -p wyd-protocol --all-targets` executa a reprodução e a integridade em `tests/contrato/gerado.rs`, que fixa o digest FNV-1a das duas tabelas e recusa mudança de bytes sem atualização declarada. O gerador histórico `deprecated/tools/protocol/gen-protocol.mjs` ficou fora da árvore.
- **Invariantes:** gerado fica fora da métrica de linha (`LPRT-15`); total medido do gerador, nunca herdado de referência (198 é piso); a tabela é congelada e não se regenera sem ADR; só arquivos de gerador em `gerado/`; a única fronteira de IO é `src/bin/gerar/`.
- **Depende de:** nenhum (dados).
- **Testes:** `gerado::tests`, `tests/contrato/gerado.rs` e `Opcode::from_wire` em `limites`.
- **Risco:** alto — tabela divergente quebra o fio.

## Guardas da `P5` (`tests/`, não é API)

- **Responsabilidade:** provar propriedade/fuzz de tamanho e impedir IO/dependência de produção e módulo manual acima de 300 linhas em `src/`.
- **Arquivos:** `tests/propriedade.rs` (3 testes, xorshift determinístico: `Size` válido em ida/volta, inválido com erro tipado e bytes aleatórios sem panic); `tests/qualidade/guardas.rs` + `tests/qualidade/guardas/regras.rs` (7 testes: varredura real de `src/` contra 26 termos de IO/rede/processo/ambiente e dependência de produção; dispensa restrita ao comando em `src/bin/gerar/`; teto de 300 com `src/gerado/` dispensado; prova sintética 300 aceito, 301/302 reprovados, ordem determinística).
- **Limites e condicionais:** `src/gerado/` fica dispensado por ser tabela gerada, com integridade fixada em `tests/contrato/gerado.rs`; a guarda de pureza dispensa apenas o comando gerador em `src/bin/gerar/`; 21 goldens de captura anonimizados cobrem abertura do handshake, enquadramento mínimo e 19 payloads; origem da `KeyWord`, B/C e o restante dos opcodes seguem pendentes, e o gerador versionado (`LPRT-16`) já reproduz as tabelas com diff, sem dados inventados.

## Inventário de pacotes (`P0`, 2026-12-15)

Fonte: `ported_opcodes()` e `declared_len()` em `crates/wyd-protocol/src/payload/mod.rs`; `Opcode::ALL` em `gerado/opcodes.rs`; tamanhos são o frame inteiro (12 B de `HEADER` + corpo). `V` = layout portado e testado com bytes sintéticos; `H` = sem captura aceita, como o catálogo de goldens registra (`goldens/catalogo.md` §1).

| Opcode (`wire`) | Payload | `WIRE_LEN` | Origem do layout | Fixture | Testes | Estado |
|---|---|---:|---|---|---|---|
| `_MSG_AccountLogin` (`0x020D`) | `AccountLogin` | 116 | `Basedef.h` v7662; `contrato-do-codec.md` §1; ADR-0020 (versão em +92) | `account_login.json` (sintética) | inline `autenticacao`; `golden_account_login`; `golden_handshake_offsets_confirmam_a_adr_0020`; `roundtrip` | `V` / `H` captura |
| `_MSG_AccountSecure` (`0x0FDE`) | `AccountSecure` | 32 | `Basedef.h` v7662 | — | inline `autenticacao`; `roundtrip` (`secure`) | `V` / `H` captura |
| `_MSG_CreateCharacter` (`0x020F`) | `CreateCharacter` | 36 | `Basedef.h` v7662 | `create_character.json` (sintética) | inline `personagem`; `golden_create_character`; `roundtrip` | `V` / `H` captura |
| `_MSG_DeleteCharacter` (`0x0211`) | `DeleteCharacter` | 44 | `Basedef.h` v7662 | — | inline `personagem`; `roundtrip` (`delete`) | `V` / `H` captura |
| `_MSG_CharacterLogin` (`0x0213`) | `CharacterLogin` | 20 (cliente 7662: 36) | `Basedef.h` v7662; `WIRE_LEN_CLIENTE` = 36 medido no cliente 7662 | `character_login.json` (sintética) | inline `personagem` (inclui 36 B); `golden_character_login`; `roundtrip` | `V` / `H` captura |
| `_MSG_CNFAccountLogin` (`0x010A`) | `CNFAccountLogin` | 2008 | `Basedef.h` v7662; `selchar.go` do porte Go 7662 (`SelChar` 840 B, `StructScore` 48 B, `StructItem` 8 B) | — | inline `selecao`; `roundtrip`; `limites` | `V` / `H` captura |
| `_MSG_CNFCharacterLogin` (`0x0114`) | `CNFCharacterLogin` | 1832 | `Basedef.h` v7662; `mob.go` do porte Go 7662 (`StructMob` 816 B) | — | inline `entrada_em_cena`; `roundtrip`; `limites` | `V` / `H` captura |
| `_MSG_CharacterLoginFail` (`0x0119`) | `CharacterLoginFail` | 12 | `Basedef.h` v7662 (header-only) | — | inline `selecao`; `roundtrip`; `limites` (inclui header-only) | `V` / `H` captura |
| `_MSG_Action` (`0x036C`) | `Action` | 52 | `Basedef.h` v7662 | `action.json` (sintética) | inline `movimento`; `golden_action`; `roundtrip`; `limites::every_ported_payload_rejects_truncation_size_and_wrong_opcode` | `V` / `H` captura |
| `_MSG_UseItem` (`0x0373`) | `UseItem` | 34 | `Basedef.h` v7662 | — | inline `inventario`; `roundtrip` | `V` / `H` captura |
| `_MSG_Quest` (`0x028B`) | `Quest` | 20 | `origin/main` `_MSG_Quest.cpp` (`MSG_STANDARDPARM2`) | — | inline `quest`; `roundtrip` | `V` / `H` captura |
| `_MSG_TradingItem` (`0x0376`) | `TradingItem` | 20 | `Basedef.h` v7662 | — | inline `inventario`; `roundtrip` | `V` / `H` captura |
| `_MSG_Buy` (`0x0379`) | `Buy` | 22 | `Basedef.h` v7662 | — | inline `comercio`; `roundtrip` | `V` / `H` captura |
| `_MSG_Sell` (`0x037A`) | `Sell` | 18 | `Basedef.h` v7662 | — | inline `comercio`; `roundtrip` | `V` / `H` captura |
| `_MSG_ShopList` (`0x017C`) | `ShopList` | 236 | `Basedef.h` v7662 (`struct MSG_ShopList`) | — | inline `comercio`; `roundtrip` | `V` / `H` captura |
| `_MSG_REQShopList` (`0x027B`) | `REQShopList` | 16 | `Basedef.h` v7662 (`struct MSG_REQShopList`) | — | inline `comercio`; `roundtrip` | `V` / `H` captura |
| `_MSG_ApplyBonus` (`0x0277`) | `ApplyBonus` | 18 | `Basedef.h` v7662 | — | inline `inventario`; `roundtrip` | `V` / `H` captura |
| `_MSG_SendItem` (`0x0182`) | `SendItem` | 24 | `Basedef.h` v7662; handler do 7662 (`0x5104f1`) e `EncodeSendItemBody` | — | inline `inventario`; `roundtrip` | `V` / `H` captura |
| `_MSG_MessagePanel` (`0x0101`) | `MessagePanel` | 140 | `Basedef.h` v7662 | — | inline `interface`; `roundtrip` | `V` / `H` captura |
| `_MSG_MessageChat` (`0x0333`) | `MessageChat` | 140 | `WYD.exe 0x4695b3`; mesmo recorte do painel | `header_only.json` (só cabeçalho) | inline `interface`; `roundtrip` | `V` / `H` captura |
| `_MSG_UpdateWeather` (`0x018B`) | `UpdateWeather` | 16 | `Basedef.h` v7662 | — | inline `interface`; `roundtrip` | `V` / `H` captura |
| `_MSG_Attack` (`0x0367`) | `AttackFull = Attack<13>` | 164 (`60 + 8×13`) | `Basedef.h` (`struct MSG_Attack`); `protocol-spec` §3.5; cliente 7662 manda 168 B (4 B de trailer tolerados na decodificação) | — | inline `combate` (inclui frame 168 B); `roundtrip` | `V` / `H` captura |
| `_MSG_AttackOne` (`0x039D`) | `AttackOne = Attack<1>` | 68 (`60 + 8×1`) | `Basedef.h`; `protocol-spec` §3.5 | — | inline `combate`; `roundtrip` | `V` / `H` captura |
| `_MSG_AttackTwo` (`0x039E`) | `AttackTwo = Attack<2>` | 76 (`60 + 8×2`) | `Basedef.h`; `protocol-spec` §3.5 | — | inline `combate`; `roundtrip` | `V` / `H` captura |
| `_MSG_CreateMob` (`0x0364`) | `CreateMob` | 232 | `Basedef.h`; porte Go 7662 (`createmob.go`, offsets fixados em teste) | — | inline `cena`; `roundtrip` | `V` / `H` captura |
| `_MSG_RemoveMob` (`0x0165`) | `RemoveMob` | 16 | `Basedef.h` v7662 (`HEADER.ID` = id da entidade) | — | inline `cena`; `roundtrip` | `V` / `H` captura |
| `_MSG_PKInfo` (`0x0166`) | `PKInfo` | 16 | `Basedef.h` (`MSG_STANDARDPARM`); `SendFunc.cpp` `SendPKInfo` (`HEADER.ID` = id do mob alvo, `Parm` 0/1) | — | inline `cena`; `roundtrip` | `V` / `H` captura |

A `P1` fechou o contrato de erro dos 35 payloads em `limites::every_ported_payload_rejects_truncation_size_and_wrong_opcode`, o limite de `Size` em `limites::max_frame_size_is_accepted_and_absurd_sizes_are_rejected`, o codec em `limites::codec_rejects_invalid_size_and_truncated_frame` e o roundtrip no fio dos 35 em `integracao::every_ported_payload_survives_the_wire`. A `P2` extraiu `modelo/` e `quadro/`, separou leitura de validação, criou `write_frame` com contrato de erro e manteve `payload/mod.rs` em 188 linhas; a `P3` (2026-12-17) separou `codec::ofuscacao`/`checksum`/`numero` e os payloads por assunto em português (dividindo `selecao`/`estado_personagem`/`entrada_em_cena`), sem mudar bytes de fixture nem opcode; `modulos_em_portugues_preservam_os_bytes_das_fixtures` prova a invariante; a `P4` (2026-12-17) isolou `gerado/{opcodes,palavras}.rs`, documentou gerador histórico/versão/comando e fixou o digest FNV-1a em `tests/contrato/gerado.rs`; a `P5` (2026-12-17) adicionou `tests/propriedade.rs` e `tests/qualidade/guardas.rs`, fechando o verificável sem captura; em 2026-12-17 o gerador versionado `LPRT-16` (`src/bin/gerar/` + `entrada/7662/` + teste de diff) foi implementado; nenhum payload importa socket ou IO.

**O que fica sem layout (`H`):** `Opcode::ALL` tem 198 entradas; 35 têm layout portado e **163** retornam `PayloadError::Unported` em `require_ported` (`declared_len` = `None`). Exemplo mantido no teste: `_MSG_Trade` (`Trade`). Nenhum handshake é inventado aqui: `tests/fixtures/cliente/captura-handshake.json` registra execução de 2026-11-08 com `"conexoes": []`, sem bytes de captura; `LPRT-03`/`LPRT-06` fecharam em 2026-12-16 como decisão de escopo/registro, e as capturas reais do `WYD.exe` foram executadas em 2026-12-20/21, ainda sem aceite. `tests/contrato/limites.rs::ported_opcodes_are_exactly_the_implemented_layouts` fixa o total 35.

### Fixtures do crate (`V`, 2026-12-15)

| Arquivo | Conteúdo | Origem | Estado |
|---|---|---|---|
| `cliente/account_login.json` | frame sintético de 116 B, campos de login | `node tools/client/captura.mjs --gen` | sintética; não é captura |
| `cliente/action.json` | frame sintético de 52 B | mesma geração | sintética; não é captura |
| `cliente/character_login.json` | frame sintético de 20 B | mesma geração | sintética; não é captura |
| `cliente/create_character.json` | frame sintético de 36 B | mesma geração | sintética; não é captura |
| `cliente/header_only.json` | frame sintético de 12 B (só `HEADER`) | mesma geração | sintética; não é captura |
| `cliente/captura-handshake.json` | `"conexoes": []` (nenhum byte de rede) | execução de 2026-11-08 em loopback | sem conteúdo; `H` |

## Árvore de código e de teste

```text
crates/wyd-protocol/
├── Cargo.toml                 # 3 alvos de teste descobertos e binário wyd-protocol-gerar
├── entrada/7662/
│   ├── opcodes.tsv            # 198 opcodes versionados (versão 7662)
│   └── palavras.txt           # 512 bytes de pKeyWord
├── src/
│   ├── lib.rs
│   ├── erro.rs
│   ├── bin/gerar/             # comando de geração (única fronteira de IO)
│   │   ├── main.rs            # CLI e diff de --verificar
│   │   ├── entrada.rs         # leitura e validação da entrada 7662
│   │   └── render.rs          # renderização determinística
│   ├── modelo/                # tipos de valor do fio, sem IO
│   │   ├── cabecalho.rs       # HEADER de 12 bytes
│   │   ├── limites.rs         # Size bounds e INITCODE
│   │   └── opcode.rs          # Opcode/Flow e accepts
│   ├── quadro/                # leitura, escrita e validação de quadro
│   │   ├── leitura.rs         # split_frame, split_frame_exact e FrameBuffer
│   │   ├── escrita.rs         # write_frame com contrato de erro
│   │   ├── validacao.rs       # FrameError, validate_size, inspect/exact
│   │   └── campos.rs          # WirePayload, macro e char[N] (reexporta WireField)
│   ├── wire/                  # compatibilidade (reexports)
│   ├── codec/
│   │   ├── ofuscacao.rs       # ofuscação e TransformError
│   │   ├── checksum.rs        # política e resultado
│   │   └── numero.rs          # WireField little-endian
│   ├── gerado/                # somente tabelas geradas
│   │   ├── opcodes.rs         # 198 opcodes (1.489 linhas)
│   │   └── palavras.rs        # KEY_TABLE[512]
│   └── payload/               # 28 layouts em 13 módulos + índice (188 linhas em mod.rs)
└── tests/
    ├── comum/mod.rs           # factory de pacote selado
    ├── contrato.rs
    ├── contrato/pacotes.rs    # goldens sintéticos (11)
    ├── contrato/limites.rs    # limites (10)
    ├── contrato/gerado.rs     # integridade e diff do gerador (4)
    ├── qualidade/guardas.rs    # IO/dependências e teto de 300 (7)
    ├── qualidade/guardas/regras.rs # regras puras da guarda
    ├── integracao.rs
    ├── integracao/roundtrip.rs # roundtrip (6)
    ├── propriedade.rs         # tamanho/fuzz determinístico (3)
    └── fixtures/cliente/      # JSON sintético, sem captura real
```

*Página de arquitetura. As unidades existem em `crates/wyd-protocol/src/` (40 `.rs` — 37 da biblioteca e 3 do comando gerador —, 49 funções públicas, 28 layouts portados e 124 testes verdes em 11 `.rs` de teste/4 alvos; o módulo de erro foi renomeado de `src/error.rs` para `src/erro.rs` em 2026-12-18, com guarda de nome em `guardas.rs`); a `P3` preservou os bytes sintéticos e os opcodes, a `P4` isolou `gerado/`, a `P5` adicionou propriedade/fuzz e guardas de IO e de 300 linhas e o gerador versionado `LPRT-16` foi entregue em 2026-12-17 com entrada `entrada/7662/` e teste de diff, fechando o plano `P0`–`P5` e o complemento; 21 goldens de captura anonimizados foram aceitos em 3 de 5 famílias (`goldens/catalogo.md` §1–§3); `LPRT-03`/`LPRT-06` fecharam como decisão de escopo/registro em 2026-12-16 e as capturas reais do `WYD.exe` têm 29 sessões com segunda leitura `concorda` e 10 sem `concorda`, sem dados inventados. A matriz `P0` acima registra os 28 layouts portados, as fixtures e o que segue `H`.*
