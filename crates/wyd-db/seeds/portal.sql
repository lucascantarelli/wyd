\getenv admin_email WYD_ADMIN_EMAIL
\getenv admin_accounts WYD_ADMIN_ACCOUNTS
\getenv login_account WYD_SERVER_LOGIN_USER

CREATE TEMP TABLE seed_staff (ordem SMALLINT PRIMARY KEY, login TEXT NOT NULL);
INSERT INTO seed_staff
SELECT ordem::SMALLINT, login
  FROM jsonb_array_elements_text(:'admin_accounts'::JSONB)
       WITH ORDINALITY AS t(login, ordem);

-- SEED: portal. Fora da série de migrations.
-- Conteúdo de CMS e economia do portal para o ambiente de desenvolvimento.
-- Idempotente: cada bloco usa a chave natural (slug, canal+versão, dia, item, chave de
-- idempotência) e completa só as linhas que faltam; a segunda execução não duplica.
-- Roda depois de `staff.sql` e `dev.sql`: o autor de cada conteúdo é a pessoa de `WYD_ADMIN_EMAIL`;
-- os logins das contas vêm de `WYD_ADMIN_ACCOUNTS` e `WYD_SERVER_LOGIN_USER`, nunca de nome fixo.
-- `banner.featured_character_id` nasce nulo porque `personagens.sql` roda depois; esse arquivo
-- preenche as vagas de home no fim dele.

-- 1. Notícias: 6 publicadas (uma fixada), 1 rascunho e 1 arquivada.
WITH noticia (slug, title, summary, body_md, cover_url, status, pinned,
              published_at, archived_at, autor) AS (VALUES
    ('manutencao-programada-de-dezembro',
     'Manutenção programada de dezembro',
     'O servidor fica fora do ar por duas horas na madrugada de 20 de dezembro.',
     E'A manutenção de 20 de dezembro começa às 03:00 UTC e termina às 05:00 UTC.\n\nO servidor de jogo e o portal param juntos. A entrega da fila do `wyd-admin` continua depois da volta, sem perder pedido. Nenhum item do mercado é vendido durante a janela.',
     'https://cdn.wyd.local/noticias/manutencao-dezembro.png',
     'published', TRUE, TIMESTAMPTZ '2026-12-12 09:00+00', NULL, :'admin_email'),
    ('temporada-de-inverno-comeca',
     'Temporada de inverno começa',
     'Novas recompensas diárias e o retorno do chefe de gelo.',
     E'A temporada de inverno vale de 10 de dezembro a 10 de janeiro.\n\nA recompensa diária ganha o sétimo dia com 50.000 de ouro. O chefe de gelo volta ao mapa de campo com o mesmo horário de geração de 2025.',
     'https://cdn.wyd.local/noticias/inverno.png',
     'published', FALSE, TIMESTAMPTZ '2026-12-10 12:00+00', NULL, :'admin_email'),
    ('novo-canal-verde-aberto',
     'Novo canal verde aberto',
     'O canal 2 do grupo 1 recebe personagens de nível 1 a 50.',
     E'O canal verde do grupo 1 está aberto em 127.0.0.3:7102.\n\nEle usa a mesma instalação do canal normal, com 1.000 sessões e sem manutenção. O canal existe para testar a entrada de personagem novo sem disputar espaço com o canal principal.',
     'https://cdn.wyd.local/noticias/canal-verde.png',
     'published', FALSE, TIMESTAMPTZ '2026-12-05 15:30+00', NULL, :'admin_email'),
    ('rebalanceamento-de-refino',
     'Rebalanceamento de refino',
     'A taxa de composição do passo 10 sobe de 28% para 30%.',
     E'A taxa de composição do passo 10 passa a 3.000 bps. Os passos 12 a 15 não mudam.\n\nA tabela `content.refine_rate` é a fonte do cálculo. O `accessory_refine_rule` continua valendo para brinco, colar, cinto e amuleto.',
     'https://cdn.wyd.local/noticias/refino.png',
     'published', FALSE, TIMESTAMPTZ '2026-11-28 11:00+00', NULL, :'admin_email'),
    ('evento-de-guildas-de-dezembro',
     'Evento de guildas de dezembro',
     'A torre de guildas fica aberta no fim de semana de 19 e 20 de dezembro.',
     E'A torre de guildas abre no sábado às 18:00 UTC e fecha no domingo às 22:00 UTC.\n\nA guilda dona da torre recebe o imposto da cidade de Noatun. A aliança entre guildas vale só para o canal normal.',
     'https://cdn.wyd.local/noticias/guildas.png',
     'published', FALSE, TIMESTAMPTZ '2026-11-25 18:00+00', NULL, :'admin_email'),
    ('mercado-do-portal-chega-ao-jogo',
     'Mercado do portal chega ao jogo',
     'Anúncio, lance e custódia de item passam a valer no portal.',
     E'O mercado do portal está aberto para venda direta e leilão.\n\nTodo anúncio ativo tem custódia do item em `game.market_escrow`. A taxa de 300 bps vale desde 1 de dezembro; a regra antiga de 500 bps fica no histórico.',
     'https://cdn.wyd.local/noticias/mercado.png',
     'published', FALSE, TIMESTAMPTZ '2026-11-20 10:00+00', NULL, :'admin_email'),
    ('guia-de-boas-vindas-em-revisao',
     'Guia de boas-vindas em revisão',
     'Texto de entrada para o jogador novo, ainda sem publicação.',
     E'Rascunho do guia de entrada. Falta revisar o passo de criação de conta e o primeiro teleporte.',
     NULL,
     'draft', FALSE, NULL, NULL, :'admin_email'),
    ('beta-de-novembro-encerrado',
     'Beta de novembro encerrado',
     'O beta fechado de novembro terminou e o servidor de teste foi desligado.',
     E'O beta de novembro recebeu 40 contas de teste e terminou em 30 de novembro.\n\nAs contas do beta foram desligadas. Nenhum personagem do beta entrou no ambiente atual.',
     'https://cdn.wyd.local/noticias/beta-novembro.png',
     'archived', FALSE, TIMESTAMPTZ '2026-11-15 09:00+00',
     TIMESTAMPTZ '2026-12-01 09:00+00', :'admin_email')
)
INSERT INTO portal.news
    (slug, title, summary, body_md, cover_url, status, pinned,
     published_at, archived_at, author_person_id, updated_by_person_id)
