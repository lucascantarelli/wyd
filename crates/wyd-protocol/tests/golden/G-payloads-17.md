# G-payloads-17 — SendItem

- **Família:** payloads
- **Opcode:** SendItem (`0x0182`), S2C, 24 B
- **Origem:** sessão `captura-gm-2026-12-31-05` (cenário `F-gm`), capturada em `2026-12-31T18:33:58Z`
- **Build:** `WYD.exe` 7662, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`
- **Operador:** `Automacao Dev`
- **Segunda leitura:** `concorda`, assinada por QA independente do operador
- **O que prova:** SendItem S2C de 24 B (Type=0x0182, ID=118): inv_type em +12, slot em +14 e STRUCT_ITEM de 8 B em +16..+24.
- **Anonimização:** sem dado sensível.
- **Frame:** `G-payloads-17.json` (bytes selados, `wireBytes`), SHA-256 `1fb181c5524de0bb9561a40af0be0b13ad89cdfe87012a0c399e91b505a6172d`
- **Teste consumidor:** `crates/wyd-protocol/tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam`
