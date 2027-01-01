# Fadas — as cinco, o que cada uma faz, quanto dura e como o servidor deve aplicá-las

Fada é **item de apoio que ocupa o slot Familiar** (`Equip[13]`), com **prazo** que só corre
enquanto está equipada. Ela não combate, não tem HP e não é pet: é um **modificador de drop/EXP**
com automação de coleta nas versões prateada e dourada.

Fontes: `docs/wyd/fontes.md` §1 (**A** oficial · **B** oficial de servidor · **C** privado com guia ·
**D** comunidade · **E** dado do repositório). Nada vira regra por estar aqui: entra por
`game_setting` + teste.

---

## 1. As cinco fadas

| Fada | Drop | EXP | Como se obtém | Duração | Nível |
|---|---:|---:|---|---|---|
| **Azul** | **+32%** | — | NPC **Prisang Nell** (Premium Neil), **80 NP** | 3 dias, só equipada | **B** |
| **Verde** | — | **+16%** | Prisang Nell, **120 NP** | 3 dias | **B** |
| **Vermelha** | **+32%** | **+16%** | Prisang Nell, **200 NP** | 3 dias | **B** |
| **Prateada** | +32% | +16% | **Vermelha + Flash Prateado** (NPC **Farche/Parche**, Erion; 2kk–5kk gold conforme servidor) | 3 dias | **B/C** |
| **Dourada** | **+50%** | **+18%** | **Vermelha + Flash Dourado** (NPC **Mai/Martin**, Niflheim/Cidade do Gelo; 12kk–15kk) | 3 dias | **B/C** |

Duas variações de fonte, registradas e não somadas:

- **Flash**: o guia oficial (Kersef) diz Prateado em Farche/Erion por **2kk** e Dourado em
  Mai/Niflheim por **12kk**; a wiki de servidor privado diz **5kk** e **15kk**. Preço vem do catálogo/override
  (`content.item_catalog.base_price` / `game.item_price`), não de `npc_shop_item` nem de constante.
- **Fada Verde 3h**: aparece como prêmio de NPC por **50 Moedas de Ouro** (WYD Brazuca) — é a
  mesma fada com **duração menor**, não outra fada. Duração é dado do item, não do tipo.

**Fada Dourada "abrange mais itens agrupáveis"** que a Prateada (UoK/Kersef, **C**). A lista
publicada da Prateada: **Pedras Arch**, **poeiras e restos de Oriharucon e Lactolerium**; a
Dourada soma outros agrupáveis. Ou seja: **quais itens a fada agrupa é lista de servidor**, não
regra do item.

**Decisão do servidor (7662):** `3913`, `3914` e `3915` usam a mesma lista de 16 itens do
`CMob.cpp::DetectFairyBuffer` (`g_pFairyAmounts`): `412`, `413`, `419`, `420`, `4019`, `4020`,
`4024`, `4025`, `4026`, `4027`, `4028`, `4117`, `4118`, `4119`, `4120`, `4121`. Implementada em
`crates/wyd-sim/src/dominio/fadas.rs`; não há auto-venda.

---

## 2. O que o código de referência prova (fonte primária)

Do servidor de referência (`Source/TMSrv/.../Functions.cpp`):

| Prova | Trecho | O que estabelece |
|---|---|---|
| `Equip[13]` é o slot Familiar | `GetTeamAlive`: `player->Equip[13].Index == 769` conta como "estar de Nyerds" | **slot 13 do `Equip[16]`** — resolve a lacuna que estava UNVERIFIED |
| Fadas são itens com prazo e o timer manda `EQUIP, 13` | `TimeLimitCheck(..., bool Fairy,...)`: `if (Item->Index >= 3900 && Item->Index <= 3908 && Fairy) {... SendItem(cId, EQUIP, 13, Item); }` | faixa de índices **3900–3908**; o item é o **mesmo** com contador decrescente |
| Contador é data/hora decrescente | `EFV3--` (com `EFV3 = 59` ao virar), `EFV2--` (com `EFV2 = 24`), `EFV1--` → `AmountMinus` | **três bytes** de tempo no próprio item: horas/minutos/segundos (ou dias/horas/min) |
| Expirou ⇒ item some | `AmountMinus(Item)` + `SendItem(...)` | expiração é **destrutiva**, não desequipa |
| Outras faixas com prazo | `3980–3989`, `4152–4158` | itens temporais usam o mesmo esquema de `EFV1..3` |
| Havia "fada" em outro slot na referência | `TimeLimitCheck` recebe `Fairy` como parâmetro e age em `EQUIP, 13` | a checagem é por **slot**, não por nome |

O que a referência **não** prova: o valor do bônus. Os percentuais (32/16/50/18) vêm de guia oficial de
servidor (**B**), não de constante lida no binário — a referência guarda bônus em tabela de servidor.

---

## 3. Como o bônus entra no cálculo (ordem que importa)

O texto oficial do WYD Global para a loja cash (2026) fecha o teto de agrupamento:

> "o sistema de **Agrupamento Inteligente** agrupa automaticamente, no momento da entrega, os itens
> idênticos … com um **limite máximo de 120 unidades por slot** do mesmo item."

Isso é **B** e confirma, no servidor oficial atual, o número que a comunidade de 2009 já dizia:
**120 por slot**. Ver `sistemas/aglutinacao.md` §3.

