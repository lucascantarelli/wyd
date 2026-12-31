# Fase 2 — `BASE_GetCurrentScore` em Rust

> Pergunta: "como o servidor recalcula o score corrente do personagem a partir do score base, do equipamento e dos efeitos, sem guardar derivado errado?"
> Público: desenvolvimento e QA do `wyd-server` e do `wyd-core`
> Dono: equipe do `wyd-server` (regra pura em `crates/wyd-server/src/dominio/`); o modelo de item/score é de `wyd-core`
> Base: `08584c4f:Source/Code/Basedef.cpp` (`BASE_GetCurrentScore` 3014–3335, `BASE_GetMobAbility` 2415–2590, `BASE_GetItemAbility`, `BASE_GetItemSanc` 2136), `08584c4f:Source/Code/ItemEffect.h`; `crates/wyd-core/src/modelo/personagem.rs`; `crates/wyd-server/src/adaptador/entrada/cpsock/resposta_selecao.rs`; `crates/wyd-server/src/dominio/velocidade.rs`; `planejamento-0.1.0/wyd-db/docs/planos/perfil-dos-personagens-admin.md` §4.1
> Revisado em: 2026-12-31

**Estado:** aceito (2026-12-31), Fase 2. Depende do aceite da seed da Fase 1 (`perfil-dos-personagens-admin.md`); não altera seed.

## 1. Objetivo e escopo

Implementar a regra pura de recálculo do **score corrente** (`current_score`) a partir do
**score base** (`base_score`), do equipamento, dos adicionais `EF_*` e dos efeitos de estado
simples. O resultado precisa ser reproduzível e testável contra vetores extraídos da referência
C++ 7662 (`V`, `Basedef.cpp:3014`).

| Dentro | Fora, e por quê |
|---|---|
| Resolver efeitos `EF_*` dos slots 0..15, com refino e substituições da referência | Balanceamento por arma/classe de `Basedef.cpp:3240+` (depende de `nUnique`/`nPos` do `ItemList.bin`, que o banco não guarda; `H`) |
| AC, dano, HP/MP máximos, STR/INT/DEX/CON, especiais, save mana, magia, velocidade de ataque/corrida, crítico, regeneração e resistências | `Soul` (`Type == 29` com `extra->Soul`): não existe campo de Soul no personagem atual; fica `H` até o modelo de Soul existir |
| Bônus de HP/MP por INT/CON e a soma dupla de MaxHp/MaxMp da referência | Clã/capa (`Clan` por `Equip[15]`) e `Rsv` de runas: `H` fora desta fase |
| Recalcular no carregamento da seleção e depois de mutações das Fases 3–4/5 | Recalcular a cada tick ou gravar score derivado no banco sem mutação: proibido (só persiste junto da mutação) |

O cálculo **não** cria coluna nova. `game.character_scores` continua dono de `base_*`/`current_*`;
`game.character_status` continua dono de `hp_max`/`mp_max` atuais. O mapeamento para
`PersonagemResumo`/`ScoreResumo` (`V`, `crates/wyd-core/src/modelo/personagem.rs`) deve manter
`hp_max`/`mp_max` de `character_status` e não confundir com `ScoreResumo.max_hp` derivado.

## 2. Evidências da referência (`V`)

- `BASE_GetCurrentScore` (`Basedef.cpp:3014`): copia `BaseScore` para `CurrentScore`, preserva
  `Hp`/`Mp`, soma `EF_AC + EF_ACADD` em AC, `EF_DAMAGE` em dano, `EF_HP`/`EF_MP` em MaxHp/MaxMp,
  soma `EF_STR/INT/DEX/CON` nos atributos.
- HP/MP por atributo (`Basedef.cpp:3060–3145`): calcula `ItemInt = Current.Int - Base.Int`,
  `ItemCon = Current.Con - Base.Con`, `HPDelta = ItemCon * 2`, `MPDelta = ItemInt * 2` e soma
  `mhp = Current.MaxHp + HPDelta` ao MaxHp (e o equivalente a MaxMp) — a referência **dobra** o
  MaxHp/MaxMp com o delta. A transcrição literal entra com vetor dourado; ver §5.
