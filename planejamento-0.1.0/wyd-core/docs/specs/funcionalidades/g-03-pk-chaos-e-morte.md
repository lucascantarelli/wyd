# G-03 — PK, chaos e penalidade de morte

> Pergunta: "quem pode matar quem, o que o chaos muda e o que se perde ao morrer?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-core` (regra) + `wyd-client` (captura dos valores)
> Base: `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-08`); `planejamento-0.1.0/checklist-aceite-donos.md` §3
> Revisado em: 2026-12-28

**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LCORE-08`); implementação
iniciada em 2026-12-28 conforme a referência OpenWYD, com os valores no cliente 7662 ainda `H` até
a captura (ver §7).

## 1. Escopo decidido

> **Regra vigente na referência (2026-12-28, `V` referência; `H` 7662):** o build de referência mantém
> `PKDrop` desligado — a morte não tem chance de drop de item da mochila (`Carry`). O único item
> tratado na morte é 753/1726 em `Equip[13]`, com carga em `EF_SANC`/`refine`, que cai um ponto por
> morte e é limpo ao zerar (detalhes e provas em §7). As frases desta seção e das RFs abaixo
> registram o escopo de 2026-12-06; onde citam drop por faixa, valem só como proposta não
> implementada.

A flag de PK é ativada manualmente (`/pk`) e desativa após tempo sem matar; há três faixas de chaos
(baixo, médio, alto) com efeito em drop e respawn; a morte tira um percentual de EXP e pode dropar
item; o chaos sobe automaticamente ao matar jogador de nível muito menor; o alvo é escolhido pelo
jogador em PK.

## 2. Requisitos

### RF-PVP-001 — Flag de PK manual
- **Entrada:** comando `/pk` e mortes de jogador.
- **Saída:** personagem em estado PK ou fora dele.
- **Aceitação:** ativar é decisão do jogador; a flag desativa após o tempo sem morte definido no
  conteúdo; o estado persiste enquanto durar.

### RF-PVP-002 — Três faixas de chaos
- **Entrada:** mortes de jogador e disparidade de nível.
- **Saída:** faixa baixa, média ou alta.
- **Aceitação:** a faixa só muda por evento de PK; cada faixa altera drop e tempo de respawn conforme
  a tabela do conteúdo (na referência não há drop de item nem tabela por faixa; ver §1 e §7).

### RF-PVP-003 — Penalidade de morte
- **Entrada:** morte do personagem.
- **Saída:** EXP reduzida e possível perda de item.
- **Aceitação:** o percentual de EXP vem do conteúdo; não há drop de item da mochila (`PKDrop`
  desligado; o item de morte 753/1726 em `Equip[13]` perde carga — §7); personagem não perde nível
  por essa regra.

### RF-PVP-004 — Chaos automático por disparidade
- **Entrada:** morte de jogador com nível muito menor.
- **Saída:** chaos elevado ao agressor.
- **Aceitação:** a disparidade que dispara o automático vem do conteúdo; o alvo do PK é sempre
  escolhido pelo jogador, nunca pelo servidor.

### RNF-PVP-001 — Valor `H` até captura
- **Critério:** nenhum número de percentual, tempo ou chance é fixado em código antes da captura;
  enquanto isso, a fonte é a tabela de conteúdo, com o valor marcado `H`.

## 3. Dados

A faixa de chaos e a flag de PK são estado do personagem e persistem. A tabela de conteúdo guardaria o
tempo de flag, os percentuais de EXP e as chances de drop por faixa; na referência não existe essa
tabela (`PKDrop` desligado, §7).

## 4. Fio e payloads

O estado de PK e a faixa de chaos precisam chegar ao cliente; os opcodes de referência ficam `H` até a
captura. O servidor decide a punição e o cliente só apresenta o resultado.

## 5. Pendente de captura (`H`)

- Percentual de EXP perdido por morte.
- Tempo de flag sem matar.
- Faixas de disparidade de nível e chance de drop por faixa (na referência a chance de drop não
existe: `PKDrop` desligado, §7).

## 6. Evidência

- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-08`)
  e em `planejamento-0.1.0/checklist-aceite-donos.md` §3.
- Prova futura: teste de flag expirando, de faixa subindo por disparidade e de penalidade por faixa.

## 7. Implementação pela referência (2026-12-28, `V` referência; `H` 7662)

