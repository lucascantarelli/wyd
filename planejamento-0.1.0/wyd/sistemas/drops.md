# Drop e farm — algoritmo, escalas e o que cai onde

## 1. O algoritmo do 7662 (TMSrv) — divisor por slot

**CONFIRMADO no código** `TMSrv/MobKilled.cpp:2759-2887` + `Basedef.cpp:222-239`:

1. Cada monstro tem até **64 slots de `Carry`**; o slot é a posição do item no `STRUCT_MOB`.
2. Ao morrer, o servidor percorre os slots 0..63. Slot vazio (`sIndex == 0`) é pulado sem
   consumir RNG.
3. A taxa base é `g_pDropRate[slot]` — um **divisor**, não um peso.
4. **Ordem exata do 7662** (`MobKilled.cpp:2758-2887`):
   1. `droprate = g_pDropRate[slot]`;
   2. `dropbonus = 100 + DropBonus` (bônus do matador/fada/evento). Se `!= 100`:
      `dropbonus = 10000 / (dropbonus + 1)` e `droprate = dropbonus * droprate / 100`;
   3. **escala pelo nível do mob**: slots 0–23 usam `<10→4%`, `<20→5%`, `<30→6%`,
      `<40→7%`, `<60→8%`, `>=60→99%`; slots 60–63 usam `<170→90%`, `<200→60%`,
      `<230→50%`, `<255→43%`, `<320→38%`, `>=320→50%`; slots 24–59 não escalam;
   4. se `Rsv & 4` do matador: `special = Special[2] / 10 + 10` e
      `droprate = (100 - special) * droprate / 100`;
   5. overrides do grupo: slots 8–10 recebem `4`; slot 11 recebe `1`;
   6. `clamp` em `0..=32000`;
   7. se `droprate == 0`: cai sem consumir RNG; se `> 0`: consome `rand() % droprate`.
      Cai quando o resto é **zero** ou no **slot 11** (fallback garantido).
5. **Filtro de item vem depois do roll** (o RNG já foi consumido mesmo para item inválido):
   `sIndex <= 390`, índice fora de `MAX_ITEMLIST` ou `454` (moeda de ouro antiga) são
   descartados. A condição `ReqLvl >= 140 && (droprate % 2) != 1` é no-op para quem cai,
   porque o resto é sempre 0 (par).
6. **Slots 8–11 são um grupo:** ao cair 8, 9 ou 10, o servidor pula os slots seguintes até
   11 (não consome RNG neles); no máximo **um** item do grupo por kill. O slot 11 é
   fallback: sempre tenta e entrega se o item for válido.
7. **Sem caixa no chão neste servidor:** o item vai direto para `Carry[64]` de quem matou;
   mochila cheia perde o item (ver §8). `SetItemBonus` (sorteio de atributos do exemplar)
   segue como lacuna documentada no §7.

Tabela base (64 posições, `Basedef.cpp:230-239`):

| Slots | Divisor | Chance base | Grupo |
|---|---:|---:|---|
| 0–7 | 900 | 1/900 = 0,111% | independente |
| 8–10 | 4 | 25% cada, um do grupo | 8–11 |
| 11 | 1 forçado | **100%** (fallback) | 8–11 |
| 12–15 | 900 | 0,111% | independente |
| 16–23 | 20.000 | 0,005% | independente |
| 24–47 | 2.000 | 0,050% | independente |
| 48–55 | 3.000 | 0,033% | independente |
| 56 | 1 | **100%** | independente |
| 57 | 35 | 2,857% | independente |
| 58 | 500 | 0,200% | independente |
| 59 | 2.500 | 0,040% | independente |
| 60–61 | 5.000 | 0,020% | independente |
| 62 | 10.000 | 0,010% | independente |
| 63 | 20.000 | 0,005% | independente |

Detalhe, fatores de nível e o modelo de dados: `22-drops-e-carry.md` (análise do banco) e
`docs/arquitetura/modelo-banco.md`.

### Variante de servidor privado (não é o 7662)

O **Drop System** do WYD International usa outro modelo: `roll = 1..1.000.000` **por item**,
`roll <= rate`; escala 1 = 0,0001%, 1.000 = 0,1%, 10.000 = 1%. É útil para comparar, mas
**não** pode ser chamado de “original” nem virar seed do nosso servidor.

> O erro clássico é misturar os dois: usar um roll de 1..1.000.000 com a tabela de slots do
> 7662 (ou o contrário) muda a probabilidade em ordens de grandeza.

### Variações de servidor (não são o original)