- Especiais (`Basedef.cpp:3148–3175`): `Special[0] += EF_SPECIAL1` limitado a 200;
  `Special[1..3] += EF_SPECIAL2..4 + EF_SPECIALALL` limitado a 255; `SaveMana = EF_SAVEMANA`.
- Magia: `(EF_MAGIC + EF_MAGICADD + 1) / 4` (`Basedef.cpp:3178`).
- Corrida/ataque: `Run = (AttackRun & 15) + EF_RUNSPEED`, limitado a 6; `Att =
  BaseScore.AttackRun / 16 * 10 + EF_ATTSPEED` (`Basedef.cpp:3182–3187`).
- Crítico: `EF_CRITICAL / 4` (`Basedef.cpp:3192`), lembrando que `EF_CRITICAL` (42) é substituído
  por `EF_CRITICAL2` (71) quando o item tem os dois (`BASE_GetItemAbility`).
- `BASE_GetItemAbility`/`BASE_GetMobAbility`: `EF_ACADD` (53) é substituído por `EF_ACADD2` (72);
  efeitos de refino (`EF_SANC`) multiplicam o valor por `(sanc + 10) / 10`, exceto os códigos de
  requisito/posição/classe/grade; slot 6 é excluído de `EF_DAMAGE` e o 7 de `EF_MAGIC`; dano com
  duas armas (6 e 7) usa a regra de `BASE_GetMobAbility` (`Basedef.cpp:2440–2480`); refino 9 em
  posição com `(nPos & 0xF00) != 0` vira 10 (`Basedef.cpp:2510+`).
- Códigos de efeito usados: `ItemEffect.h` (`EF_*` 2, 3, 4, 5, 7–14, 26, 29, 38, 42–54, 60, 71–74,
  100, 112) e `crates/wyd-core/src/modelo/adicionais.rs` (já define 2, 3, 4, 5, 26, 42, 45, 46, 54,
  60; `P`: acrescentar os demais códigos `EF_*` necessários).
- Estado atual (`V`): `ScoreResumo` tem `level/ac/damage/merchant/attack_run/direction/chaos_rate/
  max_hp/max_mp/hp/mp/strength/intelligence/dexterity/constitution/special`;
  `PersonagemResumo` guarda `magic`, `critical`, `save_mana`, `regen_hp`, `regen_mp`, `resist`;
  `resposta_selecao.rs` envia `score_corrente` lido do banco. Não existe módulo de cálculo de score
  no servidor (`V`, `crates/wyd-server/src/dominio/mod.rs` não tem `score`).

## 3. Desenho proposto (`P`)

- Novo módulo puro `crates/wyd-server/src/dominio/score.rs` (sem I/O, socket, banco, ambiente ou
  relógio). Entrada: `ScoreBase` (todos os campos de `ScoreResumo` + `hp/mp` atuais), `Equip[16]`
  com `ItemResumo` (index, refine, ancient, gem, flags), estado simples (`affects`) e `classe`.
  Saída: `ScoreCalculado` com os campos correntes e os campos de `PersonagemResumo` derivados
  (`magic`, `critical`, `save_mana`, `regen_hp`, `regen_mp`, `resist`).
- Resolver de efeitos por item em módulo próprio (`dominio/score/efeitos.rs`, se necessário para
  manter o teto de 300 linhas): lista os pares `(efeito, valor)` dos slots 0..15, aplica
  substituições `EF_CRITICAL→EF_CRITICAL2`, `EF_ACADD→EF_ACADD2`, o multiplicador de refino e as
  exclusões de slot 6/7; soma por efeito.
- `recalcular` espelha `BASE_GetCurrentScore` na ordem da referência; os clamps de especiais e de
  velocidade são explícitos; o resultado é puro e determinístico.
