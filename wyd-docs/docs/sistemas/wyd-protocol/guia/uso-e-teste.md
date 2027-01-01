> Pergunta: "como executo o `wyd-protocol` hoje, como uso o codec e como provo uma família de bytes?"
> Público: Desenvolvedor do `wyd-protocol`, QA e pesquisa do cliente
> Dono: equipe do wyd-protocol

**Estado:** vigente (2026-12-21); `P0`–`P5` executados, plano de camadas concluído e gerador versionado `LPRT-16` entregue. Superfície implementada (`V`: 40 `.rs` em `src/` — 37 da biblioteca e 3 do comando gerador —, 11 `.rs` de teste, 4 alvos, 49 funções públicas, 28 layouts e 124 testes). O último pendente do mapa de migração (`error.rs` → `erro.rs`) foi fechado em 2026-12-18, com `lib.rs` reexportando `erro::{ErrorClass, ProtocolError}` e guarda de nome em `guardas.rs`. Capturas reais executadas: 29 sessões com segunda leitura `concorda` e 21 goldens anonimizados em `tests/golden/` (`goldens/catalogo.md` §1: 3 de 5 famílias); a seção 1 descreve o que roda hoje e a seção 3, o que ainda falta (B/C, origem da `KeyWord` e o restante dos opcodes).

## 1. Rodar e testar hoje

```bash
cargo test --manifest-path crates/wyd-protocol/Cargo.toml --locked
cargo test --manifest-path crates/wyd-protocol/Cargo.toml --all-targets
cargo clippy --manifest-path crates/wyd-protocol/Cargo.toml --all-targets -- -D warnings
cargo run --manifest-path crates/wyd-protocol/Cargo.toml --bin wyd-protocol-gerar -- --verificar
cargo test -p wyd-server --test e2e login_do_binario
```

O crate tem 40 arquivos `.rs` (`modelo`, `quadro`, `codec` com `ofuscacao`/`checksum`/`numero`,
`erro`, `payload` por assunto em português, `wire` de compatibilidade, `gerado` com as tabelas
congeladas e o comando `src/bin/gerar/`) e 49 funções públicas. A suíte soma **124 testes**: 80 de lib,
11 de `pacotes`, 10 de `limites`, 5 de `gerado`, 1 de `goldens`, 8 de `guardas`, 6 de `roundtrip` e 3 de `propriedade`.
Os fixtures são sintéticos e versionados; não são golden de captura e não provam o handshake. O crate é
biblioteca pura — sem servidor ou comando de captura — e tem o comando `wyd-protocol-gerar` em
`src/bin/gerar/` para gerar/verificar as tabelas a partir de `entrada/7662/`; a CLI `wyd-captura`
existe em `wyd-client/tools/`; 29 sessões têm segunda leitura `concorda` e 21 geraram goldens anonimizados em `tests/golden/`.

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
| lib (`src/**/*.rs`) | offsets, limites, quadro (leitura/escrita/validação), checksum, taxonomia, payloads (inclui seleção/entrada em cena e troca de canal), catálogo e tabelas geradas | 80 |
| `contrato` (assunto `pacotes`) | fixtures sintéticas de login, ação, personagem e header; bytes preservados após a `P3` | 11 |
| `contrato` (assunto `limites`) | sem panic, `*_exact`, `decode_checked`, string fixa, 256 `KeyWord`, contrato de erro dos 28 payloads (inclui header-only) e `Size`/truncamento do codec | 10 |
| `contrato` (assunto `gerado`) | digest FNV-1a dos 198 opcodes e de `KEY_TABLE`, isolamento de `src/gerado/`, metadados de gerador/versão/comando, diff zerado de `--verificar` contra `entrada/7662/` e reprovação de tabela divergente | 5 |
| `contrato` (assunto `guardas`) | varredura de `src/` contra IO/dependências com dispensa restrita a `src/bin/gerar/`, teto de 300 com `src/gerado/` dispensado (prova sintética 300/301/302) e nome em português do módulo de erro (`src/erro.rs`, sem `src/error.rs`) | 8 |
| `integracao` (assunto `roundtrip`) | pacote completo, os 28 layouts no fio, módulos em português e tabelas geradas alimentando o fio | 6 |
| `propriedade` | `Size` válido em ida/volta, inválido com erro tipado e bytes aleatórios sem panic (xorshift determinístico) | 3 |
| `tests/golden/` de captura | 21 frames anonimizados em 3 famílias; `contrato/goldens.rs` refaz o pipeline e a reselagem | 1 |
| **Total** |  | **124** |

O que cada teste precisa provar (sete comportamentos, do checksum recusado ao gerador reprodutível) está
em `planejamento-0.1.0/wyd-protocol/docs/planos/plano-de-testes.md` §"O que cada teste precisa provar".
Cobertura mínima: 85% por capacidade, com código gerado fora da métrica de linha (`LPRT-15`).

A ordem de implementação segue a prova: confirmar que a página de `wire/`/`payloads/` da família já é
`aceita` (se não, o primeiro entregável é a captura), escrever o teste de contrato contra o golden antes
do código, provar roundtrip e fuzz e, na mesma entrega, atualizar o catálogo e a lacuna.

## 4. O que ainda não dá para fazer

- **Capturar:** as capturas B/C (texto acentuado) não foram executadas; 10 sessões com bruto seguem
  sem `concorda` e não geram golden. A origem da `KeyWord` e o restante dos opcodes portados seguem
  pendentes; `LPRT-03`/`LPRT-06` fecharam como decisão de escopo/registro em 2026-12-16.
- **Medir cobertura:** nenhum job mede cobertura deste crate; o job `esqueleto` do CI roda fmt, clippy e
  teste. Para medir localmente, use `--ignore-filename-regex 'gerado'`.
- **Gerador:** o comando Rust `wyd-protocol-gerar` (`src/bin/gerar/`) lê a entrada versionada
  `entrada/7662/opcodes.tsv` e `entrada/7662/palavras.txt` (versão 7662) e gera
  `src/gerado/{opcodes,palavras}.rs` de forma determinística; `cargo run -p wyd-protocol --bin
  wyd-protocol-gerar -- --verificar` reporta o diff, e `cargo test -p wyd-protocol --all-targets`
  executa a reprodução, o caso negativo de diff e a integridade em `tests/contrato/gerado.rs`. O
  gerador histórico `deprecated/tools/protocol/gen-protocol.mjs` ficou fora da árvore. A `P5`
  (2026-12-17) fechou o verificável sem captura (roundtrip dos 28, propriedade/fuzz e guardas); os 21
  goldens anonimizados cobrem a abertura do handshake, enquadramento e 19 payloads, restando B/C e a
  origem da `KeyWord`, sem dados inventados.
