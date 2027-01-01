# G-payloads-08 — CreateMob

- **Família:** payloads
- **Opcode:** CreateMob (`0x0364`), S2C, 232 B
- **Origem:** sessão `captura-cena-2026-12-30-10` (cenário `F-cena`), capturada em `2026-12-30T14:50:09Z`
- **Build:** `WYD.exe` 7662, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`
- **Operador:** `Automacao Dev`
- **Segunda leitura:** `concorda`, assinada por QA independente do operador
- **O que prova:** CreateMob S2C de 232 B (Type=0x0364, ID=30000): MobID=8 em +16, mob_name em +18..+34 (substituido por CHR-01) e corpo de 220 B; HEADER.ID e ESCENE_FIELD.
- **Anonimização:** mob_name substituido por CHR-01 em +18..+34
- **Frame:** `G-payloads-08.json` (bytes selados, `wireBytes`), SHA-256 `fdef5911d6aaa9977320d07f0ff0bb96b20087ca6e8df8143b64e252cfe45435`
- **Teste consumidor:** `crates/wyd-protocol/tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam`