| Variação | O que muda |
|---|---|
| **Drop System 1e6** | roll por item, `1..1.000.000`; é o modelo do WYD International, não do TMSrv |
| **Guaranteed drop** | contador por monstro: após N kills, entrega o item mesmo sem sorte (comum em privates recentes) |
| **Bônus de canal** | guilda que mata Kefra aumenta drop/EXP do canal |
| **Gema de diamante** | +8% de taxa no item composto |
| **Bônus de evento** | `game_matrix` "Item Drop Bonus Settings" — 16 valores (um por faixa/nível) |

## 2. Configuração no dado do servidor

`gameconfig.txt` → `game_setting` / `game_matrix` (dado **E**, já no banco):

| Chave | Valor | Significado |
|---|---|---|
| `Etc Settings / DropItem` | 0 | multiplicador/toggle global de drop |
| `Drop Item Event / evon` | 0 | evento de drop ligado/desligado |
| `Drop Item Event / evitem` | 0 | item que o evento dropa |
| `Drop Item Event / evrate` | 0 | taxa do evento |
| `Drop Item Event / evstart` | `0 0 0 1` | janela de início (4 valores → `value_text`) |
| `Drop Item Event / evdelete` | 0 | apaga o item do evento ao fim |
| `Drop Item Event / evindex` | 0 | índice do evento |
| `Etc Event Settings / double` | 200 | bônus de "double" (drop/EXP) |
| `Etc Settings / partydif` | 200 | diferença de nível permitida no grupo para dividir drop/EXP |
| `Item Drop Bonus Settings` (matriz) | 16 × `50` | bônus por faixa de nível (4 blocos, 16 valores cada) |

**Leitura importante:** `partydif = 200` significa que grupo com diferença de nível acima de
200 não compartilha recompensa. Isso é regra de jogo, não detalhe.

## 3. O que cai onde — mapa por mapa

Consolidado de **drop lists reais** (droplist.raidhut.com, WYD Brazuca, WYD Winter, WYD WoW) e
de guias de servidor. Nível **B/C/D** — é o "onde farmar", não o "quanto cai".

### Cidades e arredores

| Mapa | Grades | Itens característicos |
|---|---|---|
| **Armia** | A | sets/armas A, repleção A, resto e poeira de Ori/Lac, **ovos**, essências |
| **Azran** | B | sets/armas B, repleção B, poeira, ovos, essências |
| **Erion** | B e C | sets B/C, poeira, **Pergaminho da Água (Normal/Medium/Arcane)**, **Carta de Duelo**, pedra secreta, grades D |

### Masmorras

| Mapa | Entrada | Grades | Destaques |
|---|---|---|---|
| **Calabouço 1º andar (N)** | **Mortais** | iniciais | armas/armaduras, jóias de Anct, ovos e âmagos, **ouro** |
| **Calabouço 2º andar (M)** | **Arch e Celestiais** | M | idem, mais ouro |
| **Calabouço 3º andar (A)** | **Celestiais e "Arcanjos"** (custom) | A | idem, ouro maior |
| **Dark Dungeon** | — | D | poeira, sets/armas D, ovos, essências |
| **Kefra** | ver `quests.md` | D | **arma D**, ovos, essências, **Refinação Abençoada**, **Emblema da Proteção**, **Pedra Lunar**, **Joia da Escuridão**, pedra secreta, incubadora |

**Regra dos andares do Calabouço:** o andar é liberado por **camada** (Mortal → Arch/Celestial
→ Celestial/Arcanjo). Não é nível: é estado de transformação. **C**.

Monstros especiais (Kalintz, Berserker, Valquíria) **só renascem** quando todos os outros do
andar morrem — é isso que torna o andar "farmável em ciclo".

### Campos e zonas

| Mapa | Grades | Destaques |
|---|---|---|
| **Niffleheim / Snowfield (Gelo)** | E | **God Set**, sets/armas/repleção E, fadas, acessórios, livros, pedra secreta |
| **Noatun / Deserto** | D | **jóias**, **Pedra do Sábio**, Pedra Reluzente, **Sefirot (TK/FM/BM/HT)**, vínculos de pedra eterna |
| **Lan N** | D | poeira, armas D, sets C/D, poção 50, **Garnet**, âmagos de cavalo |
| **Lan M** | E | Ressurreição, Vinha, armas E |
| **Lan A / Celestial** | E | Concentração, Espiritual, set mortal E, **adds tops**, poeira |
| **Uxmal (runas)** | — | poeira, ovos, essências, **Nightmare (Normal/Solo, Medium/Party, Arcane/Party)** |
| **Vale Escondido** | — | 5kk, PO/PL, itens de evento |

