import { Pool, type PoolClient } from "pg";

import { databaseUrl } from "@/bff/env";

declare global {
  // O hot reload do Next recria o módulo; sem o cache global cada requisição abriria um pool.
  // eslint-disable-next-line no-var
  var __wydPortalPool: Pool | undefined;
}

export function db(): Pool {
  if (!globalThis.__wydPortalPool) {
    globalThis.__wydPortalPool = new Pool({
      connectionString: databaseUrl(),
      max: 10,
      idleTimeoutMillis: 30_000,
      connectionTimeoutMillis: 5_000,
      application_name: "wyd-portal",
    });
  }
  return globalThis.__wydPortalPool;
}

/** Transação curta: o BFF não segura conexão durante chamadas externas. */
export async function withTransaction<T>(fn: (client: PoolClient) => Promise<T>): Promise<T> {
  const client = await db().connect();
  try {
    await client.query("BEGIN");
    const result = await fn(client);
    await client.query("COMMIT");
    return result;
  } catch (error) {
    await client.query("ROLLBACK").catch(() => undefined);
    throw error;
  } finally {
    client.release();
  }
}
