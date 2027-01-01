# G-payloads-10 — RemoveMob

- **Família:** payloads
- **Opcode:** RemoveMob (`0x0165`), S2C, 16 B
- **Origem:** sessão `captura-cena-2026-12-30-10` (cenário `F-cena`), capturada em `2026-12-30T14:50:09Z`
- **Build:** `WYD.exe` 7662, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`
- **Operador:** `Automacao Dev`
- **Segunda leitura:** `concorda`, assinada por QA independente do operador
- **O que prova:** RemoveMob S2C de 16 B (Type=0x0165, ID=1128): RemoveType=0 em +12..+16 e id da entidade no HEADER.ID.
- **Anonimização:** sem dado sensível.
- **Frame:** `G-payloads-10.json` (bytes selados, `wireBytes`), SHA-256 `2ca74ffc5affd1372be00340a55acde7ee9acd53e51aecd663fc283f2bb123d5`
- **Teste consumidor:** `crates/wyd-protocol/tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam`
