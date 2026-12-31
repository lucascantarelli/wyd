# Perfil dos personagens das contas admin

> Pergunta: "o que exatamente a seed de personagens das contas admin grava no banco?"
> Público: produto, QA e operação de desenvolvimento do `wyd-db`
> Dono: equipe do `wyd-db` (seed `crates/wyd-db/seeds/personagens.sql`)
> Base: `crates/wyd-db/seeds/personagens.sql`, `staff.sql`, `portal.sql`, `mercado.sql`, `conteudo.sql`, `content.npc_shop_item` e a referência C++ `08584c4f:Source/Code/{Basedef.cpp,TMSrv/_MSG_UseItem.cpp,TMSrv/_MSG_ApplyBonus.cpp}`
> Revisado em: 2026-12-31

**Estado:** proposto — aguardando aceite do dono antes de reaplicar ou alterar a seed dos personagens.

## 1. Contas e personagens

A seed `staff.sql` cria as contas de `WYD_ADMIN_ACCOUNTS` (`admin1`..`admin5`) ligadas à pessoa
de `WYD_ADMIN_EMAIL`, com papel `moderator`, e a conta de apoio `admin6` (`admin6@teste.invalid`),
sem personagem. `personagens.sql` usa a ordem da lista para distribuir dois personagens por conta;
as vagas 2 e 3 ficam livres para `CreateCharacter`.

| Conta | Vaga | Nome | Classe | Espécie/tier | Nível | EXP | Ouro | Linhagem principal | Linhagem do mix |
|---|---|---|---|---|---|---|---|---|---|
| `admin1` | 0 | `Aegis` | TransKnight (0) | Mortal | 400 | 4.000.000.000 | 1.000.000.000 | `magic_sword` | — |
| `admin1` | 1 | `Aegis` | TransKnight (0) | Arch | 400 | 4.000.000.000 | 1.000.000.000 | `faith` | — |
| `admin2` | 0 | `Sylph` | Foema (1) | Mortal | 400 | 4.000.000.000 | 1.000.000.000 | `black_magic` | — |
| `admin2` | 1 | `Sylph` | Foema (1) | Arch | 400 | 4.000.000.000 | 1.000.000.000 | `white_magic` | — |
| `admin3` | 0 | `Fenrir` | BeastMaster (2) | Mortal | 400 | 4.000.000.000 | 1.000.000.000 | `nature` | — |
| `admin3` | 1 | `Fenrir` | BeastMaster (2) | Arch | 400 | 4.000.000.000 | 1.000.000.000 | `evocation` | — |
| `admin4` | 0 | `Artemis` | Huntress (3) | Mortal | 400 | 4.000.000.000 | 1.000.000.000 | `survival` | — |
| `admin4` | 1 | `Artemis` | Huntress (3) | Arch | 400 | 4.000.000.000 | 1.000.000.000 | `capture` | — |
| `admin5` | 0 | `Hercules` | TransKnight (0) | Mortal | 400 | 4.000.000.000 | 1.000.000.000 | `special_magic` | — |
| `admin5` | 1 | `Hercules` | TransKnight (0) | Arch | 400 | 4.000.000.000 | 1.000.000.000 | `trade` | — |

As quatro classes são cobertas; TransKnight aparece duas vezes com linhagens diferentes.
O Arch compartilha o nome do Mortal da mesma conta e é ligado por `game.character.arch_of_id`.
`content_version` aponta para a maior versão de `content.content_version`.

- `magic`: 1000 para Foema e BeastMaster; 0 para TransKnight e Huntress.
- `learned_skill_mask`: calculado pelos índices realmente aprendidos (§3), não mais 16.777.215 fixo.
- Pontos livres: fórmula da referência com nível 0-based (`Basedef.cpp` `BASE_GetBonusScorePoint` e
  `BASE_GetBonusSkillPoint`; `V`, `08584c4f`):
  - atributo (`score_bonus`): Mortal `399×5 + (399−254)×5 + (399−299)×10 − (399−354)×8 = 3360`;
    Arch `399×6 + 399×6 + (399−354)×6 = 5058`;
  - skill (`skill_bonus`): Mortal `399×3 + (399−199) = 1397`; Arch `399×3 + 112 + (399−199) = 1509`;
  - do `skill_bonus` sai o custo das skills Sephira aprendidas (§3): **500** nos dois tiers, então
    Mortal fica **897** e Arch fica **1009**;
  - `special_bonus = 0` (maestria).
