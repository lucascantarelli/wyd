# Catálogo de goldens — o que cada byte prova

> Pergunta: "que prova de fio existe hoje, quantos goldens são e o que cada um prova?"
> Público: QA, pesquisa do cliente, desenvolvimento do `wyd-protocol`
> Dono: equipe do `wyd-protocol`

**Estado:** aceito.

## 1. Regra do total

O total é a contagem de linhas da tabela de §3, e só isso: um golden entra aqui quando a captura foi aceita e o ID `G-<familia>-<nn>` foi alocado (`wyd-protocol-0.1.0.md` §7). Captura em andamento **não** conta; ficha sem aceite fica em `lacunas.md`, não nesta tabela.

| Grandeza | Valor | Como foi medido |
|---|---:|---|
| goldens aceitos | **21** | 21 linhas em §3, todas com segunda leitura `concorda` |
| famílias com prova | **3** de 5 | §2: handshake, enquadramento e payloads |
| goldens de captura em `tests/golden/` | **21** | `G-*.json` (frame selado anonimizado + ficha nos metadados) e `G-*.md` (ficha resumida); teste `crates/wyd-protocol/tests/contrato/goldens.rs` |
| sessões com segunda leitura `concorda` | **29** (10 sem `concorda`) | `D:\WYD\qa\AVISO-ANONIMIZACAO-GOLDEN.md`; os 21 frames acima vêm de 7 sessões aceitas |

## 2. Cobertura por família

As cinco famílias são as do plano (`wyd-protocol-0.1.0.md` §3). A coluna "o que falta" nomeia a lacuna restante, e não promete data.

| Família | Provas | O que falta | Lacuna |
|---|---:|---|---|
| handshake | 1 | origem da `KeyWord` e confirmação em A2 (`G-wire-01` prova a abertura `AccountLogin`, não a origem da semente) | `LPRT-03` |
| enquadramento | 1 | pacote colado/parcial e limite `Size = 8192`; `G-header-01` prova o mínimo de 12 B e `G-payloads-01` o máximo observado de 2008 B | `LPRT-04` |
| catálogo de opcodes | 0 | total de `Type` e o que é opaco em cada faixa; os 21 goldens confirmam 21 valores de `Type` observados | `LPRT-05` |
| payloads | 19 | demais opcodes portados sem frame aceito (ex.: `ApplyBonus`, `SetHpMp`, `UpdateWeather`) e B/C | `LPRT-06` |
| tipos e encoding | 0 | cenário B/C com texto acentuado e terminador literal; `G-payloads-12` registra texto fixo com byte `0xE0`, mas não fecha o cenário B/C | `LPRT-06` |

## 3. Catálogo

