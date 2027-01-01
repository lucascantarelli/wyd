# G-payloads-12 — MessageChat

- **Família:** payloads
- **Opcode:** MessageChat (`0x0333`), S2C, 140 B
- **Origem:** sessão `skillmaster-2026-12-31-05` (cenário `F-habilidades`), capturada em `2026-12-31T21:15:08Z`
- **Build:** `WYD.exe` 7662, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`
- **Operador:** `Automacao Dev`
- **Segunda leitura:** `concorda`, assinada por QA independente do operador
- **O que prova:** MessageChat S2C de 140 B (Type=0x0333, ID=1150): texto fixo de 128 B em +12..+140, terminado por NUL; amostra "Bem-vindo a minha loja!" com o byte 0xE0 no lugar do acento.
- **Anonimização:** texto sem nomes de conta/personagem em +12..+140
- **Frame:** `G-payloads-12.json` (bytes selados, `wireBytes`), SHA-256 `32c6766ca4b1d320e46e121256a0a68e281a84062287015f0c1adb2519047daf`
- **Teste consumidor:** `crates/wyd-protocol/tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam`
