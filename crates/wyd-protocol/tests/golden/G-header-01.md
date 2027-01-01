# G-header-01 — Ping

- **Família:** enquadramento
- **Opcode:** Ping (`0x03A0`), C2S, 12 B
- **Origem:** sessão `a1-7662-2026-12-30-01` (cenário `A1`), capturada em `2026-12-30T12:53:45Z`
- **Build:** `WYD.exe` 7662, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`
- **Operador:** `Automacao Dev`
- **Segunda leitura:** `concorda`, assinada por QA independente do operador
- **O que prova:** HEADER de 12 B sem corpo: Size=12 (minimo observado nas capturas aceitas), Type=0x03A0 (Ping), ID=0; prova que o menor frame e header-only e fecha no checksum estrito.
- **Anonimização:** sem dado sensível.
- **Frame:** `G-header-01.json` (bytes selados, `wireBytes`), SHA-256 `c7eff81534ebecd4939192e0ea2ef533130a5218504b7809e24b065e963bc4e1`
- **Teste consumidor:** `crates/wyd-protocol/tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam`
