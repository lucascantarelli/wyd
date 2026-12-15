> Pergunta: "quais unidades de código o `wyd-protocol` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-protocol`
> Dono: equipe do wyd-protocol

**Estado:** vigente (2026-12-15); `P0` executado. Codec, wire, payloads, erros e hardening implementados (`V`: 24 `.rs`, 35 funções públicas, 3 alvos `[[test]]`, 4 arquivos `.rs` de teste e 79 testes). As unidades abaixo descrevem o código realizado; o handshake real continua sem golden.

## `wire`

- **Responsabilidade:** representar o `HEADER` de 12 bytes, enquadrar por `Size`, acumular stream e validar limites e direção.
- **API:**
  - `Header { size, key_word, checksum, message_type, id, client_tick }`, `Header::decode`, `Header::encode`, `Header::frame_len`, `Header::decode_checked`;
  - `ValidFrame { header, opcode }`, `inspect`, `inspect_exact`, `split_frame`, `split_frame_exact`, `validate_size`;
  - `FrameBuffer::{new, with_capacity, extend, next_frame, buffered, is_empty, clear}`;
  - `Opcode::{wire, const_name, flows, from_wire, accepts}`, `Flow`, `Opcode::ALL` (198).
- **Invariantes:** `Size` em `[12, 8192]`; frame parcial é estado, não panic; `split_frame_exact` e `inspect_exact` recusam `TrailingBytes`; `FrameBuffer::next_frame` não drena bytes quando o `Size` é inválido; `HEADER_SIZE = 12` congelado.
- **Depende de:** `error`.
- **Testes:** `golden_pacotes`, `hardening_codec`, `integracao_roundtrip` e testes de lib.
- **Risco de alteração:** alto — mudar offset quebra o fio inteiro.

## `codec`

- **Responsabilidade:** transformar bytes em frame e frame em bytes: deofuscação, checksum, decodificação de `Type`.
- **API:** `decode_in_place(&mut [u8]) -> Result<u8, TransformError>`, `encode_in_place(&mut [u8], u8) -> Result<u8, TransformError>`, `check_checksum`/`verify_checksum`, `ChecksumPolicy`, `ChecksumOutcome`.
- **Invariantes:** checksum divergente é recusado em `Strict` e observável em `Tolerant` (`LPRT-02`); codec é stateless; sem I/O; sem `unsafe`; erro tipado, nunca panic.
- **Depende de:** `wire`, `error`, `generated`.
- **Testes:** roundtrip, checksum inválido, 256 `KeyWord` em `hardening_codec`.
- **Risco:** alto — é onde o fio é provado.

## `payload`

- **Responsabilidade:** decodificar e codificar o payload de cada mensagem por família, com faixa e nulidade.
- **API:** `WirePayload` (`OPCODE`, `WIRE_LEN`, `decode`, `encode_into`, `decode_checked`); 23 tipos portados; `require_ported`, `is_ported`, `ported_opcodes`, `declared_len`; `nul_trimmed`, `write_fixed_string`, `fixed_string`.
- **Invariantes:** payload tipado e validado; bytes crus não saem do crate (`LPRT-18`); campo sem proveniência reprova; string é bytes de tamanho fixo, sem transcodificação (`LPRT-06`); `write_fixed_string` não copia parcialmente em erro.
- **Depende de:** `wire`, `error`, `generated`.
- **Testes:** `integracao_roundtrip` cobre os 23 layouts; `hardening_codec` cobre string fixa e `decode_checked`; golden por família ainda não existe.
- **Risco:** alto — cada família é uma superfície de compatibilidade.

## `error`

- **Responsabilidade:** taxonomia de erro (`HeaderError`, `FrameError`, `TransformError`, `PayloadError`) e classificação recuperável/fatal.
- **API:** `ProtocolError` com `From` de cada fronteira; `ErrorClass::{Recoverable, Fatal}` via `ProtocolError::class`.
- **Invariantes:** codec classifica, `wyd-net` decide a reação; `UnknownType` não causa queda por si só; buffer curto/incompleto e layout `Unported` são recuperáveis; tamanho, opcode, checksum e corpo inválidos são fatais.
- **Depende de:** nenhum módulo de negócio.
- **Testes:** mapeamento de cada variante e classe recuperável/fatal na lib e em `hardening_codec`.
- **Risco:** médio — duplicar taxonomia cria duas políticas.

## `generated`

