# wyd-db — referência por tabela

manual, em lotes (`M26`), sem gerador: cada página resume a tabela e aponta para a página de `migrations/`
dona da forma. Este índice lista as páginas de `plano-migrations.md` §3, todas existentes.

**Páginas de migration não publicadas:** as 28 páginas escritas (de 34 em
`migrations-checklist.md` §2; as outras 6 seguem `bloqueada`) ficam em
`planejamento-0.1.0/wyd-db/migrations/`, o lugar que `convencoes.md` lhes dá. O site monta só
`planejamento-0.1.0/<sistema>/docs/`, então essas páginas ficam de fora — falta publicação, não árvore.
Por isso as páginas de tabela citam a migration dona pelo caminho, em `code`, sem link: a convenção
(*Links e citações*) pede caminho em `code` para alvo fora de `docs/`, e link relativo para lá reprova
no build.

## Lote 1 — identidade (`0001`–`0007`), 22 tabelas

| Tabela | Página | Migration |
|---|---|---|
| `content.content_version` | [content_version](content_version.md) | `0001_bootstrap` |
| `ops.audit_log` | [audit_log](audit_log.md) | `0002_ops_audit` |
| `ops.login_attempt` | [login_attempt](login_attempt.md) | `0002_ops_audit` |
| `ops.config_revision` | [config_revision](config_revision.md) | `0002_ops_audit` |
| `ops.config_change` | [config_change](config_change.md) | `0002_ops_audit` |
| `portal.person` | [person](person.md) | `0003_portal_person` |
| `portal.person_profile` | [person_profile](person_profile.md) | `0003_portal_person` |
| `portal.person_consent` | [person_consent](person_consent.md) | `0003_portal_person` |
| `portal.person_session` | [person_session](person_session.md) | `0004_portal_access` |
| `portal.person_token` | [person_token](person_token.md) | `0004_portal_access` |
| `game.account` | [account](account.md) | `0005_game_account` |
| `game.account_wallet` | [account_wallet](account_wallet.md) | `0005_game_account` |
| `game.account_ledger` | [account_ledger](account_ledger.md) | `0005_game_account` |
| `game.account_moderation` | [account_moderation](account_moderation.md) | `0005_game_account` |
| `game.pin_reset` | [pin_reset](pin_reset.md) | `0005_game_account` |
| `game.character` | [character](character.md) | `0006_game_character` |
| `game.character_status` | [character_status](character_status.md) | `0006_game_character` |
| `game.character_scores` | [character_scores](character_scores.md) | `0006_game_character` |
| `game.character_special` | [character_special](character_special.md) | `0006_game_character` |
| `game.character_short_skill` | [character_short_skill](character_short_skill.md) | `0006_game_character` |
| `game.server_channel` | [server_channel](server_channel.md) | `0007_game_session` |
| `game.session` | [session](session.md) | `0007_game_session` |

## Lote 2 — habilidades, inventário, guilda e economia (`0008`–`0011`), 22 tabelas

