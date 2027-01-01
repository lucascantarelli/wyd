# Fase 3.1 — Bônus de nível do Mortal (score, especial, skill e AC)

> Pergunta: "quais pontos e atributos o servidor concede ao subir de nível no abate Mortal e como persistilos na mesma transação?"
> Público: desenvolvimento e QA do `wyd-server`
> Dono: equipe do `wyd-server` (regra pura em `dominio/nivel.rs`; persistência em `commit/recompensa.rs`)
> Base: `08584c4f:Source/Code/TMSrv/CMob.cpp:1069-1152`; `08584c4f:Source/Code/Basedef.cpp:898-980`; `08584c4f:tmserver/internal/handler/mobkilled.go:381-433`; `crates/wyd-server/src/adaptador/entrada/cpsock/visibilidade/mobs.rs`; `crates/wyd-core/src/modelo/recompensa.rs`; `planejamento-0.1.0/wyd-db/docs/planos/perfil-dos-personagens-admin.md` §1
> Revisado em: 2026-12-31

**Estado:** aceito (2026-12-31). Decisões do dono: `tier` no resumo e só Mortal recebe bônus; Arch/Celestial ficam `H`; escopo nos quatro bônus e AC, sem cura cheia/status; `skill_bonus` +3/+4 por nível como no C++.

## 1. Objetivo e escopo

Conceder, em cada nível ganho por abate de um personagem **Mortal**, os bônus de
`CMob::CheckGetLevel`: `score_bonus` recalculado por `BASE_GetBonusScorePoint`, `special_bonus += 2`,
`skill_bonus += 3` (ou `+4` a partir do nível 0-based 200) e `base_ac`/`current_ac` += 1, persistindo
tudo na mesma transação de `SaveCharacterReward`.

| Dentro | Fora, e por quê |
|---|---|
| `Tier` em `PersonagemResumo` lido de `game.character.tier`; só `Mortal` recebe bônus | Arch/Celestial/God/Subcelestial/God2/Nightmare: `H` até o modelo de tier completo |
| Fórmula `BASE_GetBonusScorePoint` Mortal com nível 0-based e atributos-base | `BASE_GetBonusSkillPoint` derivado das skills aprendidas: entregue no plano `skill-bonus-derivado.md`; `skill_bonus` desta fatia é incremento de nível como no C++ |
| `special_bonus += 2` por nível e `skill_bonus += 3/+4` por nível | Cura cheia e atualização de `character_status.hp/mp/hp_max/mp_max`: fora desta fatia (`H`); MaxHp/MaxMp continuam derivados do nível pela Fase 2 |
| `base_ac` e `current_ac` += níveis ganhos | Reconfiguração de AC por NPC/item e bônus de Arch (`+8`/370) continuam fora |
| `BonusDeNivel` opcional em `CharacterRewardSave` e transação com CAS | Cliente 7662 real: `H` até captura |

## 2. Evidências (`V`)

- `CMob.cpp:1069-1152` (`08584c4f`): `CheckGetLevel` sobe `BaseScore.Level`, soma `g_pIncrementHp/Mp`,
  e em Mortal/Arch incrementa `SkillBonus += 3` (ou `+4` com nível 0-based `>= 200`),
  `SpecialBonus += 2`, recalcula `ScoreBonus` por `BASE_GetBonusScorePoint` e faz `BaseScore.Ac++`;
  o `Level` da referência é 0-based (o banco guarda 1-based).
- `Basedef.cpp:898-980`: para Mortal, `leveluse = lvl*5 + (lvl-254)*5 + (lvl-299)*10 -
  (lvl-354)*8` (com `lvl` 0-based) e `ScoreBonus = leveluse - totaluse`, onde `totaluse` é a soma dos
  atributos-base acima de `BaseSIDCHM[class]`; a seed de nível 400 dá `3360` (`V`, `perfil-dos-personagens-admin.md` §1).
- `mobkilled.go:381-433`: `applyLevelUps` incrementa `BaseAC++`, `SkillBonus`/`SpecialBonus` por nível
  Mortal/Arch, recalcula `ScoreBonus` e envia `UpdateScore`/`UpdateEtc`; o teste
  `mobkilled_test.go:100-171` fixa `ScoreBonus = nível_db × 5` no nível 2 quando nada foi gasto e a
  subtração dos pontos alocados.
