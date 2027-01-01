# G-payloads-13 — MessageWhisper

- **Família:** payloads
- **Opcode:** MessageWhisper (`0x0334`), C2S, 160 B
- **Origem:** sessão `captura-gm-2026-12-31-05` (cenário `F-gm`), capturada em `2026-12-31T18:33:58Z`
- **Build:** `WYD.exe` 7662, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`
- **Operador:** `Automacao Dev`
- **Segunda leitura:** `concorda`, assinada por QA independente do operador
- **O que prova:** MessageWhisper C2S de 160 B (Type=0x0334, ID=118): destinatario gm em +12..+28, texto em +28..+156 e cor em +156..+160; comando "set hp 1" no texto.
- **Anonimização:** texto sem nomes de conta/personagem; destinatario gm/srv mantido em +12..+28
- **Frame:** `G-payloads-13.json` (bytes selados, `wireBytes`), SHA-256 `8b89fd38e1db9a45778d802577d27d14af22b9ed90074d48f90f1f4fbaea7072`
- **Teste consumidor:** `crates/wyd-protocol/tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam`
