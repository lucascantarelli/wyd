# G-payloads-14 — DBCNFServerChange

- **Família:** payloads
- **Opcode:** DBCNFServerChange (`0x052A`), S2C, 80 B
- **Origem:** sessão `servidor-2027-01-01-34` (cenário `F-servidor`), capturada em `2027-01-01T17:11:11Z`
- **Build:** `WYD.exe` 7662, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`
- **Operador:** `Automacao Dev`
- **Segunda leitura:** `concorda`, assinada por QA independente do operador
- **O que prova:** DBCNFServerChange S2C de 80 B (Type=0x052A, ID=344): account_name em +12..+28 (substituido por ACC-01) e token opaco de 52 B em +28..+80 (zerado na anonimizacao); tamanho e offsets preservados.
- **Anonimização:** account_name substituido por ACC-01 em +12..+28; token enc zerado em +28..+80
- **Frame:** `G-payloads-14.json` (bytes selados, `wireBytes`), SHA-256 `0e68f2c1b045ef728977561165197c383866764322f4b79a567df1de38b6fde5`
- **Teste consumidor:** `crates/wyd-protocol/tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam`