O dono orientou seguir a referência OpenWYD sem inventar valores. O legado/Go de referência
(`MobKilled.cpp`, `death_exp.go`, `pvpkilled.go`, `player_death.go`, `Basedef.h:89`,
`_MSG_Restart.cpp`) não implementa as três faixas, o percentual de EXP nem o drop de item desta
spec: `PKDrop` está desligado; a perda de EXP é por nível (`alpha`/divisor, tetos 150.000/30.000,
`×3` para `10 < PKPoint <= 25`, `×5` nos demais, `/6` no PvP de campo), Mortal `level < 35` legado
(`level <= 35` no banco 1-based) é protegido, PvP em cidade/arena não perde EXP e `PKPoint` é `1..=150`
com neutro 75 (`character_chaos.cp + 75`). O servidor passou a carregar `cp` no resumo, aplicar
essas fórmulas no `Restart` (momento atual do fluxo; a referência desconta no evento de morte).
`save_de_penalidade` persiste a EXP preservando nível e moeda (`PKDrop` está desligado, nenhum item de
`Carry` muda na morte e `items` sai vazio) e o item de morte 753/1726, que é `Equip[13]` (carga de
`EF_SANC` em `refine`, `MobKilled.cpp:3483-3499`), não `Carry`: `dominio::renascimento::item_de_morte::{mudanca_do_item_de_morte, aplicar_item_de_morte}`
decrementa a carga na morte, limpa o slot ao zerar e a mudança vai em `CharacterRewardSave.equip`
(`EquipItemChange`), gravada na mesma transação do respawn em `game.character_item` slot 13 e
aplicada ao resumo em cena. Testes puros
`item_de_morte_753_1726_em_equip_13_decrementa_e_limpa_ao_zerar` e
`save_de_penalidade_persiste_item_de_morte_mesmo_sem_perda_de_exp` e loopbacks
`restart::item_morte::{restart_decrementa_carga_do_item_de_morte_753_em_equip_13_e_persiste, restart_limpa_item_de_morte_1726_ao_zerar_carga_e_persiste}`
cobrem decremento, limpeza, persistência e relogin (`EF_SANC` 43 no fio); o `SendItem` imediato ao
cliente e a captura 7662 seguem `H`. O teste
`restart_carrega_cp_do_character_chaos_no_postgres_real_e_aplica_penalidade` (feature `pg`) prova
em PostgreSQL real que o `LEFT JOIN` preserva personagem sem linha (`cp` 0, `PKPoint` 75), que
`cp = -55` chega ao `MobName[12]` como 20 e que a penalidade de nível 36 no campo leva 200.000 →
199.603.

O **respawn automático de 180 s** é regra de produto do dono (2026-12-28), não valor da referência
nem do cliente 7662: o build de referência só tem `Restart` C2S (`_MSG_Restart`).
`dominio::renascimento::{RESPAWN_AUTOMATICO_SEGUNDOS, respawn_automatico_vencido}` fixa o prazo
explícito de 180 s após a morte, igual para todos os personagens, sem prazo por faixa. `Morto`
guarda `morto_em`, `CentralDeCena` usa `RelogioDeParede` injetável e uma varredura de 100 ms chama
`processar_respawn_automatico`, que chama `restart::renascer_automatico`, reutilizando persistência,
spawn da última cidade e pacotes do `Restart` manual. O loopback determinístico desliga a varredura
automática, usa relógio fixo e chama a varredura manualmente: aos 179 s não há quadro e aos 180 s
sai o respawn completo. O timeout ocioso do CPSock não desconecta o morto: quando `ler_frame`
devolve `TimeoutIdle` e `CentralDeCena::esta_morto` é verdadeiro, `selecao::manter` renova a
ociosidade (`ConexaoDeRede::renovar_ociosidade`) e continua o loop, sem mudar o prazo das sessões
vivas; o loopback determinístico `restart::timeout` prova a renovação, a ausência de EOF, o respawn
e o fechamento da sessão viva depois. O loopback
`restart::automatico::morto_sobrevive_ao_timeout_ocioso_e_renasce_sozinho_aos_180_segundos` combina
o perfil curto de 300 ms com o relógio fixo: prova a renovação, a ausência de EOF, 179 s sem quadro
e o respawn automático aos 180 s sem `Restart` manual. O watchdog e o `Restart` manual disputam o corpo pelo marcador
`renascendo` (`retirar_morto`), então só um renasce e o perdedor não envia `Action`; a corrida de HP
entre dois ataques é serializada por `persistir_hp_do_alvo` com releitura do HP da cena. Ambos têm
loopbacks determinísticos em `testes_visibilidade` (`restart::concorrencia` e `combate_concorrencia`).

**Chaos da morte PvP (2026-12-28, `V` referência; `H` 7662):** `dominio::renascimento::chaos`
porta `pvpkilled.go` no ramo padrão disponível no resumo (`SameClan=false`, `Guilty=false`,
`atWar=false`, sem capa): no campo o assassino perde `clamp(3*PKPoint/ -25, -9, 0)` de CP e a
vítima recupera `+1` de `PKPoint` se ainda estiver abaixo de 75; na cidade/arena o assassino perde
`clamp(3*PKPoint/ -20, -9, 0)` e a vítima não recupera. O assassino ganha `CurKill` (até 200) e
`TotKill` (até 32767); o `CurKill` da vítima zera e o `TotKill` dela não muda. `character_chaos`
recebe `cur_kill`/`tot_kill` na migration `0041_character_kill_streaks.sql` (`SCHEMA_VERSION=41`),
`PersonagemResumo` os carrega e `MobName[13]`/`MobName[14..15]` (LE) os enviam em
`CNFCharacterLogin`/`CreateMob`. `CharacterRewardSave` ganhou `chaos: Option<ChaosSave>` (CAS de
CP/streaks gravado na mesma transação por `SaveCharacterReward`); na morte PvP, o chaos do
assassino vai junto da recompensa do ataque e o da vítima é gravado antes do ack de morte. A
penalidade de EXP do `Restart` usa o `cp` anterior à recuperação da vítima. Cobertura: testes puros
`dominio::renascimento::testes` (campo, arena, tetos, recuperação) e loopback
`restart::chaos::morte_pvp_no_campo_persiste_cp_e_streaks_junto_da_morte`; o teste PostgreSQL real
`restart_carrega_cp_do_character_chaos_no_postgres_real_e_aplica_penalidade` cobre a gravação de
CP/streaks (vítima `-55→-54`, `CurKill` 3→0, `TotKill` 9; assassino sem linha `0→-2`, `CurKill` 1,
`TotKill` 1).

