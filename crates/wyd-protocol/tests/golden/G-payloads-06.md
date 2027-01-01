# G-payloads-06 — Action

- **Família:** payloads
- **Opcode:** Action (`0x036C`), C2S, 52 B
- **Origem:** sessão `captura-movimento-2026-12-30-02` (cenário `F-movimento`), capturada em `2026-12-30T13:46:31Z`
- **Build:** `WYD.exe` 7662, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`
- **Operador:** `Automacao Dev`
- **Segunda leitura:** `concorda`, assinada por QA independente do operador
- **O que prova:** Action C2S de 52 B (Type=0x036C, ID=3): pos_x=2096 e pos_y=2096 em +12/+14; corpo de 40 B com rota em +24..+48 e alvo em +48/+50.
- **Anonimização:** sem dado sensível.
- **Frame:** `G-payloads-06.json` (bytes selados, `wireBytes`), SHA-256 `c6b25bd73900c03409f35b0fa65b50267875c037d3d647a33be00dbb54fbd017`
- **Teste consumidor:** `crates/wyd-protocol/tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam`
