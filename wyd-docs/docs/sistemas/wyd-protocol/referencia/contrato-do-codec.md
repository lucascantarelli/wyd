> Pergunta: "qual é o contrato do codec — tipos, entradas, saídas, erros e limites — e o que ainda não é fato?"
> Público: Desenvolvedor do `wyd-protocol`, `wyd-net` e `wyd-core`
> Dono: equipe do wyd-protocol
> Base: [componentes](../arquitetura/componentes.md); `requisitos.md` `RF-PRT`/`RNF-PRT`; `lacunas.md` §2; plano diretor §1.4
> Revisado em: 2026-12-04

**Estado:** proposto (2026-11-30); **superfície implementada em 2026-12-04** (`V`, 24 `.rs`, 35
funções públicas, 3 alvos e 79 testes). O que falta é o golden de captura que prova os offsets do
handshake (`LPRT-03`/`LPRT-06`).

Esta página é a **consulta rápida** do contrato do crate. Ela não é dona de offset, largura ou terminador:
esses fatos pertencem às páginas de `wire/` e `payloads/` e só valem com golden — nenhuma delas existe
ainda (`wyd-protocol-0.1.0.md` §4 é teto). O que falta provar está em §3; quando a falta é decisão, o
`LPRT-nn` está nomeado; quando é byte, o que falta é golden.

## 1. Superfície implementada (`V`, 2026-12-04)

| Unidade | API realizada | Invariante |
|---|---|---|
| `wire` | `Header`, `ValidFrame`, `Header::decode_checked`, `FrameBuffer`, `split_frame`, `split_frame_exact`, `inspect`, `inspect_exact`, `validate_size` | `HEADER_SIZE = 12`; `Size` em `[12, 8192]`; frame parcial é estado; bytes excedentes são erro em `*_exact` |
| `codec` | `decode_in_place`, `encode_in_place`, `check_checksum`, `verify_checksum`, `ChecksumPolicy`, `ChecksumOutcome` | `Strict` recusa divergência; `Tolerant` preserva `Mismatch`; stateless, sem I/O, sem `unsafe` |
| `payload` | `WirePayload::decode_checked`, `require_ported`, `is_ported`, `ported_opcodes`, `declared_len`, `nul_trimmed`, `write_fixed_string`, `fixed_string` | 23 layouts portados; opcode/tamanho errados são recusados; string é `char[N]` cru, sem UTF-8 |
| `error` | `ProtocolError`, `ErrorClass`, `ProtocolError::class` | recuperável × fatal; o crate classifica, `wyd-net` reage |
| `generated` | `Opcode` (198), `Flow`, `Opcode::ALL`, `Opcode::accepts`, `KEY_TABLE` | tabela congelada; direção vem da tabela; total não é herdado do legado |

### 1.1 Enquadramento e stream

`FrameBuffer` acumula leituras TCP e entrega um frame por vez, sem drenar bytes quando o `Size` é
inválido. O frame sai **selado**; a desofuscação vem antes de `inspect_exact`.

```rust
use wyd_protocol::{decode_in_place, inspect_exact, FrameBuffer};

let mut buffer = FrameBuffer::new();
buffer.extend(&read);
while let Some(mut frame) = buffer.next_frame()? {
    let _checksum = decode_in_place(&mut frame)?;
    let valid = inspect_exact(&frame)?; // recusa bytes depois do Size
    // valid.header, valid.opcode
}
```

`Header::decode_checked` valida `Size` e a presença do frame declarado; ele não substitui o checksum:

```rust
use wyd_protocol::Header;

let header = Header::decode_checked(&clear_frame)?;
let declared = header.frame_len()?;
```

### 1.2 Checksum observável

```rust
use wyd_protocol::{check_checksum, ChecksumOutcome, ChecksumPolicy};

let outcome = check_checksum(computed, header.checksum, ChecksumPolicy::Tolerant)?;
if let ChecksumOutcome::Mismatch { computed, declared } = outcome {
    // diagnóstico: os dois valores ficam disponíveis
}
```

### 1.3 Payload com opcode e tamanho validados

`WirePayload::decode_checked` exige que o `HEADER` seja do opcode e do `WIRE_LEN` do tipo. Para um
opcode sem layout documentado, `Unported` é recuperável e nunca vira parse.

```rust
use wyd_protocol::{is_ported, ported_opcodes, require_ported, Action, Opcode, WirePayload};

let action = Action::decode_checked(&clear_frame)?;
let len = require_ported(Opcode::Action)?;
assert!(is_ported(Opcode::Action));
assert_eq!(ported_opcodes().count(), 23);
```

### 1.4 String `char[N]`

`write_fixed_string` só zera o destino depois de confirmar que a string cabe; em erro, o destino fica
intacto.

```rust
use wyd_protocol::{fixed_string, write_fixed_string};

let name: [u8; 16] = fixed_string(b"Hero")?; // padding NUL
let mut field = [0xAAu8; 16];
write_fixed_string(&mut field, b"Hero")?;
```

### 1.5 Direção e classificação de erro

