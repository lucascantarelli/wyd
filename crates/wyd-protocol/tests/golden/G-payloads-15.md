# G-payloads-15 — UpdateEtc

- **Família:** payloads
- **Opcode:** UpdateEtc (`0x0337`), S2C, 48 B
- **Origem:** sessão `captura-gm-2026-12-31-05` (cenário `F-gm`), capturada em `2026-12-31T18:33:58Z`
- **Build:** `WYD.exe` 7662, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`
- **Operador:** `Automacao Dev`
- **Segunda leitura:** `concorda`, assinada por QA independente do operador
- **O que prova:** UpdateEtc S2C de 48 B (Type=0x0337, ID=118): corpo de 36 B com Hold em +12, Exp em +16, Learn em +24, bonus em +32..+40 e Coin em +40.
- **Anonimização:** sem dado sensível.
- **Frame:** `G-payloads-15.json` (bytes selados, `wireBytes`), SHA-256 `467d760ff065105ee4188d203f6dca54bfd3fcbbdbb91bb31ad4b2af8de1962f`
- **Teste consumidor:** `crates/wyd-protocol/tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam`