### Faixas de quest (o "farm guiado" do early game)

| Faixa | Local | Recompensa de drop |
|---|---|---|
| **1–40** | Campo de Treino (stages) | chave de stage, set A |
| **41–115** | Spirit Guardian | Caixa de Sabedoria (100k EXP/100k gold), orbes, colar, restos/poeira |
| **116–190** | Jardim de Deus | Lágrimas de Anjo (200k EXP/200k gold), olhos, poeira |
| **Mortal Quest 1–351** | cadeia principal | progressão de equipamento |

**D** (WYD Winter), mas bate com a estrutura oficial de quests por faixa.

## 4. Onde farmar por faixa de nível

Síntese prática (o "passo a passo" que o jogador pede):

| Nível | Onde | Por quê |
|---|---|---|
| 1–40 | Armia, cemitério (X:2374 Y:2097), Campo de Treino | primeiro set, primeiro ouro |
| 41–115 | Calabouço 1º andar (N) | armas/armaduras + jóias de Anct + ouro |
| 116–190 | Jardim de Deus + Calabouço 1º | Caixa/Lágrima = EXP + ouro, set da faixa |
| 191–250 | Deserto/Noatun | **jóias e Pedra do Sábio** (o gargalo do +10) |
| 251–320 | Kefra, Lan N | arma D, poeira, Garnet, âmagos |
| 321–400 | Lan A/Celestial, Gelo | set E, adds tops, God Set |
| Endgame | Uxmal (Nightmare), Dragon Field | Nightmare, essências, itens de God2 |

> O gargalo econômico do servidor é **Pedra do Sábio** (50kk + 2 itens +9 por tentativa de
> +10) e **jóias**. Quem controla o Deserto controla o mercado de +10. Isso é design, não
> acidente: a guerra de Noatun acontece no mapa adjacente ao Deserto por esse motivo.

## 5. Números concretos de drop (amostra)

Do `droplist.raidhut.com`, mapa **Kefra** (nível B, nomes PT-BR):

| Monstro | Drops |
|---|---|
| **FunerSeamer** | resto de Lac, resto de Ori, **Botas/Elmo/Armadura/Calça/Manopla Anã (Le)**, Pergaminho Selado, poeira de Lac |
| **FunerMomenter** | resto/poeira de Lac, resto de Ori, **Chapéu/Túnica/Calça/Luvas/Botas Conjuradoras (Le)**, **Gungnir** |
| **GrubSwarm** | resto de Ori, **Presas de Behemoth**, poeira de Lac, peças Mytril (M) |
| **Ape** | resto/poeira, **Pedra de Adamantita**, **Arco Divino**, **Espada Vorpal**, **Garra Draconiana**, poeira de Ori, **Âmago de Unicórnio** |
| **ApeBleg** | poeira, **Elmo Embutido (A)**, **Chapéu Mytril (A)**, **Peitoral de Teia (A)** |

Repare no padrão: **o mesmo monstro entrega peça (M) e (A) e (Le)** — a grade/refino do
exemplar é aleatorizada por `SetItemBonus`, não uma linha por grade. O que o modelo precisa é
**uma linha por `(monstro, carry_slot)`** + um perfil de bônus por faixa de nível; a mesma peça
em slots diferentes tem chances diferentes.

## 6. Modelo de dado

A fonte do drop é o **`Carry[64]` dos templates de NPC**, não a droplist 7.54 nem uma tabela
`content.mob_carry`:

- `content.npc_template` + `assets/npc/templates.bin` (816 B por template; `Carry` em offset
  268 + `slot * 8`: `sIndex i16` + 3 pares `(u8 efeito, u8 valor)`);
- decodificado por `crates/wyd-server/src/dominio/npc/template.rs` em `NpcPronto.carry[64]`;
- 20.622 entradas não vazias, 16.844 em mobs combatentes; os efeitos são preservados na
  entrega (`qty` de `EF_AMOUNT`, `refine` de `EF_SANC <= 15`, até 2 pares em `flags`).

Tabelas auxiliares já existentes: `game_matrix` (`Item Drop Bonus Settings`), `game_setting`
(evento/drop global) e `content.item_catalog` (filtro de item válido no drop). Não há
`drop_slot`/`drop_claim` materializado: os 64 divisores e os grupos ficam na fórmula
(`crates/wyd-sim/src/dominio/drop.rs`) e a entrega no servidor (`mobs/drop.rs`).

### Regras