| Tabela | Página | Migration |
|---|---|---|
| `game.character_skill` | [character_skill](character_skill.md) | `0008_game_skills` |
| `game.character_learned_skill` | [character_learned_skill](character_learned_skill.md) | `0008_game_skills` |
| `game.character_lineage` | [character_lineage](character_lineage.md) | `0008_game_skills` |
| `game.character_affect` | [character_affect](character_affect.md) | `0008_game_skills` |
| `game.character_chaos` | [character_chaos](character_chaos.md) | `0008_game_skills` |
| `game.character_item` | [character_item](character_item.md) | `0009_game_inventory` |
| `game.vault_item` | [vault_item](vault_item.md) | `0009_game_inventory` |
| `game.refine_pity` | [refine_pity](refine_pity.md) | `0009_game_inventory` |
| `game.guild` | [guild](guild.md) | `0010_game_guild` |
| `game.guild_member` | [guild_member](guild_member.md) | `0010_game_guild` |
| `game.guild_relation` | [guild_relation](guild_relation.md) | `0010_game_guild` |
| `game.guild_tower` | [guild_tower](guild_tower.md) | `0010_game_guild` |
| `game.city` | [city](city.md) | `0011_game_economy` |
| `game.item_price` | [item_price](item_price.md) | `0011_game_economy` |
| `game.personal_shop` | [personal_shop](personal_shop.md) | `0011_game_economy` |
| `game.city_tax_ledger` | [city_tax_ledger](city_tax_ledger.md) | `0011_game_economy` |
| `portal.donate_shop_item` | [donate_shop_item](donate_shop_item.md) | `0011_game_economy` |
| `portal.daily_reward_item` | [daily_reward_item](daily_reward_item.md) | `0011_game_economy` |
| `portal.daily_reward_claim` | [daily_reward_claim](daily_reward_claim.md) | `0011_game_economy` |
| `portal.kingdom_cape_price` | [kingdom_cape_price](kingdom_cape_price.md) | `0011_game_economy` |
| `portal.donate_credit` | [donate_credit](donate_credit.md) | `0011_game_economy` |
| `portal.donate_debit` | [donate_debit](donate_debit.md) | `0011_game_economy` |

## Lote 3 — mundo do conteúdo (`0019`), 13 tabelas

| Tabela | Página | Migration |
|---|---|---|
| `content.content_source` | [content_source](content_source.md) | `0016_content_world` |
| `content.npc_template` | [npc_template](npc_template.md) | `0016_content_world` |
| `content.npc_definition` | [npc_definition](npc_definition.md) | `0016_content_world` |
| `content.npc_shop_item` | [npc_shop_item](npc_shop_item.md) | `0016_content_world` |
| `content.level_item` | [level_item](level_item.md) | `0016_content_world` |
| `content.guard_spawn` | [guard_spawn](guard_spawn.md) | `0016_content_world` |
| `content.guard_spawn_reward` | [guard_spawn_reward](guard_spawn_reward.md) | `0016_content_world` |
| `content.mob_merc` | [mob_merc](mob_merc.md) | `0016_content_world` |
| `content.game_setting` | [game_setting](game_setting.md) | `0016_content_world` |
| `content.game_matrix` | [game_matrix](game_matrix.md) | `0016_content_world` |
| `content.region` | [region](region.md) | `0016_content_world` |
| `content.world_item_seed` | [world_item_seed](world_item_seed.md) | `0016_content_world` |
| `content.guild_zone` | [guild_zone](guild_zone.md) | `0016_content_world` |

As 11 páginas restantes fecharam o arquivo; a forma das 13 está em
`0016_content_world.md`.

## Lote 4 — entrega assíncrona (`0012`), 1 tabela

| Tabela | Página | Migration |
|---|---|---|
| `ops.delivery_queue` | [delivery_queue](delivery_queue.md) | `0012_ops_delivery` |

## Lote 5 — catálogo de item (`0014`), 1 tabela

| Tabela | Página | Migration |
|---|---|---|
| `content.item_catalog` | [item_catalog](item_catalog.md) | `0014_content_item` |

## Lote 6 — mapas (`0024`), 2 tabelas

| Tabela | Página | Migration |
|---|---|---|
| `content.map_definition` | [map_definition](map_definition.md) | `0019_content_maps` |
| `content.teleport_route` | [teleport_route](teleport_route.md) | `0019_content_maps` |

## Lote 7 — taxonomias (`0013`), 5 tabelas

| Tabela | Página | Migration |
|---|---|---|
| `content.game_system` | [game_system](game_system.md) | `0013_content_taxonomy` |
| `content.game_class` | [game_class](game_class.md) | `0013_content_taxonomy` |
| `content.skill_lineage` | [skill_lineage](skill_lineage.md) | `0013_content_taxonomy` |
| `content.item_kind` | [item_kind](item_kind.md) | `0013_content_taxonomy` |
| `content.item_effect` | [item_effect](item_effect.md) | `0013_content_taxonomy` |

