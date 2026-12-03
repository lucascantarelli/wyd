import { hash, verify } from "@node-rs/argon2";

/**
 * Parâmetros OWASP para Argon2id (19 MiB, 2 iterações, 1 thread). O schema exige o prefixo
 * `$argon2id$`; o algoritmo padrão da biblioteca é Argon2id.
 */
const OPTIONS = {
  memoryCost: 19_456,
  timeCost: 2,
  parallelism: 1,
} as const;

/** Hash de uma senha descartável: verificar contra ele gasta o mesmo tempo de um usuário real. */
const DUMMY_HASH =
  "$argon2id$v=19$m=19456,t=2,p=1$VUBBJwBqTK6pYImievo+4Q$AiRogRjc42xSt8ftdGq9E1E2yUI7Fz54RFUUW5/8iEs";

export function hashPassword(password: string): Promise<string> {
  return hash(password, OPTIONS);
}

export async function verifyPassword(passwordHash: string, password: string): Promise<boolean> {
  try {
    return await verify(passwordHash, password, OPTIONS);
  } catch {
    return false;
  }
}

/** Mantém o custo de tempo mesmo quando o e-mail não existe. */
export async function burnPasswordCheck(password: string): Promise<void> {
  await verifyPassword(DUMMY_HASH, password);
}
