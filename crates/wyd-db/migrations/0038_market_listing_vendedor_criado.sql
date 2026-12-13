-- migrate:up
-- Índice da listagem "meus anúncios" do portal (`portal.market/leitura.rs`, `meus`).
-- A consulta filtra `seller_account_id` e ordena por `created_at DESC`; sem este índice,
-- o plano medido em 2026-12-13 leu 5.000 linhas e ordenou 835 para devolver uma conta.
CREATE INDEX ix_market_listing_vendedor_criado
    ON portal.market_listing (seller_account_id, created_at DESC);

-- migrate:down
DROP INDEX portal.ix_market_listing_vendedor_criado;