SELECT n.slug, n.title, n.summary, n.body_md, n.cover_url, n.status, n.pinned,
       n.published_at, n.archived_at, p.id, p.id
  FROM noticia n
  JOIN portal.person p ON p.email_fold = n.autor
ON CONFLICT (slug) DO NOTHING;

-- 2. Banners: um por vaga. O personagem em destaque entra no fim de `personagens.sql`.
INSERT INTO portal.banner
    (slot, title, subtitle, image_url, link_url, priority, enabled,
     starts_at, ends_at, author_person_id)
SELECT v.slot, v.title, v.subtitle, v.image_url, v.link_url, v.priority, v.enabled,
       v.starts_at, v.ends_at, p.id
  FROM (VALUES
    ('home_hero', 'Temporada de inverno', 'Recompensas diárias até 10 de janeiro',
     'https://cdn.wyd.local/banners/inverno-hero.png', 'https://wyd.local/noticias/temporada-de-inverno-comeca',
     10::SMALLINT, TRUE, TIMESTAMPTZ '2026-12-01 00:00+00', TIMESTAMPTZ '2027-01-10 00:00+00', :'admin_email'),
    ('home_side', 'Mercado aberto', 'Venda direta e leilão com custódia',
     'https://cdn.wyd.local/banners/mercado-side.png', 'https://wyd.local/mercado',
     20::SMALLINT, TRUE, TIMESTAMPTZ '2026-11-20 00:00+00', NULL, :'admin_email'),
    ('login', 'Volte ao reino', 'Canal normal com 1.000 sessões',
     'https://cdn.wyd.local/banners/login.png', 'https://wyd.local/entrar',
     30::SMALLINT, TRUE, TIMESTAMPTZ '2026-11-01 00:00+00', NULL, :'admin_email'),
    ('launcher', 'Launcher 7662.3.0', 'Atualização obrigatória para jogar',
     'https://cdn.wyd.local/banners/launcher.png', 'https://wyd.local/launcher',
     40::SMALLINT, FALSE, TIMESTAMPTZ '2026-12-01 00:00+00', NULL, :'admin_email')
  ) AS v(slot, title, subtitle, image_url, link_url, priority, enabled, starts_at, ends_at, autor)
  JOIN portal.person p ON p.email_fold = v.autor
 WHERE NOT EXISTS (SELECT 1 FROM portal.banner b WHERE b.slot = v.slot);