As cinco fecharam; a forma delas está em `migrations/0013_content_taxonomy.md`, e a
função `content.fn_fold` do mesmo arquivo não tem página própria (não é tabela).

## Lote 8 — catálogo de skill e regras de refino (`0015` + `0021`), 5 tabelas

| Tabela | Página | Migration |
|---|---|---|
| `content.skill_catalog` | [skill_catalog](skill_catalog.md) | `0015_content_skill` |
| `content.refine_rate` | [refine_rate](refine_rate.md) | `0017_content_rules` |
| `content.refine_gem_effect` | [refine_gem_effect](refine_gem_effect.md) | `0017_content_rules` |
| `content.sanc_rate` | [sanc_rate](sanc_rate.md) | `0017_content_rules` |
| `content.combine_value` | [combine_value](combine_value.md) | `0017_content_rules` |

O `0015` cria uma tabela só; o lote completou as cinco com quatro das cinco do `0021`, e a quinta
(`accessory_refine_rule`) abre o lote 9.

## Lote 9 — acessório e overrides (`0021` + `0022`), 4 tabelas

| Tabela | Página | Migration |
|---|---|---|
| `content.accessory_refine_rule` | [accessory_refine_rule](accessory_refine_rule.md) | `0017_content_rules` |
| `content.refine_rate_override` | [refine_rate_override](refine_rate_override.md) | `0018_content_overrides` |
| `content.sanc_rate_override` | [sanc_rate_override](sanc_rate_override.md) | `0018_content_overrides` |
| `content.combine_value_override` | [combine_value_override](combine_value_override.md) | `0018_content_overrides` |

O `0021` fecha com a quinta tabela; as três de `0022` são a camada de edição do staff, com `GRANT` de
escrita para `wyd_portal` e reset por `DELETE`.

## Lote 10 — combate (`0025`), 4 tabelas

| Tabela | Página | Migration |
|---|---|---|
| `content.mob_template_stat` | [mob_template_stat](mob_template_stat.md) | `0020_content_combat` |
| `content.mob_template_equip` | [mob_template_equip](mob_template_equip.md) | `0020_content_combat` |
| `content.drop_rate_override` | [drop_rate_override](drop_rate_override.md) | `0020_content_combat` |
| `content.content_rate_override` | [content_rate_override](content_rate_override.md) | `0020_content_combat` |

As duas primeiras são filhas do template, com `CASCADE`; as duas de regra usam item com `RESTRICT` e
família de taxa fechada em `kind`, com `rate_bps` até `1.000.000`.

## Lote 11 — quests e eventos (`0026`), 6 tabelas

| Tabela | Página | Migration |
|---|---|---|
| `content.quest` | [quest](quest.md) | `0021_content_quests_events` |
| `content.quest_step` | [quest_step](quest_step.md) | `0021_content_quests_events` |
| `content.quest_reward` | [quest_reward](quest_reward.md) | `0021_content_quests_events` |
| `content.world_event` | [world_event](world_event.md) | `0021_content_quests_events` |
| `content.event_schedule` | [event_schedule](event_schedule.md) | `0021_content_quests_events` |
| `content.arena` | [arena](arena.md) | `0021_content_quests_events` |

Quest, passo e recompensa formam uma cadeia com `CASCADE` no filho; evento e agenda repetem a relação com
horário em minuto do dia; a arena é definição fechada, sem partida — o estado dela é de `0028`.

## Lote 12 — estado de jogo (`0028`), 7 tabelas

| Tabela | Página | Migration |
|---|---|---|
| `game.character_quest` | [character_quest](character_quest.md) | `0022_game_quests_events` |
| `game.event_participation` | [event_participation](event_participation.md) | `0022_game_quests_events` |
| `game.kefra_state` | [kefra_state](kefra_state.md) | `0022_game_quests_events` |
| `game.castle_state` | [castle_state](castle_state.md) | `0022_game_quests_events` |
| `game.arena_match` | [arena_match](arena_match.md) | `0022_game_quests_events` |
| `game.arena_round` | [arena_round](arena_round.md) | `0022_game_quests_events` |
| `game.arena_score` | [arena_score](arena_score.md) | `0022_game_quests_events` |

