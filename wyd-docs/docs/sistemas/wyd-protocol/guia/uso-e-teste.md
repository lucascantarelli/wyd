> Pergunta: "como executo o `wyd-protocol` hoje, como uso o codec e como provo uma família de bytes?"
> Público: Desenvolvedor do `wyd-protocol`, QA e pesquisa do cliente
> Dono: equipe do wyd-protocol
> Base: `crates/wyd-protocol/` (medido em 2026-12-04); `plano-de-testes.md`; `goldens/como-capturar.md`; `lacunas.md` §2
> Revisado em: 2026-12-04

**Estado:** proposto (2026-11-30); **codec, wire e payloads implementados em 2026-12-04** (`V`, 24
`.rs`, 35 funções públicas, 3 alvos e 79 testes). A seção 1 descreve o que roda hoje; a seção 3
descreve a prova que ainda falta.

## 1. Rodar e testar hoje (`V`, 2026-12-04)

```bash
cargo test --manifest-path crates/wyd-protocol/Cargo.toml --locked
cargo test --manifest-path crates/wyd-protocol/Cargo.toml --all-targets
cargo clippy --manifest-path crates/wyd-protocol/Cargo.toml --all-targets -- -D warnings
```

O crate tem 24 arquivos `.rs` (`codec`, `error`, `wire`, `payload` e tabelas geradas) e 35 funções
públicas. A suíte soma **79 testes**: 57 de lib, 10 de `golden_pacotes`, 8 de `hardening_codec` e 4 de
`integracao_roundtrip`. Os fixtures são sintéticos e versionados; não são golden de captura e não provam
o handshake. O crate é biblioteca pura: sem binário, servidor ou comando de captura — a CLI fica em
`wyd-client/tools`.

Não existe `Cargo.toml` de workspace na raiz — por isso todo comando usa `--manifest-path` ou é rodado
dentro de `crates/wyd-protocol/`.

## 2. Usar o codec

O frame chega **selado**; a ordem do pipeline é `FrameBuffer`/`split_frame` → `decode_in_place` →
`inspect`/`inspect_exact` → `require_ported` → `T::decode_checked`. O payload atravessa tipado e
validado, e a reação a erro é de `wyd-net`, não do crate.

```rust
use wyd_protocol::{decode_in_place, inspect_exact, Action, FrameBuffer, Opcode, WirePayload};

let mut buffer = FrameBuffer::new();
buffer.extend(&read);
while let Some(mut frame) = buffer.next_frame()? {
    let _checksum = decode_in_place(&mut frame)?;
    let valid = inspect_exact(&frame)?;
    if valid.opcode == Opcode::Action {
        let action = Action::decode_checked(&frame)?;
        // usar action; _checksum fica para a política de wyd-net
    }
}
```

Para um frame isolado, `Header::decode_checked` valida o `Size` e a presença do corpo; use
`split_frame_exact`/`inspect_exact` quando bytes depois do frame precisam ser recusados:

```rust
use wyd_protocol::{Header, split_frame_exact};

let header = Header::decode_checked(&clear_frame)?;
let (same_header, declared) = split_frame_exact(&clear_frame)?;
assert_eq!(header, same_header);
assert_eq!(declared, header.frame_len()?);
```

A superfície, os limites e o que o chamador pode assumir estão no
[contrato do codec](../referencia/contrato-do-codec.md) §1, §3 e §5.

## 3. Provar uma família de bytes

O caminho é o de `goldens/como-capturar.md`, e a prova só existe depois da segunda leitura:

1. **Capturar** com o procedimento aprovado (`LPRT-10`): frame datado, conta/nome/IP anonimizados.
2. **Segunda leitura** aprova; sem ela nada entra e a lacuna continua bloqueada.
3. **Alocar o ID** `G-<familia>-<nn>` no [catálogo](../goldens/catalogo.md) §3, com o que o byte prova.
4. **Guardar** o frame anonimizado e a ficha resumida em `tests/golden/`.
5. **Escrever o teste** que consome o golden e citá-lo na linha do catálogo.

| Alvo implementado | O que prova | Testes |
|---|---|---:|
| lib (`src/**/*.rs`) | offsets, limites, checksum, taxonomia, payloads e catálogo | 57 |
| `golden_pacotes` | fixtures sintéticas de login, ação, personagem e header | 10 |
| `hardening_codec` | sem panic, `FrameBuffer`, `*_exact`, `decode_checked`, string fixa e 256 `KeyWord` | 8 |
| `integracao_roundtrip` | pacote completo e os 23 layouts no fio | 4 |
| `tests/golden/` de captura | bytes com origem de cliente | 0 |

O que cada teste precisa provar (sete comportamentos, do checksum recusado ao gerador reprodutível) está
em `planejamento-0.1.0/wyd-protocol/docs/planos/plano-de-testes.md` §"O que cada teste precisa provar".
Cobertura mínima: 85% por capacidade, com código gerado fora da métrica de linha (`LPRT-15`).

A ordem de implementação segue a prova: confirmar que a página de `wire/`/`payloads/` da família já é
`aceita` (se não, o primeiro entregável é a captura), escrever o teste de contrato contra o golden antes
do código, provar roundtrip e fuzz e, na mesma entrega, atualizar o catálogo e a lacuna.

## 4. O que ainda não dá para fazer

- **Capturar:** a captura A1 está autorizada desde 2026-11-23 e não executada; o ECAP e o peer A1
  existem, mas faltam operador nomeado e segunda leitura (`LPRT-03`, `LPRT-06`).
- **Medir cobertura:** nenhum job mede cobertura deste crate; o job `esqueleto` do CI roda fmt, clippy e
  teste.
- **Regenerar o catálogo:** o gerador `gen-protocol.mjs` está apenas em `deprecated/`; a tabela de 198
  opcodes está congelada no crate e não é regenerada nesta árvore.