1. **Uma linha por `(template, carry_slot)` no blob do template.** O mesmo item em slots
   diferentes tem chances diferentes; `(template, item)` perde essa informação.
2. **O divisor é divisor**, não peso. `rand() % rate == 0`; `rate = 1` é 100% e `rate = 0`
   também cai, sem consumir RNG.
3. **Slots 8–11 são um grupo** (no máximo 1, fallback 11). Não somar os quatro.
4. **Bônus de canal/jogador** entra no divisor, com teto de 32.000 — não é um segundo roll.
5. **Log por kill** (`drop_claim`) só se o servidor usar guaranteed; no original não existe.
6. **`1e6` é outra família de servidor.** Não comparar `rate` de modelos diferentes.

## 7. Lacunas

| Ponto | Status |
|---|---|
| taxa do 7662 | **`g_pDropRate[slot]`**, 64 divisores no servidor; o cliente não tem taxa — ver `22-drops-e-carry.md` |
| tabela completa monstro→item | **16.991 candidatos** de `Carry` (16.969 inseríveis; 22 órfãos/9 IDs), 1.051 templates estruturais / 1.043 com item nomeado, 1.075 itens (1.066 nomeados), sem validação em runtime |
| `DropItem` é peso? | **Não no 7662.** `DropItem` é config de outra família de servidor; o TMSrv lê `g_pDropRate`/`g_pDropBonus` |
| `ItemDropList.txt` é a tabela? | **Não.** É índice reverso gerado pelo `DropTool`; 3.002 linhas, 1.925 sem mob e 1.077 com mob, sem slot/divisor |
| `LevelItem.txt` é drop? | **Não.** 318 linhas de prêmio por nível |
| efeito exato de `double = 200` | **percentual de EXP: 200 = 200% (2×)** — `/gm +set double` liga/desliga EXP dobrada |
| `SetItemBonus` (atributos do exemplar dropado) | **bloqueado por metadados**: precisa de `nPos`, `nUnique`, efeitos estáticos e `ReqLvl` do item, ausentes em `content.item_catalog`; preservar os efeitos do `Carry` e documentar a lacuna |
| bônus de EXP no caminho de recompensa | **conectado** (2026-12-31): `ExpBonus` em `mobs.rs::exp_base` soma `fadas::bonus(...).exp`, `+2` por item equipado de grau 7 (`content.item_catalog.grade`, 122 itens no seed) e `+2` por item com gema Coral (`gem_effect == 3`); o grau chega pelo catálogo carregado do banco; ver `fadas.md` §3 e §5 |
| fauna de servidor privado / `1e6` | **não é o 7662**; mantido só como comparação na seção 1 |

## 8. Drop direto no inventário e agrupamento por fada

Regra **do nosso servidor** (decisão do mantenedor): o sorteio do §1 não muda, mas o item cai
direto em `Carry[64]` de quem matou, sem caixa no chão. É o mesmo comportamento do `PutItem`
do 7662: primeiro slot livre, sem empilhar item já existente.

1. **Sem fada de agrupamento em `Equip[13]`:** o item ocupa o primeiro slot livre
   (`index == 0 && qty == 0`) e mantém `qty`/refino/adicionais do `Carry`. Se a mochila está
   cheia, `PutItem` falha e o item é perdido — não nasce caixa.
2. **Fadas 3913, 3914 e 3915** (lista de 16 itens do `CMob.cpp::DetectFairyBuffer`):
   `412`, `413`, `419`, `420`, `4019`, `4020`, `4024`, `4025`, `4026`, `4027`, `4028`,
   `4117`, `4118`, `4119`, `4120`, `4121`. Só esses itens, quando idênticos em índice,
   refino, Ancient, gema e `flags`, completam pilhas existentes até **120** por slot antes de
   ocupar slots livres. Item diferente ou fora da lista não agrupa.
3. **Sem auto-venda:** o que não couber é perdido, como no 7662.
4. **Persistência e fio:** as mudanças de `Carry` são coalescidas por slot (um
   `CarryItemChange` por slot, `expected_item` original e `after_item` final) e enviadas ao
   cliente com `UpdateEtc`/`SendItem` pelo mesmo caminho da recompensa de abate. Os efeitos
   extras do `Carry` são preservados em `flags` (dois pares) mais `qty` (`EF_AMOUNT`) e
   `refine` (`EF_SANC <= 15`); efeitos de grau com valor zero também são preservados.