- Estado atual (`V`): `PersonagemResumo` não tem `tier`; `game.character.tier` existe com
  `CHECK` (`mortal`, `god`, `arch`, `subcelestial`, `god2`, `nightmare`); `conceder_com_exp` só
  atualiza `level`, `exp`, `coin` e `level` dos scores; `CharacterRewardSave` só carrega EXP, nível,
  moeda, itens, equipe e chaos; `commit/recompensa.rs` grava `game.character.level/exp/coin` e não
  atualiza `score_bonus`, `special_bonus`, `skill_bonus`, `base_ac` ou `current_ac`.

## 3. Desenho proposto (`P`)

- **Core (`crates/wyd-core/src/modelo/`)**: `Tier::{Mortal, Arch, Outro}` em
  `modelo/personagem.rs` (parse por texto; `Default = Mortal` para fixtures antigas) e
  `PersonagemResumo.tier`; `BonusDeNivel` em `modelo/recompensa.rs` com pares
  expected/after de `score_bonus`, `special_bonus`, `skill_bonus`, `base_ac` e `current_ac`.
  `CharacterRewardSave.bonus_de_nivel: Option<BonusDeNivel>`; `recompensa_valida` exige o bloco
  apenas com nível subindo, valores não negativos e after >= expected.
- **Regra pura (`crates/wyd-server/src/dominio/nivel.rs`)**: recebe o resumo antes do ganho e o
  `level_after`; para `Tier::Mortal` e `level_after > antes.level` calcula os valores finais usando
  `BaseSIDCHM` da classe (tabela única em `dominio/score.rs`, sem duplicar), o teto de 400 e os
  atributos-base (nunca o corrente com equipamento). Devolve `PlanoDeNivel { depois, bonus }` com o
  resumo atualizado e o `BonusDeNivel`; outros tiers ou sem subida devolvem `None` (`H`).
- **Abate (`visibilidade/mobs.rs`)**: `conceder_com_exp` aplica o plano de nível quando há subida,
  preserva EXP/moeda/itens e devolve `bonus_de_nivel` em `CharacterRewardSave`; `acumular` combina
  expected do primeiro com after do último em vários abates no mesmo pacote. Respostas existentes
  (`UpdateScore`, `Motion`, `CreateMob`, `UpdateEtc`) continuam; `UpdateEtc` passa a mostrar os
  pontos novos.
- **Persistência (`commit/recompensa.rs` e `personagem/recompensa.rs`)**: na mesma transação já
  travada, atualiza `game.character.score_bonus/special_bonus/skill_bonus` com CAS dos valores
  esperados e `game.character_scores.base_ac/current_ac` com CAS dos esperados; divergência devolve
  `VersionConflict` e faz rollback. Sem migration; schema e respostas não mudam.
- **Dublê de teste (`testes_visibilidade/repo/recarga.rs`)**: `aplicar_recompensa` atualiza os campos
  do bônus e recalcula o score, como a persistência real.

## 4. Critérios de teste

| Nível | Teste | Critério |
|---|---|---|
| Unitário (`dominio/nivel`) | Mortal nível 1→2 e 1→6 | `ScoreBonus = 5`/`25`, `SpecialBonus +2` por nível, `SkillBonus +3` por nível, AC +1 por nível |
| Unitário (`dominio/nivel`) | Fronteiras de nível | nível 200→201 usa `+4` de skill; nível 400 pela fórmula mortal dá `ScoreBonus = 3360`; atributos gastos reduzem o score livre |
| Unitário (`dominio/nivel`) | Tier não Mortal / sem subida / classe inválida | Devolve `None` sem mutar o resumo |
| Loopback CPSock (`combate_morte::levelup`) | Abate com level-up | `UpdateEtc` traz os saldos novos e `UpdateScore` traz o AC novo; dublê persiste `bonus_de_nivel` |
| Sistema PostgreSQL (`--features pg`) | Persistência atômica | Após sucesso, `game.character` e `game.character_scores` batem com os bônus; CAS divergente não altera linhas |

