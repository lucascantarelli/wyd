# G-payloads-05 — ChangeCity

- **Família:** payloads
- **Opcode:** ChangeCity (`0x0291`), C2S, 16 B
- **Origem:** sessão `captura-cena-2026-12-30-10` (cenário `F-cena`), capturada em `2026-12-30T14:50:09Z`
- **Build:** `WYD.exe` 7662, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`
- **Operador:** `Automacao Dev`
- **Segunda leitura:** `concorda`, assinada por QA independente do operador
- **O que prova:** ChangeCity C2S de 16 B (Type=0x0291, ID=8): MSG_STANDARDPARM com parm=2227 em +12..+16.
- **Anonimização:** sem dado sensível.
- **Frame:** `G-payloads-05.json` (bytes selados, `wireBytes`), SHA-256 `7c679d0a6b2b19de1ca8ab3d3554130bb531293ef21597c85a4aa961f90184b5`
- **Teste consumidor:** `crates/wyd-protocol/tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam`
