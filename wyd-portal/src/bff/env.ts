const MIN_SECRET_LENGTH = 32;

/** Lê uma variável obrigatória sem derrubar o build: a falha acontece na primeira requisição. */
export function requireEnv(name: string): string {
  const value = process.env[name]?.trim();
  if (!value) {
    throw new Error(`variável de ambiente ausente: ${name}`);
  }
  return value;
}

export function databaseUrl(): string {
  return requireEnv("DATABASE_URL");
}

/**
 * Chave HS256 do cookie de sessão. O mínimo de 32 caracteres é deliberado: uma chave curta
 * torna a assinatura adivinhável e o cookie vira credencial forjável.
 */
export function sessionSecret(): Uint8Array {
  const secret = requireEnv("SESSION_SECRET");
  if (secret.length < MIN_SECRET_LENGTH) {
    throw new Error(`SESSION_SECRET precisa de pelo menos ${MIN_SECRET_LENGTH} caracteres`);
  }
  return new TextEncoder().encode(secret);
}

export function termsVersion(): string {
  return process.env.TERMS_VERSION?.trim() || "2026-12-03";
}

export function isProduction(): boolean {
  return process.env.NODE_ENV === "production";
}
