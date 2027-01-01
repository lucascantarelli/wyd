# Fase 5 — `SkillMaster` e regra da SOUL

> Pergunta: "como o servidor valida e cobra o aprendizado de skill pelo `ApplyBonus` tipo 2 e como bloqueia a skill `Limite_da_Alma` (102) fora do Mortal?"
> Público: desenvolvimento e QA do `wyd-server` e do `wyd-db`
> Dono: equipe do `wyd-server` (regra pura em `dominio/skill_master.rs`; handler em `adaptador/entrada/cpsock/selecao/bonus_skill.rs`, delegado por `bonus.rs`); o catálogo de skills é de `content.skill_catalog` e os requisitos de `content.item_catalog` (`wyd-db`)
> Base: `08584c4f:Source/Code/TMSrv/_MSG_ApplyBonus.cpp` (tipo 2); `08584c4f:Source/Code/Basedef.h:2143–2152`; `08584c4f:Source/Code/Basedef.cpp` (`BASE_GetBonusSkillPoint`, `SOUL_*` 282–304); `crates/wyd-protocol/src/payload/inventario.rs` (`ApplyBonus`); `content.skill_catalog` (linhas 96–102 e 241, `V`); `planejamento-0.1.0/wyd/classes.md` §3; `planejamento-0.1.0/wyd-db/docs/planos/perfil-dos-personagens-admin.md` §3 e D-P2; `planejamento-0.1.0/wyd-server/lacunas.md` §47
> Revisado em: 2026-12-31

**Estado:** regra, handler e persistência aceitos e entregues (2026-12-31), Fase 5. Depende das
Fases 1 (skills/pontos), 2 (score) e 3 (handler `ApplyBonus`); não altera schema (a limpeza de
Skillmasters duplicados no seed está em §4.1). Os textos legados de recusa foram entregues no
servidor e observados no cliente 7662 na captura real de 2026-12-31 (§4.1); a origem das Sephira e
`ClassMaster` seguem `H`.

**Decisão do dono (2026-12-31):** a fonte fail-closed dos requisitos de skill é
`content.item_catalog`, linhas 5000–5095, lendo `req_level`/`req_str`/`req_int`/`req_dex`/`req_con`
do item `Detail` na operação; `content.skill_catalog` fornece `skill_index`, `skill_point` e
`enabled`. Linha ausente, desabilitada ou requisito inválido é recusada, sem migration. O item
5102 (`Limite_da_Alma`) fica fora de 5000–5095: a SOUL permanece um gate reutilizável por
`skill_index` 102, também exercitado com `Detail` 5102 para o Arch.

## 1. Objetivo e escopo

Implementar o ramo **tipo 2** de `_MSG_ApplyBonus` — o **Skillmaster** da classe — e a regra da
**SOUL**: a skill `Limite_da_Alma` (índice 102) só pode ser aprendida por **Mortal**; qualquer
pedido em **Arch** é recusado antes de gastar ponto, ouro ou tempo.

| Dentro | Fora, e por quê |
|---|---|
| Aprender skill de classe pelo `Detail` 5000..5095, com classe, ponto de skill, pré-requisitos, ouro e máscara de aprendizado | Skills 9ª/10ª/11ª/12ª e NPCs 9thMaster/Jazeg: regras de topo, `H` |
| Regra do 8º/16º/24º slot: custa 50.000.000 de ouro, exige os 7 anteriores e só permite um bit entre 7/15/23 | Aquisição das skills Sephira por livro/quest/drop: o caminho de origem é `H`; a regra da SOUL é exposta como gate reutilizável |
| Gate `gate_soul(personagem, skill_index)` chamado por `pode_aprender`: `Limite_da_Alma` (102) só Mortal; Arch recusa; demais skills seguem o catálogo | Reconfigurar pontos de status (30 safiras) e respec de linhagem: outro sistema |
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
- Estado anterior à entrega (`V`): `PersonagemResumo` já carregava `learned_skill_mask`,
  `skill_bonus`, `coin`, `magic`; `SkillCatalogoBanco`/`SessaoPersistida::definir_habilidades` já
  entregava o catálogo de habilidades de combate; `crates/wyd-core/src/dominio/habilidade/mod.rs`
  tinha `aprender` para o domínio de skill. Esta entrega adicionou o handler
  `selecao/bonus_skill.rs` e a leitura de `req_*` via `content.item_catalog`.

## 3. Regras da SOUL e do Skillmaster (`V`)

