> Pergunta: "quais unidades de código o `wyd-protocol` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-protocol`
> Dono: equipe do wyd-protocol

**Estado:** vigente (2026-12-16); `P0`, `P1` e `P2` executados. Modelo, quadro, codec, payloads, erros e hardening implementados (`V`: 35 `.rs`, 44 funções públicas, 2 alvos de integração, 6 arquivos `.rs` de teste e 88 testes: 64 lib, 20 contrato e 4 integração). Os 26 layouts incluem os payloads de seleção/entrada em cena (`CNFAccountLogin`, `CNFCharacterLogin`, `CharacterLoginFail`); `LPRT-03`/`LPRT-06` fecharam em 2026-12-16 como decisão de escopo/registro e a captura real do `WYD.exe` segue operacional pendente, sem golden aceito.

## `modelo`

- **Responsabilidade:** tipos de valor do fio — `HEADER` de 12 bytes, catálogo de opcodes e limites — sem IO e sem conhecer payload.
- **API:** `modelo::{cabecalho,limites,opcode}`; `Header { size, key_word, checksum, message_type, id, client_tick }`, `Header::decode`, `Header::encode`, `Header::frame_len`, `Header::decode_checked`; `Opcode::{wire, const_name, flows, from_wire, accepts}`, `Flow`, `Opcode::ALL` (198); `HEADER_SIZE`, `MIN_MESSAGE_SIZE`, `MAX_MESSAGE_SIZE`, `INITCODE`, `APP_VERSION`, `SKIPCHECKTICK`.
- **Invariantes:** `HEADER_SIZE = 12` congelado; `Size` em `[12, 8192]`; `repr(C)` conferido por offset; leitura explícita little-endian, sem `unsafe`.
- **Depende de:** `wire/generated/opcode_table.rs` (tabela congelada) e nenhum módulo de payload ou de quadro.
- **Testes:** `modelo::cabecalho`, `modelo::opcode` na lib; limites em `limites` e `quadro::validacao`.
- **Risco de alteração:** alto — mudar offset ou valor de opcode quebra o fio inteiro.

## `quadro`

- **Responsabilidade:** ler, escrever e validar um quadro CPSock completo; a leitura de bytes fica separada da validação de contrato e o contrato comum de payload fica fora de `payload/mod.rs`.
- **API:** `quadro::{leitura,escrita,validacao}` (com `campos` interno); `split_frame`, `split_frame_exact`, `FrameBuffer::{new, with_capacity, extend, next_frame, buffered, is_empty, clear}`; `write_frame(&Header, &[u8], &mut [u8]) -> Result<usize, FrameError>`; `validate_size`, `ValidFrame { header, opcode }`, `inspect`, `inspect_exact`, `FrameError`; `WirePayload` (`OPCODE`, `WIRE_LEN`, `decode`, `encode_into`, `decode_checked`), `WireField`, `PayloadError`, `nul_trimmed`, `write_fixed_string`, `fixed_string`.
- **Invariantes:** frame parcial é estado, não panic; `split_frame_exact` e `inspect_exact` recusam `TrailingBytes`; `FrameBuffer::next_frame` não drena bytes quando o `Size` é inválido; `write_frame` recusa `SizeMismatch`, `BufferTooShort` e `SizeOutOfRange`; payload não lê socket nem faz IO.
- **Depende de:** `modelo`, `error`.
- **Testes:** `quadro::{leitura,escrita,validacao}` na lib; `pacotes`, `limites` e `roundtrip` nos alvos de integração.
- **Risco de alteração:** alto — mudar enquadramento ou contrato de payload quebra o fio inteiro.

## `wire` (compatibilidade)

- **Responsabilidade:** manter os caminhos públicos históricos `wyd_protocol::wire::{header,opcode,frame,stream}` por reexportação de `modelo` e `quadro` e abrigar a tabela gerada até a `P4`.
- **API:** reexports de `Header`, `HeaderError`, `Opcode`, `Flow`, constantes e flags, `split_frame`, `split_frame_exact`, `inspect`, `inspect_exact`, `validate_size`, `FrameError`, `ValidFrame`, `FrameBuffer` e `INITCODE`; `wire::generated::opcode_table`.
- **Invariantes:** nenhuma regra própria; a implementação mora em `modelo/` e `quadro/`.
- **Depende de:** `modelo`, `quadro`.
- **Testes:** indiretos pelos alvos `pacotes`, `limites`, `roundtrip` e lib.
- **Risco de alteração:** médio — caminho antigo usado por `wyd-server`; não recebe lógica nova.

## `codec`

