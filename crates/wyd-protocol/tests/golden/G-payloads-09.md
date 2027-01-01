# G-payloads-09 — PKInfo

- **Família:** payloads
- **Opcode:** PKInfo (`0x0166`), S2C, 16 B
- **Origem:** sessão `captura-cena-2026-12-30-10` (cenário `F-cena`), capturada em `2026-12-30T14:50:09Z`
- **Build:** `WYD.exe` 7662, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`
- **Operador:** `Automacao Dev`
- **Segunda leitura:** `concorda`, assinada por QA independente do operador
- **O que prova:** PKInfo S2C de 16 B (Type=0x0166, ID=8): MSG_STANDARDPARM com parm=0 em +12..+16.
- **Anonimização:** sem dado sensível.
- **Frame:** `G-payloads-09.json` (bytes selados, `wireBytes`), SHA-256 `011e1328a705ca59ce5e6216b5838384bcdf74c2fb5354f12c74c3556ef34df7`
- **Teste consumidor:** `crates/wyd-protocol/tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam`
