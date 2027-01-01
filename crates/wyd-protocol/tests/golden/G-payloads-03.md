# G-payloads-03 — CharacterLogin

- **Família:** payloads
- **Opcode:** CharacterLogin (`0x0213`), C2S, 36 B
- **Origem:** sessão `captura-cena-2026-12-30-10` (cenário `F-cena`), capturada em `2026-12-30T14:50:09Z`
- **Build:** `WYD.exe` 7662, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`
- **Operador:** `Automacao Dev`
- **Segunda leitura:** `concorda`, assinada por QA independente do operador
- **O que prova:** CharacterLogin C2S de 36 B (Type=0x0213, ID=0): cliente 7662 envia 36 B, nao os 20 B do layout portado; slot=0 em +12 e force=0 em +16; cauda de 16 B nao modelada.
- **Anonimização:** sem dado sensível.
- **Frame:** `G-payloads-03.json` (bytes selados, `wireBytes`), SHA-256 `f96a9bd41c072cbc3e233f44ba8fbd5a4c922693f35823a096d6ce021b402f97`
- **Teste consumidor:** `crates/wyd-protocol/tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam`
