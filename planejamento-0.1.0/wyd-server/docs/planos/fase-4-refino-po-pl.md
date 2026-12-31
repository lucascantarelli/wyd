# Fase 4 — refino PO/PL no `UseItem`

> Pergunta: "como o servidor refina item com Poeira de Oriharukon (`PO`) e Poeira de Lactolerium (`PL`) pelo `UseItem`, com taxa, piedade e persistência corretas?"
> Público: desenvolvimento e QA do `wyd-server` e do `wyd-db`
> Dono: equipe do `wyd-server` (regra pura em `dominio/refino.rs`; handler em `adaptador/entrada/cpsock/selecao/item.rs`); as taxas são dado de `content.sanc_rate`/`content.refine_rate_override` (dono `wyd-db`)
> Base: `08584c4f:Source/Code/TMSrv/_MSG_UseItem.cpp:153–330, 790–975`; `08584c4f:Source/Code/Basedef.cpp:68–122, 2238–2266, 2280–2310` (`g_pSancRate`, `BASE_GetSuccessRate`, `BASE_GetItemSancSuccess`, `BASE_SetItemSanc`); `08584c4f:Source/Code/ItemEffect.h` (`EF_VOLATILE=38`, `EF_NOSANC=126`); `crates/wyd-db/migrations/0017_content_rules.sql`; `planejamento-0.1.0/wyd/sistemas/refino-auditoria.md` §1–§2; `crates/wyd-server/src/adaptador/entrada/cpsock/selecao/item.rs`; `crates/wyd-server/src/dominio/vida.rs`
> Revisado em: 2026-12-31

**Estado:** aceito (2026-12-31), Fase 4. Depende das Fases 1 (dados/taxas) e 2 (recálculo de score).

## 1. Objetivo e escopo

Implementar o ramo de **refino com pó** (`Vol == 4` PO, `Vol == 5` PL) do `_MSG_UseItem` no
handler atual, que hoje só trata poções (`V`, `crates/wyd-server/src/adaptador/entrada/cpsock/selecao/item.rs`:
"poções de HP/MP da mocila"; `UseItem` já tem 34 B e o slot de origem/destino).

| Dentro | Fora, e por quê |
|---|---|
| Pó de Oriharukon (`412`, `Vol 4`) de +0 até +6; Pó de Lactolerium (`413`, `Vol 5`) de +0 até +9 e +10→+11 (15%, gema preservada); `+9→+10` é recusado pela referência | Barra de Mithril (`Vol 235..238`) → frente separada; `H` |
| Taxa por `content.sanc_rate` + piedade de `game.refine_pity` + pesos `g_pSuccessRate` da referência | Pó Âmago (`4141` / `Vol 2`), `+12..+15` (Odin), item selado no inventário, ovos de montaria, tintura, `EF_VOLATILE` 6/7/8/9 e demais ramos de `UseItem` |
| Recusa por `EF_VOLATILE` não nulo no alvo, `EF_NOSANC`, `PO` com refino ≥ 6, `PL` com refino ≥ 11, item 769 com refino ≥ 9, slot inválido | Composições (Ailyn, Anct, Odin), acessórios/brincos +10..14, refino de brinco: sistemas separados, `H` |
| Consumo de 1 pó, atualização do refino/piedade, recálculo de score (Fase 2), respostas `SendItem`/`UpdateScore` | Textos de `SendClientMessage` (tabela de strings do cliente não está no banco): `H`, sem inventar texto |

## 2. Evidências (`V`)

- `UseItem` já decodifica `sour_type/sour_pos/dest_type/dest_pos`; o handler atual só chama
  `decidir_uso_de_pocao`/`aplicar_uso_de_pocao` (`V`, `dominio/vida.rs` e `selecao/item.rs`).