- Mortais e Archs não têm pontos gastos; o jogador distribui no cliente.
- `progressao.md` e `classes.md` hoje citam 5/3 por nível e precisam ser alinhados na Fase 1 (`P`).

### 1.1 Matriz de combinações (48 personagens)

Decisão do dono: cobrir **4 classes × 2 tiers (Mortal/Arch) × 3 linhagens = 24 combos**, e cada
combo em **2 builds (físico e mágico) = 48 personagens**.

| Classe | Linhagens da matriz |
|---|---|
| TransKnight | `faith`, `trans`, `magic_sword` |
| Foema | `white_magic`, `black_magic`, `special_magic` |
| BeastMaster | `elemental`, `evocation`, `nature` |
| Huntress | `survival`, `trade`, `capture` |

- Contas: **24 contas novas**, `admin7`..`admin30`, uma por combo (classe + tier + linhagem),
  com pessoa própria e e-mail `adminNN@teste.invalid` (`V`: padrão `admin6@teste.invalid` já usado
  em `staff.sql`).
- Cada conta tem 2 personagens do mesmo combo: **vaga 0 = build físico**, **vaga 1 = build
  mágico**. Mortal e Arch são combos distintos (contas distintas), então `arch_of_id` fica nulo na
  matriz; o vínculo `arch_of_id` continua só nos 10 personagens de `admin1`..`admin5`.
- Nomes: `P` — proposto `<linhagem>_<tier>_<build>`, por exemplo `Faith_Mortal_Fis` e
  `Faith_Mortal_Mag`.
- Nova variável no `.env.example`: `WYD_ADMIN_MATRIX_ACCOUNTS`, lista JSON dos logins da matriz;
  o dono adiciona o valor ao `.env` (não versionado). Senha e PIN usam os mesmos hashes de
  `WYD_ADMIN_ACCOUNTS_PASSWORD_HASH`/`WYD_ADMIN_ACCOUNTS_PIN_HASH`.
- Os 10 personagens de `admin1`..`admin5` continuam existindo para as fixtures de portal, mercado e
  guildas; a matriz é adicional.

## 2. Atributos, status e efeitos

`game.character_scores` (base = atual), por classe:

| Classe | AC | Dano | Attack run | Direction | Chaos | STR | INT | DEX | CON |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| TransKnight | 2000 | 4000 | 82 | 204 | 75 | 8 | 4 | 7 | 6 |
| Foema | 2000 | 4000 | 82 | 204 | 75 | 5 | 8 | 5 | 5 |
| BeastMaster | 2000 | 4000 | 82 | 204 | 75 | 6 | 6 | 9 | 5 |
| Huntress | 2000 | 4000 | 82 | 204 | 75 | 8 | 9 | 13 | 6 |

`game.character_status`: HP/MP atuais e máximos por classe (TransKnight 60000/30000,
Foema 25000/60000, BeastMaster 40000/45000, Huntress 35000/40000), `pvp_points = 500`,
`regen_hp = 10`, `regen_mp = 10`, resistências fogo/gelo/trovão/magia = 50.

`game.character_special`: `special_1..4 = 0`.
`game.character_chaos`: `cp = 0`.
`game.character_affect`: nos Mortais, efeitos 1 (valor 20), 2 (valor 15) e 3 (valor 10, expirado,
`remaining_ticks = 0`); nos Archs, apenas efeitos 1 e 2. O efeito 3 expirado só existe em `Aegis`.

`game.character_short_skill` (slots 1..4):

| Classe | slot_1 | slot_2 | slot_3 | slot_4 |
|---|---:|---:|---:|---:|
| TransKnight | 1 | 5 | 8 | 12 |
| Foema | 27 | 29 | 32 | 33 |
| BeastMaster | 48 | 49 | 53 | 56 |
| Huntress | 24 | 72 | 80 | 81 |