- **Responsabilidade:** transformar bytes em frame e frame em bytes: deofuscação, checksum, decodificação de `Type`.
- **API:** `decode_in_place(&mut [u8]) -> Result<u8, TransformError>`, `encode_in_place(&mut [u8], u8) -> Result<u8, TransformError>`, `check_checksum`/`verify_checksum`, `ChecksumPolicy`, `ChecksumOutcome`.
- **Invariantes:** checksum divergente é recusado em `Strict` e observável em `Tolerant` (`LPRT-02`); codec é stateless; sem I/O; sem `unsafe`; erro tipado, nunca panic.
- **Depende de:** `modelo`, `quadro`, `error`, `generated`.
- **Testes:** roundtrip, checksum inválido, 256 `KeyWord` e recusa de `Size` inválido/truncado em `limites`.
- **Risco:** alto — é onde o fio é provado.

## `payload`

- **Responsabilidade:** decodificar e codificar o payload de cada mensagem por família, com faixa e nulidade.
- **API:** `WirePayload` (`OPCODE`, `WIRE_LEN`, `decode`, `encode_into`, `decode_checked`) e helpers definidos em `quadro::campos`, expostos por `quadro::validacao` e reexportados por `payload`; 26 tipos portados; `require_ported`, `is_ported`, `ported_opcodes`, `declared_len`; `payload/mod.rs` com 180 linhas.
- **Invariantes:** payload tipado e validado; bytes crus não saem do crate (`LPRT-18`); campo sem proveniência reprova; string é bytes de tamanho fixo, sem transcodificação (`LPRT-06`); `write_fixed_string` não copia parcialmente em erro; nenhum payload lê socket nem faz IO.
- **Depende de:** `modelo`, `quadro`, `error`.
- **Testes:** `roundtrip` cobre os 26 layouts; `limites` cobre string fixa, `decode_checked` e o contrato de erro/tamanho de todos os 26 payloads (inclusive `CharacterLoginFail` header-only); golden por família ainda não existe.
- **Risco:** alto — cada família é uma superfície de compatibilidade.

## `error`

- **Responsabilidade:** taxonomia de erro (`HeaderError`, `FrameError`, `TransformError`, `PayloadError`) e classificação recuperável/fatal.
- **API:** `ProtocolError` com `From` de cada fronteira; `ErrorClass::{Recoverable, Fatal}` via `ProtocolError::class`.
- **Invariantes:** codec classifica, `wyd-net` decide a reação; `UnknownType` não causa queda por si só; buffer curto/incompleto e layout `Unported` são recuperáveis; tamanho, opcode, checksum e corpo inválidos são fatais.
- **Depende de:** nenhum módulo de negócio.
- **Testes:** mapeamento de cada variante e classe recuperável/fatal na lib e em `limites`.
- **Risco:** médio — duplicar taxonomia cria duas políticas.

## `generated`

- **Responsabilidade:** tabelas congeladas (`Opcode`, `KEY_TABLE`) e sua origem.
- **API:** `Opcode` (198 variantes), `Flow`, `KEY_TABLE` (512 bytes).
- **Invariantes:** gerado fica fora da métrica de linha (`LPRT-15`); total medido do gerador, nunca herdado de referência (198 é piso); a tabela é congelada e não se regenera sem ADR.
- **Depende de:** nenhum (dados).
- **Testes:** `Opcode::from_wire` para todas as variantes e ausência de duplicata em `limites`.
- **Risco:** alto — tabela divergente quebra o fio.

## Inventário de pacotes (`P0`, 2026-12-15)

Fonte: `ported_opcodes()` e `declared_len()` em `crates/wyd-protocol/src/payload/mod.rs`; `Opcode::ALL` em `wire/generated/opcode_table.rs`; tamanhos são o frame inteiro (12 B de `HEADER` + corpo). `V` = layout portado e testado com bytes sintéticos; `H` = sem captura aceita, como o catálogo de goldens registra (`goldens/catalogo.md` §1).

