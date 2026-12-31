# Fase 5 — `SkillMaster` e regra da SOUL

> Pergunta: "como o servidor valida e cobra o aprendizado de skill pelo `ApplyBonus` tipo 2 e como bloqueia a skill `Limite_da_Alma` (102) fora do Mortal?"
> Público: desenvolvimento e QA do `wyd-server` e do `wyd-db`
> Dono: equipe do `wyd-server` (regra pura em `dominio/skill_master.rs`; handler em `adaptador/entrada/cpsock/selecao/bonus.rs`); o catálogo de skills é de `content.skill_catalog` (`wyd-db`)
> Base: `08584c4f:Source/Code/TMSrv/_MSG_ApplyBonus.cpp` (tipo 2); `08584c4f:Source/Code/Basedef.h:2143–2152`; `08584c4f:Source/Code/Basedef.cpp` (`BASE_GetBonusSkillPoint`, `SOUL_*` 282–304); `crates/wyd-protocol/src/payload/inventario.rs` (`ApplyBonus`); `content.skill_catalog` (linhas 96–102 e 241, `V`); `planejamento-0.1.0/wyd/classes.md` §3; `planejamento-0.1.0/wyd-db/docs/planos/perfil-dos-personagens-admin.md` §3 e D-P2; `planejamento-0.1.0/wyd-server/lacunas.md` §47
> Revisado em: 2026-12-31

**Estado:** aceito (2026-12-31), Fase 5. Depende das Fases 1 (skills/pontos), 2 (score) e 3 (handler
`ApplyBonus`); não altera seed.

## 1. Objetivo e escopo

Implementar o ramo **tipo 2** de `_MSG_ApplyBonus` — o **Skillmaster** da classe — e a regra da
**SOUL**: a skill `Limite_da_Alma` (índice 102) só pode ser aprendida por **Mortal**; qualquer
pedido em **Arch** é recusado antes de gastar ponto, ouro ou tempo.

| Dentro | Fora, e por quê |
|---|---|
| Aprender skill de classe pelo `Detail` 5000..5095, com classe, ponto de skill, pré-requisitos, ouro e máscara de aprendizado | Skills 9ª/10ª/11ª/12ª e NPCs 9thMaster/Jazeg: regras de topo, `H` |
| Regra do 8º/16º/24º slot: custa 50.000.000 de ouro, exige os 7 anteriores e só permite um 8º por bloco | Aquisição das skills Sephira por livro/quest/drop: o caminho de origem é `H`; a regra da SOUL é exposta como gate reutilizável |
| Gate `pode_aprender(personagem, skill)`: `Limite_da_Alma` (102) só Mortal; Arch recusa; demais linhagens/skills seguem o catálogo | Reconfigurar pontos de status (30 safiras) e respec de linhagem: outro sistema |
| Persistência atômica de `learned_skill_mask`, `skill_bonus`, `coin` (quando cobrado) e score recalculado | `ClassMaster` diferente de Mortal/Arch (Celestial/Subcelestial): `H` até o modelo de tier |

## 2. Evidências (`V`)

- `MSG_ApplyBonus` (`Basedef.h:2143`): `BonusType` 0 = ScoreBonus, 1 = Special, **2 = Skill**;
  `Detail` para tipo 2 é `5000..5095`; `TargetID` é `u16` (`ApplyBonus` já decodifica os três
  campos em `crates/wyd-protocol/src/payload/inventario.rs`).