## 3. Skills e linhagens

- A seed aprende **apenas o conjunto Sephira**, não todas as skills da classe (`V`: catálogo
  `content.skill_catalog`):

  | Índice | Skill | `skill_point` |
  |---:|---|---:|
  | 97 | `Canhão_Guardião` | 0 |
  | 98 | `Muro_de_Espinhos` | 36 |
  | 99 | `Ressureição` | 35 |
  | 100 | `Concentração` | 40 |
  | 101 | `Força_Espectral` | 39 |
  | 102 | `Limite_da_Alma` (SOUL) | 0 |
  | 241 | `Absorção_de_Alma` | 350 |

  Soma do custo: **500**. As demais skills de classe e de linhagem ficam desaprendidas.
- `Limite_da_Alma` (102) só é aprendida em **Mortal**; o servidor bloqueia o aprendizado em Arch
  (`_MSG_ApplyBonus`/`SkillMaster`, Fase 5). Nos Archs ficam as outras 6 Sephira.
- `game.character_skill`: somente os índices acima, com maestria 300.
- `game.character_learned_skill`: categorias 0..3 com máscara derivada dos índices Sephira
  aprendidos, não 255 fixo.
- `game.character_lineage`: apenas a linhagem do personagem, com maestria 300. **Removida** a regra
  antiga que dava as 13 linhagens ao Arch; as demais linhagens ficam limpas.

## 4. Equipamento (slots 0..15)

Todo personagem tem os slots 0..15 preenchidos, exceto o slot 1 do Arch (Arch não usa elmo).
Refino: **+11** no set, armas, capa e brinco; **+9** nos amuletos, orbe e medalha; **+0** em Nyerdes
e montaria. O refino máximo do jogo é +15 (loja codifica 250–253), mas a seed fica em +11/+9 por
decisão do dono (`V`: `Basedef.cpp` `BASE_GetItemSanc`; `H` para o corte +11/+9).
Itens do set e armas são Ancient (`ancient = true`) com gema 4/10. A gema não é aplicada nos
acessórios.

| Slot | TransKnight Mortal | TransKnight Arch | Foema | BeastMaster | Huntress |
|---:|---|---|---|---|---|
| 0 rosto | 1 | 6 | 11 Mortal / 16 Arch | 21 / 26 | 31 / 36 |
| 1 elmo | 3801 Elmo Mortal (Le) | vazio | 3821 Elmo Templário (Le) | 3841 Elmo do Corvo (Le) | 3861 Elmo Legionário (Le) |
| 2 armadura | 3802 Armadura Mortal (Le) | 1221 Armadura Flamejante | 3822 Túnica Templária (Le) | 3842 Armadura do Corvo (Le) | 3862 Peitoral Legionário (Le) |
| 3 calça | 3803 Calça Mortal (Le) | 1222 Calça Flamejante | 3823 Calça Templária (Le) | 3843 Calça do Corvo (Le) | 3863 Calça Legionário (Le) |
| 4 luvas | 3804 Manoplas Mortais (Le) | 1223 Manoplas Flamejantes | 3824 Manoplas Templárias (Le) | 3844 Manoplas do Corvo (Le) | 3864 Manoplas Legionário (Le) |
| 5 botas | 3805 Botas Mortais (Le) | 1224 Botas Flamejantes | 3825 Botas Templárias (Le) | 3845 Botas do Corvo (Le) | 3865 Botas Legionário (Le) |
| 6 arma | 3604 Asa Draconiana (Anct) | 2734 Caliburn (Anct) | 3728 Cajado Caótico (Anct) | 3764 Éden (Anct) | 3624 Arco do Guardião (Anct) |
| 7 arma 2 | 3604 Asa Draconiana (Anct) | 2734 Caliburn (Anct) | vazio | vazio | vazio |
| 8 brinco | 591 Brinco de Athena | 591 | 591 | 591 | 591 |
| 9 amuleto | 570 Amuleto Arcano | 570 | 570 | 570 | 570 |
| 10 orbe | 604 Orb Sagrada | 604 | 604 | 604 | 604 |
| 11 amuleto | 1738 Amuleto dos Amantes | 1738 | 1738 | 1738 | 1738 |
| 12 medalha | 508 Medalha da Guilda | 508 | 508 | 508 | 508 |
| 13 Nyerdes | 769 | 769 | 769 | 769 | 769 |
| 14 montaria | 3988 Klazedale (30 dias) | 3990 Tigre de Fogo | 3991 Dragão Vermelho | 3991 Dragão Vermelho | 3990 Tigre de Fogo |
| 15 capa | 1771 Capa dos Campeões | 1771 | 1771 | 1771 | 1771 |

