# G-wire-01 — AccountLogin

- **Família:** handshake
- **Opcode:** AccountLogin (`0x020D`), C2S, 116 B
- **Origem:** sessão `a1-7662-2026-12-30-01` (cenário `A1`), capturada em `2026-12-30T12:53:45Z`
- **Build:** `WYD.exe` 7662, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`
- **Operador:** `Automacao Dev`
- **Segunda leitura:** `concorda`, assinada por QA independente do operador
- **O que prova:** Abertura do handshake do cliente 7662: Size=116, Type=0x020D (AccountLogin), ID=0; ClientVersion=12000 em +92 e db_need_save=1 em +96; senha/conta/adapter_name anonimizados preservam os offsets. Nao conclui a origem da KeyWord.
- **Anonimização:** senha zerada em +12..+24; conta substituida por ACC-01 em +24..+40; adapter_name zerado em +100..+116
- **Frame:** `G-wire-01.json` (bytes selados, `wireBytes`), SHA-256 `662157e6fbbd3aa1b98f0cff3dce89f61013572fc0f9d8d1114e2e845fc094fa`
- **Teste consumidor:** `crates/wyd-protocol/tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam`
