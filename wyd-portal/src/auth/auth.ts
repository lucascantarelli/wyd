import { createHash, randomBytes } from "node:crypto";

import { chamar, pedir } from "@/adaptadores/saida/gateway/portal";
import { DomainError } from "@/dominio/erro";
import { termsVersion } from "@/infra/env";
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
	locked_until: string | null;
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

function expiresIn(seconds: number): string {
	return new Date(Date.now() + seconds * 1_000).toISOString();
}

/**
 * Cadastro no gateway (`G2`). O portal confere a senha antes de mandar; o token de verificação
 * nasce aqui e o gateway guarda só o hash.
 */
export async function registerPerson(input: {
	email: string;
	password: string;
	displayName: string;
}): Promise<{ personId: string; verificationToken: string }> {
	const email = normalizeEmail(input.email);
	const passwordHash = await hashPassword(input.password);
	const verificationToken = newOpaqueToken();

	try {
		const data = await pedir("POST", "/portal-persons", {
			email,
			password_hash: passwordHash,
			display_name: input.displayName,
			terms_version: termsVersion(),
			token_hash: sha256Hex(verificationToken),
			expires_at: expiresIn(VERIFY_TTL_SECONDS),
		});
		return { personId: String(data.person_id), verificationToken };
	} catch (error) {
		if (error instanceof DomainError && error.status === 409) {
			throw new DomainError(
				"email_em_uso",
				"este e-mail já está cadastrado",
				409,
			);
		}
		throw error;
	}
}

/** Consome o token de verificação e ativa a pessoa. */
export async function verifyEmail(token: string): Promise<boolean> {
	const data = await pedir("POST", "/portal-email-verifications", {
		token_hash: sha256Hex(token),
	});
	return data.verified === true;
}

async function recordLoginAttempt(
	identifier: string,
	ip: string | null,
	result: "ok" | "bad_secret" | "blocked" | "locked" | "unknown_identifier",
): Promise<void> {
	try {
		await chamar("POST", "/portal-login-attempts", {
			identifier_hash: sha256Hex(normalizeEmail(identifier)),
			ip,
			result,
		});
	} catch {
		// Auditoria nunca derruba o login; a falha fica para o monitoramento do banco.
	}
}

export type LoginResult =
	| { ok: true; person: AuthenticatedPerson }
	| { ok: false; reason: "invalid" | "pending" | "blocked" | "locked" };

/** Pessoa pelo e-mail normalizado; `undefined` quando o identificador não existe. */
async function findPersonByEmail(
	email: string,
): Promise<PersonRow | undefined> {
	const { status, json } = await chamar(
		"GET",
		`/portal-persons/by-email?email=${encodeURIComponent(email)}`,
	);
	if (status === 404) return undefined;
	if (status !== 200) {
		throw new DomainError(
			"gateway_recusou",
			"não foi possível ler a conta",
			503,
		);
	}
	const row = (json.data ?? json) as PersonRow;
	/* O gateway manda `id` numérico em JSON; o domínio e o `sub` do JWT pedem string. */
	return { ...row, id: String(row.id) };
}

/** Bloqueio vigente: `locked_until` no futuro, medido no relógio do portal. */
function stillLocked(person: PersonRow): boolean {
	return (
		person.locked_until !== null &&
		new Date(person.locked_until).getTime() > Date.now()
	);
}

/** Soma a falha e aplica o bloqueio no limite, no gateway. */
async function registerBadSecret(person: PersonRow): Promise<void> {
	await pedir("POST", `/portal-persons/${person.id}/login-failed`, {
		limite: MAX_FAILED_LOGINS,
		minutos: LOCK_MINUTES,
	});
}

/** Marca o login aceito: último acesso agora, falhas e bloqueio zerados. */
async function markLoginAccepted(person: PersonRow): Promise<void> {
	await pedir("POST", `/portal-persons/${person.id}/login-accepted`);
}

/** Sessão mínima publicada ao cliente: sem hash, contador de falha nem bloqueio. */
function authenticatedPerson(person: PersonRow): AuthenticatedPerson {
	return {
		id: person.id,
		email: person.email,
		role: person.role,
		displayName: person.email,
	};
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
		return {
			ok: false,
			reason: person.status === "pending" ? "pending" : "blocked",
		};
	}

	await markLoginAccepted(person);
	await recordLoginAttempt(email, ip, "ok");
	return { ok: true, person: authenticatedPerson(person) };
}

export async function requestPasswordReset(
	email: string,
): Promise<string | null> {
	const token = newOpaqueToken();
	const data = await pedir("POST", "/portal-password-resets", {
		email: normalizeEmail(email),
		token_hash: sha256Hex(token),
		expires_at: expiresIn(RESET_TTL_SECONDS),
	});
	return data.emitted === true ? token : null;
}

export async function resetPassword(
	token: string,
	newPassword: string,
): Promise<boolean> {
	const passwordHash = await hashPassword(newPassword);
	const data = await pedir("POST", "/portal-password-resets/consume", {
		token_hash: sha256Hex(token),
		password_hash: passwordHash,
	});
	return data.reset === true;
}