-- 3. Guias: 5 publicados e 1 rascunho.
WITH guia (slug, category, title, body_md, status, published_at, autor, revisor) AS (VALUES
    ('primeiros-passos', 'iniciante', 'Primeiros passos no reino',
     E'1. Crie a conta no portal e confirme o e-mail.\n2. Escolha um personagem e entre no canal normal.\n3. Fale com o NPC de treino e pegue a primeira arma.\n4. Use a recompensa diária para comprar poções.',
     'published', TIMESTAMPTZ '2026-11-20 10:00+00', :'admin_email', :'admin_email'),
    ('escolha-de-classe', 'classes', 'Como escolher a classe',
     E'TransKnight usa espada e escudo. Foema usa cajado e magia. BeastMaster invoca feras. Huntress ataca à distância.\n\nA classe define a arma, a máscara de skills e a linhagem inicial.',
     'published', TIMESTAMPTZ '2026-11-21 10:00+00', :'admin_email', :'admin_email'),
    ('refino-de-item', 'refino', 'Refino de item passo a passo',
     E'1. Junte a poeira do refino e o item no NPC de refino.\n2. Escolha o passo. A taxa vem de `content.refine_rate`.\n3. A partir do passo 10, item comum aceita gema; Ancient não exige o passo 10.',
     'published', TIMESTAMPTZ '2026-11-22 10:00+00', :'admin_email', :'admin_email'),
    ('mercado-e-custodia', 'mercado', 'Vender e comprar no mercado',
     E'1. Coloque o item em custódia no anúncio.\n2. Defina preço e taxa. A taxa vigente é de 300 bps.\n3. No leilão, o maior lance vence no prazo.\n4. O saldo do portal fecha com o extrato da carteira.',
     'published', TIMESTAMPTZ '2026-11-23 10:00+00', :'admin_email', :'admin_email'),
    ('pvp-e-guilda', 'pvp', 'PvP e guerra de guildas',
     E'A torre de guildas abre no fim de semana. A guilda dona recebe o imposto da cidade.\n\nAliança e guerra ficam em `game.guild_relation`. O personagem só entra em uma guilda.',
     'published', TIMESTAMPTZ '2026-11-24 10:00+00', :'admin_email', :'admin_email'),
    ('guia-de-quests', 'quests', 'Quests do reino',
     E'Rascunho: lista de quests por nível e recompensa. Falta conferir a quest de nível 50.',
     'draft', NULL, :'admin_email', NULL)
)
INSERT INTO portal.guide
    (slug, category, title, body_md, status, published_at,
     author_person_id, updated_by_person_id)
SELECT g.slug, g.category, g.title, g.body_md, g.status, g.published_at,
       a.id, COALESCE(r.id, a.id)
  FROM guia g
  JOIN portal.person a ON a.email_fold = g.autor
  LEFT JOIN portal.person r ON r.email_fold = g.revisor
ON CONFLICT (slug) DO NOTHING;

-- 4. Launcher: stable publicada, stable em rascunho e beta publicada.
INSERT INTO portal.launcher_release
    (channel, version, manifest_url, manifest_sha256, min_version, notes_md,
     status, released_at, published_by_person_id)
