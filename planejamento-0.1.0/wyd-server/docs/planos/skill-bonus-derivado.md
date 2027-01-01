# Derivação do `skill_bonus` por skills aprendidas (`BASE_GetBonusSkillPoint`)

> Pergunta: "como derivar `skill_bonus` a partir do nível, tier e skills aprendidas, como no `BASE_GetBonusSkillPoint`?"
> Público: desenvolvimento e QA do `wyd-server`
> Dono: equipe do `wyd-server` (regra pura em `dominio/skill_bonus.rs`; leitura no adaptador PostgreSQL)
> Base: `08584c4f:Source/Code/Basedef.cpp:850-896`; `08584c4f:tmserver/internal/handler/skill.go`; `game.character_skill`; `content.skill_catalog`; `planejamento-0.1.0/wyd-db/docs/planos/perfil-dos-personagens-admin.md` D-P1; `lacunas.md` §52/§53
> Revisado em: 2026-12-31

**Estado:** aceito (2026-12-31), pendência da Fase 5 (`bonus-de-nivel.md` §5). Decisões:
regra pura em `dominio/skill_bonus.rs`; aplicada na leitura dos resumos pelo adaptador
PostgreSQL (`SessaoPostgres`) e sincronizada em `game.character.skill_bonus` quando diverge do
persistido, para o CAS de `ApplyBonus` e level-up ver o mesmo valor. Sem migration e sem alteração
da seed.

## 1. Objetivo e escopo

Calcular `skill_bonus` por `BASE_GetBonusSkillPoint` a cada leitura de personagem na seleção e
na recarga, reproduzindo a fórmula da referência com o modelo atual de skills aprendidas.

| Dentro | Fora, e por quê |
|---|---|
| Nível 0-based (`level_db - 1`), `+3` por nível, `+1` por nível acima de 199 | `ClassMaster` Celestial/Subcelestial/God e mapeamento de `Tier::Outro`: `H`; mantém o valor persistido |
| `Arch` soma `+112`; `PilulaOrc` soma `+9` por parâmetro explícito (padrão `false`) | Flag `PilulaOrc` persistida (item 470): `H`, sem campo no modelo atual |
| Custo somado de `content.skill_catalog.skill_point` das linhas de `game.character_skill` do personagem; piso zero | Mudar a seed ou o contrato do CAS; persistir `PilulaOrc`/`Tier::Outro`: para Mortal/Arch válidos o derivado é gravado condicionalmente em `game.character.skill_bonus` (seed 897/1009 compatível) |
| Aplicação em `listar_personagens`/`criar_personagem`/`excluir_personagem` do adaptador PostgreSQL e gravação condicional do derivado em `game.character.skill_bonus` (`version` incrementada) | Dublês de teste e fluxos sem o adaptador real: preservam o valor do fixture |

## 2. Evidências (`V`)

- `08584c4f:Source/Code/Basedef.cpp:850-896` (`BASE_GetBonusSkillPoint`):
  `spellperlevel = Level*3`; `ARCH += 112`; não-`ARCH`/não-`MORTAL` `+= 1500`; se
  `Level - 199 > 0` soma `Level - 199`; `PilulaOrc != 0` soma `9`; subtrai
  `g_pSpell[Class*24 + j].SkillPoint` dos bits 0..23 de `LearnedSkill`; `SkillBonus = rest`.
  `CurrentScore.Level` é 0-based; o banco guarda 1-based (`lvl = level_db - 1`).
- `08584c4f:tmserver/internal/handler/skill.go` (`deriveSkillBonus`): aplica no login/load,
  círculo e criação do Arch; custo zerado para Sephira e `rest < 0` vira `0`; o campo não é
  persistido no porte Go (`db.proto`).
- Estado atual (`V`): `game.character_skill` é a fonte viva das skills aprendidas (classe +
  universais/Sephira); a seed D-P1 resulta `1397 - 500 = 897` (Mortal) e `1509 - 500 = 1009`
  (Arch), e cada aprendizado debita `skill_point` e faz upsert em `game.character_skill`.
  `learned_skill_mask` só cobre bits de classe e a seed usa `% 24`; por isso o custo vem da
  soma de `game.character_skill` com `content.skill_catalog`, não da máscara.
- `crates/wyd-db/migrations/0008_game_skills.sql:15-16`: `game.character_skill.skill_index`
  aceita `0..=247` sem FK para `content.skill_catalog`, que cobre só parte dos 248 índices;
  linha de catálogo ausente preserva o `skill_bonus` persistido.

## 3. Desenho (`P`)

- **Regra pura (`dominio/skill_bonus.rs`)**: `derivar_skill_bonus(personagem, custo, pilula_orc)`
  devolve `Option<i32>`; `Tier::Outro`, classe fora de `0..=3`, nível `< 1` ou custo negativo
  devolvem `None` sem mutar nada. Fórmula em `i64`, piso zero e teto `i32::MAX`.