Critério de saída: unitários, loopback e PostgreSQL verdes; `cargo test -p wyd-server --lib`,
contrato e `pre-commit run --all-files` verdes; documentação dona atualizada.

## 5. Fora do escopo

- Fórmula Arch/Celestial, `MortalLevel` do Arch, `+3×400` Celestial e `ClassMaster`.
- Cura cheia HP/MP e persistência de `character_status` no level-up.
- `PilulaOrc` persistida, `Tier::Outro`/`ClassMaster` na derivação de `skill_bonus` (`H`).

## 6. Execução (2026-12-31, `V`/`H`/`P`)

- **Entregue (`V`):** `Tier::{Mortal, Arch, Outro}` e `PersonagemResumo.tier` em
  `crates/wyd-core/src/modelo/personagem.rs`; leitura de `c.tier` em
  `crates/wyd-db/src/adaptador/postgres/personagem/lista.rs`; `BonusDeNivel` e
  `CharacterRewardSave.bonus_de_nivel` em `crates/wyd-core/src/modelo/recompensa.rs`; validação em
  `crates/wyd-core/src/aplicacao/recompensa.rs`; regra pura em
  `crates/wyd-server/src/dominio/nivel.rs` com tabela única de atributos-base em
  `dominio/score.rs`; aplicação no abate e combinação em `visibilidade/mobs.rs`; persistência
  atômica em `commit/recompensa.rs` e `personagem/recompensa.rs`; dublê em
  `testes_visibilidade/repo/recarga.rs`.
- **Regra Mortal (`V`):** `ScoreBonus` usa `lvl = level_db - 1` e os atributos-base (sem
  equipamento), com `leveluse = lvl*5 + max(0, lvl-254)*5 + max(0, lvl-299)*10 -
  max(0, lvl-354)*8` menos os pontos gastos e piso em zero; `SpecialBonus += 2` por nível;
  `SkillBonus += 3` por nível até o nível DB 200 e `+4` a partir do DB 201 (equivale ao nível
  0-based 200 do C++); `base_ac` e `current_ac` += níveis ganhos. Nível 400 sem gasto reproduz
  `ScoreBonus = 3360` e `SkillBonus = 1397`; a seed de `skill_bonus = 897` permanece compatível
  após 500 pontos gastos.
- **Persistência (`V`):** `character_bonus_update` faz CAS em
  `game.character.score_bonus/special_bonus/skill_bonus` e
  `game.character_scores.base_ac/current_ac`; divergência devolve `VersionConflict` e faz rollback
  antes de `character_reward_update`. Sem migration; schema e rotas inalterados. Arch, os demais
  tiers, cura cheia e persistência de `character_status` no level-up continuam `H`; o cliente
  7662 real continua `H`.
- **Testes (`V`):** 5 unitários em `dominio/nivel/testes.rs` (níveis 1→2, 1→6, fronteiras
  199→200→201, fórmula de nível 400, pontos gastos/equipamento, tier não Mortal/sem subida/classe
  inválida); loopback `combate_morte::levelup` afirma `UpdateEtc` (25/10/15), `UpdateScore.ac = 5` e
  `bonus_de_nivel` no save (3/3 com `premio_nivel`); `tests/sistema/bonus_nivel_pg.rs` prova bônus
  e AC persistidos e rollback por CAS divergente contra PostgreSQL 17 real (1/1); contrato 21/21
  verde; `pre-commit run --all-files` com os 12 hooks `Passed`. `cargo fmt --all` sem pendências.
- **Derivação (`V`):** a pendência `BASE_GetBonusSkillPoint` foi entregue no plano
  `skill-bonus-derivado.md` e na §54 de `lacunas.md`: `dominio/skill_bonus.rs` deriva por nível
  e custo de `game.character_skill` + `content.skill_catalog.skill_point`, aplicada e sincronizada
  na leitura do `SessaoPostgres` (`sincronizar_skill_bonus` condicional ao valor lido), para o CAS
  de level-up ver o mesmo valor no resumo e no banco; `skill_bonus_pg` 3/3 (inclui nível 10 -> 11
  com valor antigo e catálogo ausente); `PilulaOrc` e `Tier::Outro`/`ClassMaster` seguem `H`.