SELECT v.channel, v.version, v.manifest_url, v.manifest_sha256, v.min_version, v.notes_md,
       v.status, v.released_at, p.id
  FROM (VALUES
    ('stable', '7662.3.0', 'https://cdn.wyd.local/launcher/stable/7662.3.0/manifest.json',
     'c351749cda3cd0d78074b6512748ff775a16a76d7af8bd849bc450d8696f329c',
     '7662.0.0', 'Correção do login e do canal verde.',
     'published', TIMESTAMPTZ '2026-12-01 08:00+00', :'admin_email'),
    ('stable', '7662.4.0-rc.1', 'https://cdn.wyd.local/launcher/stable/7662.4.0-rc.1/manifest.json',
     '04407ca51eddec0d7574c6e999e2526a36269ab1608a928d8c0baab5ed63e178',
     '7662.3.0', 'Rascunho do próximo stable.',
     'draft', NULL, :'admin_email'),
    ('beta', '7663.0.0-beta.2', 'https://cdn.wyd.local/launcher/beta/7663.0.0-beta.2/manifest.json',
     'f3336b1a6392134c9b7e33d744fee3f929b9f1cdb8643d7c8f7846d8d635897c',
     '7662.3.0', 'Beta do cliente 7663 com o mercado novo.',
     'published', TIMESTAMPTZ '2026-12-05 08:00+00', :'admin_email')
  ) AS v(channel, version, manifest_url, manifest_sha256, min_version, notes_md, status, released_at, autor)
  JOIN portal.person p ON p.email_fold = v.autor
ON CONFLICT (channel, version) DO NOTHING;

-- 5. Recompensa diária: dias 1 a 6 com item e dia 7 com ouro.
INSERT INTO portal.daily_reward_item (day, item_index, gold, qty, account_wide)
SELECT v.day, v.item_index, v.gold, v.qty, TRUE
  FROM (VALUES
    (1::SMALLINT, 400,  0::BIGINT, 3::SMALLINT),
    (2::SMALLINT, 401,  0::BIGINT, 2::SMALLINT),
    (3::SMALLINT, 405,  0::BIGINT, 3::SMALLINT),
    (4::SMALLINT, 428,  0::BIGINT, 1::SMALLINT),
    (5::SMALLINT, 1103, 0::BIGINT, 1::SMALLINT),
    (6::SMALLINT, 591,  0::BIGINT, 1::SMALLINT),
    (7::SMALLINT, NULL, 50000::BIGINT, 1::SMALLINT)
  ) AS v(day, item_index, gold, qty)
 WHERE NOT EXISTS (SELECT 1 FROM portal.daily_reward_item r WHERE r.day = v.day);

-- 6. Resgates: três contas em dias diferentes.
INSERT INTO portal.daily_reward_claim (account_id, reward_item_id, claim_date)
SELECT a.id, r.id, v.claim_date
  FROM (VALUES
    ((SELECT login FROM seed_staff WHERE ordem = 1), 1::SMALLINT, DATE '2026-12-08'),
    ((SELECT login FROM seed_staff WHERE ordem = 2), 2::SMALLINT, DATE '2026-12-09'),
    (:'login_account', 3::SMALLINT, DATE '2026-12-10')
  ) AS v(login, dia, claim_date)
  JOIN game.account a ON a.login = v.login
  JOIN portal.daily_reward_item r ON r.day = v.dia
ON CONFLICT (account_id, claim_date) DO NOTHING;

-- 7. Loja de doação: 6 itens de catálogo com preço em crédito.
INSERT INTO portal.donate_shop_item (item_index, price_credits, duration_days, enabled)
SELECT v.item_index, v.price_credits, v.duration_days, TRUE
  FROM (VALUES
    (400,  100, NULL::SMALLINT),
    (405,  100, NULL::SMALLINT),
    (428,  250, NULL::SMALLINT),
    (572, 1500, 30::SMALLINT),
    (591, 1200, 30::SMALLINT),
    (1226, 900, 30::SMALLINT)
  ) AS v(item_index, price_credits, duration_days)
 WHERE NOT EXISTS (
       SELECT 1 FROM portal.donate_shop_item x WHERE x.item_index = v.item_index);

-- 8. Preço da capa de reino: linha única, versão 1.
INSERT INTO portal.kingdom_cape_price (id, version, hekalotia_cost, akelonia_cost)
VALUES (1, 1, 8, 8)
ON CONFLICT (id) DO NOTHING;

