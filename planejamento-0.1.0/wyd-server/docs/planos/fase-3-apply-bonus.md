# Fase 3 — handler `ApplyBonus` (pontos de atributo e maestria)

> Pergunta: "como o cliente gasta `score_bonus` e `special_bonus` pelo fio e como o servidor valida, persiste e responde?"
> Público: desenvolvimento e QA do `wyd-server`
> Dono: equipe do `wyd-server` (regra pura em `dominio/apply_bonus.rs`; handler em `adaptador/entrada/cpsock/selecao/`)
> Base: `08584c4f:Source/Code/TMSrv/_MSG_ApplyBonus.cpp` (tipos 0 e 1); `08584c4f:Source/Code/Basedef.h:2143–2152` (`MSG_ApplyBonus`); `crates/wyd-protocol/src/payload/inventario.rs` (`ApplyBonus` 18 B); `crates/wyd-protocol/src/gerado/opcodes.rs:118` (`0x0277`); `crates/wyd-server/src/adaptador/entrada/cpsock/selecao.rs`; `planejamento-0.1.0/wyd-db/docs/planos/perfil-dos-personagens-admin.md` §1 e §7
> Revisado em: 2026-12-31

**Estado:** aceito (2026-12-31), Fase 3. Usa a regra de score da Fase 2 e os pontos da seed da Fase 1.

## 1. Objetivo e escopo

Implementar o handler CPSock de `_MSG_ApplyBonus` (`0x0277`) para **tipo 0** (gastar
`score_bonus` em STR/INT/DEX/CON) e **tipo 1** (gastar `special_bonus` em maestria 1..4). O
**tipo 2** (aprender skill/Skillmaster) fica na Fase 5.

| Dentro | Fora, e por quê |
|---|---|
| Decodificar `ApplyBonus` (já existe no protocolo; `bonus_type`, `detail`, `target_id`) | Tipo 2 (skill) → Fase 5 |
| Validar personagem em cena, vivo (`HP > 0`) e em `USER_PLAY` | Reconfiguração de status por NPC (30 safiras): sistema separado, `H` |
| Aplicar pontos, recalcular score (Fase 2), persistir e responder `UpdateScore` + `UpdateEtc` | Bônus de Celestial (`+3×400` maestria) e `ClassMaster` além de Mortal/Arch: `H` nesta fase |
| Recusas sem gasto (sem pontos, detalhe inválido, morto/fora de cena, maestria no teto) | Textos das mensagens `SendClientMessage`: a tabela de strings do cliente não está no repositório; `H`, registrar em log e não inventar texto |

## 2. Evidências (`V`)

- O payload `ApplyBonus` já tem 18 B e campos `bonus_type@12 (i16)`, `detail@14 (i16)`,
  `target_id@16 (u16)` (`crates/wyd-protocol/src/payload/inventario.rs:49–120`; teste de roundtrip
  existente); o opcode `Opcode::ApplyBonus` é `0x0277`, fluxo `Client2Game`
  (`crates/wyd-protocol/src/gerado/opcodes.rs:118, 688, 1101`).
- O despacho de `selecao.rs` **não** trata `ApplyBonus` (`V`: só há `UseItem` na linha 115 e
  `if opcode != Some(Opcode::CharacterLogin)` tolera o desconhecido; não existe arquivo de handler
  de `ApplyBonus` em `cpsock/`).
- Regra da referência (`_MSG_ApplyBonus.cpp`):
  - entrada: `CurrentScore.Hp <= 0` ou `Mode != USER_PLAY` → `SendHpMode` e retorno;
  - **tipo 0**: exige `ScoreBonus > 0` e `Detail` 0..3; `pontos = 100` se `ScoreBonus >= 300`,
    senão `1`; `ScoreBonus -= pontos`; soma `pontos` a `BaseScore` STR (0), INT (1), DEX (2) ou CON
    (3); INT e CON também somam `2 × pontos` a `BaseScore.MaxMp/MaxHp` e a
    `CurrentScore.MaxMp/MaxHp`; chama `GetCurrentScore`, `SendEtc` e `SendScore`;
  - **tipo 1**: exige `SpecialBonus > 0` e `Detail` 0..3; `max_special_level = 3 × (Level + 1)` com
    `Level` 0-based (o banco guarda 1-based: equivale a `3 × level_db`); `max_special = 200`, sobe
    para 255 se o bit 7/15/23 de `LearnedSkill` corresponder ao `Detail` 1/2/3; Celestial soma
    `3×400`; só gasta 1 ponto se `Special[Detail] < (max_special_level >> 1)` e
    `Special[Detail] < max_special`; senão devolve aviso (`Maximum_Point_200` / `Maximum_Point`) e
    não gasta; recalcula e envia `UpdateScore` + `UpdateEtc`;
  - `SendScore` = `UpdateScore` (152 B) e `SendEtc` = `UpdateEtc` (48 B), ambos já implementados em
    `crates/wyd-protocol/src/payload/estado_score.rs` e `estado_etc.rs`.