```rust
use wyd_protocol::{ErrorClass, Flow, Opcode, ProtocolError};

assert!(Opcode::AccountLogin.accepts(Flow::Client2Game));

fn react(error: &ProtocolError) {
    match error.class() {
        ErrorClass::Recoverable => { /* aguardar mais bytes ou ignorar layout não portado */ }
        ErrorClass::Fatal => { /* encerrar o frame/conexão conforme wyd-net */ }
    }
}
```

A taxonomia foi decidida em 2026-11-20 (`LPRT-13`): quatro fronteiras (`Header`, `Frame`, `Transform`,
`Payload`) e nenhuma reação de conexão decidida dentro do crate.

## 2. Fronteira com os consumidores

| Consumidor | O que recebe | O que fornece | Dono da forma |
|---|---|---|---|
| `wyd-net` | `FrameBuffer`, `decode_in_place`, `inspect`, erro classificado, política de checksum | buffer completo por conexão, descarte e limite de conexão | `wyd-protocol` (forma), `wyd-net` (reação) |
| `wyd-core` | payload tipado por família, já validado em faixa | semântica do campo e efeito no tick | `wyd-core` |
| `wyd-server` | frame decodificado e roteável por `Type` | composição do processo e ordem de despacho | `wyd-net` |
| `wyd-bots` | o mesmo codec, em modo cliente | cenário que exercita o fio | `wyd-protocol` |
| `wyd-client` | nada — o crate não fala com o cliente | captura de referência e `strdef.bin` para nome de mensagem | `wyd-ops` (processo de captura) |

Regra da fronteira: **payloads atravessam tipados e validados**; se um consumidor precisa de offset, o
contrato está incompleto (`LPRT-18`, 2026-11-20).

## 3. Decidido × provado

| Assunto | Decidido (data) | Código | Prova de captura |
|---|---|---|---|
| Checksum divergente | recusar em `Strict` (`LPRT-02`, 2026-11-20) | `check_checksum` + `hardening_codec` | falta golden de frame corrompido |
| Leitura do fio | explícita, sem `unsafe` (`LPRT-05`) | `Header`/`Frame` + testes de offset | offsets seguem `H` (`LPRT-03`) |
| Limite de frame | `Size = 8192` aceito; acima, erro (`LPRT-07`) | `validate_size` + `hardening_codec` | borda exige golden (`LPRT-10`) |
| `Type` desconhecido | `UnknownType`; reação é de `wyd-net` (`LPRT-08`) | `inspect`/`inspect_exact` | falta golden de opcode real |
| Payload | tipado e validado; bytes crus não saem (`LPRT-18`) | 23 layouts + roundtrip | golden por família (`LPRT-06`) |
| Ofuscação | XOR por tabela; não é criptografia (`LPRT-17`) | `encode_in_place`/`decode_in_place` | falta exemplo de captura |
| Strings | sem transcodificação; `char[N]` (`LPRT-06`) | `fixed_string`/`write_fixed_string` | **bloqueada como prova** |
| `KeyWord` | recebida do chamador (`LPRT-03`) | 256 valores no `hardening_codec` | **bloqueada como prova** |
| Catálogo | 198 opcodes congelados; total medido do gerador | `Opcode::ALL` | gerador não versionado nesta árvore |

As duas linhas bloqueadas não têm captura: o ECAP e o peer A1 existem, mas não há operação com o
cliente 7662 nem segunda leitura de QA. O desbloqueio nomeado está em `lacunas.md` §2. As demais linhas
com “falta golden” não são lacuna aberta: a decisão fechou e o código existe; o que falta é o byte de
captura pelo processo de `LPRT-10`.

## 4. O que esta referência não decide

| Assunto | Dono |
|---|---|
| Roteamento, sessão, timeout e rate-limit | `wyd-net` |
| Regra de jogo, dano, EXP e drop | `wyd-core` / `wyd-sim` |
| Captura em produção e ferramenta de captura | `wyd-ops` / `wyd-client` |
| Offset, tipo e terminador de cada campo | páginas de `wire/` e `payloads/`, com golden |
| Total de opcodes publicado | tabela congelada + gerador, com proveniência por linha (`LPRT-16`, `LPRT-20`) |

## 5. Erros: o que o chamador pode assumir

1. **Nenhum panic em decode** (`RNF-PRT-003`): entrada hostil até o limite produz erro, não queda; `hardening_codec` percorre todo prefixo e todo `Size` válido.
2. **Nenhum `unsafe`** na leitura do fio (`RNF-PRT-002`); o crate declara `unsafe_code = "forbid"`.
3. **Determinismo** (`RNF-PRT-001`): o mesmo input produz o mesmo output em qualquer plataforma.
4. **Erro classificado**: `ProtocolError::class` diz se é recuperável ou fatal; a política de conexão não é dele.
5. **Sem vazamento de bytes**: o chamador recebe tipo validado, nunca fatia crua do buffer.

A prova de cada um está nos alvos de [guia de uso e teste](../guia/uso-e-teste.md) §3. Nenhum deles é
golden de captura; o que falta é o byte do cliente 7662.