-- 9. Crédito de doação: quatro contas, uma chave de idempotência por linha.
INSERT INTO portal.donate_credit (idempotency_key, account_id, credits, created_by, created_at)
SELECT v.idem::UUID, a.id, v.credits, p.id, v.created_at
  FROM (VALUES
    ('11111111-1111-4111-8111-111111111111', (SELECT login FROM seed_staff WHERE ordem = 1),  5000::BIGINT, TIMESTAMPTZ '2026-12-01 10:00+00'),
    ('22222222-2222-4222-8222-222222222222', (SELECT login FROM seed_staff WHERE ordem = 2),  3000::BIGINT, TIMESTAMPTZ '2026-12-02 10:00+00'),
    ('33333333-3333-4333-8333-333333333333', :'login_account', 10000::BIGINT, TIMESTAMPTZ '2026-12-03 10:00+00'),
    ('44444444-4444-4444-8444-444444444444', (SELECT login FROM seed_staff WHERE ordem = 3),  2000::BIGINT, TIMESTAMPTZ '2026-12-04 10:00+00')
  ) AS v(idem, login, credits, created_at)
  JOIN portal.person p ON p.email_fold = :'admin_email'
  JOIN game.account a ON a.login = v.login
ON CONFLICT (idempotency_key) DO NOTHING;

-- 10. Débito de doação: gasto de loja das mesmas contas, sempre menor que o crédito.
INSERT INTO portal.donate_debit (idempotency_key, account_id, credits, reason, created_by, created_at)
SELECT v.idem::UUID, a.id, v.credits, 'shop_purchase', p.id, v.created_at
  FROM (VALUES
    ('55555555-5555-4555-8555-555555555555', (SELECT login FROM seed_staff WHERE ordem = 1),  1200::BIGINT, TIMESTAMPTZ '2026-12-06 10:00+00'),
    ('66666666-6666-4666-8666-666666666666', (SELECT login FROM seed_staff WHERE ordem = 2),   500::BIGINT, TIMESTAMPTZ '2026-12-07 10:00+00'),
    ('77777777-7777-4777-8777-777777777777', :'login_account', 4000::BIGINT, TIMESTAMPTZ '2026-12-08 10:00+00')
  ) AS v(idem, login, credits, created_at)
  JOIN game.account a ON a.login = v.login
  JOIN portal.person p ON p.email_fold = :'admin_email'
ON CONFLICT (idempotency_key) DO NOTHING;

-- 11. Perfil de exibição das duas pessoas de desenvolvimento. O cadastro do portal cria esta
-- linha; os seeds antigos criavam a pessoa direto e deixavam `person_profile` vazio.
INSERT INTO portal.person_profile (person_id, display_name)
SELECT p.id, v.display_name
  FROM (VALUES
    (lower(:'admin_email'),      'Admin WYD'),
    (lower(:'login_account') || '@teste.invalid',    'Aprendiz de Teste')
  ) AS v(email_fold, display_name)
  JOIN portal.person p ON p.email_fold = v.email_fold
ON CONFLICT (person_id) DO NOTHING;

-- 12. Consentimentos vivos de termos e privacidade, na versão padrão do portal. O cadastro
-- grava os dois; marketing fica fora porque o fluxo não o coleta. A checagem por pessoa e tipo
-- mantém a carga repetível e não cria segundo consentimento vivo.
INSERT INTO portal.person_consent (person_id, kind, version, granted_at)
SELECT p.id, v.kind, '2026-12-03', now()
  FROM (VALUES
    (lower(:'admin_email')),
    (lower(:'login_account') || '@teste.invalid')
  ) AS pessoa(email_fold)
  JOIN portal.person p ON p.email_fold = pessoa.email_fold
 CROSS JOIN (VALUES ('terms'), ('privacy')) AS v(kind)
 WHERE NOT EXISTS (
       SELECT 1 FROM portal.person_consent c
        WHERE c.person_id = p.id AND c.kind = v.kind AND c.revoked_at IS NULL);
