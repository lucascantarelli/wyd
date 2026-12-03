-- 0023_seed_rules: regras de refino, gemas, SANC, composição e acessório
--
-- Fonte reconferida em 2026-12-03: staging `wyd_legacy` com `0022_seed_refino.sql`
-- (bbb15a04...), `0025_seed_sanc_rate.sql` (5e4d1a6e...), `0026_seed_sanc_rate_defaults.sql`
-- (20cd4895...), `0027_seed_combine.sql` (9d84bba3...) e `0038_seed_acessorio_refino.sql`
-- (cd141ca8...).
-- Contagens medidas: 15 refinos, 4 gemas, 36 células SANC, 36 valores de composição e 52
-- regras de acessório (15 das 67 ficam de fora: bônus de falha de 10% sem `fail_bonus_item`, e o
-- catálogo não tem o item Lágrima de Bahamut para preencher a FK). Evidência: `0038` linhas 24-52
-- declara Bahamut Tear a 10%, mas `item-list.json`/`Itemname.csv` do 7662 só têm 4118
-- `Lágrima_Angelical` (não Bahamut); `grep -rIn -i 'bahamut tear' deprecated` acha só comentários.
-- `0021_content_rules.sql` exige `fail_bonus_item IS NOT NULL OR fail_bonus_bps = 0`, então não há como
-- gravar os 10% sem inventar o item; as 15 linhas ficam fora até a fonte do item aparecer.
-- Os 4 códigos de gema (drop/pierce/exp/absorb) entram no lookup `content.item_effect`, porque
-- `fk_refine_gem_effect_codigo` aponta para ele e o vocabulário EF_* não os continha.
-- `sanc_rate.percent` (0–100) vira `rate_bps` (×100); `combine_value` separa `rate_bps`
-- (percentual ×100) de `coin` conforme `unit`; campos de fonte/nota não existem no schema novo.

-- migrate:up
INSERT INTO content.refine_rate (kind, step, rate_bps) VALUES
('compose', 10, 3000),
('compose', 12, 400),
('compose', 13, 300),
('compose', 14, 200),
('compose', 15, 100),
('dust', 1, 9000),
('dust', 2, 8500),
('dust', 3, 8000),
('dust', 4, 7500),
('dust', 5, 7000),
('dust', 6, 6500),
('dust', 7, 6000),
('dust', 8, 5500),
('dust', 9, 5000),
('dust', 11, 300);

INSERT INTO content.item_effect (slug, name) VALUES
    ('drop', 'Drop'), ('pierce', 'Perfuração'), ('exp', 'EXP'), ('absorb', 'Absorção')
ON CONFLICT (slug) DO NOTHING;
INSERT INTO content.refine_gem_effect (item_index, effect_code, flat_value, per_level_value, min_refine, max_refine, allows_ancient) VALUES
(3386, 'drop', 8, 0, 10, 15, true),
(3387, 'pierce', 0, 40, 10, 15, true),
(3388, 'exp', 2, 0, 10, 15, true),
(3389, 'absorb', 0, 40, 10, 15, true);

INSERT INTO content.sanc_rate (powder, refine_index, rate_bps) VALUES
('AMAGO', 0, 10000),
('AMAGO', 1, 8000),
('AMAGO', 2, 6000),
('AMAGO', 3, 4000),
('AMAGO', 4, 2000),
('AMAGO', 5, 1000),
('AMAGO', 6, 1000),
('AMAGO', 7, 1000),
('AMAGO', 8, 500),
('AMAGO', 9, 500),
('AMAGO', 10, 500),
('AMAGO', 11, 500),
('PL', 0, 10000),
('PL', 1, 10000),
('PL', 2, 10000),
('PL', 3, 10000),
('PL', 4, 10000),
('PL', 5, 10000),
('PL', 6, 8000),
('PL', 7, 7000),
('PL', 8, 7000),
('PL', 9, 1000),
('PL', 10, 0),
('PL', 11, 0),
('PO', 0, 10000),
('PO', 1, 10000),
('PO', 2, 10000),
('PO', 3, 8500),
('PO', 4, 7000),
('PO', 5, 4000),
('PO', 6, 0),
('PO', 7, 0),
('PO', 8, 0),
('PO', 9, 0),
('PO', 10, 0),
('PO', 11, 0);

