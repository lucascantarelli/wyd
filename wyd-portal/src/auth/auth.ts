import { createHash, randomBytes } from "node:crypto";

import type { PoolClient } from "pg";

import { termsVersion } from "@/bff/env";
import { db, withTransaction } from "@/banco/db";
import { burnPasswordCheck, hashPassword, verifyPassword } from "./password";

export type TokenPurpose = "email_verify" | "password_reset";

export interface AuthenticatedPerson {
  id: string;
  email: string;
  role: "member" | "moderator" | "admin";
  displayName: string;
}

interface PersonRow {
  id: string;
  email: string;
  password_hash: string;
  role: AuthenticatedPerson["role"];
  status: "pending" | "active" | "suspended" | "closed";
  failed_login_count: number;
  locked_until: Date | null;
}

const MAX_FAILED_LOGINS = 5;
const LOCK_MINUTES = 15;
const VERIFY_TTL_SECONDS = 24 * 60 * 60;
const RESET_TTL_SECONDS = 60 * 60;

export function normalizeEmail(email: string): string {
  return email.trim().toLowerCase();
}

export function sha256Hex(value: string): string {
  return createHash("sha256").update(value).digest("hex");
}

function newOpaqueToken(): string {
  // 32 bytes em base64url: 43 caracteres, sem padding e seguro em URL.
  return randomBytes(32).toString("base64url");
}

async function issueToken(
  client: PoolClient,
  personId: string,
  purpose: TokenPurpose,
  ttlSeconds: number,
): Promise<string> {
  const token = newOpaqueToken();
  // O índice único exige um token vivo por pessoa/propósito: reemitir invalida o anterior.
  await client.query(
    "UPDATE portal.person_token SET used_at = now() WHERE person_id = $1 AND purpose = $2 AND used_at IS NULL",
    [personId, purpose],
  );
  await client.query(
    `INSERT INTO portal.person_token (person_id, purpose, token_hash, expires_at)
     VALUES ($1, $2, $3, now() + make_interval(secs => $4))`,
    [personId, purpose, sha256Hex(token), ttlSeconds],
  );
  return token;
}

export async function registerPerson(input: {
  email: string;
  password: string;
  displayName: string;
}): Promise<{ personId: string; verificationToken: string }> {
  const email = normalizeEmail(input.email);
  const passwordHash = await hashPassword(input.password);

  return withTransaction(async (client) => {
    const inserted = await client.query<{ id: string }>(
      `INSERT INTO portal.person (email, password_hash, status)
       VALUES ($1, $2, 'pending')
       RETURNING id`,
      [email, passwordHash],
    );
    const personId = inserted.rows[0].id;

    await client.query(
      "INSERT INTO portal.person_profile (person_id, display_name) VALUES ($1, $2)",
      [personId, input.displayName],
    );
    await client.query(
      `INSERT INTO portal.person_consent (person_id, kind, version)
       VALUES ($1, 'terms', $2), ($1, 'privacy', $2)`,
      [personId, termsVersion()],
    );

    const verificationToken = await issueToken(client, personId, "email_verify", VERIFY_TTL_SECONDS);
    return { personId, verificationToken };
  });
}

export async function verifyEmail(token: string): Promise<boolean> {
  return withTransaction(async (client) => {
    const consumed = await client.query<{ person_id: string }>(
      `UPDATE portal.person_token
          SET used_at = now()
        WHERE token_hash = $1
          AND purpose = 'email_verify'
          AND used_at IS NULL
          AND expires_at > now()
        RETURNING person_id`,
      [sha256Hex(token)],
    );
    if (consumed.rowCount !== 1) return false;

    const updated = await client.query(
      `UPDATE portal.person
          SET status = 'active', email_verified_at = now()
        WHERE id = $1 AND status = 'pending'`,
      [consumed.rows[0].person_id],
    );
    return updated.rowCount === 1;
  });
}

async function recordLoginAttempt(
  identifier: string,
  ip: string | null,
  result: "ok" | "bad_secret" | "blocked" | "locked" | "unknown_identifier",
): Promise<void> {
  try {
    await db().query(
      `INSERT INTO ops.login_attempt (surface, identifier_hash, ip, result)
       VALUES ('portal', $1, $2::inet, $3)`,
      [sha256Hex(normalizeEmail(identifier)), ip, result],
    );
  } catch {
    // Auditoria nunca derruba o login; a falha fica para o monitoramento do banco.
  }
}

