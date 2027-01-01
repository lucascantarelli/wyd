> Pergunta: "qual é o contrato do codec — tipos, entradas, saídas, erros e limites — e o que ainda não é fato?"
> Público: Desenvolvedor do `wyd-protocol`, `wyd-net` e `wyd-core`
> Dono: equipe do wyd-protocol

**Estado:** vigente (2026-12-18); `P0`–`P5` executados, plano de camadas concluído e gerador versionado `LPRT-16` entregue. Superfície implementada (`V`: 40 `.rs` em `src/` — 37 da biblioteca e 3 do comando gerador —, 11 `.rs` de teste, 4 alvos, 49 funções públicas, 28 layouts e 124 testes). `LPRT-03`/`LPRT-06` fecharam em 2026-12-16 como decisão de escopo/registro; a `P3` renomeou codec/payloads por assunto em português e preservou os bytes sintéticos; a `P4` isolou `gerado/` com teste de integridade, a `P5` adicionou propriedade/fuzz de tamanho e guardas de IO e de 300 linhas e o gerador versionado lê `entrada/7662/` com teste de diff. As capturas reais do `WYD.exe` foram executadas; 29 sessões têm segunda leitura `concorda` e 21 goldens anonimizados estão em `tests/golden/` (`goldens/catalogo.md` §1: 3 de 5 famílias); B/C, origem da `KeyWord` e o restante dos opcodes seguem pendentes, sem dados inventados.

Esta página é a **consulta rápida** do contrato do crate. Ela não é dona de offset, largura ou terminador:
esses fatos pertencem às páginas de `wire/` e `payloads/` e só valem com golden — nenhuma delas existe
ainda (`wyd-protocol-0.1.0.md` §4 é teto). O que falta provar está em §3; quando a falta é decisão, o
`LPRT-nn` está nomeado; quando é byte, o que falta é golden.

## 1. Superfície implementada

| Unidade | API realizada | Invariante |
|---|---|---|
| `wire` | `Header`, `ValidFrame`, `Header::decode_checked`, `FrameBuffer`, `split_frame`, `split_frame_exact`, `inspect`, `inspect_exact`, `validate_size` | `HEADER_SIZE = 12`; `Size` em `[12, 8192]`; frame parcial é estado; bytes excedentes são erro em `*_exact` |
| `codec` | `codec::{ofuscacao,checksum,numero}`; `decode_in_place`, `encode_in_place`, `check_checksum`, `verify_checksum`, `ChecksumPolicy`, `ChecksumOutcome`, `WireField` | `Strict` recusa divergência; `Tolerant` preserva `Mismatch`; stateless, sem I/O, sem `unsafe` |
| `payload` | `WirePayload::decode_checked`, `require_ported`, `is_ported`, `ported_opcodes`, `declared_len`, `nul_trimmed`, `write_fixed_string`, `fixed_string`; módulos por assunto em português | 28 layouts portados; opcode/tamanho errados são recusados; string é `char[N]` cru, sem UTF-8 (o servidor codifica nomes em `CP1252` com `\0`) |
| `erro` | `ProtocolError`, `ErrorClass`, `ProtocolError::class` | recuperável × fatal; o crate classifica, `wyd-net` reage |
| `gerado` | `gerado::{opcodes,palavras}`; `Opcode` (198), `Flow`, `Opcode::ALL`, `Opcode::accepts`, `KEY_TABLE` | tabela congelada em `src/gerado/`; gerador versionado `wyd-protocol-gerar` (`src/bin/gerar/`) lê `entrada/7662/` (versão 7662) e verifica diff com `--verificar`; direção vem da tabela; `tests/contrato/gerado.rs` fixa o digest FNV-1a e o diff |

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
assert_eq!(ported_opcodes().count(), 28);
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

