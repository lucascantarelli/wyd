# G-payloads-16 — UpdateScore

- **Família:** payloads
- **Opcode:** UpdateScore (`0x0336`), S2C, 152 B
- **Origem:** sessão `captura-gm-2026-12-31-05` (cenário `F-gm`), capturada em `2026-12-31T18:33:58Z`
- **Build:** `WYD.exe` 7662, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`
- **Operador:** `Automacao Dev`
- **Segunda leitura:** `concorda`, assinada por QA independente do operador
- **O que prova:** UpdateScore S2C de 152 B (Type=0x0336, ID=118): STRUCT_SCORE em +12..+60, Affect em +62..+126, CurrHp/CurrMp em +136/+140 e cauda 0xCC em +148..+152.
- **Anonimização:** sem dado sensível.
- **Frame:** `G-payloads-16.json` (bytes selados, `wireBytes`), SHA-256 `f58c4f45ca600fe0a0b27587a54229c10ef8cb1bc6ea6203fa3b16712c7cb1e4`
- **Teste consumidor:** `crates/wyd-protocol/tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam`
