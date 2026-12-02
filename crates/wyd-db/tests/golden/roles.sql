-- db/roles.sql — GERADO por `wyd-db provision render`. Não editar à mão.
-- Papéis do cluster e o schema `public` deste banco: uma vez por banco, reexecutar é no-op. Não é migration.
DO $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'wyd_owner') THEN
    CREATE ROLE wyd_owner NOLOGIN;
  END IF;
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'wyd_migrator') THEN
    CREATE ROLE wyd_migrator LOGIN;
  END IF;
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'wyd_game') THEN
    CREATE ROLE wyd_game LOGIN;
  END IF;
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'wyd_portal') THEN
    CREATE ROLE wyd_portal LOGIN;
  END IF;
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'wyd_admin') THEN
    CREATE ROLE wyd_admin LOGIN;
  END IF;
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'wyd_read') THEN
    CREATE ROLE wyd_read LOGIN;
  END IF;
END $$;

-- membership separada: `IN ROLE` só vale na criação do papel
GRANT wyd_owner TO wyd_migrator;

-- `public` existe com o banco, antes da série, e é onde o runner cria o ledger: o estado dele é de
-- ambiente, não de migration. `PUBLIC` não escreve em `public`; `wyd_migrator` atravessa e cria ali.
REVOKE CREATE ON SCHEMA public FROM PUBLIC;
GRANT USAGE, CREATE ON SCHEMA public TO wyd_migrator;