A montaria `3988` (temporária, 30 dias) é exclusiva do Mortal de `admin1`; o Arch de `admin1`
recebe `3990`. Em Foema e BeastMaster a montaria é `3991`; em TransKnight e Huntress é `3990`.

### 4.1 Adicionais full — conjunto oficial do 7662

Fonte de verdade: `content.npc_shop_item` dos NPCs de `content.map_definition.map_id = 0` (Armia)
— `Set_TK`, `Set_FM`, `Set_BM`, `Set_HT`, `Arma_Arch`, `Arma_Mortal`, `Arma_SemiDeus`,
`Acessorios`, `Ferreiro`, `Vigia_`, `Arqueiro_Zakum_`, `Ciclope_Cruel`, `Rapein`, `Troll`,
`Arnod`, `Leo`, `Meio_Orc` — e a referência `_MSG_UseItem.cpp` (`Vol 235..238`). `V`, consultado
em 2026-12-31. Os pares vão nos bits 0–31 de `flags`; `item_wire` monta os dois pares e o
`EF_SANC` (`refine`).

A tabela vale para as **4 classes**; o item de cada classe/slot está na tabela §4. O **Arch não usa
elmo** (slot 1 vazio). Cada linha traz as variantes que a loja vende; a seed usa a coluna **build**
(físico = dano/crítico/skill; mágico = ataque mágico + defesa).

Itens por classe/slot (`seed (Le)` / `loja base`, `V`):

| Classe | Elmo | Peito | Calça | Luvas | Botas |
|---|---|---|---|---|---|
| TransKnight Mortal | 3801 / 1225 | 3802 / 1226 | 3803 / 1227 | 3804 / 1228 | 3805 / 1229 |
| Foema Mortal | 3821 / 1360 | 3822 / 1361 | 3823 / 1362 | 3824 / 1363 | 3825 / 1364 |
| BeastMaster Mortal | 3841 / 1510 | 3842 / 1511 | 3843 / 1512 | 3844 / 1513 | 3845 / 1514 |
| Huntress Mortal | 3861 / 1660 | 3862 / 1661 | 3863 / 1662 | 3864 / 1663 | 3865 / 1664 |
| TransKnight Arch | vazio | 1221 | 1222 | 1223 | 1224 |
| Foema Arch | vazio | 1356 | 1357 | 1358 | 1359 |
| BeastMaster Arch | vazio | 1515 | 1516 | 1517 | 1518 |
| Huntress Arch | vazio | 1656 | 1657 | 1658 | 1659 |

A loja de Armia vende a versão base (grade 1); a seed usa a versão `(Le)` (grade 4) nos Mortais.
Os adicionais full de §4.1 são aplicados às duas versões por classe/slot (`H`: a versão `Le` não
tem linha própria em `content.npc_shop_item`; conferir em teste de contrato).

**Set Mortal D (Le)** — Mortal, Templário, Corvo, Legionário (elmo + peito/calça + luvas + botas):

| Slot | Build físico (dano) | Variante física (defesa) | Build mágico |
|---|---|---|---|
| 1 elmo | `EF_DAMAGE 30` + `EF_AC 30` | — | `EF_AC 30` + `EF_MAGIC 10` |
| 2 peito e 3 calça | `EF_DAMAGE 30` + `EF_CRITICAL2 70` | `EF_DAMAGE 30` + `EF_AC 30` | `EF_AC 30` + `EF_MAGIC 10` |
| 4 luvas | `EF_DAMAGE 30` + `EF_AC 30` | `EF_AC 30` + `EF_RESISTALL 18` | `EF_AC 30` + `EF_MAGIC 10` |
| 5 botas | `EF_DAMAGE 30` + `EF_SPECIALALL 18` | `EF_DAMAGE 30` + `EF_AC 30` | `EF_AC 30` + `EF_MAGIC 10` |

