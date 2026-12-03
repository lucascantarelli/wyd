-- 0016_seed_taxonomy: taxonomia do conteúdo (20 sistemas, 6 classes, 13 linhagens, 16 categorias)
--
-- Fonte reconferida em 2026-12-03: staging `wyd_legacy` carregado de
-- `deprecated/crates/wyd-db/migrations/0017_seed_taxonomia.sql` (sha256
-- 51327c14202532658cd7f813d140d139750701bad726d47a5f9cd674eb17b9cc), por sua vez
-- gerado do dataset do cliente 7662. Comando: awk das seções `up` + psql.
-- Contagens medidas no staging, iguais às do checklist: 20/6/13/16.
-- Campos sem coluna no schema novo (category/description/role/slot/class_code) ficam fora.

-- migrate:up
INSERT INTO content.game_system (slug, name) VALUES
('armazem', 'Armazém'),
('castelo', 'Castelo'),
('combate', 'Combate'),
('craft', 'Craft'),
('diaria', 'Recompensa diária'),
('donate', 'Donate'),
('drop', 'Drop'),
('evento', 'Eventos'),
('guerra_guilda', 'Guerra de guilda'),
('guilda', 'Guilda'),
('loja', 'Loja de NPC'),
('mix', 'Mix'),
('montaria', 'Montaria'),
('mundo', 'Mundo'),
('progressao', 'Progressão'),
('quest', 'Quests'),
('refino', 'Refino'),
('reino', 'Reinos'),
('replecao', 'Repleção'),
('teleporte', 'Teleporte');

INSERT INTO content.game_class (slug, name) VALUES
('arch', 'Arch'),
('beastmaster', 'BeastMaster'),
('common', 'Comum'),
('foema', 'Foema'),
('huntress', 'Huntress'),
('transknight', 'TransKnight');

INSERT INTO content.skill_lineage (slug, name) VALUES
('black_magic', 'Black Magic'),
('capture', 'Capture'),
('common', 'Comum'),
('elemental', 'Elemental'),
('evocation', 'Evocation'),
('faith', 'Faith'),
('magic_sword', 'Magic Sword'),
('nature', 'Nature'),
('special_magic', 'Special Magic'),
('survival', 'Survival'),
('trade', 'Trade'),
('trans', 'Trans'),
('white_magic', 'White Magic');

INSERT INTO content.item_kind (slug, name) VALUES
('accessory', 'Acessório'),
('ammo', 'Munição'),
('armor', 'Armadura'),
('boots', 'Botas'),
('cash', 'Item premium'),
('cloak', 'Manto/Capa'),
('consumable', 'Consumível'),
('container', 'Caixa/Pacote'),
('cosmetic', 'Cosmético'),
('gloves', 'Luvas'),
('helmet', 'Elmo'),
('material', 'Material'),
('misc', 'Diversos'),
('quest', 'Item de quest'),
('shield', 'Escudo'),
('weapon', 'Arma');

-- migrate:down
DELETE FROM content.item_kind;
DELETE FROM content.skill_lineage;
DELETE FROM content.game_class;
DELETE FROM content.game_system;
