# G-payloads-19 — REQShopList

- **Família:** payloads
- **Opcode:** REQShopList (`0x027B`), C2S, 16 B
- **Origem:** sessão `skillmaster-2026-12-31-05` (cenário `F-habilidades`), capturada em `2026-12-31T21:15:08Z`
- **Build:** `WYD.exe` 7662, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`
- **Operador:** `Automacao Dev`
- **Segunda leitura:** `concorda`, assinada por QA independente do operador
- **O que prova:** REQShopList C2S de 16 B (Type=0x027B, ID=134): Target=1150 em +12..+14 e Unk=0 em +14..+16.
- **Anonimização:** sem dado sensível.
- **Frame:** `G-payloads-19.json` (bytes selados, `wireBytes`), SHA-256 `b56acdbb87ab84f50b7be2a3dcc8204cddae1e3d6f3b871b3ef375c5962cc0ca`
- **Teste consumidor:** `crates/wyd-protocol/tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam`
