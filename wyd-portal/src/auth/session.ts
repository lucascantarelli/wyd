import { createHash, randomBytes } from "node:crypto";

import { jwtVerify, SignJWT } from "jose";
import { cookies } from "next/headers";
import { redirect } from "next/navigation";

import {
	criarSessaoRemota,
	lerSessaoRemota,
	revogarSessaoRemota,
} from "@/adaptadores/saida/gateway/sessoes";
import { isProduction, sessionSecret } from "@/infra/env";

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
		const { payload } = await jwtVerify(token, sessionSecret(), {
			algorithms: ["HS256"],
		});
		if (!payload.jti || !payload.sub) return null;
		return { jti: payload.jti, personId: payload.sub };
	} catch {
		return null;
	}
}

/**
 * Sessão do login: a assinatura é local, o registro revogável é do gateway (`G3`). O portal não
 * abre transação nem lê `portal.person_session`.
 */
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

	await criarSessaoRemota({
		personId,
		tokenHash: tokenHash(jti),
		ip,
		userAgent,
		expiresAt,
	});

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
 * Sessão válida = assinatura HS256 local + registro vivo no gateway. Revogar no gateway derruba o
 * cookie mesmo que a assinatura continue válida.
 */
export async function getSession(): Promise<Session | null> {
	const token = (await cookies()).get(SESSION_COOKIE)?.value;
	if (!token) return null;

	const payload = await readSignedToken(token);
	if (!payload) return null;

	const remota = await lerSessaoRemota(tokenHash(payload.jti));
	if (!remota) return null;

	return {
		personId: remota.personId,
		email: remota.email,
		role: remota.role,
		displayName: remota.displayName,
		expiresAt: remota.expiresAt,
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
		if (payload) await revogarSessaoRemota(tokenHash(payload.jti));
	}
	store.delete(SESSION_COOKIE);
}