| Regra | Onde | Prova |
|---|---|---|
| sorteio, grupo 8–11, bônus e RNG | `crates/wyd-sim/src/dominio/drop.rs` | testes de tabela base, escala, `Rsv & 4`, clamp, consumo de RNG e grupo |
| bônus e lista de fadas | `crates/wyd-sim/src/dominio/fadas.rs` | testes de percentuais e dos 16 itens nas fadas 3913/3914/3915 |
| entrega, auto-agrupamento e mochila cheia | `crates/wyd-server/src/adaptador/entrada/cpsock/visibilidade/mobs/drop.rs` | testes de slot fallback 11, grupo 8–11, pilha em mochila cheia, teto 120 e perda sem fada |
| preservação dos efeitos do `Carry` | `crates/wyd-core/src/modelo/adicionais.rs` | par `(efeito, 0)` preservado; `item_do_drop` cobre refino, dois pares e grau |

### Aglutinação — teto por item, nunca global

O WYD **não** agrupa item igual por padrão: set, arma e peça têm uma instância por slot (refino,
Anct, gema e ADD distinguem duas peças "iguais"). O que agrupa é **item classificado como
aglutinável**, e o teto é **do item** — **não** é o `EF_AMOUNT` (esse é conteúdo de pack; a
distinção completa está em `sistemas/aglutinacao.md`):

| Item | Teto por slot | Fonte |
|---|---|---|
| Poção (Poderosa, Grande, Divina…) | **120** | regra de agrupamento do jogo + "120x Poção Poderosa"; 120 no `BaseMob` (401/406) prova que cabe |
| Moeda de Ouro (evento) | **100** | guia WYD Brazuca: "cada slot pode acumular até 100 unidades" |
| Pack de poeira (Lac/Ori) | **10** | loja: "Pack … contém 10 unidades" |
| Resto de Ori/Lac, poeira, joia (Coral, Garnet, Esmeralda, Diamante) | agrupa | drop lists + refino; teto 120 confirmado pela `0050` |
| Set, arma, escudo, elmo, bota, luva, calça, capa, acessório | **1** (não agrupa) | uma instância por slot |

**Estado real do catálogo** (`item_catalog`, medido em 2026-11-10):

| Medida | Valor |
|---|---|
| `stackable = true` | **423** (368 já classificados + 52 packs por `EF_AMOUNT` + 416/419/420 curados) |
| `stackable = false` | **2.797** (1.320 já classificados + 1.477 sem prova, conservador) |
| `stackable` nulo | **0** (migração `0050`) |
| `kind` nulo | **1.529** (as 1.532 originais menos 416/419/420) |
| linhas com `EF_AMOUNT` no `fields` | **94** |

As 1.532 que estavam sem `kind` **misturavam três coisas**: ruído (índices 1/6/7/8/9 com nome
de classe, `TransKnight`/`Foema`), **item real não classificado** (`416 Antídoto`,
`419 Resto_de_Oriharucon`, `4141 Lactolerium_100`) e placeholder (`not_used`). A separação foi
feita pela view `item_bucket`; a correção dos casos comprovados está na GAME-12/GAME-15 (migração
`0050`). `kind` nulo não é falha: é a marca de que o nome não prova categoria.

Duas consequências para o código, medidas agora:

1. **`ItemRules::max_stack` de produção existe agora** (`inventory::StackCaps`: aglutinável = 120,
   resto = 1, conteúdo de pack em mapa separado), com testes. **Alimentada do banco**: a consulta
   `item_stack_caps` lê a view `item_stack_cap`, que extrai `EF_AMOUNT` do array plano de `fields`
   (não de `->>`), e o core só copia `(índice, teto, conteúdo)` no boot.
2. **`EF_AMOUNT` é conteúdo de pack, não teto.** A referência multiplica o preço pelo `EF_AMOUNT`
   com o comentário *"itens no pack"*; no catálogo os 94 valores são 5 (37×), 10 (24×), 20 (12×),
   100 (15×), 1 (3×) e 120 (3×) — kits, pacotes e restos ".x N". Em poção, `effects[0]` é a **cura**
   (50/200/300): derivar pilha daí seria errado por dois motivos independentes.

### Bags / expansão de inventário

`BAG_SLOTS` = 64 fixos (`Carry[64]` de referência): 64 é o **tamanho do array no fio**, não limite de
jogo. Servidores que vendem expansão usam a "Bolsa do Andarilho" (item de conveniência); o WYD
Brazuca declara "inventário LIVRE (não temos bolsa do andarilho)". **UNVERIFIED:** como o 7662
representa slot extra — o `STRUCT_MOB` tem 64 posições de `Carry`, então expansão provavelmente é
convenção de servidor sobre o mesmo array, não campo novo. Nada de código hoje aceita slot > 63.