- `_MSG_UseItem.cpp:153`: `if (Vol == 4 || Vol == 5) // PO - PL`; confere `dest`, rejeita alvo
  `EF_VOLATILE`, `EF_NOSANC` e `sanc >= 6 && Vol == 4`; rejeita também `sanc == 9`, `sanc >= REF_11`,
  `sanc < 0` e `dest->sIndex == 769 && sanc >= 9` (`_MSG_UseItem.cpp:802`); no ramo de equipamento
  rejeita `DestType` inválido, `DestPos == 0`, `DestPos 12..14` salvo 753/769/1726, e alvo volátil.
- `BASE_GetSuccessRate` (`Basedef.cpp:2243`): `sanc == REF_10` retorna 15 (PL) ou 100 (Âmago);
  senão `sanc %= 10`, `rate = g_pSancRate[OriLacto][sanc + 1] + succ * g_pSuccessRate[sanc + 1]`;
  `g_pSuccessRate = [5,5,5,5,4,4,3,3,2,1,0]`. O sucesso incrementa `sanc` em 1 (com `g_pSancGrade`
  igual a 1 para PO/PL) e zera a piedade; falha consome o pó e, com `rand()%4 <= 2`, soma 1 de
  piedade (PL sempre; PO só se `sanc <= 5`), teto 20 (`_MSG_UseItem.cpp:945–963`). No caminho comum
  de equipamento a falha **não** destrói o item; apenas gasta o pó.
- `BASE_SetItemSanc` (`Basedef.cpp:2280`): guarda `sanc + 10*success`; para sanc 10..15 codifica
  `230/234/238/242/246/250 + success` na gema; `BASE_GetItemSanc` decodifica 230–253 em +10..+15.
  A seed atual guarda `refine` simples 0..15 em `game.character_item.refine` (`V`,
  `crates/wyd-core/src/modelo/personagem.rs` `ItemResumo.refine`).
- `content.sanc_rate` (36 linhas, `V`, consultado em 2026-12-31): PO `10000,10000,10000,8500,
  7000,4000,0...`; PL `10000,10000,10000,10000,10000,10000,8000,7000,7000,1000,0,0` em bps
  (`rate_bps`); índice é `sanc + 1` (o índice 0 não é usado; célula `i` é `i-1 → i`;
  `refine-auditoria.md` §2). `content.refine_rate_override` existe vazio (`V`).
  `game.refine_pity` existe com `pity` por personagem/slot (`V`, `crates/wyd-db/migrations/` e
  seed `personagens.sql`).
- O banco **não** tem os valores estáticos de `EF_VOLATILE`; `content.item_catalog` só tem nomes de
  efeito (`effect_names`). Mapa oficial desta fase: `412` (Poeira de Oriharucon) → `Vol 4`;
  `413` (Poeira de Lactolerium) → `Vol 5`; `H` para confirmar o valor no `ItemList.bin` em teste de
  contrato (a referência e o nome do catálogo concordam).
- `RNG`: a referência usa `rand() % 100` para a taxa e `rand() % 4` para a piedade; o servidor já
  tem gerador MSVC em `wyd-sim` para combate (`V`, `crates/wyd-sim/src/dominio/`). A regra pura
  recebe os dois rolls prontos para teste determinístico; o adaptador usa o gerador da sessão.

## 3. Desenho proposto (`P`)

- Regra pura `crates/wyd-server/src/dominio/refino.rs`:
  - `tipo_de_po(item_index) -> Option<Powder>` (`412 = PO`, `413 = PL`);
  - `taxa_sucesso_bps(powder, sanc, pity, taxa_linha_bps) -> u32`: implementa
    `BASE_GetSuccessRate` com `g_pSancRate` em bps e `g_pSuccessRate`; retorna 0 para `sanc+1`
    ausente; caso `REF_10` (PL) retorna 1500 bps;
  - `aplicar_tentativa(estado, powder, sanc, pity, roll_taxa, roll_piedade, taxa_linha_bps) -> DecisaoRefino`
    com `Sucesso { sanc_novo, pity_novo: 0 }`, `Falha { sanc_novo, pity_novo }`, `Recusa(motivo)`;
  - regras de recusa: `EF_NOSANC`, alvo volátil, PO com `sanc >= 6`, PL com `sanc >= 11`, item 769
    com `sanc >= 9`, `sanc == 10` no PO/PL fora do caso PL +10→+11, slot fora do permitido,
    personagem fora de cena/morto.