- Estado atual de persistência (`V`): `PersonagemResumo` carrega `score_bonus`, `special_bonus`,
  `skill_bonus`, `base_score`, `current_score` (`crates/wyd-core/src/modelo/personagem.rs`);
  `RepositorioSessao` tem `salvar_hp`/`salvar_mp`/`salvar_recompensa`; não existe operação
  específica para pontos de bônus (`P` para adicionar no contrato).

## 3. Desenho proposto (`P`)

- Regra pura `crates/wyd-server/src/dominio/apply_bonus.rs`:
  - `aplicar_pontos(base: &mut ScoreBase, score_bonus: &mut i32, detail: i16, tier)` devolve
    `DecisaoBonus` (`Aplicado { pontos }`, `SemPontos`, `DetalheInvalido`, `ForaDoJogo`);
  - `aplicar_maestria(base: &mut ScoreBase, special_bonus: &mut i32, learned: i64, level_db: i32, detail: i16, tier)`
    devolve `Aplicado`, `SemPontos`, `DetalheInvalido`, `Teto200`, `TetoNivel`;
  - a regra não lê banco, socket nem relógio; recebe o `ScoreBase` tipado da Fase 2.
- Handler `crates/wyd-server/src/adaptador/entrada/cpsock/selecao/bonus.rs` (novo; manter ≤ 300
  linhas) e despacho em `selecao.rs` para `Opcode::ApplyBonus`:
  - exige sessão aberta e personagem em cena (mesmos gates de `item.rs`); `HP <= 0` recusa e loga;
  - decodifica `ApplyBonus::decode_checked`, delega à regra, recalcula o score (Fase 2), persiste
    numa transação e responde `UpdateEtc` (`responder_update_etc`) + `UpdateScore`
    (`resposta::responder_payload_com_tick` ou helper equivalente);
  - recusa sem mutação: não responde `UpdateScore`; loga `result=applybonus_recusado motivo=...`;
  - `Detail` fora da faixa e `bonus_type` desconhecido não derrubam a sessão (mesmo contrato
    tolerante de `selecao.rs`).
- Persistência: nova operação em `RepositorioSessao`/`SessaoPostgres` (ex.: `salvar_bonus`) que grava
  em uma transação `game.character.score_bonus/special_bonus/coin`, `game.character_scores.base_*` e
  `current_*`, e `game.character_special.special_1..4`; usa trava/CAS de `version` como as demais
  mutações. Falha antes do commit não aplica em memória; `CommitUncertain` devolve
  `Erro::Persistencia` sem reenvio cego.
- Ordem: aplicar memória só depois do commit (ou aplicar em cópia e publicar após commit),
  seguindo o padrão de `UseItem`.

## 4. Critérios de teste

| Nível | Teste | Critério |
|---|---|---|
| Unitário | Tipo 0 com `ScoreBonus = 299` | Gasta 1 ponto; atributo +1 |
| Unitário | Tipo 0 com `ScoreBonus = 300` | Gasta 100 pontos; atributo +100 |
| Unitário | Tipo 0 INT/CON | Soma `2×pontos` a MaxMp/MaxHp base e corrente; STR/DEX não alteram HP/MP |
| Unitário | Tipo 0 sem pontos / detalhe fora de 0..3 / morto | Nenhuma mutação e decisão tipada correta |
| Unitário | Tipo 1 sem pontos / teto 200 / teto por nível (`3×level_db >> 1`) / bit 7/15/23 | Só gasta quando as duas condições passam; `Special` incrementa 1; nunca passa de 200/255 |
| Unitário | Tipo 1 Celestial | Soma `3×400` ao teto por nível (quando o tier for modelado; `H` até lá) |
| Loopback CPSock | Tipo 0 feliz | `UpdateScore` (152 B) e `UpdateEtc` (48 B) recebidos; `score_bonus` e `base_str` persistidos no dublê/real |
| Loopback CPSock | Tipo 1 feliz e recusa | `UpdateScore` com `special` recalculado; recusa não envia score e não consome ponto |
| Loopback CPSock | Corpo inválido / sem seleção / morto | Sessão continua atendendo; log de recusa; sem `UpdateScore` |
| Sistema PostgreSQL (`--features pg`) | Persistência atômica | Após sucesso, `game.character.score_bonus`, `game.character_scores.base_*` e `game.character_special` lidos do banco batem com a soma; falha forçada não altera linhas |

