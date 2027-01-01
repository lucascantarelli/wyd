# G-payloads-18 — ShopList

- **Família:** payloads
- **Opcode:** ShopList (`0x017C`), S2C, 236 B
- **Origem:** sessão `skillmaster-2026-12-31-05` (cenário `F-habilidades`), capturada em `2026-12-31T21:15:08Z`
- **Build:** `WYD.exe` 7662, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`
- **Operador:** `Automacao Dev`
- **Segunda leitura:** `concorda`, assinada por QA independente do operador
- **O que prova:** ShopList S2C de 236 B (Type=0x017C, ID=30000): ShopType em +12, 27 STRUCT_ITEM a partir de +16 e Tax em +232..+236.
- **Anonimização:** sem dado sensível.
- **Frame:** `G-payloads-18.json` (bytes selados, `wireBytes`), SHA-256 `f72d16176b20eeab91c8c4f807b8831edeae95d71787af629667f1f9af6e0b08`
- **Teste consumidor:** `crates/wyd-protocol/tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam`