É o único bloco de `game` que referencia `content`: progresso, histórico e placar usam `RESTRICT` para a
definição e `CASCADE`/`SET NULL` para o dono da linha. Kefra e castelo são linha única com `CHECK (id = 1)`.

## Lote 13 — conteúdo do portal (`0030`), 4 tabelas

| Tabela | Página | Migration |
|---|---|---|
| `portal.news` | [news](news.md) | `0024_portal_content` |
| `portal.banner` | [banner](banner.md) | `0024_portal_content` |
| `portal.guide` | [guide](guide.md) | `0024_portal_content` |
| `portal.launcher_release` | [launcher_release](launcher_release.md) | `0024_portal_content` |

É o CMS e o launcher: notícia e guia com estado editorial e `slug` único, banner com janela e prioridade,
e versão de launcher com **uma** publicada por canal (`ux_launcher_release_vigente`). Autoria em
`portal.person` com `RESTRICT`, e `featured_character_id` sem FK porque `portal` não alcança `game`.

## Lote 14 — MFA e idempotência (`0031` + `0033`), 2 tabelas

| Tabela | Página | Migration |
|---|---|---|
| `portal.person_authenticator` | [person_authenticator](person_authenticator.md) | `0025_portal_mfa` |
| `ops.idempotency_record` | [idempotency_record](idempotency_record.md) | `0027_ops_idempotency` |

Duas migrations, uma tabela cada: o segundo fator TOTP do staff, com segredo cifrado e revogação por
`UPDATE`, e o registro de idempotência do contrato C4, cuja PK é o escopo da chave e que o `wyd_admin`
escreve por `GRANT` próprio.

## Lote 15 — mercado e armaria (`0034`), 11 tabelas

| Tabela | Página | Migration |
|---|---|---|
| `portal.market_wallet` | [market_wallet](market_wallet.md) | `0028_portal_market` |
| `portal.market_ledger` | [market_ledger](market_ledger.md) | `0028_portal_market` |
| `portal.market_fee_rule` | [market_fee_rule](market_fee_rule.md) | `0028_portal_market` |
| `portal.market_listing` | [market_listing](market_listing.md) | `0028_portal_market` |
| `portal.market_bid` | [market_bid](market_bid.md) | `0028_portal_market` |
| `portal.market_transaction` | [market_transaction](market_transaction.md) | `0028_portal_market` |
| `portal.market_review` | [market_review](market_review.md) | `0028_portal_market` |
| `portal.market_reputation` | [market_reputation](market_reputation.md) | `0028_portal_market` |
| `portal.market_notification` | [market_notification](market_notification.md) | `0028_portal_market` |
| `portal.market_dispute` | [market_dispute](market_dispute.md) | `0028_portal_market` |
| `game.market_escrow` | [market_escrow](market_escrow.md) | `0028_portal_market` |

Dez em `portal` e uma em `game`: crédito, extrato append-only, taxa versionada, anúncio com retrato da
instância, lance, liquidação com dinheiro conservado, avaliação, reputação, aviso e disputa; e a custódia
do item, escrita pelo `wyd_admin` com `INSERT`/`UPDATE` e **sem** `DELETE`.

## Lote 16 — troca de canal (`0039`), 1 tabela

| Tabela | Página | Migration |
|---|---|---|
| `game.channel_handoff` | [channel_handoff](channel_handoff.md) | `0039_channel_handoff` |

Consumo durável do digest SHA-256 do token de troca de canal (`/srv`): a PK garante um único consumo
por digest e a linha sobrevive ao reinício do processo destino.

## Fila restante

**Nenhuma.** As 110 tabelas de `plano-migrations.md` §3 têm página, e nenhuma das 39 migrations fica sem
dono coberto: os seeds `0016`–`0018`, `0020`, `0023` e `0027` não criam tabela e não entram na contagem.
Cada lote novo, se a série mudar, é proposto por arquivo de migration, como o de `0019`.