- `_MSG_ApplyBonus.cpp` tipo 2:
  - `Skillclass = (Detail − 5000) / 24`; `skillpos = (Detail − 5000) % 24`; exige
    `Detail >= 5000 && Detail <= 5095`;
  - `Skillbonus = g_pSpell[skillpos + 24 × skillclass].SkillPoint`; exige `Skillbonus <=
    myskillbonus` (o `myskillbonus` é o `SkillBonus` atual; em Celestial vira 1500);
  - classe do personagem precisa ser `skillclass`;
  - `skillpos` 7, 15 ou 23 (8ª/16ª/24ª): só pode haver **um** bit entre 7/15/23 ligado; exige os 7
    bits anteriores daquele bloco ligados; custa **50.000.000** de moeda (`Coin`); sem moeda,
    recusa;
  - se já aprendida, recusa; exige `CurrentScore.Level >= g_pItemList[Detail].ReqLvl` e
    `Special[1] >= ReqInt`, `Special[2] >= ReqDex`, `Special[3] >= ReqCon`;
  - sucesso: `Coin -= 50.000.000` no 8º/16º/24º, `LearnedSkill |= 1 << skillpos`,
    `SkillBonus -= Skillbonus`, recalcula score, envia `UpdateScore` + `UpdateEtc`;
  - recusas: mensagens específicas (`Not_Enough_Skill_Point`, `Cant_Learn_Other_Class_Skill`,
    `Already_Learned_It`, `Need_More_Level_To_Learn`, `Need_More_Mastery_To_Learn`,
    `Only_OneSkillLearn`, `Befor_LearnSkill`, custo em ouro); não gastam ponto.
- Catálogo (`V`, `content.skill_catalog`, consultado em 2026-12-31): `skill_point` existe;
  `Limite_da_Alma` é índice **102** (`class_slug` nulo, `lineage_slug` nulo, `skill_point = 0`);
  as outras Sephira do seed são 97 (0), 98 (36), 99 (35), 100 (40), 101 (39) e 241 (350).
  O catálogo **não** tem `req_level`/`req_int`/`req_dex`/`req_con` — na referência esses valores vêm
  de `g_pItemList[Detail]` (`ItemList.bin`, slots 5000..5095), ausente do banco (`H`; ver §4).
- Decisão do dono (`perfil-dos-personagens-admin.md` D-P2, `V`): as skills Sephira são o único
  conjunto aprendido na seed; `Limite_da_Alma` só Mortal; o servidor bloqueia aprendizado em Arch;
  as demais linhagens ficam limpas.
- Estado atual (`V`): `PersonagemResumo` carrega `learned_skill_mask`, `skill_bonus`, `coin`,
  `magic`; `SkillCatalogoBanco`/`SessaoPersistida::definir_habilidades` já entrega o catálogo de
  habilidades de combate ao servidor; `crates/wyd-core/src/dominio/habilidade/mod.rs` tem
  `aprender` para o domínio de skill, mas **não** há handler de `ApplyBonus` (§3 da Fase 3) nem
  leitura de `req_*` do `ItemList`.

## 3. Regras da SOUL e do Skillmaster (`P`)

- Regra pura `crates/wyd-server/src/dominio/skill_master.rs`:
  - `pode_aprender(personagem, skill) -> Result<(), RecusaSkill>`: aplica classe/linhagem,
    pré-requisitos do catálogo, já aprendida, ponto de skill, 8º/16º/24º (7 bits anteriores, único
    bit 7/15/23, 50.000.000 de ouro) e pré-requisitos de nível/especiais;
  - **SOUL**: `skill_index == 102` (`Limite_da_Alma`) só passa se `tier == Mortal`; em `Arch` (e
    demais tiers) devolve `RecusaSkill::SoulSomenteMortal`, antes de qualquer cobrança; o gate é
    chamado por qualquer caminho de aprendizado (Skillmaster, livro/quest futuro, GM com registro);
  - `aplicar_aprendizado(personagem, skill, detail)` devolve a mutação tipada:
    `learned_skill_mask |= 1 << skillpos`, `skill_bonus -= skill_point`, `coin -= 50_000_000` se
    `skillpos` 7/15/23; recalcula score (Fase 2) e devolve `UpdateScore`/`UpdateEtc`;
  - as recusas são tipadas e não mutam nada; os textos de `SendClientMessage` ficam `H` (sem
    inventar texto; log com motivo).
