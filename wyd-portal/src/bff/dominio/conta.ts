import { adminPostServico } from "@/admin/client";
import { hashPassword } from "@/auth/password";
import { db } from "@/banco/db";
import { assert, DomainError } from "./erros";

export interface GameAccount {
	id: string;
	slot: number;
	login: string;
	status: string;
	role: string;
	createdAt: Date;
	characters: { id: string; name: string; level: number; class: number }[];
}

/** Conta de jogo da pessoa; sem `requested`, usa a de menor slot. */
export async function accountForPerson(
	personId: string,
	requested?: string,
): Promise<string> {
	const result = await db().query<{ id: string }>(
		`SELECT id FROM portal.v_account
      WHERE person_id = $1 AND status = 'active' ${requested ? "AND id = $2" : ""}
      ORDER BY slot LIMIT 1`,
		requested ? [personId, requested] : [personId],
	);
	assert(
		result.rows[0],
		"sem_conta_jogo",
		"crie uma conta de jogo primeiro",
		409,
	);
	return result.rows[0].id;
}

export async function listGameAccounts(
	personId: string,
): Promise<GameAccount[]> {
	// View não tem chave primária: a dependência funcional de agrupar só por `a.id` não vale aqui,
	// então as colunas da conta entram no agrupamento. Sem isso o Postgres recusa a consulta.
	const result = await db().query<{
		id: string;
		slot: number;
		login: string;
		status: string;
		role: string;
		created_at: Date;
		characters: GameAccount["characters"];
	}>(
		`SELECT a.id, a.slot, a.login, a.status, a.role, a.created_at,
            coalesce(json_agg(json_build_object('id', c.id, 'name', c.name,
              'level', c.level, 'class', c.class) ORDER BY c.slot)
              FILTER (WHERE c.id IS NOT NULL AND c.deleted_at IS NULL), '[]'::json) AS characters
       FROM portal.v_account a
       LEFT JOIN portal.v_character c ON c.account_id = a.id
      WHERE a.person_id = $1
      GROUP BY a.id, a.slot, a.login, a.status, a.role, a.created_at
      ORDER BY a.slot`,
		[personId],
	);
	return result.rows.map((row) => ({ ...row, createdAt: row.created_at }));
}

/** Personagens visíveis de todas as contas da pessoa, na ordem das contas e dos slots. */
export function charactersOf(
	accounts: GameAccount[],
): GameAccount["characters"] {
	return accounts.flatMap((account) => account.characters);
}

/** Cria a conta de jogo com no máximo cinco por pessoa; a sexta é recusada. */
export async function createGameAccount(input: {
	personId: string;
	login: string;
	password: string;
	pin: string;
	idempotencyKey?: string;
}): Promise<{ id: string; slot: number }> {
	const login = input.login.trim();
	assert(
		/^[A-Za-z0-9_.-]{4,16}$/.test(login),
		"login_invalido",
		"login deve ter de 4 a 16 caracteres",
	);
	assert(
		input.password.length >= 8,
		"senha_curta",
		"a senha do jogo precisa de ao menos 8 caracteres",
	);
	assert(
		/^[0-9]{4}$/.test(input.pin),
		"pin_invalido",
		"o PIN precisa de quatro dígitos",
	);

	const [passwordHash, pinHash] = await Promise.all([
		hashPassword(input.password),
		hashPassword(input.pin),
	]);

	// A escrita é do `wyd-admin` (`ADR-POR-0002`): o portal autentica a pessoa e envia o comando,
	// sem tocar em `game.account`. O papel `wyd_portal` não tem `USAGE` em `game` (`0001`).
	try {
		const chave = input.idempotencyKey ?? crypto.randomUUID();
		const data = await adminPostServico("/accounts", input.personId, chave, {
			person_id: Number(input.personId),
			login,
			password_hash: passwordHash,
			pin_hash: pinHash,
		});
		return { id: String(data.id), slot: Number(data.slot) };
	} catch (error) {
		if (error instanceof DomainError) {
			if (error.code === "ADM_ACCOUNT_LIMIT") {
				throw new DomainError(
					"sem_vaga",
					"as cinco vagas de conta de jogo já estão ocupadas",
					409,
				);
			}
			if (error.code === "ADM_LOGIN_TAKEN") {
				throw new DomainError(
					"login_em_uso",
					"este login de jogo já está em uso",
					409,
				);
			}
		}
		throw error;
	}
}

export async function listSessions(personId: string) {
	const result = await db().query<{
		id: string;
		created_at: Date;
		last_seen_at: Date;
		expires_at: Date;
		user_agent: string | null;
	}>(
		`SELECT id, created_at, last_seen_at, expires_at, user_agent
       FROM portal.person_session
      WHERE person_id = $1 AND revoked_at IS NULL AND expires_at > now()
      ORDER BY last_seen_at DESC`,
		[personId],
	);
	return result.rows;
}

export async function revokeSession(
	personId: string,
	sessionId: string,
): Promise<boolean> {
	const result = await db().query(
		`UPDATE portal.person_session SET revoked_at = now()
      WHERE id = $1 AND person_id = $2 AND revoked_at IS NULL`,
		[sessionId, personId],
	);
	return result.rowCount === 1;
}

export async function revokeAllSessions(personId: string): Promise<number> {
	const result = await db().query(
		`UPDATE portal.person_session SET revoked_at = now()
      WHERE person_id = $1 AND revoked_at IS NULL`,
		[personId],
	);
	return result.rowCount ?? 0;
}

export async function listConsents(personId: string) {
	const result = await db().query<{
		kind: string;
		version: string;
		granted_at: Date;
		revoked_at: Date | null;
	}>(
		`SELECT kind, version, granted_at, revoked_at
       FROM portal.person_consent
      WHERE person_id = $1
      ORDER BY granted_at DESC, kind`,
		[personId],
	);
	return result.rows;
}

/** Consentimento é histórico: aceitar de novo grava versão nova, não sobrescreve a antiga. */
export async function acceptConsent(
	personId: string,
	kind: string,
	version: string,
) {
	assert(
		["terms", "privacy"].includes(kind),
		"consentimento_invalido",
		"consentimento desconhecido",
	);
	assert(
		version.trim().length > 0,
		"versao_invalida",
		"versão do consentimento ausente",
	);
	const existing = await db().query(
		`SELECT 1 FROM portal.person_consent
      WHERE person_id = $1 AND kind = $2 AND version = $3 AND revoked_at IS NULL`,
		[personId, kind, version],
	);
	if (existing.rowCount) return { created: false };
	await db().query(
		"INSERT INTO portal.person_consent (person_id, kind, version) VALUES ($1, $2, $3)",
		[personId, kind, version],
	);
	return { created: true };
}