**Set Arch** — Flamejante, Guardiã, Dríade, Rake, Mélpomene, Potâmides, Destruição, Urânia:

| Slot | Build físico (dano) | Variante física (defesa) | Build mágico |
|---|---|---|---|
| 2 peito e 3 calça | `EF_DAMAGE 42` + `EF_CRITICAL2 90` | `EF_DAMAGE 42` + `EF_AC 70` | `EF_MAGIC 14` + `EF_AC 70` |
| 4 luvas | `EF_DAMAGE 42` + `EF_AC 70` | `EF_RESISTALL 18` + `EF_ACADD2 42` | `EF_MAGIC 14` + `EF_AC 70` |
| 5 botas | `EF_DAMAGE 42` + `EF_SPECIALALL 18` | `EF_DAMAGE 42` + `EF_AC 70` | `EF_MAGIC 14` + `EF_AC 70` |

**Armas** (por tier e build):

| Tier / build | Armas de exemplo na loja | Adicionais |
|---|---|---|
| Arch físico | Balmung, Skytalos, Khyrius, Caliburn, Hermai, Thrasytes, Basileus | `EF_DAMAGE 81` + `EF_CRITICAL2 90` |
| Arch mágico | Gleipnir, Neorion, Eirenus | `EF_MAGIC 36` |
| SemiDeus físico | Machado Gaoth, Eithna, Lupercus, Tyrfing, Kenten, Hrotti, Martelo Kaumodaki | `EF_DAMAGE 81` + `EF_CRITICAL2 90` |
| SemiDeus mágico | Gae Bulg, Cetro Rithil, Dordje | `EF_MAGIC 36` |
| Mortal físico | Asa Draconiana, Arco do Guardião, Dianus, Vingadora, Karikas, Éden, Demolidor Celestial | `EF_DAMAGE 81` |
| Mortal mágico | Foice Platinada, Força Eterna, Cajado Caótico | `EF_MAGIC 32` |
| Escudos (Hophlon, Escudo do Guardião, Svalin) | — | `EF_AC 99` + `EF_HP 120` |

**Acessórios fixos da loja** (não recebem par de adicional): `Brinco de Athena/Hecate/Hercules/Titã/Zeus`
= `EF_SANC 253` (+15); `Ankh` = `EF_SANC 9`; `Nyerdes` = `EF_DAMAGE 30`; `Cythera Arcana`
(`3507`) = `EF_AC 70` + `EF_DAMAGE 81` ou `EF_AC 70` + `EF_MAGIC 36` com `EF_SANC 253` (+15).

**Codificação do refino**: os valores `EF_SANC` 230–253 da loja são a codificação de +10..+15
(`BASE_GetItemSanc`: 235 = +11, 250/251/253 = +15, `V`). A seed grava o refino simples em
`character_item.refine` (+11/+9, D-P4) e não copia esse valor para `flags`.

**Tetos de referência (`_MSG_UseItem.cpp`, `V`)**: dano 81 arma / 42 set (+9/+6 por uso), magia 36
arma / 14 set (+4/+2), defesa `EF_AC` 40 (+5) ou `EF_ACADD2` 70 (+10), crítico 90 = 9% (+10);
sucesso dano/magia/crítico 18%, defesa 50%. A loja usa `EF_SPECIALALL 18` e `EF_RESISTALL 18`
(não 36). Os valores dos sets Mortais (30/70/30/10/18) são presets fechados da própria loja, abaixo
do teto da barra; não são obtidos por Barra de Mithril.

**Conjunto escolhido para o 7662**: os presets das lojas de Armia acima, que batem com os tetos do
código 7662 para os itens Arch e trazem o preset fechado dos sets D. Não se usam os limites maiores
de servidores modernos nem os patches de comunidade.

### 4.2 Divergências por servidor