A taxonomia foi decidida (`LPRT-13`): quatro fronteiras (`Header`, `Frame`, `Transform`,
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
contrato está incompleto.

## 3. Decidido × provado

| Assunto | Decidido (data) | Código | Prova de captura |
|---|---|---|---|
| Checksum divergente | recusar em `Strict` | `check_checksum` + `limites` | falta golden de frame corrompido |
| Leitura do fio | explícita, sem `unsafe` (`LPRT-05`) | `Header`/`Frame` + testes de offset | offsets do legado; 21 goldens aceitos em `tests/golden/`, abertura em `G-wire-01` (`LPRT-03` fechada como escopo/registro) |
| Limite de frame | `Size = 8192` aceito; acima, erro (`LPRT-07`) | `validate_size` + `limites` | borda exige golden (`LPRT-10`) |
| `Type` desconhecido | `UnknownType`; reação é de `wyd-net` (`LPRT-08`) | `inspect`/`inspect_exact` | falta golden de opcode real |
| Payload | tipado e validado; bytes crus não saem (`LPRT-18`) | 28 layouts + roundtrip | 19 payloads com golden em `tests/golden/`; B/C e demais opcodes pendentes (`LPRT-06` fechada como escopo/registro) |
| Ofuscação | XOR por tabela; não é criptografia (`LPRT-17`) | `encode_in_place`/`decode_in_place` | falta exemplo de captura |
| Strings | sem transcodificação no codec; `char[N]` e servidor em `CP1252` com `\0` (`LPRT-06`) | `fixed_string`/`write_fixed_string` + `dominio/encodacao.rs` | captura real executada em 2026-12-20/21, aceite pendente (`LPRT-06` fechada como escopo/registro) |
| `KeyWord` | recebida do chamador (`LPRT-03`) | 256 valores em `limites` | abertura em `G-wire-01`, origem da semente pendente (`LPRT-03` fechada como escopo/registro) |
| Catálogo | 198 opcodes congelados; total medido do gerador | `Opcode::ALL` em `gerado/opcodes.rs` | gerador versionado em `src/bin/gerar/` sobre `entrada/7662/`; integridade e diff fixados em `tests/contrato/gerado.rs` |

`LPRT-03` e `LPRT-06` fecharam em 2026-12-16 como decisão de escopo/registro, com a seleção e a entrada
em cena implementadas e provadas no e2e do `wyd-server`; as capturas reais foram executadas em
2026-12-20/21 (A1 completa em 2026-12-21; `registro-do-cliente.md` §7.3), mas não há segunda leitura de
QA nem golden aceito. O que falta é a aceitação pelo processo de `LPRT-10`, com operador distinto e
segunda leitura, para aceitar goldens; as demais linhas com “falta golden” não são lacuna aberta.

## 4. O que esta referência não decide

| Assunto | Dono |
|---|---|
| Roteamento, sessão, timeout e rate-limit | `wyd-net` |
| Regra de jogo, dano, EXP e drop | `wyd-core` / `wyd-sim` |
| Captura em produção e ferramenta de captura | `wyd-ops` / `wyd-client` |
| Offset, tipo e terminador de cada campo | páginas de `wire/` e `payloads/`, com golden |
| Total de opcodes publicado | tabela congelada + gerador, com proveniência por linha (`LPRT-16`, `LPRT-20`) |

## 5. Erros: o que o chamador pode assumir

1. **Nenhum panic em decode** (`RNF-PRT-003`): entrada hostil até o limite produz erro, não queda; `limites` percorre todo prefixo e todo `Size` válido; `tests/propriedade.rs` cobre tamanhos válidos/inválidos e bytes aleatórios com PRNG determinístico, e `tests/qualidade/guardas.rs` prova que `src/` não faz IO fora do comando em `src/bin/gerar/` e não passa de 300 linhas fora de `src/gerado/`.
2. **Nenhum `unsafe`** na leitura do fio (`RNF-PRT-002`); o crate declara `unsafe_code = "forbid"`.
3. **Determinismo** (`RNF-PRT-001`): o mesmo input produz o mesmo output em qualquer plataforma.
4. **Erro classificado**: `ProtocolError::class` diz se é recuperável ou fatal; a política de conexão não é dele.
5. **Sem vazamento de bytes**: o chamador recebe tipo validado, nunca fatia crua do buffer.

A prova de cada um está nos alvos de [guia de uso e teste](../guia/uso-e-teste.md) §3. Nenhum deles é
golden de captura; o que falta é o byte do cliente 7662.
