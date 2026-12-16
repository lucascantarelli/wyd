> Pergunta: "como executo o `wyd-protocol` hoje, como uso o codec e como provo uma família de bytes?"
> Público: Desenvolvedor do `wyd-protocol`, QA e pesquisa do cliente
> Dono: equipe do wyd-protocol

**Estado:** vigente (2026-12-16); `P0`, `P1` e `P2` executados. Superfície implementada (`V`: 35 `.rs`, 44 funções públicas, 2 alvos de integração, 26 layouts e 88 testes). A seção 1 descreve o que roda hoje; a seção 3
descreve a prova que ainda falta.

## 1. Rodar e testar hoje

```bash
cargo test --manifest-path crates/wyd-protocol/Cargo.toml --locked
cargo test --manifest-path crates/wyd-protocol/Cargo.toml --all-targets
cargo clippy --manifest-path crates/wyd-protocol/Cargo.toml --all-targets -- -D warnings
```

O crate tem 35 arquivos `.rs` (`modelo`, `quadro`, `codec`, `error`, `payload`, `wire` de
compatibilidade e tabelas geradas) e 44 funções públicas. A suíte soma **88 testes**: 64 de lib, 10
de `pacotes`, 10 de `limites` e 4 de `roundtrip`. Os fixtures são sintéticos e versionados; não são
golden de captura e não provam o handshake. O crate é biblioteca pura: sem binário, servidor ou
comando de captura — a CLI `wyd-captura` não existe na árvore.

O workspace Cargo é único na raiz; os comandos usam `--manifest-path` ou `cargo test -p wyd-protocol`.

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
| lib (`src/**/*.rs`) | offsets, limites, quadro (leitura/escrita/validação), checksum, taxonomia, payloads (inclui seleção/entrada em cena) e catálogo | 64 |
| `contrato` (assunto `pacotes`) | fixtures sintéticas de login, ação, personagem e header | 10 |
| `contrato` (assunto `limites`) | sem panic, `*_exact`, `decode_checked`, string fixa, 256 `KeyWord`, contrato de erro dos 26 payloads (inclui header-only) e `Size`/truncamento do codec | 10 |
| `integracao` (assunto `roundtrip`) | pacote completo e os 26 layouts no fio | 4 |
| `tests/golden/` de captura | bytes com origem de cliente | 0 |

O que cada teste precisa provar (sete comportamentos, do checksum recusado ao gerador reprodutível) está
em `planejamento-0.1.0/wyd-protocol/docs/planos/plano-de-testes.md` §"O que cada teste precisa provar".
Cobertura mínima: 85% por capacidade, com código gerado fora da métrica de linha (`LPRT-15`).

A ordem de implementação segue a prova: confirmar que a página de `wire/`/`payloads/` da família já é
`aceita` (se não, o primeiro entregável é a captura), escrever o teste de contrato contra o golden antes
do código, provar roundtrip e fuzz e, na mesma entrega, atualizar o catálogo e a lacuna.

## 4. O que ainda não dá para fazer

- **Capturar:** a captura A1 está autorizada e não executada; o ECAP e o peer A1
  existem, mas faltam operador nomeado e segunda leitura. `LPRT-03`/`LPRT-06` fecharam como decisão de
  escopo/registro em 2026-12-16; a captura real do `WYD.exe` segue evidência operacional pendente.
- **Medir cobertura:** nenhum job mede cobertura deste crate; o job `esqueleto` do CI roda fmt, clippy e
  teste.
- **Gerador:** `tools/protocol/gen-protocol.mjs` existe apenas em referência do jogo e não está
  versionado nesta árvore; a tabela de 198 opcodes está congelada no crate e não é regenerada.