| Fonte | Dano arma/set | Magia arma/set | Defesa | Crítico | Refino |
|---|---|---|---|---|---|
| **7662 local (escolhido)** — lojas de Armia + `_MSG_UseItem.cpp` | 81 / 42 Arch; 30 set D | 36 / 14 Arch; 10 set D; arma Mortal 32 | AC 40 ou ACADD2 70; set D AC 30 | 9% (90) Arch; 7% (70) set D | +11..+15 (230–253) |
| Portal UoK (oficial clássico) | 81 / 42 | 36 / 14 | 40 ou 70 | 9% | Barra exige +10/+11; +15 existe |
| WYD Global/Kersef (atual) | 99 / 54 (bota 84, luva 66) | 44 / 20 | 60 (luva 90) | 13% | +15 + Ancient Ore |
| WYD Brazuca (patch comunitário) | 96 / 54 | 70 / 18 | 50 (luva 45) | 8% | próprio do servidor |
| Cythera Arcana (Kersef/Asgard oficial) | sem dano/magia oficiais | sem magia oficial | add fixo por nível (HP/MP/Def/Imun.) | sem crítico oficial | só Poeira de Lac |

- **Portal UoK** confirma os mesmos tetos do 7662: 81/42, 36/14, 40/70, 9% (`V`,
  `portaluok.com/guia-barra-de-mithril`). Mesmo assim, a fonte local do 7662 manda no dado da seed.
- **WYD Global/Kersef** tem números maiores porque o servidor atual permite Barra em itens
  Celestiais e usa Ancient Ore (`V`, `feedback.kersef.com/.../24025-guia-barra-de-mithril`).
- **WYD Brazuca** é patch comunitário; os valores não são usados no 7662 (`V`, `wydbrazuca.com.br`).
- **Cythera Arcana**: a loja local do 7662 vende `70 AC + 81 dano` ou `70 AC + 36 magia` com +15,
  mas as fontes oficiais atuais dizem que Cythera **não** aceita Barra de Mithril e tem adicionais
  fixos por nível, sem dano/magia/crítico/velocidade (`V` web). Decisão: para o 7662 vale o preset
  da loja local; a seed não equipa Cythera no set (slot 0/8/9/10 etc. usam os itens da tabela §4).
- Não foram encontradas fontes públicas de “Fábrica de Adicionais” nem dos NPCs `Tomas`/`Arnold`
  aplicando adicionais; o “FULL” de set é atributo do item de loja/composição, não de NPC.

## 5. Mochila (slots 16..79)

Decisão do dono: **mochila limpa**. Os slots 16..79 ficam vazios; não entram ovos, montarias extras,
poções empilhadas, segundo conjunto, acessórios extras, gemas, materiais, pedras, pergaminhos, kill
mark (`547`) nem `Bolsa do Andarilho`.

Se o fluxo de criação/cliente exigir consumível inicial para teste, o máximo permitido é o par
básico `401 Poção de Cura M.` e `405 Poção de Mana` com quantidade 1; confirmar no aceite (`H`).

Consequências: `game.character_item` grava apenas os slots 0..15; `game.refine_pity` continua nos
slots refináveis (1..8 e 15, exceto slot 1 do Arch e slot 7 sem arma dupla).

## 6. Baú, guildas e portal

- `game.vault_item`: para cada conta admin, slots 0..3 com 200 Poção de Cura M. (401),
  200 Poção de Mana XG (408), 1 Cavalo Gullfaxi (2961) e 1 Ovo de Sleipnir (2328).
- `game.guild`: `[GM] Staff`, `Guardiões`, `Mercadores`. Mortais entram em `[GM] Staff`
  (`Aegis` é líder; os outros são membros); Archs entram em `Guardiões` como `sub_leader`.
  Relações: `[GM] Staff` aliada de `Guardiões` e hostil a `Mercadores`; torre 1 pertence a
  `[GM] Staff`.
- `portal.banner`: `home_hero` aponta para `Aegis` Mortal; `home_side` aponta para `Artemis` Arch.
- `game.character_item` é recriado para os slots 0..15 dos personagens oficiais a cada execução;
  `game.refine_pity` é recriado para os mesmos personagens.