- Regra pura `crates/wyd-server/src/dominio/skill_master.rs`:
  - `pode_aprender(personagem, detail, dados: Option<&DadosDeSkillMaster>) -> Result<(), RecusaSkill>`:
    aplica classe (`skill_index / 24`), pré-requisitos do catálogo, já aprendida, ponto de skill,
    8º/16º/24º (7 bits anteriores, único bit 7/15/23, 50.000.000 de ouro) e pré-requisitos de
    nível/especiais;
  - **SOUL**: `skill_index == 102` (`Limite_da_Alma`) só passa se `tier == Mortal`; em `Arch` (e
    demais tiers) devolve `RecusaSkill::SoulSomenteMortal`, antes de qualquer cobrança; o gate é
    chamado por qualquer caminho de aprendizado (Skillmaster, livro/quest futuro, GM com registro);
  - `aplicar_aprendizado(personagem, detail, dados: Option<&DadosDeSkillMaster>)` valida uma vez
    por `pode_aprender` e devolve a mutação tipada: `learned_skill_mask |= 1 << skillpos`,
    `skill_bonus -= skill_point`, `coin -= 50_000_000` se `skillpos` 7/15/23; recalcula score
    (Fase 2) e devolve `UpdateScore`/`UpdateEtc`;
  - as recusas são tipadas e não mutam nada; `RecusaSkill::mensagem_cliente()` devolve o texto legado
    exato de `Language.txt` (blob `70668d5d…`) e `_MSG_ApplyBonus.cpp` para classe diferente, já
    aprendida, ponto de skill insuficiente, 8º/16º/24º slot (anteriores e já usado), ouro
    insuficiente, nível e especiais; o typo legado de `SlotEspecialExigeAnteriores` é preservado.
    `None` para fora da faixa, dado ausente/inválido e SOUL (sem texto no legado); `bonus_skill.rs`
    envia `MessagePanel` ID 0 em CP1252 quando há texto e só loga `result=applybonus_recusado` quando
    não há.
- Handler: `selecao/bonus.rs` da Fase 3 delega `bonus_type == 2` a `selecao/bonus_skill.rs`, que
  chama `skill_master::aplicar_aprendizado` uma vez; `TargetID` fora de `MAX_USER..MAX_MOB` é
  ignorado sem resposta, como na referência (`H` o mapeamento exato de `TargetID` no fio 7662).
- **Dado de pré-requisitos (`V`, decisão do dono)**: a operação lê `content.item_catalog` pelo
  `item_index = Detail` (5000..5095, linha habilitada) e `content.skill_catalog` por
  `skill_index = Detail - 5000` (`enabled`, `skill_point`); `req_level`, `req_str`, `req_int`,
  `req_dex` e `req_con` vêm do item. Linha ausente/desabilitada, `skill_index` divergente,
  `skill_point` ou requisito negativo ou fora da faixa são `RecusaSkill::DadoAusente`/
  `DadoInvalido`; nada assume zero. Sem migration.
- Persistência: `RepositorioSessao::{dados_de_skill_master,aplicar_skill}` e `SessaoPostgres`
  gravam numa transação `game.character.learned_skill_mask`, `skill_bonus`, `coin`,
  `character_scores` correntes e `game.character_skill` (upsert com maestria mínima 300); travam
  sessão/personagem com CAS dos campos e `character_touch_version`; `CommitUncertain` devolve
  `Erro::Persistencia`.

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
| Loopback CPSock | Tipo 2 SOUL em Arch | Nenhum `UpdateScore`; sessão segue atendendo; recusa sem resposta e sem gravação; motivo do log coberto por `RecusaSkill::como_str` no unitário |
| Loopback CPSock | Recusa com texto legado | `JaAprendida` responde `MessagePanel` ID 0 com o texto exato em CP1252 e não grava; recusas sem texto legado não respondem |
| Sistema PostgreSQL (`--features pg`) | Persistência atômica | `learned_skill_mask`, `skill_bonus`, `coin` e `character_skill` lidos do banco batem após sucesso; falha forçada não altera linhas |

Critério de saída: unitários, loopbacks e sistema PostgreSQL verdes; `cargo test -p wyd-server --lib`
e `cargo check --all-targets --all-features` verdes. Nesta revisão, `cargo test -p wyd-server --lib
skill_master` — 11/11 (`V`: 7 unitários e 4 loopbacks). Os textos legados de recusa no servidor estão
`V`; a UI do Skillmaster, o mapeamento de `TargetID` e a exibição das recusas no cliente 7662 foram
observados na captura real de 2026-12-31 (§4.1).

### 4.1 Captura no cliente 7662 (2026-12-31, `V`/`H`)