**PvP em cidade e Arena_PvP de Armia (2026-12-28, `V` referência/cliente; `H` 7662):** a
referência OpenWYD (`/tmp/w2pp_openwyd`, commit `7404db3`) **não tem bloqueio geral de PvP na
cidade**. `tmserver/internal/world/city.go` define `PvPZone(x,y) = Arena(x,y) >= 0 ||
Village(x,y) >= 0` (retângulo `CityLimit` ou área de guerra de guilda; o comentário registra que a
arena PvP de Armia fica dentro do `CityLimit`). Em `Source/Code/TMSrv/_MSG_Attack.cpp:1345-1410`
("PK - War - Miss"), a recusa `CantKillUser` e o `Guilty` só rodam fora de cidade/guerra
(`arena == MAX_GUILDZONE && village == MAX_GUILDZONE && MapPK == FALSE && isWar == FALSE`); o gate
de atributo `0x40` sob o atacante exige `TargetPK`/`TargetGuilty` (`_MSG_Attack.cpp:405-419`). O
porte Go (`handler/combat.go`, `handler/pvp_zone_test.go`) cobre `armia square` e `armia arena`
com dano permitido, atacante caótico não bloqueado na cidade e bloqueado no campo; `TestPvPZone`
marca `armia pvp arena` em `(2135,2147)` como cidade, `field east of armia` `(2185,2100)` como
fora e a área de guerra de Armia `(220,220)` como `PvPZone`; `MobKilled.cpp:3131-3140` não tira
EXP em cidade/arena. No cliente 7662 (`V`), `client/minimap.dat` traz `2123 2144 2 -30 -15
Arena_PvP`; `client/Env/AttributeMap.dat` (sha256 `7f3248ca…`, `Mesh`/`UI` com o mesmo retângulo)
marca bit `0x40` nas células `x=531..536, y=535..538` (tiles `x=2124..2147, y=2140..2155`), dentro
do `CityLimit` de Armia (`2052..2171 × 2052..2163`, `dominio/cidade.rs`). O ponto `(2135,2147)` tem
`0x40`. `Campo_(Armia)` (`2144,2102`) e `Zona_de_Teleporte(Campo_Armia)` (`2141,2069`) aparecem no
minimapa, mas os atributos nesses pontos são `0x01` e `0x11`, não `0x40`: não há prova de zona PvP
nesse "campo". Conclusão: a **zona de PvP de Armia é a `Arena_PvP` dentro da cidade**, não um campo
fora dela; o bloqueio de PvP na cidade não se confirma na referência. O servidor Rust ainda chama
`regras.pvp_permitido(true)` constante (`crates/wyd-server/src/adaptador/entrada/cpsock/acoes.rs`),
então libera PvP em qualquer posição; o comportamento do servidor/cliente 7662 para bloqueio de PvP
em cidade (e o gate `0x40` de alvo sem PK/Guilty) segue `H` até captura/decisão, sem alteração de
código nesta rodada.

Permanecem `H`/pendentes: captura 7662 dos valores/layout (inclusive do `SendItem` do item de
morte), gatilho real no cliente 7662, flag `/pk`, disparidade de nível, `SameClan` real, `Guilty`,
guerra e capa 548/549 ×3.
As três faixas de chaos da RF-PVP-002 (limiares e efeito em drop/tempo) não estão implementadas
porque a referência não as implementa; o respawn automático não depende delas. Detalhes e testes em
`planejamento-0.1.0/wyd-server/lacunas.md` (2026-12-28).

**Familiar Nyerds (769) no golpe mortal (2026-12-28, `V` unidade/loopback; `H` 7662):** o Nyerds
salva a vítima da morte: consome uma carga de `Equip[13]` (`EF_SANC`/`refine`), restaura
`HP=MaxHp`/`req_hp=MaxHp`, mantém a vítima em cena e persiste a mudança de equipamento; não há
`RemoveMob::DEATH`. Detalhes e testes em `planejamento-0.1.0/wyd-server/lacunas.md` §47 e
`g-14-fadas-e-familiares.md` §7.