INSERT INTO content.combine_value (family, key, rate_bps, coin) VALUES
('Aylin', 'BASE', 100, NULL),
('Aylin', 'CHANCE_BASE', 1000, NULL),
('Aylin', 'COST', NULL, 50000000),
('Compositor', 'BASE', 100, NULL),
('Compositor', 'ITEM_+7', 200, NULL),
('Compositor', 'ITEM_+8', 400, NULL),
('Compositor', 'ITEM_+9', 1000, NULL),
('Odin', 'CAPA_CELESTIAL', 10000, NULL),
('Odin', 'CELESTIAL', 3500, NULL),
('Odin', 'DESTRAVE_LV40', 10000, NULL),
('Odin', 'PEDRA_DA_FURIA', 10000, NULL),
('Odin', 'PISTA', 4000, NULL),
('Odin', 'PLUS12_BASE', 10000, NULL),
('Odin', 'PLUS12_MINUS_12', 200, NULL),
('Odin', 'PLUS12_MINUS_13', 300, NULL),
('Odin', 'PLUS12_MINUS_14', 400, NULL),
('Odin', 'PLUS12_MINUS_15', 500, NULL),
('Odin', 'PLUS12_REF_0', 200, NULL),
('Odin', 'PLUS12_REF_1', 300, NULL),
('Odin', 'PLUS12_REF_2', 400, NULL),
('Odin', 'PLUS12_REF_3', 500, NULL),
('Odin', 'PLUS12_REF_4', 600, NULL),
('Odin', 'PLUS12_REF_5', 700, NULL),
('Odin', 'PLUS12_REF_6', 800, NULL),
('Odin', 'PLUS12_REF_7', 900, NULL),
('Odin', 'PLUS12_REF_8', 1200, NULL),
('Odin', 'PLUS12_REF_9', 1500, NULL),
('Odin', 'PLUS12_RUNE', 100, NULL),
('Odin', 'SECRETA_AGUA', 10000, NULL),
('Odin', 'SECRETA_SOL', 10000, NULL),
('Odin', 'SECRETA_TERRA', 10000, NULL),
('Odin', 'SECRETA_VENTO', 10000, NULL),
('Odin', 'SEMENTE_CRISTAL', 10000, NULL),
('Odin', 'SETS', 10000, NULL),
('Powder', 'AMAGO', 10000, NULL),
('Powder', 'GEM_LEVEL', 1500, NULL);

