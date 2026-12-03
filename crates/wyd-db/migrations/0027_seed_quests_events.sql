-- 0027_seed_quests_events: quest de campo, calendário de eventos, arenas e NPCs do Campo de Treinamento
--
-- Também sela a versão de conteúdo da série: os seis seeds (0016, 0017, 0018, 0020, 0023 e 0027)
-- fecham a linha única de `content_version` em 7, como previsto no plano. O `0020` permanece
-- intocado; a linha é gravada no último seed da ordem.
--
-- Fonte reconferida em 2026-12-03: staging `wyd_legacy` com `0044_seed_quest_campo.sql`
-- (7263edd3...), `0046_seed_campo_treinamento.sql` (1e3cba81...), `0049_seed_campo_sephira.sql`
-- (7102d17b...), `0013_quests.sql`/`0014_eventos.sql` e `0015_arena.sql`.
-- Contagens medidas: 1 quest, 4 passos, 3 recompensas, 3 eventos, 3 agendas, 2 arenas e
-- 11 NPCs do Campo (6.301–6.311, fora do snapshot de 6.100 de 0020).
-- `event_schedule.start_time` vira `start_minute` (hora×60+minuto); `content_source`/
-- `confidence` não existem nas tabelas novas.

-- migrate:up
INSERT INTO content.quest (code, name, kind, min_level, class_code, repeatable, cooldown_seconds, requires, description) VALUES
('campo_de_treinamento', 'Campo de Treinamento', 'main', 1, NULL, false, 0, '{}'::text[], 'Quatro treinadores, tres portoes e o Guerreiro Orc. Limite de nivel 1 a 35.');

INSERT INTO content.quest_step (quest_code, step, objective, target_id, count, map_id, pos_x, pos_y, description) VALUES
('campo_de_treinamento', 1, 'collect', 451, 1, NULL, NULL, NULL, 'Entregar a Chave da Primeira Porta ao primeiro treinador'),
('campo_de_treinamento', 2, 'collect', 452, 1, NULL, NULL, NULL, 'Entregar a Chave da Segunda Porta ao segundo treinador'),
('campo_de_treinamento', 3, 'collect', 453, 1, NULL, NULL, NULL, 'Entregar a Chave da Ultima Porta ao terceiro treinador'),
('campo_de_treinamento', 4, 'collect', 524, 1, NULL, NULL, NULL, 'Entregar o Emblema Orc ao Chefe de Treino');

INSERT INTO content.quest_reward (quest_code, kind, item_index, amount) VALUES
('campo_de_treinamento', 'item', 481, 1),
('campo_de_treinamento', 'item', 652, 1),
('campo_de_treinamento', 'item', 682, 1);

INSERT INTO content.world_event (code, name, kind, enabled, requires_city, description) VALUES
('city_war', 'Guerra de Cidades', 'city_war', true, false, 'Aposta na sexta, guerra no domingo; 14 membros por guilda por cidade.'),
('kefra', 'Kefra', 'kefra', true, false, 'Respawn fixo no sábado; +100 de fama para a guilda que matar.'),
('noatun', 'Guerra de Noatun', 'noatun', true, true, 'Quinzenal, 3 rounds no Altar de Thor; só entra quem tem cidade no servidor.');

INSERT INTO content.event_schedule (event_code, weekday, start_minute, duration_minutes, timezone, every_n_weeks, enabled) VALUES
('city_war', 0, 1200, 30, 'America/Sao_Paulo', 1, true),
('kefra', 6, 840, 60, 'America/Sao_Paulo', 1, true),
('noatun', 0, 1260, 60, 'America/Sao_Paulo', 2, true);

INSERT INTO content.arena (code, name, kind, team_size, rounds, round_ms, respawns, min_level, no_drop, enabled) VALUES
('arena_real', 'Arena Real', 'royal', 16, 3, 300000, 1, 200, true, true),
('battle_royale', 'Battle Royale', 'battle_royale', 16, 3, 300000, 1, 200, true, true);

INSERT INTO content.npc_definition (id, slug, template_name, display_name, enabled, map_id, pos_x, pos_y, route_type, merchant, origin, generator_index, follower_template, minute_generate, min_group, max_group, max_num_mob, formation, generator_data) VALUES
(6301, 'campo_treinador_1', 'FirstTrainer', 'Primeiro Treinador', true, 0, 2077, 2017, 0, 36, 'custom', NULL, '', 0, 0, 0, 1, 0, '{}'::jsonb),
(6302, 'campo_treinador_2', 'SecondTrainer', 'Segundo Treinador', true, 0, 2144, 1989, 0, 40, 'custom', NULL, '', 0, 0, 0, 1, 0, '{}'::jsonb),
(6303, 'campo_treinador_3', 'ThirdTrainer', 'Terceiro Treinador', true, 0, 2082, 1966, 0, 41, 'custom', NULL, '', 0, 0, 0, 1, 0, '{}'::jsonb),
(6304, 'campo_chefe_treino', 'TrainerChief', 'Chefe de Treino', true, 0, 2122, 2041, 0, 100, 'custom', NULL, '', 0, 0, 0, 1, 0, '{}'::jsonb),
(6305, 'campo_unicorn', 'Unicorn', 'Unicorn', true, 0, 2130, 2040, 0, 0, 'custom', NULL, '', 0, 0, 0, 1, 0, '{}'::jsonb),
(6306, 'campo_cabuncle', 'Cabuncle', 'Cabuncle Wind', true, 0, 2131, 2033, 0, 0, 'custom', NULL, '', 0, 0, 0, 1, 0, '{}'::jsonb),
(6307, 'campo_gremlin_decoy', 'GremlinDecoy', 'Gremlin Decoy', true, 0, 2076, 2022, 0, 0, 'custom', NULL, '', 0, 0, 0, 1, 0, '{}'::jsonb),
(6308, 'campo_giant_crill', 'GiantCrill', 'Giant Crill', true, 0, 2146, 1997, 0, 0, 'custom', NULL, '', 0, 0, 0, 1, 0, '{}'::jsonb),
(6309, 'campo_orc_sniper', 'OrcSniper', 'Orc Sniper', true, 0, 2078, 1971, 0, 0, 'custom', NULL, '', 0, 0, 0, 1, 0, '{}'::jsonb),
(6310, 'campo_orc_warrior', 'OrcWarrior', 'Guerreiro Orc', true, 0, 2135, 1948, 0, 0, 'custom', NULL, '', 0, 0, 0, 1, 0, '{}'::jsonb),
(6311, 'campo_sephira_9', 'Refinacoes', 'Sephira +9', true, 0, 2133, 2040, 0, 0, 'custom', NULL, '', 0, 0, 0, 1, 0, '{}'::jsonb);

-- Fecha a versão de conteúdo da série; esta linha pertence ao bloco `up` corrente.
INSERT INTO content.content_version (id, version, note)
VALUES (1, 7, 'seeds 0016, 0017, 0018, 0020, 0023 e 0027 aplicados')
ON CONFLICT (id) DO UPDATE SET
    version = EXCLUDED.version,
    note = EXCLUDED.note,
    applied_at = now();

-- migrate:down
DELETE FROM content.npc_definition WHERE id BETWEEN 6301 AND 6311;
DELETE FROM content.arena;
DELETE FROM content.event_schedule;
DELETE FROM content.world_event;
DELETE FROM content.quest_reward;
DELETE FROM content.quest_step;
DELETE FROM content.quest;
DELETE FROM content.content_version WHERE id = 1;