- Fiação:
  - `resposta_selecao::score_corrente` passa a usar `score::recalcular` sobre o resumo carregado
    (sem gravar no banco só por selecionar; a persistência ocorre na próxima mutação);
  - Fase 3 (`ApplyBonus`) e Fase 4 (`UseItem`/refino) chamam o mesmo `recalcular` antes de responder
    e de gravar a mutação;
  - constantes `EF_*` novas entram em `wyd-core::modelo::adicionais` como dono único (as Fases 2–5
    importam de lá, não duplicam).
- `H`: a tabela de `nUnique`/`nPos` do cliente 7662 não está no banco; a regra de duas armas fica
  limitada ao que `ItemResumo`/`index` permite (`P` para o resolver básico; o balanceamento de
  classe por arma fica para a frente de classes).

## 4. Persistência e respostas

- Nenhuma resposta nova nesta fase. A seleção continua enviando `CNFAccountLogin`/`CNFCharacterLogin`
  (`StructScore` 152 B, `score_corrente`).
- Quando a Fase 3/4/5 gravar uma mutação, o mesmo commit persiste `base_*`, `current_*` e
  `character_status.hp_max/mp_max` conforme a operação; o cálculo em si não grava nada.
- Incerteza de commit: se o `UpdateScore` não puder ser confirmado, vale a política de
  `ErroSessaoPersistida::Persistencia(StoreError::CommitUncertain)` já usada em `UseItem`/comércio;
  não reenviar mutação sem reler o personagem.

## 5. Critérios de teste

| Nível | Teste | Critério |
|---|---|---|
| Unitário | Vetores dourados extraídos de `Basedef.cpp` | Para cada efeito isolado (`EF_AC`, `EF_ACADD`, `EF_ACADD2`, `EF_DAMAGE`, `EF_HP`, `EF_MP`, `EF_STR/INT/DEX/CON`, `EF_SPECIAL*`, `EF_MAGIC`, `EF_MAGICADD`, `EF_ATTSPEED`, `EF_RUNSPEED`, `EF_CRITICAL`/`EF_CRITICAL2`, `EF_REGEN*`, `EF_SAVEMANA`, `EF_RESIST*`, `EF_RESISTALL`) o resultado é igual ao da referência |
| Unitário | Refino e substituições | `EF_SANC` 0, 9 (regra de posição), 11 e 15 aplicam `(sanc+10)/10`; `EF_CRITICAL` vira `EF_CRITICAL2`; `EF_ACADD` vira `EF_ACADD2`; efeitos excluídos não escalam |
| Unitário | Duas armas (slots 6/7) | `EF_DAMAGE` ignora o slot 6 e soma a regra de par 6/7 da referência; `EF_MAGIC` ignora o slot 7 |
| Unitário | Limites | `Special[0]` ≤ 200, `Special[1..3]` ≤ 255; `Run` ≤ 6; soma dupla de MaxHp/MaxMp e deltas 2×Con/Int batem com o vetor C++ |
| Unitário | Pureza | O módulo não importa `tokio`, `sqlx`, `std::env`, socket ou relógio (guarda de contrato existente) |
| Contrato | Módulo e teto | `tests/contrato/adaptadores.rs` aceita `dominio/score` e cada arquivo fica ≤ 300 linhas |
| Loopback | Seleção | Personagem seed com equipamento/adicionais tem `current_score` enviado no `CNFCharacterLogin` igual ao calculado; sem equipamento o resultado é o base |
| Loopback | Mutações das Fases 3–5 | Após `ApplyBonus`/refino bem-sucedido, o `UpdateScore` enviado é o recalculado e é igual ao que a seleção enviaria |

Critério de saída: todos os testes unitários e de loopback verdes; `cargo test -p wyd-server --lib`
e `cargo check --all-targets --all-features` verdes; nenhum comportamento do cliente 7662 real é
afirmado sem captura (`H` para golden de score).

## 6. Fora do escopo

- Balanceamento por arma/classe (`Basedef.cpp:3240+`) e clã/capa.
- `Soul` de estado (`extra->Soul`) e afetos de transformação; entram com o modelo de Soul.
- Alterar seed ou `content.item_catalog`; a Fase 1 é dona dos dados de equipamento/adicionais.
