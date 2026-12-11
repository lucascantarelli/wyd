> Pergunta: "quais unidades de código o `wyd-protocol` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-protocol`
> Dono: equipe do wyd-protocol
> Base: `wyd-protocol-0.1.0.md` §1.4, §5.2, §6.2; `crates/wyd-protocol/src` (medido em 2026-12-04)
> Revisado em: 2026-12-04

**Estado:** proposto (2026-11-25); **codec, wire, payloads, erros e hardening implementados em
2026-12-04** (`V`, 24 `.rs`, 35 funções públicas, 3 alvos `[[test]]`, 4 arquivos `.rs` de teste e 79
testes). As unidades abaixo descrevem o código realizado; o handshake real continua sem golden.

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
- **Invariantes:** gerado fica fora da métrica de linha (`LPRT-15`); total medido do gerador, nunca herdado do legado (198 é piso); a tabela é congelada e não se regenera sem ADR.
- **Depende de:** nenhum (dados).
- **Testes:** `Opcode::from_wire` para todas as variantes e ausência de duplicata em `hardening_codec`.
- **Risco:** alto — tabela divergente quebra o fio.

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
    ├── common/mod.rs          # factory de pacote selado
    ├── golden/pacotes.rs      # goldens sintéticos
    ├── integracao/roundtrip.rs # testes de roundtrip
    ├── hardening.rs           # testes de hardening
    └── fixtures/cliente/      # JSON sintético, sem captura real
```

*Página de arquitetura. As unidades existem em `crates/wyd-protocol/src/`; nenhum golden de captura
foi aceito e `LPRT-03`/`LPRT-06` continuam bloqueando a prova de fio.*
