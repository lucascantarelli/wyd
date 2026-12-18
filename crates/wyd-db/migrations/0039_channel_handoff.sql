-- migrate:up
-- Consumo durável do token de troca de canal (`/srv`): o digest SHA-256 do token
-- é a chave; a linha sobrevive ao reinício do processo destino e barra replay.
CREATE TABLE game.channel_handoff (
    token_digest BYTEA NOT NULL,
    group_id     SMALLINT NOT NULL,
    channel      SMALLINT NOT NULL,
    expires_at   BIGINT NOT NULL,
    consumed_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT pk_channel_handoff PRIMARY KEY (token_digest),
    CONSTRAINT ck_channel_handoff_digest CHECK (octet_length(token_digest) = 32),
    CONSTRAINT ck_channel_handoff_grupo CHECK (group_id BETWEEN 0 AND 9),
    CONSTRAINT ck_channel_handoff_canal CHECK (channel BETWEEN 1 AND 10),
    CONSTRAINT ck_channel_handoff_expira CHECK (expires_at > 0)
);
CREATE INDEX ix_channel_handoff_expira ON game.channel_handoff (expires_at);

-- migrate:down
DROP TABLE game.channel_handoff;