- **Responsabilidade:** tabelas congeladas (`Opcode`, `KEY_TABLE`) e sua origem.
- **API:** `Opcode` (198 variantes), `Flow`, `KEY_TABLE` (512 bytes).
- **Invariantes:** gerado fica fora da métrica de linha (`LPRT-15`); total medido do gerador, nunca herdado de referência (198 é piso); a tabela é congelada e não se regenera sem ADR.
- **Depende de:** nenhum (dados).
- **Testes:** `Opcode::from_wire` para todas as variantes e ausência de duplicata em `hardening_codec`.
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
| `_MSG_Action` (`0x036C`) | `Action` | 52 | `Basedef.h` v7662 | `action.json` (sintética) | inline `movement`; `golden_action`; `roundtrip`; `limites::decode_checked_requires_matching_opcode_and_size` | `V` / `H` captura |
| `_MSG_UseItem` (`0x0373`) | `UseItem` | 34 | `Basedef.h` v7662 | — | inline `inventory`; `roundtrip` | `V` / `H` captura |
| `_MSG_Quest` (`0x028B`) | `Quest` | 20 | `origin/main` `_MSG_Quest.cpp` (`MSG_STANDARDPARM2`) | — | inline `quest` | `V` / `H` captura |
| `_MSG_TradingItem` (`0x0376`) | `TradingItem` | 20 | `Basedef.h` v7662 | — | inline `inventory`; `roundtrip` | `V` / `H` captura |
| `_MSG_Buy` (`0x0379`) | `Buy` | 22 | `Basedef.h` v7662 | — | inline `commerce`; `roundtrip` | `V` / `H` captura |
| `_MSG_Sell` (`0x037A`) | `Sell` | 18 | `Basedef.h` v7662 | — | inline `commerce`; `roundtrip` | `V` / `H` captura |
| `_MSG_ShopList` (`0x017C`) | `ShopList` | 236 | `Basedef.h` v7662 (`struct MSG_ShopList`) | — | inline `commerce` | `V` / `H` captura |
| `_MSG_REQShopList` (`0x027B`) | `REQShopList` | 16 | `Basedef.h` v7662 (`struct MSG_REQShopList`) | — | inline `commerce` | `V` / `H` captura |
| `_MSG_ApplyBonus` (`0x0277`) | `ApplyBonus` | 18 | `Basedef.h` v7662 | — | inline `inventory`; `roundtrip` | `V` / `H` captura |
| `_MSG_SendItem` (`0x0182`) | `SendItem` | 24 | `Basedef.h` v7662; handler do 7662 (`0x5104f1`) e `EncodeSendItemBody` | — | inline `inventory` | `V` / `H` captura |
| `_MSG_MessagePanel` (`0x0101`) | `MessagePanel` | 140 | `Basedef.h` v7662 | — | inline `ui`; `roundtrip` | `V` / `H` captura |
| `_MSG_MessageChat` (`0x0333`) | `MessageChat` | 140 | `WYD.exe 0x4695b3`; mesmo recorte do painel | `header_only.json` (só cabeçalho) | inline `ui` | `V` / `H` captura |
| `_MSG_UpdateWeather` (`0x018B`) | `UpdateWeather` | 16 | `Basedef.h` v7662 | — | inline `ui`; `roundtrip` | `V` / `H` captura |
| `_MSG_Attack` (`0x0367`) | `AttackFull = Attack<13>` | 164 (`60 + 8×13`) | `Basedef.h` (`struct MSG_Attack`); `protocol-spec` §3.5; cliente 7662 manda 168 B (4 B de trailer tolerados na decodificação) | — | inline `combat` (inclui frame 168 B); `roundtrip` | `V` / `H` captura |
| `_MSG_AttackOne` (`0x039D`) | `AttackOne = Attack<1>` | 68 (`60 + 8×1`) | `Basedef.h`; `protocol-spec` §3.5 | — | inline `combat`; `roundtrip` | `V` / `H` captura |
| `_MSG_AttackTwo` (`0x039E`) | `AttackTwo = Attack<2>` | 76 (`60 + 8×2`) | `Basedef.h`; `protocol-spec` §3.5 | — | inline `combat`; `roundtrip` | `V` / `H` captura |
| `_MSG_CreateMob` (`0x0364`) | `CreateMob` | 232 | `Basedef.h`; porte Go 7662 (`createmob.go`, offsets fixados em teste) | — | inline `scene` | `V` / `H` captura |
| `_MSG_RemoveMob` (`0x0165`) | `RemoveMob` | 16 | `Basedef.h` v7662 (`HEADER.ID` = id da entidade) | — | inline `scene` | `V` / `H` captura |

**O que fica sem layout (`H`):** `Opcode::ALL` tem 198 entradas; 23 têm layout portado e **175** retornam `PayloadError::Unported` em `require_ported` (`declared_len` = `None`). Exemplo mantido no teste: `_MSG_Trade` (`Trade`). Nenhum handshake é inventado aqui: `tests/fixtures/cliente/captura-handshake.json` registra execução de 2026-11-08 com `"conexoes": []`, sem bytes de captura; `LPRT-03`/`LPRT-06` continuam bloqueando a prova de fio. `tests/contrato/limites.rs::ported_opcodes_are_exactly_the_implemented_layouts` fixa o total 23.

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
├── Cargo.toml                 # 3 alvos [[test]] explícitos
├── src/
│   ├── lib.rs
│   ├── error.rs
│   ├── wire/
│   │   ├── header.rs          # HEADER de 12 bytes
│   │   ├── frame.rs           # split/inspect/validate
│   │   ├── stream.rs          # FrameBuffer
│   │   ├── opcode.rs          # Opcode/Flow e accepts
│   │   └── generated/         # opcode_table.rs
│   ├── codec/
│   │   ├── keyword.rs         # ofuscação
│   │   ├── checksum.rs        # política e resultado
│   │   └── generated/         # keyword_table.rs
│   └── payload/               # 23 layouts + helpers de char[N]
└── tests/
    ├── comum/mod.rs           # factory de pacote selado
    ├── contrato/pacotes.rs    # goldens sintéticos (10)
    ├── contrato/limites.rs    # hardening (8)
    ├── integracao/roundtrip.rs # roundtrip (4)
    └── fixtures/cliente/      # JSON sintético, sem captura real
```

*Página de arquitetura. As unidades existem em `crates/wyd-protocol/src/`; nenhum golden de captura
foi aceito e `LPRT-03`/`LPRT-06` continuam bloqueando a prova de fio. A matriz `P0` acima registra
os 23 layouts portados, as fixtures e o que segue `H`.*