- Handler: o mesmo `selecao/bonus.rs` da Fase 3 recebe `bonus_type == 2` e chama
  `skill_master::pode_aprender`/`aplicar_aprendizado`; `TargetID` inválido/alvo fora do jogador é
  recusado conforme a referência (`MAX_USER <= TargetID < MAX_MOB` no C++; `H` o mapeamento exato
  de `TargetID` no fio 7662).
- **Dado de pré-requisitos (`H`/`P`)**: como `content.skill_catalog` não tem `req_level/req_int/
  req_dex/req_con`, a implementação lê esses valores do `ItemList.bin`/tabela estática por
  `Detail` (mesma lacuna de `EF_VOLATILE` da Fase 4) ou de uma fonte de conteúdo explicitamente
  aprovada; se o dado faltar, a regra **recusa** (fail-closed), não assume zero. O plano não cria
  coluna silenciosa; se a fonte virar tabela do `wyd-db`, a migration é planejada e aceita antes.
- Persistência: nova operação em `RepositorioSessao`/`SessaoPostgres` (ex.: `salvar_skill`) grava
  numa transação `game.character.learned_skill_mask`, `skill_bonus`, `coin`, `character_scores`
  correntes e `game.character_skill` (linha da skill com maestria 300 quando aplicável); valida
  `version`/lock como as demais mutações; `CommitUncertain` devolve `Erro::Persistencia`.

## 4. Critérios de teste

| Nível | Teste | Critério |
|---|---|---|
| Unitário | Classe errada / `Detail` fora de 5000..5095 / skill já aprendida | `RecusaSkill` tipada; nenhum ponto, ouro ou máscara muda |
| Unitário | Ponto insuficiente | `skill_point > skill_bonus` recusa; `skill_point == skill_bonus` aceita e zera o saldo |
| Unitário | 8º/16º/24º slot | `skillpos` 7/15/23 exige os 7 bits anteriores; recusa se já existe outro 7/15/23; exige 50.000.000 de ouro; sem ouro recusa sem aprender |
| Unitário | Pré-requisitos | Nível e `Special[1..3]` abaixo do mínimo recusam; valores lidos da fonte estática; ausência de dado recusa (fail-closed) |
| Unitário | **SOUL** | `skill_index 102` em Mortal com pré-requisitos passa; em Arch devolve `SoulSomenteMortal` mesmo com `skill_bonus` e ouro suficientes; skill 102 nunca entra na máscara de Arch |
| Unitário | Demais Sephira | 97/98/99/100/101/241 não são bloqueadas pelo gate da SOUL; o gate não altera `lineage` |
| Loopback CPSock | Tipo 2 sucesso | `ApplyBonus` com `Detail` válido devolve `UpdateScore` + `UpdateEtc`, `learned_skill_mask` ganha o bit e `skill_bonus` diminui; ouro só cai em 8º/16º/24º |
| Loopback CPSock | Tipo 2 SOUL em Arch | Nenhum `UpdateScore`; sessão segue atendendo; log de recusa `motivo=soul_somente_mortal` |
| Sistema PostgreSQL (`--features pg`) | Persistência atômica | `learned_skill_mask`, `skill_bonus`, `coin` e `character_skill` lidos do banco batem após sucesso; falha forçada não altera linhas |

Critério de saída: unitários, loopbacks e sistema PostgreSQL verdes; `cargo test -p wyd-server --lib`
e `cargo check --all-targets --all-features` verdes. A UI do Skillmaster no cliente 7662 e o texto
das recusas ficam `H` até captura.

## 5. Fora do escopo

- 9ª, 10ª, 11ª e 12ª skills, NPCs de topo e reset de linhagem.
- Origem das skills Sephira (livro/quest/drop) e recompensas de missão.
- `ClassMaster` Celestial/Subcelestial (`myskillbonus = 1500`) e respec por 30 safiras.