| ID | Família | Opcode | Origem | O que prova | Teste consumidor |
|---|---|---|---|---|---|
| `G-wire-01` | handshake | `AccountLogin` (`0x020D`) | `a1-7662-2026-12-30-01`, C→S, 116 B | Abertura do handshake: `Size=116`, `Type=0x020D`, `ID=0`, `ClientVersion=12000` em +92, `db_need_save=1` em +96; senha, conta e `adapter_name` anonimizados preservam offsets; não conclui a origem da `KeyWord` | `tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam` |
| `G-header-01` | enquadramento | `Ping` (`0x03A0`) | `a1-7662-2026-12-30-01`, C→S, 12 B | `HEADER` de 12 B sem corpo: `Size=12` (mínimo observado), `Type=0x03A0`, `ID=0`; fecha no checksum estrito | `tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam` |
| `G-payloads-01` | payloads | `CNFAccountLogin` (`0x010A`) | `captura-cena-2026-12-30-10`, S→C, 2008 B | Corpo de 1996 B: `SelChar` em +32..+860, `account_name` em +1888..+1904 do corpo e `keys` em +1904..+1916 do corpo; nomes e conta anonimizados preservam tamanho e offsets | `tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam` |
| `G-payloads-02` | payloads | `AccountSecure` (`0x0FDE`) | `captura-login-2026-12-30-02`, C→S, 32 B | Corpo de 20 B: `numeric_token` em +12..+18 (zerado), `unknown` em +18..+28 e `change_numeric` em +28..+32 | `tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam` |
| `G-payloads-03` | payloads | `CharacterLogin` (`0x0213`) | `captura-cena-2026-12-30-10`, C→S, 36 B | Cliente 7662 envia 36 B, não os 20 B do layout portado; `slot=0` em +12 e `force=0` em +16; cauda de 16 B não modelada | `tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam` |
| `G-payloads-04` | payloads | `CNFCharacterLogin` (`0x0114`) | `captura-cena-2026-12-30-10`, S→C, 1832 B | `pos_x=2096` e `pos_y=2096` em +12/+14; `mob_name` em +16..+32 (substituído por `CHR-01`); `slot` em +1040 e `client_id=8` em +1042 | `tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam` |
| `G-payloads-05` | payloads | `ChangeCity` (`0x0291`) | `captura-cena-2026-12-30-10`, C→S, 16 B | `MSG_STANDARDPARM` com `parm=2227` em +12..+16 | `tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam` |
| `G-payloads-06` | payloads | `Action` (`0x036C`) | `captura-movimento-2026-12-30-02`, C→S, 52 B | `pos_x=2096` e `pos_y=2096` em +12/+14; corpo de 40 B com rota em +24..+48 e alvo em +48/+50 | `tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam` |
| `G-payloads-07` | payloads | `ReqTeleport` (`0x0290`) | `captura-cena-2026-12-30-10`, C→S, 16 B | `MSG_STANDARDPARM` com `parm=0` em +12..+16 | `tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam` |
| `G-payloads-08` | payloads | `CreateMob` (`0x0364`) | `captura-cena-2026-12-30-10`, S→C, 232 B | `MobID=8` em +16, `mob_name` em +18..+34 (substituído por `CHR-01`) e corpo de 220 B; `HEADER.ID` é `ESCENE_FIELD` (30000) | `tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam` |
| `G-payloads-09` | payloads | `PKInfo` (`0x0166`) | `captura-cena-2026-12-30-10`, S→C, 16 B | `MSG_STANDARDPARM` com `parm=0` em +12..+16 e id da entidade no `HEADER.ID` | `tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam` |
| `G-payloads-10` | payloads | `RemoveMob` (`0x0165`) | `captura-cena-2026-12-30-10`, S→C, 16 B | `RemoveType=0` em +12..+16 e id da entidade no `HEADER.ID` | `tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam` |
| `G-payloads-11` | payloads | `MessagePanel` (`0x0101`) | `captura-gm-2026-12-31-05`, S→C, 140 B | Texto fixo de 128 B em +12..+140, terminado por NUL e com padding zero; amostra `GM: ok` | `tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam` |
| `G-payloads-12` | payloads | `MessageChat` (`0x0333`) | `skillmaster-2026-12-31-05`, S→C, 140 B | Texto fixo de 128 B em +12..+140, terminado por NUL; amostra da loja com o byte `0xE0` no lugar do acento | `tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam` |
| `G-payloads-13` | payloads | `MessageWhisper` (`0x0334`) | `captura-gm-2026-12-31-05`, C→S, 160 B | Destinatário `gm` em +12..+28, texto em +28..+156 e cor em +156..+160; comando `set hp 1` no texto | `tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam` |
| `G-payloads-14` | payloads | `DBCNFServerChange` (`0x052A`) | `servidor-2027-01-01-34`, S→C, 80 B | `account_name` em +12..+28 (substituído por `ACC-01`) e token opaco de 52 B em +28..+80 (zerado na anonimização); tamanho e offsets preservados | `tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam` |
| `G-payloads-15` | payloads | `UpdateEtc` (`0x0337`) | `captura-gm-2026-12-31-05`, S→C, 48 B | Corpo de 36 B com `Hold` em +12, `Exp` em +16, `Learn` em +24, bônus em +32..+40 e `Coin` em +40 | `tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam` |
| `G-payloads-16` | payloads | `UpdateScore` (`0x0336`) | `captura-gm-2026-12-31-05`, S→C, 152 B | `STRUCT_SCORE` em +12..+60, `Affect` em +62..+126, `CurrHp`/`CurrMp` em +136/+140 e cauda `0xCC` em +148..+152 | `tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam` |
| `G-payloads-17` | payloads | `SendItem` (`0x0182`) | `captura-gm-2026-12-31-05`, S→C, 24 B | `inv_type` em +12, `slot` em +14 e `STRUCT_ITEM` de 8 B em +16..+24 | `tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam` |
| `G-payloads-18` | payloads | `ShopList` (`0x017C`) | `skillmaster-2026-12-31-05`, S→C, 236 B | `ShopType` em +12, 27 `STRUCT_ITEM` a partir de +16 e `Tax` em +232..+236 | `tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam` |
| `G-payloads-19` | payloads | `REQShopList` (`0x027B`) | `skillmaster-2026-12-31-05`, C→S, 16 B | `Target=1150` em +12..+14 e `Unk=0` em +14..+16 | `tests/contrato/goldens.rs::goldens_de_captura_anonimizados_decodificam` |