| Opcode (`wire`) | Payload | `WIRE_LEN` | Origem do layout | Fixture | Testes | Estado |
|---|---|---:|---|---|---|---|
| `_MSG_AccountLogin` (`0x020D`) | `AccountLogin` | 116 | `Basedef.h` v7662; `contrato-do-codec.md` §1; ADR-0020 (versão em +92) | `account_login.json` (sintética) | inline `auth`; `golden_account_login`; `golden_handshake_offsets_confirmam_a_adr_0020`; `roundtrip` | `V` / `H` captura |
| `_MSG_AccountSecure` (`0x0FDE`) | `AccountSecure` | 32 | `Basedef.h` v7662 | — | inline `auth`; `roundtrip` (`secure`) | `V` / `H` captura |
| `_MSG_CreateCharacter` (`0x020F`) | `CreateCharacter` | 36 | `Basedef.h` v7662 | `create_character.json` (sintética) | inline `character`; `golden_create_character`; `roundtrip` | `V` / `H` captura |
| `_MSG_DeleteCharacter` (`0x0211`) | `DeleteCharacter` | 44 | `Basedef.h` v7662 | — | inline `character`; `roundtrip` (`delete`) | `V` / `H` captura |
| `_MSG_CharacterLogin` (`0x0213`) | `CharacterLogin` | 20 (cliente 7662: 36) | `Basedef.h` v7662; `WIRE_LEN_CLIENTE` = 36 medido no cliente 7662 | `character_login.json` (sintética) | inline `character` (inclui 36 B); `golden_character_login`; `roundtrip` | `V` / `H` captura |
| `_MSG_CNFAccountLogin` (`0x010A`) | `CNFAccountLogin` | 2008 | `Basedef.h` v7662; `selchar.go` do porte Go 7662 (`SelChar` 840 B, `StructScore` 48 B, `StructItem` 8 B) | — | inline `selection`; `roundtrip`; `limites` | `V` / `H` captura |
| `_MSG_CNFCharacterLogin` (`0x0114`) | `CNFCharacterLogin` | 1832 | `Basedef.h` v7662; `mob.go` do porte Go 7662 (`StructMob` 816 B) | — | inline `mob`; `roundtrip`; `limites` | `V` / `H` captura |
| `_MSG_CharacterLoginFail` (`0x0119`) | `CharacterLoginFail` | 12 | `Basedef.h` v7662 (header-only) | — | inline `selection`; `roundtrip`; `limites` (inclui header-only) | `V` / `H` captura |
| `_MSG_Action` (`0x036C`) | `Action` | 52 | `Basedef.h` v7662 | `action.json` (sintética) | inline `movement`; `golden_action`; `roundtrip`; `limites::every_ported_payload_rejects_truncation_size_and_wrong_opcode` | `V` / `H` captura |
| `_MSG_UseItem` (`0x0373`) | `UseItem` | 34 | `Basedef.h` v7662 | — | inline `inventory`; `roundtrip` | `V` / `H` captura |
| `_MSG_Quest` (`0x028B`) | `Quest` | 20 | `origin/main` `_MSG_Quest.cpp` (`MSG_STANDARDPARM2`) | — | inline `quest`; `roundtrip` | `V` / `H` captura |
| `_MSG_TradingItem` (`0x0376`) | `TradingItem` | 20 | `Basedef.h` v7662 | — | inline `inventory`; `roundtrip` | `V` / `H` captura |
| `_MSG_Buy` (`0x0379`) | `Buy` | 22 | `Basedef.h` v7662 | — | inline `commerce`; `roundtrip` | `V` / `H` captura |
| `_MSG_Sell` (`0x037A`) | `Sell` | 18 | `Basedef.h` v7662 | — | inline `commerce`; `roundtrip` | `V` / `H` captura |
| `_MSG_ShopList` (`0x017C`) | `ShopList` | 236 | `Basedef.h` v7662 (`struct MSG_ShopList`) | — | inline `commerce`; `roundtrip` | `V` / `H` captura |
| `_MSG_REQShopList` (`0x027B`) | `REQShopList` | 16 | `Basedef.h` v7662 (`struct MSG_REQShopList`) | — | inline `commerce`; `roundtrip` | `V` / `H` captura |
| `_MSG_ApplyBonus` (`0x0277`) | `ApplyBonus` | 18 | `Basedef.h` v7662 | — | inline `inventory`; `roundtrip` | `V` / `H` captura |
| `_MSG_SendItem` (`0x0182`) | `SendItem` | 24 | `Basedef.h` v7662; handler do 7662 (`0x5104f1`) e `EncodeSendItemBody` | — | inline `inventory`; `roundtrip` | `V` / `H` captura |
| `_MSG_MessagePanel` (`0x0101`) | `MessagePanel` | 140 | `Basedef.h` v7662 | — | inline `ui`; `roundtrip` | `V` / `H` captura |
| `_MSG_MessageChat` (`0x0333`) | `MessageChat` | 140 | `WYD.exe 0x4695b3`; mesmo recorte do painel | `header_only.json` (só cabeçalho) | inline `ui`; `roundtrip` | `V` / `H` captura |
| `_MSG_UpdateWeather` (`0x018B`) | `UpdateWeather` | 16 | `Basedef.h` v7662 | — | inline `ui`; `roundtrip` | `V` / `H` captura |
| `_MSG_Attack` (`0x0367`) | `AttackFull = Attack<13>` | 164 (`60 + 8×13`) | `Basedef.h` (`struct MSG_Attack`); `protocol-spec` §3.5; cliente 7662 manda 168 B (4 B de trailer tolerados na decodificação) | — | inline `combat` (inclui frame 168 B); `roundtrip` | `V` / `H` captura |
| `_MSG_AttackOne` (`0x039D`) | `AttackOne = Attack<1>` | 68 (`60 + 8×1`) | `Basedef.h`; `protocol-spec` §3.5 | — | inline `combat`; `roundtrip` | `V` / `H` captura |
| `_MSG_AttackTwo` (`0x039E`) | `AttackTwo = Attack<2>` | 76 (`60 + 8×2`) | `Basedef.h`; `protocol-spec` §3.5 | — | inline `combat`; `roundtrip` | `V` / `H` captura |
| `_MSG_CreateMob` (`0x0364`) | `CreateMob` | 232 | `Basedef.h`; porte Go 7662 (`createmob.go`, offsets fixados em teste) | — | inline `scene`; `roundtrip` | `V` / `H` captura |
| `_MSG_RemoveMob` (`0x0165`) | `RemoveMob` | 16 | `Basedef.h` v7662 (`HEADER.ID` = id da entidade) | — | inline `scene`; `roundtrip` | `V` / `H` captura |