- **Leitura (`wyd-db`)**: `AdaptadorCore::custo_de_skills_aprendidas(character_id)` soma
  `content.skill_catalog.skill_point` das linhas de `game.character_skill`; se faltar linha de
  catálogo devolve `None` (preserva o persistido), erro de banco sobe como `StoreError`.
- **Adaptador (`SessaoPostgres`)**: módulo `sessao/derivacao.rs` aplica a regra sobre os resumos
  devolvidos por `listar_personagens`, `criar_personagem` e `excluir_personagem`; quando o derivado
  diverge do persistido, `AdaptadorCore::sincronizar_skill_bonus` grava `skill_bonus` e incrementa
  `version` com `WHERE skill_bonus = esperado AND deleted_at IS NULL`; se outra escrita concorrente
  mudou o campo, devolve `VersionConflict` sem sobrescrever. A recarga usa `listar_personagens`,
  então herda a sincronização.

## 4. Critérios de teste

| Nível | Teste | Critério |
|---|---|---|
| Unitário (`dominio/skill_bonus`) | Fórmula base | Mortal 400 sem skills = `1397`; Arch 400 sem skills = `1509`; nível 200/201 = `597`/`601`; nível 1 = `0` |
| Unitário (`dominio/skill_bonus`) | Custo e Sephira | Mortal 400 com custo 500 = `897`; Arch 400 com custo 500 = `1009` |
| Unitário (`dominio/skill_bonus`) | `PilulaOrc` e piso | Flag soma `9`; custo maior que o total zera; `Outro`/classe/ nível/custo inválidos devolvem `None` |
| Sistema PostgreSQL (`--features pg`) | Leitura real | `listar_personagens` deriva e grava `897`/`1009`/`1509`/`1397` conforme Sephira, `Arch` e skills; valor antigo `1` vira `27` ao derivar nível 10 Mortal sem skills |
| Sistema PostgreSQL (`--features pg`) | Divergência antiga | Personagem com `skill_bonus = 1` sincronizado para `27` aprende skill 0 (`27 -> 3`) e sobe de nível 10 -> 11 (`3 -> 6`) com CAS real de `aplicar_skill` e `salvar_recompensa`; derivado final confere com o persistido |
| Sistema PostgreSQL (`--features pg`) | Catálogo ausente | Skill sem linha em `content.skill_catalog` preserva o `skill_bonus` persistido no resumo e no banco, sem derivar nem gravar |
| Regressão | Testes existentes | `sessao_processo_pg`, `bonus_nivel_pg`, `bonus_skill_pg`, contrato e pre-commit verdes; `troca_canal_pg` cobre o score recalculado na seleção (`ac=10`, `max_hp=416`) sem gravar no banco |

Critério de saída: unitários, PostgreSQL real (`skill_bonus_pg` 3/3, `bonus_skill_pg`,
`bonus_nivel_pg`), lib e contrato verdes; `pre-commit run --all-files` verde; `lacunas.md`,
`GAP_INVENTORY.md` e `bonus-de-nivel.md` atualizados.

## 5. Fora do escopo

- Persistir `PilulaOrc` (item 470) e ler a flag do inventário/quest; nesses casos o valor persistido é preservado.
- Modelo completo de `Tier::Outro` (Celestial/Subcelestial/God/God2/Nightmare) e `ClassMaster`; nesses casos o valor persistido é preservado.

## 6. Execução (2026-12-31, `V`/`H`/`P`)

- **Entregue (`V`):** `dominio/skill_bonus.rs` e `testes.rs`; `custo_de_skills_aprendidas` e
  `sincronizar_skill_bonus` em `wyd-db` (`conteudo_skill.rs`/`api.rs`); `sessao/derivacao.rs`
  aplicado e sincronizado na leitura de `listar_personagens`, `criar_personagem` e
  `excluir_personagem`; testes `tests/sistema/skill_bonus_pg.rs` (derivação, divergência antiga e
  catálogo ausente); docs em `lacunas.md` §54, `GAP_INVENTORY.md`, `bonus-de-nivel.md` e
  `fase-5-skillmaster-soul.md`. Sem migration e sem mudança de seed.
- **Testes (`V`):** 5 unitários `dominio::skill_bonus`; PostgreSQL real `skill_bonus_pg` 3/3,
  `bonus_skill_pg` 1/1 e `bonus_nivel_pg` 1/1; lib 590/590; contrato 21/21; `pre-commit run
  --all-files` com os 12 hooks `Passed`.
- **Regressão corrigida (`V`):** `troca_canal_pg` passou 1/1
  (`processo_real_troca_de_canal_reloga_no_canal_2_com_mesmo_personagem`) após ajustar as
  asserções ao score recalculado da Fase 2 (`current_score.ac=10`, `damage=20`, `max_hp=416`,
  `max_mp=178`) com o persistido (`11`/`200`/`100`) intacto. `resposta_selecao::score_corrente`
  segue `fase-2-score-corrente.md`: recalcula na seleção sem gravar no banco e não preserva o AC
  corrente antigo.
