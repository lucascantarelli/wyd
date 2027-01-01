# G-payloads-07 — ReqTeleport

- **Família:** payloads
- **Opcode:** ReqTeleport (`0x0290`), C2S, 16 B
- **Origem:** sessão `captura-cena-2026-12-30-10` (cenário `F-cena`), capturada em `2026-12-30T14:50:09Z`
- **Build:** `WYD.exe` 7662, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`
- **Operador:** `Automacao Dev`
- **Segunda leitura:** `concorda`, assinada por QA independente do operador
- **O que prova:** ReqTeleport C2S de 16 B (Type=0x0290, ID=8): MSG_STANDARDPARM com parm=0 em +12..+16.
- **Anonimização:** sem dado sensível.
- **Frame:** `G-payloads-07.json` (bytes selados, `wireBytes`), SHA-256 `544d1bc2cf20e067b5d2df882e17cd8c73b110364ea107b5b0391971bf71d373`
- **Teste consumidor:** `crates/wyd-protocol/tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam`