INSERT INTO content.accessory_refine_rule (kind, recipe, step_from, step_to, rate_bps, fail_mode, fail_bonus_item, fail_bonus_bps, gold_cost, material_item, material_name, material_qty) VALUES
('belt', 'lac1', 0, 1, 6000, 'reset', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 1),
('belt', 'lac1', 1, 2, 6000, 'reset', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 1),
('belt', 'lac1', 2, 3, 6000, 'reset', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 1),
('belt', 'lac1', 3, 4, 6000, 'reset', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 1),
('belt', 'lac1', 4, 5, 6000, 'reset', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 1),
('belt', 'lac1', 5, 6, 6000, 'reset', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 1),
('belt', 'lac1', 6, 7, 3000, 'reset', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 1),
('belt', 'lac1', 7, 8, 3000, 'reset', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 1),
('belt', 'lac1', 8, 9, 3000, 'reset', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 1),
('belt', 'lac1', 9, 10, 3000, 'reset', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 1),
('belt', 'lac1', 10, 11, 3000, 'reset', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 1),
('belt', 'lac100', 0, 1, 7500, 'keep', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 100),
('belt', 'lac100', 1, 2, 7500, 'keep', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 100),
('belt', 'lac100', 2, 3, 7500, 'keep', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 100),
('belt', 'lac100', 3, 4, 7500, 'keep', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 100),
('belt', 'lac100', 4, 5, 7500, 'keep', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 100),
('belt', 'lac100', 5, 6, 5000, 'keep', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 100),
('belt', 'lac100', 6, 7, 5000, 'keep', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 100),
('belt', 'lac100', 7, 8, 2500, 'keep', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 100),
('belt', 'lac100', 8, 9, 2500, 'keep', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 100),
('belt', 'lac100', 9, 10, 2500, 'keep', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 100),
('belt', 'lac100', 10, 11, 1000, 'keep', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 100),
('belt', 'torvald', 11, 12, 2000, 'keep', NULL, 0, 10000000, NULL, 'Amunra Crystal', 1),
('belt', 'torvald', 12, 13, 1500, 'keep', NULL, 0, 10000000, NULL, 'Amunra Crystal', 1),
('belt', 'torvald', 13, 14, 1000, 'keep', NULL, 0, 10000000, NULL, 'Amunra Crystal', 1),
('belt', 'torvald', 14, 15, 500, 'keep', NULL, 0, 10000000, NULL, 'Amunra Crystal', 1),
('necklace', 'lac1', 0, 1, 6000, 'reset', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 1),
('necklace', 'lac1', 1, 2, 6000, 'reset', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 1),
('necklace', 'lac1', 2, 3, 6000, 'reset', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 1),
('necklace', 'lac1', 3, 4, 6000, 'reset', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 1),
('necklace', 'lac1', 4, 5, 6000, 'reset', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 1),
('necklace', 'lac1', 5, 6, 6000, 'reset', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 1),
('necklace', 'lac1', 6, 7, 3000, 'reset', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 1),
('necklace', 'lac1', 7, 8, 3000, 'reset', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 1),
('necklace', 'lac1', 8, 9, 3000, 'reset', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 1),
('necklace', 'lac1', 9, 10, 3000, 'reset', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 1),
('necklace', 'lac1', 10, 11, 3000, 'reset', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 1),
('necklace', 'lac100', 0, 1, 7500, 'keep', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 100),
('necklace', 'lac100', 1, 2, 7500, 'keep', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 100),
('necklace', 'lac100', 2, 3, 7500, 'keep', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 100),
('necklace', 'lac100', 3, 4, 7500, 'keep', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 100),
('necklace', 'lac100', 4, 5, 7500, 'keep', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 100),
('necklace', 'lac100', 5, 6, 5000, 'keep', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 100),
('necklace', 'lac100', 6, 7, 5000, 'keep', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 100),
('necklace', 'lac100', 7, 8, 2500, 'keep', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 100),
('necklace', 'lac100', 8, 9, 2500, 'keep', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 100),
('necklace', 'lac100', 9, 10, 2500, 'keep', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 100),
('necklace', 'lac100', 10, 11, 1000, 'keep', NULL, 0, 10000000, NULL, 'Poeira de Lactolerium', 100),
('necklace', 'torvald', 11, 12, 2000, 'keep', NULL, 0, 10000000, NULL, 'Amunra Crystal', 1),
('necklace', 'torvald', 12, 13, 1500, 'keep', NULL, 0, 10000000, NULL, 'Amunra Crystal', 1),
('necklace', 'torvald', 13, 14, 1000, 'keep', NULL, 0, 10000000, NULL, 'Amunra Crystal', 1),
('necklace', 'torvald', 14, 15, 500, 'keep', NULL, 0, 10000000, NULL, 'Amunra Crystal', 1);

-- migrate:down
DELETE FROM content.accessory_refine_rule;
DELETE FROM content.combine_value;
DELETE FROM content.sanc_rate;
DELETE FROM content.refine_gem_effect;
DELETE FROM content.refine_rate;
DELETE FROM content.item_effect WHERE slug IN ('drop', 'pierce', 'exp', 'absorb');
