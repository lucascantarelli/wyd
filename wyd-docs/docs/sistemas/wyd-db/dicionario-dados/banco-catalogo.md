# Catálogo de banco — 111 tabelas

> Pergunta: "quais tabelas a série cria, em qual arquivo e onde está a página do dicionário?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`

**Estado:** aceito.

Este é o texto que o alvo `contrato_catalogo` lê. Cada linha liga a tabela criada pela série ao
arquivo que a cria e à página que explica a tabela. O alvo reprova tabela ausente, schema divergente,
arquivo divergente e página sem `## Papel`.

| Tabela | Arquivo da série | Página do dicionário |
|---|---|---|
| `content.accessory_refine_rule` | `0017_content_rules.sql` | [`gerado/accessory_refine_rule.md`](gerado/accessory_refine_rule.md) |
| `content.arena` | `0021_content_quests_events.sql` | [`gerado/arena.md`](gerado/arena.md) |
| `content.combine_value` | `0017_content_rules.sql` | [`gerado/combine_value.md`](gerado/combine_value.md) |
| `content.combine_value_override` | `0018_content_overrides.sql` | [`gerado/combine_value_override.md`](gerado/combine_value_override.md) |
| `content.content_rate_override` | `0020_content_combat.sql` | [`gerado/content_rate_override.md`](gerado/content_rate_override.md) |
| `content.content_source` | `0016_content_world.sql` | [`gerado/content_source.md`](gerado/content_source.md) |
| `content.content_version` | `0001_bootstrap.sql` | [`gerado/content_version.md`](gerado/content_version.md) |
| `content.drop_rate_override` | `0020_content_combat.sql` | [`gerado/drop_rate_override.md`](gerado/drop_rate_override.md) |
| `content.event_schedule` | `0021_content_quests_events.sql` | [`gerado/event_schedule.md`](gerado/event_schedule.md) |
| `content.game_class` | `0013_content_taxonomy.sql` | [`gerado/game_class.md`](gerado/game_class.md) |
| `content.game_matrix` | `0016_content_world.sql` | [`gerado/game_matrix.md`](gerado/game_matrix.md) |
| `content.game_setting` | `0016_content_world.sql` | [`gerado/game_setting.md`](gerado/game_setting.md) |
| `content.game_system` | `0013_content_taxonomy.sql` | [`gerado/game_system.md`](gerado/game_system.md) |
| `content.guard_spawn` | `0016_content_world.sql` | [`gerado/guard_spawn.md`](gerado/guard_spawn.md) |
| `content.guard_spawn_reward` | `0016_content_world.sql` | [`gerado/guard_spawn_reward.md`](gerado/guard_spawn_reward.md) |
| `content.guild_zone` | `0016_content_world.sql` | [`gerado/guild_zone.md`](gerado/guild_zone.md) |
| `content.item_catalog` | `0014_content_item.sql` | [`gerado/item_catalog.md`](gerado/item_catalog.md) |
| `content.item_effect` | `0013_content_taxonomy.sql` | [`gerado/item_effect.md`](gerado/item_effect.md) |
| `content.item_kind` | `0013_content_taxonomy.sql` | [`gerado/item_kind.md`](gerado/item_kind.md) |
| `content.level_item` | `0016_content_world.sql` | [`gerado/level_item.md`](gerado/level_item.md) |
| `content.map_definition` | `0019_content_maps.sql` | [`gerado/map_definition.md`](gerado/map_definition.md) |
| `content.mob_merc` | `0016_content_world.sql` | [`gerado/mob_merc.md`](gerado/mob_merc.md) |
| `content.mob_template_equip` | `0020_content_combat.sql` | [`gerado/mob_template_equip.md`](gerado/mob_template_equip.md) |
| `content.mob_template_stat` | `0020_content_combat.sql` | [`gerado/mob_template_stat.md`](gerado/mob_template_stat.md) |
| `content.npc_definition` | `0016_content_world.sql` | [`gerado/npc_definition.md`](gerado/npc_definition.md) |
| `content.npc_shop_item` | `0016_content_world.sql` | [`gerado/npc_shop_item.md`](gerado/npc_shop_item.md) |
| `content.npc_template` | `0016_content_world.sql` | [`gerado/npc_template.md`](gerado/npc_template.md) |
| `content.quest` | `0021_content_quests_events.sql` | [`gerado/quest.md`](gerado/quest.md) |
| `content.quest_reward` | `0021_content_quests_events.sql` | [`gerado/quest_reward.md`](gerado/quest_reward.md) |
| `content.quest_step` | `0021_content_quests_events.sql` | [`gerado/quest_step.md`](gerado/quest_step.md) |
| `content.refine_gem_effect` | `0017_content_rules.sql` | [`gerado/refine_gem_effect.md`](gerado/refine_gem_effect.md) |
| `content.refine_rate` | `0017_content_rules.sql` | [`gerado/refine_rate.md`](gerado/refine_rate.md) |
| `content.refine_rate_override` | `0018_content_overrides.sql` | [`gerado/refine_rate_override.md`](gerado/refine_rate_override.md) |
| `content.region` | `0016_content_world.sql` | [`gerado/region.md`](gerado/region.md) |
| `content.sanc_rate` | `0017_content_rules.sql` | [`gerado/sanc_rate.md`](gerado/sanc_rate.md) |
| `content.sanc_rate_override` | `0018_content_overrides.sql` | [`gerado/sanc_rate_override.md`](gerado/sanc_rate_override.md) |
| `content.skill_catalog` | `0015_content_skill.sql` | [`gerado/skill_catalog.md`](gerado/skill_catalog.md) |
| `content.skill_lineage` | `0013_content_taxonomy.sql` | [`gerado/skill_lineage.md`](gerado/skill_lineage.md) |
| `content.teleport_route` | `0019_content_maps.sql` | [`gerado/teleport_route.md`](gerado/teleport_route.md) |
| `content.world_event` | `0021_content_quests_events.sql` | [`gerado/world_event.md`](gerado/world_event.md) |
| `content.world_item_seed` | `0016_content_world.sql` | [`gerado/world_item_seed.md`](gerado/world_item_seed.md) |
| `game.account` | `0005_game_account.sql` | [`gerado/account.md`](gerado/account.md) |
| `game.account_ledger` | `0005_game_account.sql` | [`gerado/account_ledger.md`](gerado/account_ledger.md) |
| `game.account_moderation` | `0005_game_account.sql` | [`gerado/account_moderation.md`](gerado/account_moderation.md) |
| `game.account_wallet` | `0005_game_account.sql` | [`gerado/account_wallet.md`](gerado/account_wallet.md) |
| `game.arena_match` | `0022_game_quests_events.sql` | [`gerado/arena_match.md`](gerado/arena_match.md) |
| `game.arena_round` | `0022_game_quests_events.sql` | [`gerado/arena_round.md`](gerado/arena_round.md) |
| `game.arena_score` | `0022_game_quests_events.sql` | [`gerado/arena_score.md`](gerado/arena_score.md) |
| `game.castle_state` | `0022_game_quests_events.sql` | [`gerado/castle_state.md`](gerado/castle_state.md) |
| `game.channel_handoff` | `0039_channel_handoff.sql` | [`gerado/channel_handoff.md`](gerado/channel_handoff.md) |
| `game.character` | `0006_game_character.sql` | [`gerado/character.md`](gerado/character.md) |
| `game.character_affect` | `0008_game_skills.sql` | [`gerado/character_affect.md`](gerado/character_affect.md) |
| `game.character_chaos` | `0008_game_skills.sql` | [`gerado/character_chaos.md`](gerado/character_chaos.md) |
| `game.character_item` | `0009_game_inventory.sql` | [`gerado/character_item.md`](gerado/character_item.md) |
| `game.character_learned_skill` | `0008_game_skills.sql` | [`gerado/character_learned_skill.md`](gerado/character_learned_skill.md) |
| `game.character_lineage` | `0008_game_skills.sql` | [`gerado/character_lineage.md`](gerado/character_lineage.md) |
| `game.character_quest` | `0022_game_quests_events.sql` | [`gerado/character_quest.md`](gerado/character_quest.md) |
| `game.character_scores` | `0006_game_character.sql` | [`gerado/character_scores.md`](gerado/character_scores.md) |
| `game.character_short_skill` | `0006_game_character.sql` | [`gerado/character_short_skill.md`](gerado/character_short_skill.md) |
| `game.character_skill` | `0008_game_skills.sql` | [`gerado/character_skill.md`](gerado/character_skill.md) |
| `game.character_special` | `0006_game_character.sql` | [`gerado/character_special.md`](gerado/character_special.md) |
| `game.character_status` | `0006_game_character.sql` | [`gerado/character_status.md`](gerado/character_status.md) |
| `game.city` | `0011_game_economy.sql` | [`gerado/city.md`](gerado/city.md) |
| `game.city_tax_ledger` | `0011_game_economy.sql` | [`gerado/city_tax_ledger.md`](gerado/city_tax_ledger.md) |
| `game.event_participation` | `0022_game_quests_events.sql` | [`gerado/event_participation.md`](gerado/event_participation.md) |
| `game.guild` | `0010_game_guild.sql` | [`gerado/guild.md`](gerado/guild.md) |
| `game.guild_member` | `0010_game_guild.sql` | [`gerado/guild_member.md`](gerado/guild_member.md) |
| `game.guild_relation` | `0010_game_guild.sql` | [`gerado/guild_relation.md`](gerado/guild_relation.md) |
| `game.guild_tower` | `0010_game_guild.sql` | [`gerado/guild_tower.md`](gerado/guild_tower.md) |
| `game.item_price` | `0011_game_economy.sql` | [`gerado/item_price.md`](gerado/item_price.md) |
| `game.kefra_state` | `0022_game_quests_events.sql` | [`gerado/kefra_state.md`](gerado/kefra_state.md) |
| `game.level_item_claim` | `0042_level_item_claim.sql` | [`gerado/level_item_claim.md`](gerado/level_item_claim.md) |
| `game.market_escrow` | `0028_portal_market.sql` | [`gerado/market_escrow.md`](gerado/market_escrow.md) |
| `game.personal_shop` | `0011_game_economy.sql` | [`gerado/personal_shop.md`](gerado/personal_shop.md) |
| `game.pin_reset` | `0005_game_account.sql` | [`gerado/pin_reset.md`](gerado/pin_reset.md) |
| `game.refine_pity` | `0009_game_inventory.sql` | [`gerado/refine_pity.md`](gerado/refine_pity.md) |
| `game.server_channel` | `0007_game_session.sql` | [`gerado/server_channel.md`](gerado/server_channel.md) |
| `game.session` | `0007_game_session.sql` | [`gerado/session.md`](gerado/session.md) |
| `game.vault_item` | `0009_game_inventory.sql` | [`gerado/vault_item.md`](gerado/vault_item.md) |
| `ops.audit_log` | `0002_ops_audit.sql` | [`gerado/audit_log.md`](gerado/audit_log.md) |
| `ops.config_change` | `0002_ops_audit.sql` | [`gerado/config_change.md`](gerado/config_change.md) |
| `ops.config_revision` | `0002_ops_audit.sql` | [`gerado/config_revision.md`](gerado/config_revision.md) |
| `ops.delivery_queue` | `0012_ops_delivery.sql` | [`gerado/delivery_queue.md`](gerado/delivery_queue.md) |
| `ops.idempotency_record` | `0027_ops_idempotency.sql` | [`gerado/idempotency_record.md`](gerado/idempotency_record.md) |
| `ops.login_attempt` | `0002_ops_audit.sql` | [`gerado/login_attempt.md`](gerado/login_attempt.md) |
| `portal.banner` | `0024_portal_content.sql` | [`gerado/banner.md`](gerado/banner.md) |
| `portal.daily_reward_claim` | `0011_game_economy.sql` | [`gerado/daily_reward_claim.md`](gerado/daily_reward_claim.md) |
| `portal.daily_reward_item` | `0011_game_economy.sql` | [`gerado/daily_reward_item.md`](gerado/daily_reward_item.md) |
| `portal.donate_credit` | `0011_game_economy.sql` | [`gerado/donate_credit.md`](gerado/donate_credit.md) |
| `portal.donate_debit` | `0011_game_economy.sql` | [`gerado/donate_debit.md`](gerado/donate_debit.md) |
| `portal.donate_shop_item` | `0011_game_economy.sql` | [`gerado/donate_shop_item.md`](gerado/donate_shop_item.md) |
| `portal.guide` | `0024_portal_content.sql` | [`gerado/guide.md`](gerado/guide.md) |
| `portal.kingdom_cape_price` | `0011_game_economy.sql` | [`gerado/kingdom_cape_price.md`](gerado/kingdom_cape_price.md) |
| `portal.launcher_release` | `0024_portal_content.sql` | [`gerado/launcher_release.md`](gerado/launcher_release.md) |
| `portal.market_bid` | `0028_portal_market.sql` | [`gerado/market_bid.md`](gerado/market_bid.md) |
| `portal.market_dispute` | `0028_portal_market.sql` | [`gerado/market_dispute.md`](gerado/market_dispute.md) |
| `portal.market_fee_rule` | `0028_portal_market.sql` | [`gerado/market_fee_rule.md`](gerado/market_fee_rule.md) |
| `portal.market_ledger` | `0028_portal_market.sql` | [`gerado/market_ledger.md`](gerado/market_ledger.md) |
| `portal.market_listing` | `0028_portal_market.sql` | [`gerado/market_listing.md`](gerado/market_listing.md) |
| `portal.market_notification` | `0028_portal_market.sql` | [`gerado/market_notification.md`](gerado/market_notification.md) |
| `portal.market_reputation` | `0028_portal_market.sql` | [`gerado/market_reputation.md`](gerado/market_reputation.md) |
| `portal.market_review` | `0028_portal_market.sql` | [`gerado/market_review.md`](gerado/market_review.md) |
| `portal.market_transaction` | `0028_portal_market.sql` | [`gerado/market_transaction.md`](gerado/market_transaction.md) |
| `portal.market_wallet` | `0028_portal_market.sql` | [`gerado/market_wallet.md`](gerado/market_wallet.md) |
| `portal.news` | `0024_portal_content.sql` | [`gerado/news.md`](gerado/news.md) |
| `portal.person` | `0003_portal_person.sql` | [`gerado/person.md`](gerado/person.md) |
| `portal.person_authenticator` | `0025_portal_mfa.sql` | [`gerado/person_authenticator.md`](gerado/person_authenticator.md) |
| `portal.person_consent` | `0003_portal_person.sql` | [`gerado/person_consent.md`](gerado/person_consent.md) |
| `portal.person_profile` | `0003_portal_person.sql` | [`gerado/person_profile.md`](gerado/person_profile.md) |
| `portal.person_session` | `0004_portal_access.sql` | [`gerado/person_session.md`](gerado/person_session.md) |
| `portal.person_token` | `0004_portal_access.sql` | [`gerado/person_token.md`](gerado/person_token.md) |

Total: **111** tabelas; a série tem 42 arquivos `.sql`.