- **Sessão final:** `skillmaster-2026-12-31-05` (`F-habilidades`, `sessao_servidor=134`,
  cliente 7662 via `wyd-client/automacoes` e relay dev-only): `ok=true`, `acao_ok=true`,
  `arquivos_originais=true`, `processos_limpos=true`, `verify_exit=0`, `restore_exit=0`,
  `captura_completa=true`; o relay injetou 5 quadros C2S `ApplyBonus` tipo 2 (`type=0x0277`,
  `size=18`, `id=134`) e o canal respondeu os 5 eventos.
- **4 Skillmasters reais em Armia, abertos e testados:** `Foema_Ancian` id 152 `(2094,2126)` ->
  alvo 1150, `result=loja_aberta ... merchant=19 shop_type=3 itens=24`; `Mestre_Archi` id 2786
  `(2077,2123)` -> alvo 3782; `ForeLearner` id 374 `(2130,2125)` -> alvo 1371; `Cap.Cavaleiros`
  id 30 `(2144,2120)` -> alvo 1029. O clique calibrado é `(492,334)` com o jogador em
  `(npc_x, npc_y+3)`; o Foema abriu pela abordagem leste `(2097,2126)` com clique `(334,319)`.
- **Sucesso (`V`):** `ApplyBonus` tipo 2 `detail=5000` no `Cap.Cavaleiros` (alvo 1029) resultou em
  `result=applybonus sessao=134 personagem=1 tipo=2 skill_bonus=873 learned_skill_mask=127
  coin=1000000000`. No banco local pós-captura: `game.character` id 1 com
  `learned_skill_mask=127`, `skill_bonus=873`, `coin=1000000000`, `version=122`, e
  `game.character_skill` ganhou `skill_index=0`.
- **Recusas (`V`):** repetir `detail=5000` no TK deu `result=applybonus_recusado ... motivo=ja_aprendida`;
  `detail=5024` no Foema, `detail=5048` no Mestre Archi e `detail=5072` no ForeLearner deram
  `result=applybonus_recusado ... motivo=classe_diferente`. As telas
  `07-skillmaster-{foema,bm,huntress,tk}-janela.png` e
  `08-applybonus-{foema-classe_diferente,bm-classe_diferente,huntress-classe_diferente,tk-sucesso,tk-recusa_ja_aprendida}.png`
  mostram a janela aberta e o texto legado de recusa no cliente (`MessagePanel` ID 0; visto
  "Não pode aprender habilidades de outra classe.").
- **Duplicatas removidas (`V`):** o seed tinha 8 NPCs `merchant=19`; além dos 4 de Armia, havia 4
  cópias fora de Armia em `Campo_de_Treino` (ids 37 `cap_cavaleiros_5991` `(2095,2047)`, 263
  `foema_ancian_5993` `(2097,2038)`, 464 `forelearner_5992` `(2090,2047)`, 2843
  `mestre_archi_5994` `(2102,2038)`), cada uma com 24 linhas de `content.npc_shop_item`. As 4 e seus
  96 slots foram removidos de `crates/wyd-db/seeds/conteudo.sql` e do banco local
  (`content.npc_definition` 6.109; `content.npc_shop_item` 6.608; 4 Skillmasters restantes). O baú
  `guarda_carga_4227` id 1212 `(2104,2050)` é `merchant=2` e não é Skillmaster; foi mantido.
- **Sessões anteriores (`H`):** `captura-skillmaster-2026-12-31-02` abriu só o TK antigo em
  `(2095,2047)`; `captura-skillmaster-2026-12-31-03/04` ajustaram o clique e os recuos de abordagem
  (a 04 já obteve as recusas `classe_diferente` de Mestre Archi e ForeLearner, sem alterar a máscara).
- **Pendente (`P`):** aceite/golden e assinatura do QA na segunda leitura preparada da sessão 05
  (`D:/WYD/capture/skillmaster-2026-12-31-05/segunda-leitura.md`); origem das Sephira, `ClassMaster`
  e uso/cooldown de skill seguem `H`.

## 5. Fora do escopo

- 9ª, 10ª, 11ª e 12ª skills, NPCs de topo e reset de linhagem.
- Origem das skills Sephira (livro/quest/drop) e recompensas de missão.
- `ClassMaster` Celestial/Subcelestial (`myskillbonus = 1500`) e respec por 30 safiras.

## 6. Pendência entregue

A derivação de `skill_bonus` por skills aprendidas (`BASE_GetBonusSkillPoint`) foi entregue
separadamente no plano `planejamento-0.1.0/wyd-server/docs/planos/skill-bonus-derivado.md` e
registrada em `lacunas.md` §54; a leitura sincroniza o derivado em `game.character` quando diverge,
para o CAS do tipo 2 e do level-up; `PilulaOrc` e `Tier::Outro` seguem `H`.