Critério de saída: unitários e loopbacks verdes; sistema PostgreSQL verde; `cargo test -p wyd-server --lib`
e `cargo check --all-targets --all-features` verdes. O cliente 7662 real fica `H` até captura de
`ApplyBonus`/mensagens de teto.

## 5. Fora do escopo

- Tipo 2 (Skillmaster) e regra da SOUL: Fase 5.
- Reconfiguração de atributos por NPC e respec.
- `ClassMaster` Celestial/Subcelestial, bônus `+3×400` e mensagens de chat específicas.

## 6. Execução (2026-12-31, `V`/`H`/`P`)

- **Entregue (`V`):** `dominio/apply_bonus.rs` (tipos 0/1; tipo 2 fica `Ignorar`), handler
  `selecao/bonus.rs` e roteamento em `selecao/despacho.rs`; `AlteracaoDeBonus` em
  `wyd-core/src/modelo/bonus.rs`; `RepositorioSessao::aplicar_bonus` (nome real da operação; o
  plano citava `salvar_bonus` como exemplo) e `commit/bonus.rs`.
- **Decisões de execução (`V`):** o teto de maestria usa `3 × personagem.level` (o resumo carrega
  o nível 1-based do banco, equivalente ao `Level + 1` 0-based da referência); INT/CON atualizam
  `base_score.max_mp/max_hp` e persistem `character_status.hp_max/mp_max` via `vida_max`; tipo 0
  sem pontos responde só `UpdateScore` e tipo 1 sem pontos só `UpdateEtc`, como no C++
  (`SendScore`/`SendEtc`), enquanto as recusas de regra não respondem; respostas mantêm a ordem
  `UpdateEtc`→`UpdateScore` (tipo 0) e `UpdateScore`→`UpdateEtc` (tipo 1), com `UpdateScore`
  multicast aos observadores que veem o sujeito. Textos legados continuam `H`. Os tipos 0/1 não
  alteram `skill_bonus`, `learned_skill_mask` nem `coin`; `AlteracaoDeBonus` cobre só
  `score_bonus`, `special_bonus`, atributos, especiais e `vida_max` (o plano citava `coin` na
  transação; a Fase 5 o inclui ao cobrar a 8ª skill).
- **Testes (`V`):** 6 unitários (`dominio::apply_bonus`), 3 loopbacks
  (`testes_visibilidade::bonus`) e 1 sistema PostgreSQL real (`tests/sistema/bonus_pg.rs`, base
  local do Compose com `WYD_DB_TEST_DSN` sem expor a DSN). Detalhes e `H` em
  `planejamento-0.1.0/wyd-server/lacunas.md` §51.
- **Revisão com olhos frescos (2026-12-31, `V`):** removido o gate duplicado de `hp <= 0` do
  handler; o domínio devolve `Recusar("morto")` e a recusa é logada uma única vez. Removido
  `PlanoDeBonus.tipo`, pois o handler já tem o `bonus_type` do pedido. `commit/bonus.rs` passou a
  exigir `rows_affected == 1` em `character_scores`, `character_status` e
  `character_touch_version`. `AlteracaoDeBonus` mantém somente os campos usados pelos tipos 0/1
  (`score_bonus`, `special_bonus`, atributos, especiais e `vida_max`), sem `coin`, `skill_bonus`
  ou `learned_skill_mask`. Reexecutados 6 unitários, 3 loopbacks, 1 PostgreSQL (`bonus_pg`) e
  contrato 21/21; `pre-commit run --all-files` com os 12 hooks `Passed`.