O ID `G-<familia>-<nn>` nasce na aceitação, não na captura: é o catálogo que o aloca, e o número não é reaproveitado depois de aceito. A ficha de origem completa (bytes, ambiente, operador, segunda leitura) fica fora do repositório, no campo 8 de `como-capturar.md` §7; em `tests/golden/` ficam o frame anonimizado e a ficha resumida.

## 4. O que este catálogo não é

- **Não é o procedimento de captura:** como produzir um golden é de [`como-capturar.md`](como-capturar.md).
- **Não é a lista de lacunas:** o estado de cada prova pendente é de `lacunas.md` §2; aqui só entra o que já foi aceito.
- **Não é dono de opcode nem de offset:** o total de `Type` é de `tabela-de-opcodes.md` e os offsets do `HEADER` são de `header.md` — as duas páginas ainda **não existem** (`wyd-protocol-0.1.0.md` §4 é teto declarado).
- **Não guarda bytes:** o frame anonimizado e a ficha resumida ficam em `tests/golden/`; o bruto fica em acesso restrito, fora do repositório (D5).

## 5. Como um golden entra

1. A captura é feita pelo procedimento de `como-capturar.md` e a ficha é preenchida.
2. A segunda leitura aprova; sem ela, nada entra e a lacuna continua `aberta`.
3. O ID é alocado nesta tabela, com família, opcode, origem, data e **o que prova** — a frase tem de dizer o que o byte demonstra, não o que se esperava dele.
4. O frame anonimizado e a ficha resumida entram em `tests/golden/` e o teste que os consome é citado na linha da tabela.
5. O total de §1 e a cobertura de §2 são atualizados na mesma entrega; a lacuna correspondente muda de estado em `lacunas.md`.

## 6. O que ainda falta

| Item | Estado | Destrava |
|---|---|---|
| `G-text-01` (capturas B/C) | **não executado** | texto acentuado e terminador literal; `LPRT-06` |
| origem da `KeyWord` | `G-wire-01` prova a abertura, mas não a origem da semente | confirmação em A2 e página `keyword-e-checksum.md` |
| cobertura de opcodes e payloads | 21 de 198 `Type` observados; 19 payloads portados com golden | demais capturas aceitas por família; `LPRT-05`/`LPRT-06` |
| 10 sessões sem `concorda` | não geram golden (checklist §4.9 E) | nova captura/segunda leitura quando aplicável |

## Referências

- Plano e teto de páginas: `wyd-protocol-0.1.0.md` §4, §6.7 e §7.
- Procedimento de captura: [`como-capturar.md`](como-capturar.md) §7.
- Lacunas: `lacunas.md` §2 (`LPRT-03`–`LPRT-06`).
- Decisão de build-alvo: `Q-PRT-1` = A (cliente 7662), em `docs/proposta-decisoes-protocol.md`.
