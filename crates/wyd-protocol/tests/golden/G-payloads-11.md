# G-payloads-11 — MessagePanel

- **Família:** payloads
- **Opcode:** MessagePanel (`0x0101`), S2C, 140 B
- **Origem:** sessão `captura-gm-2026-12-31-05` (cenário `F-gm`), capturada em `2026-12-31T18:33:58Z`
- **Build:** `WYD.exe` 7662, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`
- **Operador:** `Automacao Dev`
- **Segunda leitura:** `concorda`, assinada por QA independente do operador
- **O que prova:** MessagePanel S2C de 140 B (Type=0x0101, ID=0): texto fixo de 128 B em +12..+140, terminado por NUL, com padding zero; amostra "GM: ok".
- **Anonimização:** texto sem nomes de conta/personagem em +12..+140
- **Frame:** `G-payloads-11.json` (bytes selados, `wireBytes`), SHA-256 `da6d02b38d6c2981b174205bc032d4551c1a3f3e25b56f1c4ca0efb5b48f8521`
- **Teste consumidor:** `crates/wyd-protocol/tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam`
