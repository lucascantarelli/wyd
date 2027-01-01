# G-payloads-01 — CNFAccountLogin

- **Família:** payloads
- **Opcode:** CNFAccountLogin (`0x010A`), S2C, 2008 B
- **Origem:** sessão `captura-cena-2026-12-30-10` (cenário `F-cena`), capturada em `2026-12-30T14:50:09Z`
- **Build:** `WYD.exe` 7662, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`
- **Operador:** `Automacao Dev`
- **Segunda leitura:** `concorda`, assinada por QA independente do operador
- **O que prova:** CNFAccountLogin de 2008 B (Type=0x010A, ID=30002) com SelChar em +32..+860, account_name em +1888..+1904 do corpo (+1900..+1916 do frame) e keys em +1904..+1916 do corpo; nomes e conta anonimizados preservam tamanho e offsets.
- **Anonimização:** nomes de vaga substituidos por CHR-01 em +48..+112 quando nao vazios; account_name substituido por ACC-01 em +1900..+1916; keys zeradas em +1916..+1928
- **Frame:** `G-payloads-01.json` (bytes selados, `wireBytes`), SHA-256 `cbcf19fa2bbb5b9904c62fabb7a5e1fb54a6252d043241a565c325103d7ddcea`
- **Teste consumidor:** `crates/wyd-protocol/tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam`
