-- migrate:up
-- Índice de custódia retida por anúncio (`proposta-auditoria-do-banco.md` §4.2, Q4).
-- A conferência de custódia repetida filtra `listing_ref` com `state = 'retido'` e, sem este
-- índice, faz `Seq Scan` em `game.market_escrow` (medido: 3.001 linhas lidas para achar 1).
-- Índice parcial porque o filtro é fixo: só a custódia aberta é consultada.
CREATE INDEX ix_market_escrow_listing_retido
    ON game.market_escrow (listing_ref)
 WHERE state = 'retido';

-- migrate:down
DROP INDEX game.ix_market_escrow_listing_retido;
