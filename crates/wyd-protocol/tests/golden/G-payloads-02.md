# G-payloads-02 — AccountSecure

- **Família:** payloads
- **Opcode:** AccountSecure (`0x0FDE`), C2S, 32 B
- **Origem:** sessão `captura-login-2026-12-30-02` (cenário `F-login`), capturada em `2026-12-30T12:49:45Z`
- **Build:** `WYD.exe` 7662, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`
- **Operador:** `Automacao Dev`
- **Segunda leitura:** `concorda`, assinada por QA independente do operador
- **O que prova:** AccountSecure C2S de 32 B (Type=0x0FDE, ID=0): corpo de 20 B com numeric_token em +12..+18 (zerado), unknown em +18..+28 e change_numeric em +28..+32.
- **Anonimização:** numeric_token zerado em +12..+18
- **Frame:** `G-payloads-02.json` (bytes selados, `wireBytes`), SHA-256 `cac2d6da21d0e3b49eb0d9a3a5f8932875f88b7f2f7129faa4c17507415c3852`
- **Teste consumidor:** `crates/wyd-protocol/tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam`
