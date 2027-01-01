# G-payloads-04 — CNFCharacterLogin

- **Família:** payloads
- **Opcode:** CNFCharacterLogin (`0x0114`), S2C, 1832 B
- **Origem:** sessão `captura-cena-2026-12-30-10` (cenário `F-cena`), capturada em `2026-12-30T14:50:09Z`
- **Build:** `WYD.exe` 7662, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`
- **Operador:** `Automacao Dev`
- **Segunda leitura:** `concorda`, assinada por QA independente do operador
- **O que prova:** CNFCharacterLogin S2C de 1832 B (Type=0x0114, ID=30000): pos_x=2096/pos_y=2096 em +12/+14, mob_name em +16..+32 (substituido por CHR-01), slot em +1040 e client_id=8 em +1042.
- **Anonimização:** mob_name substituido por CHR-01 em +16..+32
- **Frame:** `G-payloads-04.json` (bytes selados, `wireBytes`), SHA-256 `de7a524aba6aaa92a1374617f50717a02b40131c798339e87c4871263a583ab6`
- **Teste consumidor:** `crates/wyd-protocol/tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam`