A `P1` fechou o contrato de erro dos 26 payloads em `limites::every_ported_payload_rejects_truncation_size_and_wrong_opcode`, o limite de `Size` em `limites::max_frame_size_is_accepted_and_absurd_sizes_are_rejected`, o codec em `limites::codec_rejects_invalid_size_and_truncated_frame` e o roundtrip no fio dos 26 em `integracao::every_ported_payload_survives_the_wire`. A `P2` extraiu `modelo/` e `quadro/`, separou leitura de validação, criou `write_frame` com contrato de erro e manteve `payload/mod.rs` em 180 linhas; nenhum payload importa socket ou IO.

**O que fica sem layout (`H`):** `Opcode::ALL` tem 198 entradas; 26 têm layout portado e **172** retornam `PayloadError::Unported` em `require_ported` (`declared_len` = `None`). Exemplo mantido no teste: `_MSG_Trade` (`Trade`). Nenhum handshake é inventado aqui: `tests/fixtures/cliente/captura-handshake.json` registra execução de 2026-11-08 com `"conexoes": []`, sem bytes de captura; `LPRT-03`/`LPRT-06` fecharam em 2026-12-16 como decisão de escopo/registro, com a captura real do `WYD.exe` como evidência operacional pendente. `tests/contrato/limites.rs::ported_opcodes_are_exactly_the_implemented_layouts` fixa o total 26.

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
├── Cargo.toml                 # 2 alvos de integração descobertos (contrato, integracao)
├── src/
│   ├── lib.rs
│   ├── error.rs
│   ├── modelo/                # tipos de valor do fio, sem IO
│   │   ├── cabecalho.rs       # HEADER de 12 bytes
│   │   ├── limites.rs         # Size bounds e INITCODE
│   │   └── opcode.rs          # Opcode/Flow e accepts
│   ├── quadro/                # leitura, escrita e validação de quadro
│   │   ├── leitura.rs         # split_frame, split_frame_exact e FrameBuffer
│   │   ├── escrita.rs         # write_frame com contrato de erro
│   │   ├── validacao.rs       # FrameError, validate_size, inspect/exact
│   │   └── campos.rs          # WirePayload/WireField, macro e char[N]
│   ├── wire/                  # compatibilidade + generated/opcode_table.rs até P4
│   ├── codec/
│   │   ├── keyword.rs         # ofuscação
│   │   ├── checksum.rs        # política e resultado
│   │   └── generated/         # keyword_table.rs
│   └── payload/               # 26 layouts + índice de tamanhos (180 linhas em mod.rs)
└── tests/
    ├── comum/mod.rs           # factory de pacote selado
    ├── contrato.rs
    ├── contrato/pacotes.rs    # goldens sintéticos (10)
    ├── contrato/limites.rs    # limites (10)
    ├── integracao.rs
    ├── integracao/roundtrip.rs # roundtrip (4)
    └── fixtures/cliente/      # JSON sintético, sem captura real
```

*Página de arquitetura. As unidades existem em `crates/wyd-protocol/src/` (35 `.rs`, 44 funções públicas,
26 layouts portados e 88 testes verdes); nenhum golden de captura foi aceito; `LPRT-03`/`LPRT-06`
fecharam como decisão de escopo/registro em 2026-12-16 e a captura real do `WYD.exe` segue evidência
operacional pendente. A matriz `P0` acima registra os 26 layouts portados, as fixtures e o que segue `H`.*