Ordem correta no abate (servidor autoridade, confirmada em `MobKilled.cpp:2758-2887`):

1. **divisor do slot** (`g_pDropRate` + bônus do matador + escala de nível + `Rsv & 4` +
   overrides 8–11 + clamp) — a fada entra no `DropBonus` do divisor, **antes** do roll;
   fórmula completa em `sistemas/drops.md` §1;
2. **roll** `rand() % divisor == 0`; o slot 11 é fallback garantido e o grupo 8–11 entrega no
   máximo um item;
3. **filtro do item** depois do roll (índice, `454`, catálogo);
4. **entrega direta em `Carry[64]`** (`PutItem`): primeiro slot livre, sem caixa no chão;
5. **fada 3913/3914/3915**: antes de ocupar slot livre, junta itens idênticos da lista de 16 do
   7662 em pilhas de até **120**; mesmo com a mochila cheia, a pilha existente ainda recebe o
   item. Item fora da lista ou sem fada vai para o primeiro slot livre; se não houver slot,
   o item é perdido (sem caixa e sem auto-venda).

O bônus de **drop** entra no divisor (§1 de `drops.md`) e o bônus de **EXP** entra como `ExpBonus`
do matador em `mobs.rs::exp_base`, antes do rateio da equipe. O mesmo `ExpBonus` soma `+2` por
item de grau 7 e `+2` por item com gema Coral em `Equip[0..16]`, como em `CMob.cpp:824-873`:
no 7662, `g_pItemList[ItemId].Grade == 7` e `itemGem == 2` (Coral, `BASE_GetItemGem` 0-based)
cada um somam 2; a condição `1..=499` de `MobKilled.cpp:1363` vale para o total (ver §5),
como no `CMob.cpp`. Auto-venda não existe neste servidor — a decisão foi seguir o 7662 e não vender
nem largar item no chão.

---

## 4. Duração — o detalhe que mais erra

- O prazo **só corre equipada** ("Tempo não é gasto a não ser que seja equipada", **C**, coerente
  com a referência: o timer é chamado no laço do jogador em jogo).
- Expirar **destrói** o item (referência: `AmountMinus`), não devolve ao inventário.
- Trocar de fada **não** acumula: cada item tem seu contador.
- Duração é **por item**, não por tipo: existe Fada Verde de 3 dias (NP) e de 3 horas (50 Moedas
  de Ouro). Modelar duração no item (`game_setting`/`item_catalog`), nunca no `kind`.

---

## 5. O que o nosso servidor precisa

| Requisito | Onde | Estado |
|---|---|---|
| slot Familiar = `Equip[13]` | `crates/wyd-sim/src/dominio/fadas.rs` (`SLOT_FAMILIAR`) e `Equip[13]` no servidor | **ativo** no bônus de drop e no auto-agrupamento |
| bônus de drop/EXP da fada | `crates/wyd-sim/src/dominio/fadas.rs` (`bonus`) + `mobs/drop.rs` + `mobs.rs` (`exp_base`) | bônus de **drop** ativo no divisor; bônus de **EXP** ativo como `ExpBonus` do abate, antes do rateio da equipe, junto com grau 7 e gema Coral (+2 cada) |
| duração com contador no item | `character_items` (flags/efeitos) | **não existe**; precisa de 3 bytes ou data |
| auto-venda de não agrupável | caminho de loot | **não existe** (decisão: não implementar) |
| agrupamento garantido (3913/3914/3915) | `crates/wyd-server/.../visibilidade/mobs/drop.rs` | **ativo** com a lista de 16 itens do 7662 e teto 120 |
| log `event=autosell` | `cpsock` | **não se aplica** sem auto-venda |

Issue: `roadmap-rust/issues/GAME-14-fadas-bonus-e-auto-coleta.md`.

---

## 6. Lacunas

| Ponto | Status |
|---|---|
| constante de bônus (32/16/50/18) no código de referência | **não está no cliente**; é tabela de servidor → `game_setting`; no código atual fica na tabela de `fadas::bonus` |
| faixa exata de índices das fadas (3900–3908 lido; azul/verde/vermelha/dourada mapeiam para quais?) | **UNVERIFIED** item a item; 3913/3914/3915 são as que auto-agrupam no 7662 |
| lista de itens que cada fada agrupa | **decidida**: lista de 16 do 7662 para 3913/3914/3915; fonte publicada só parcialmente |
| fada e morte do jogador (prazo corre morto?) | **UNVERIFIED** |
| fada dourada 2026 muda bônus? | **UNVERIFIED** — números acima são de 2009–2011 |
| bônus de EXP da fada no abate | **ativo** (2026-12-31): `fadas::bonus(...).exp` vira `ExpBonus` em `mobs.rs::exp_base`, somado a `+2` por item de grau 7 e `+2` por item com gema Coral (`gem_effect == 3`, 1-based; `itemGem == 2` no 7662); coberto por `mobs/testes.rs` |
| `g_pFairyContent[0] = 30` da fada 3913 (`CMob.cpp::DetectFairyBuffer`) | **não modelado**: a tabela de `fadas::bonus` usa o valor de guia (16%); o `30` do 7662 só entraria se existisse a tabela de conteúdo |
| "fada" de montaria/pet (homônimo) | não existe no WYD clássico; não confundir |