## 7. Decisões desta revisão (2026-12-31)

| ID | Decisão | Estado |
|---|---|---|
| D-P1 | Pontos com fórmula da referência e nível 0-based: `score_bonus` 3360/5058; `skill_bonus` 1397/1509 menos 500 de Sephira = 897/1009 | aceita pelo dono |
| D-P2 | Skills: só as 7 Sephira; `Limite_da_Alma` (102) só Mortal, bloqueada em Arch; linhagens “limpas” (sem as 13 no Arch) | aceita |
| D-P3 | Mochila limpa (slots 16..79 vazios; sem extensões) | aceita |
| D-P4 | Refino +11 em set/armas/capa/brinco e +9 em amuletos/orbe/medalha | aceita |
| D-P5 | Adicionais full da tabela §4.1 (lojas de Armia + `_MSG_UseItem.cpp`), incluindo o preset dos sets Mortais e de armas; divergências por servidor em §4.2 | aceita; conjunto 7662 fechado |
| D-P6 | Matriz 24 combos × 2 builds = 48 personagens em contas `adminNN@teste.invalid`; variável `WYD_ADMIN_MATRIX_ACCOUNTS` no `.env.example` | aceita; nomes/vagas `P` |
| D-P7 | Seeds só mudam depois do aceite deste documento | em vigor |

## 8. Auditoria de lacunas da seed

| Lacuna | Situação | Impacto | Proposta |
|---|---|---|---|
| Faixa de nível | Todos os personagens são nível 400 | Não testa progressão, quests de baixo nível, drops e limites iniciais | Adicionar personagens de nível 1 e intermediários em vaga livre ou avaliar conta sem personagem |
| Conta de apoio `admin6` | Criada em `staff.sql` sem personagem | É a âncora de fixtures de portal/mercado/operação | Manter sem personagem por decisão do dono; documentar no plano de seeds |
| Adicionais do set Mortal | Preset fechado das lojas de Armia: 30 dano + 70 crítico / 30 AC / 10 magia / 18 skill (`V` §4.1) | Nenhum: tabela definitiva fechada | Aplicar §4.1 na Fase 1 |
| Cythera Arcana | Loja local tem 70 AC + 81/36 e +15; fonte oficial diz add fixo sem barra | Divergência de servidor | Não usar na seed; registrar em teste próprio |
| Armas Arch na seed | `personagens.sql` usa `2734`/`2898`; a loja `Arma_Arch` tem `2731`/`2895` | IDs diferentes com o mesmo nome | Conferir `item_catalog` e corrigir na Fase 1 se o dono aceitar |
| `game.item_price` | Não semeada | Comércio de NPC pode depender de preço padrão | Definir se preços entram em `mercado.sql` ou `conteudo.sql` |
| `world_item_seed` | Sem linhas | Não cobre geração de itens por mapa/monstro | Definir origem e contexto antes de semear |
| Valores de `flags` | Tabela definitiva em §4.1 | Documento descreve a fórmula e a tabela | Implementar a função SQL a partir de §4.1 e validar com teste de contrato |
| Guildas e baús | Cobertura parcial (3 guildas, 4 itens de baú) | Não cobre todas as relações e limites de baú | Avaliar novos cenários conforme necessidade de QA |
| Nomes de arquivos/contexto | Seeds ainda agrupados em `portal`, `mercado`, `admin`, `staff`, `personagens`; `dev.sql` removido | Dificulta saber o dono de cada fixture | Manter o corte por contexto proposto e atualizar `plano-seeds-dev.md` |

## 9. Critério de aceite

1. O dono confere as tabelas acima contra `crates/wyd-db/seeds/personagens.sql`.
2. O dono aprova este documento (estado passa a `aceito` com data) e responde à pendência do set
   Mortal e à distribuição de vagas da matriz.
3. Só depois a seed de personagens é alterada ou reaplicada em banco de desenvolvimento.
4. `wyd-ops/scripts/ci/seeds-aceite.sh` continua passando com zero nas sete consultas e contagens
   estáveis na segunda execução.