export type LoginResult =
  | { ok: true; person: AuthenticatedPerson }
  | { ok: false; reason: "invalid" | "pending" | "blocked" | "locked" };

/** Pessoa pelo e-mail normalizado; `undefined` quando o identificador não existe. */
async function findPersonByEmail(email: string): Promise<PersonRow | undefined> {
  const found = await db().query<PersonRow>(
    `SELECT id, email, password_hash, role, status, failed_login_count, locked_until
       FROM portal.person
      WHERE email_fold = lower(btrim($1))`,
    [email],
  );
  return found.rows[0];
}

/** Bloqueio vigente: `locked_until` no futuro, medido no relógio do portal. */
function stillLocked(person: PersonRow): boolean {
  return person.locked_until !== null && person.locked_until.getTime() > Date.now();
}

/** Soma a falha e aplica o bloqueio no limite; a auditoria da recusa vem depois. */
async function registerBadSecret(person: PersonRow): Promise<void> {
  await db().query(
    `UPDATE portal.person
        SET failed_login_count = failed_login_count + 1,
            locked_until = CASE
              WHEN failed_login_count + 1 >= $2 THEN now() + make_interval(mins => $3)
              ELSE locked_until
            END
      WHERE id = $1`,
    [person.id, MAX_FAILED_LOGINS, LOCK_MINUTES],
  );
}

/** Marca o login aceito: último acesso agora, falhas e bloqueio zerados. */
async function markLoginAccepted(person: PersonRow): Promise<void> {
  await db().query(
    `UPDATE portal.person
        SET last_login_at = now(), failed_login_count = 0, locked_until = NULL
      WHERE id = $1`,
    [person.id],
  );
}

/** Sessão mínima publicada ao cliente: sem hash, contador de falha nem bloqueio. */
function authenticatedPerson(person: PersonRow): AuthenticatedPerson {
  return { id: person.id, email: person.email, role: person.role, displayName: person.email };
}

export async function authenticate(
  email: string,
  password: string,
  ip: string | null,
): Promise<LoginResult> {
  const person = await findPersonByEmail(email);
  if (!person) {
    await burnPasswordCheck(password);
    await recordLoginAttempt(email, ip, "unknown_identifier");
    return { ok: false, reason: "invalid" };
  }

  if (stillLocked(person)) {
    await recordLoginAttempt(email, ip, "locked");
    return { ok: false, reason: "locked" };
  }

  if (!(await verifyPassword(person.password_hash, password))) {
    await registerBadSecret(person);
    await recordLoginAttempt(email, ip, "bad_secret");
    return { ok: false, reason: "invalid" };
  }

  if (person.status !== "active") {
    await recordLoginAttempt(email, ip, "blocked");
    return { ok: false, reason: person.status === "pending" ? "pending" : "blocked" };
  }

  await markLoginAccepted(person);
  await recordLoginAttempt(email, ip, "ok");
  return { ok: true, person: authenticatedPerson(person) };
}

export async function requestPasswordReset(email: string): Promise<string | null> {
  const found = await db().query<{ id: string }>(
    "SELECT id FROM portal.person WHERE email_fold = lower(btrim($1)) AND status = 'active'",
    [email],
  );
  const person = found.rows[0];
  if (!person) return null;

  return withTransaction((client) => issueToken(client, person.id, "password_reset", RESET_TTL_SECONDS));
}

export async function resetPassword(token: string, newPassword: string): Promise<boolean> {
  const passwordHash = await hashPassword(newPassword);

  return withTransaction(async (client) => {
    const consumed = await client.query<{ person_id: string }>(
      `UPDATE portal.person_token
          SET used_at = now()
        WHERE token_hash = $1
          AND purpose = 'password_reset'
          AND used_at IS NULL
          AND expires_at > now()
        RETURNING person_id`,
      [sha256Hex(token)],
    );
    if (consumed.rowCount !== 1) return false;

    const personId = consumed.rows[0].person_id;
    await client.query(
      `UPDATE portal.person
          SET password_hash = $2,
              password_changed_at = now(),
              failed_login_count = 0,
              locked_until = NULL
        WHERE id = $1`,
      [personId, passwordHash],
    );
    await client.query(
      `UPDATE portal.person_session
          SET revoked_at = now()
        WHERE person_id = $1 AND revoked_at IS NULL`,
      [personId],
    );
    return true;
  });
}
