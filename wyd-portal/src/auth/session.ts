import { createHash, randomBytes } from "node:crypto";

import { SignJWT, jwtVerify } from "jose";
import { cookies } from "next/headers";
import { redirect } from "next/navigation";

import { db } from "@/banco/db";
import { isProduction, sessionSecret } from "@/bff/env";

export const SESSION_COOKIE = "wyd_session";
export const SESSION_TTL_SECONDS = 8 * 60 * 60;

export interface Session {
  personId: string;
  email: string;
  role: "member" | "moderator" | "admin";
  displayName: string;
  expiresAt: Date;
}

function tokenHash(jti: string): string {
  return createHash("sha256").update(jti).digest("hex");
}

async function readSignedToken(
  token: string,
): Promise<{ jti: string; personId: string } | null> {
  try {
    const { payload } = await jwtVerify(token, sessionSecret(), { algorithms: ["HS256"] });
    if (!payload.jti || !payload.sub) return null;
    return { jti: payload.jti, personId: payload.sub };
  } catch {
    return null;
  }
}

export async function createSession(
  personId: string,
  ip: string | null,
  userAgent: string,
): Promise<void> {
  const jti = randomBytes(32).toString("base64url");
  const expiresAt = new Date(Date.now() + SESSION_TTL_SECONDS * 1000);

  const token = await new SignJWT({})
    .setProtectedHeader({ alg: "HS256" })
    .setSubject(personId)
    .setJti(jti)
    .setIssuedAt()
    .setExpirationTime(Math.floor(expiresAt.getTime() / 1000))
    .sign(sessionSecret());

  await db().query(
    `INSERT INTO portal.person_session (person_id, token_hash, ip, user_agent, expires_at)
     VALUES ($1, $2, $3::inet, $4, $5)`,
    [personId, tokenHash(jti), ip, userAgent.slice(0, 512), expiresAt],
  );

  const store = await cookies();
  store.set({
    name: SESSION_COOKIE,
    value: token,
    httpOnly: true,
    sameSite: "lax",
    secure: isProduction(),
    path: "/",
    expires: expiresAt,
  });
}

/**
 * Sessão válida = assinatura HS256 + registro vivo em `portal.person_session` + pessoa ativa.
 * Revogar no banco derruba o cookie mesmo que a assinatura continue válida.
 */
export async function getSession(): Promise<Session | null> {
  const token = (await cookies()).get(SESSION_COOKIE)?.value;
  if (!token) return null;

  const payload = await readSignedToken(token);
  if (!payload) return null;

  const found = await db().query<{
    id: string;
    person_id: string;
    email: string;
    role: Session["role"];
    display_name: string | null;
    expires_at: Date;
  }>(
    `SELECT s.id, s.person_id, s.expires_at, p.email, p.role,
            pr.display_name
       FROM portal.person_session s
       JOIN portal.person p ON p.id = s.person_id
       LEFT JOIN portal.person_profile pr ON pr.person_id = p.id
      WHERE s.token_hash = $1
        AND s.revoked_at IS NULL
        AND s.expires_at > now()
        AND p.status = 'active'`,
    [tokenHash(payload.jti)],
  );
  const row = found.rows[0];
  if (!row) return null;

  // RF-POR-002: `last_seen_at` é sinal de vida, não expiração. Renova no máximo a cada 5 min
  // para não transformar cada leitura de página em escrita no banco.
  await db().query(
    `UPDATE portal.person_session
        SET last_seen_at = now()
      WHERE id = $1
        AND last_seen_at < now() - interval '5 minutes'
        AND expires_at > now()`,
    [row.id],
  );

  return {
    personId: row.person_id,
    email: row.email,
    role: row.role,
    displayName: row.display_name?.trim() || row.email,
    expiresAt: row.expires_at,
  };
}

export async function requireSession(nextPath = "/conta"): Promise<Session> {
  const session = await getSession();
  if (!session) {
    redirect(`/login?next=${encodeURIComponent(nextPath)}`);
  }
  return session;
}

export async function revokeCurrentSession(): Promise<void> {
  const store = await cookies();
  const token = store.get(SESSION_COOKIE)?.value;
  if (token) {
    const payload = await readSignedToken(token);
    if (payload) {
      await db().query(
        `UPDATE portal.person_session
            SET revoked_at = now()
          WHERE token_hash = $1 AND revoked_at IS NULL`,
        [tokenHash(payload.jti)],
      );
    }
  }
  store.delete(SESSION_COOKIE);
}