- Handler `selecao/item.rs` (ou submódulo `item/refino.rs` para manter ≤ 300 linhas):
  - deprecia o caminho de poção só quando o item de origem é 412/413; demais itens seguem o
    caminho atual;
  - valida o alvo (`dest_type`/`dest_pos` de equipamento 1..11 e 15; slot 12..14 só 753/769/1726
    se o escopo futuro permitir), lê `ItemResumo` do alvo, `refine`, `flags`/`EF_NOSANC` e
    `game.refine_pity`; carrega taxa de `content.sanc_rate` (e override se existir);
  - chama a regra, persiste numa transação o alvo (`refine`/`flags`), a quantidade do pó (1 unidade
    ou limpa o slot), `game.refine_pity` e o score recalculado (Fase 2);
  - responde `SendItem` do alvo (`responder_send_item_equip`), `SendItem` do pó (carry) e, no
    sucesso, `UpdateScore`; na falha, sem `UpdateScore`; log `result=refino ...` sem segredo.
  - `CommitUncertain`: devolve `Erro::Persistencia` como `UseItem` atual, sem reaplicar em memória.
- Dados: reutilizar `content.sanc_rate`/`content.refine_rate_override` sem migration nova; o acesso
  entra no repositório de conteúdo já usado por `SkillCatalogoBanco`/`NpcLoja` (porta própria,
  fail-closed: sem taxa = recusa, nunca chuta porcentagem).

## 4. Critérios de teste

| Nível | Teste | Critério |
|---|---|---|
| Unitário | Tabela `sanc_rate` PO e PL | Cada `(powder, sanc)` com `pity = 0` devolve a taxa da tabela em bps; PO `+5→+6` = 0 sem piedade; PL `+8→+9` = 10%; PL `+10→+11` = 15% |
| Unitário | Piedade | Sucesso zera; falha com `roll_piedade <= 2` soma 1 em PL e em PO com `sanc <= 5`; PO com `sanc > 5` não soma; teto 20; taxa total = base + pity × peso (`5,5,5,5,4,4,3,3,2,1,0`) limitada a 100% |
| Unitário | Recusas | `sanc >= 6` com PO, `sanc >= 11` com PL, item 769 com `sanc >= 9`, `EF_NOSANC`, alvo volátil, slot inválido e item que não é 412/413 não consomem pó nem alteram refino |
| Unitário | Início em +0 | `sanc == 0` garante o par `EF_SANC` no alvo antes de gravar (como `BASE_SetItemSanc`), sem mexer nos outros adicionais |
| Loopback CPSock | PO sucesso/falha | Pó 412 no slot 16, alvo no equipamento; sucesso aumenta `refine` e envia `SendItem`+`UpdateScore`; falha não envia score; pó diminui 1 e slot é limpo ao zerar a pilha |
| Loopback CPSock | PL +10→+11 | Refino 10 com PL e roll de sucesso vira 11 preservando gema; roll de falha mantém 10, gasta pó e acumula piedade |
| Loopback CPSock | Delay/fora de cena | Uso sem personagem em cena, corpo inválido e alvo vazio recusam sem consumir pó |
| Sistema PostgreSQL (`--features pg`) | Persistência atômica | Após sucesso, `game.character_item.refine`, `qty` do pó, `game.refine_pity` e score persistido batem; falha forçada não deixa refino novo nem pó consumido |

Critério de saída: unitários, loopbacks e sistema PostgreSQL verdes; `cargo test -p wyd-server --lib`
e `cargo check --all-targets --all-features` verdes. O fluxo real no cliente 7662 (arrastar o pó no
item e ver `SendItem`/emoção) fica `H` até captura.

## 5. Fora do escopo

- Barra de Mithril e refino `+12..+15` (Odin); composição `+10` (Ailyn) e Ancient.
- Pó Âmago, item selado no inventário, ovos, tintura e demais ramos de `Vol`.
- Mensagens de texto do cliente; só log e os payloads existentes.
