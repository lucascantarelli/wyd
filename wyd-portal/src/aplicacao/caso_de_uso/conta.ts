import { adminPostServico } from "@/adaptadores/saida/admin/cliente";
import { chamar, pedir, pedirLista } from "@/adaptadores/saida/gateway/portal";
import {
	listarSessoesRemotas,
	revogarSessaoRemotaPorId,
	revogarTodasSessoesRemotas,
} from "@/adaptadores/saida/gateway/sessoes";
import { hashPassword } from "@/auth/password";
import type { GameAccount } from "@/dominio/conta";
import { afirmar, DomainError } from "@/dominio/erro";

export type { GameAccount } from "@/dominio/conta";
export {
	charactersOf,
	loginValido,
	pinValido,
	senhaValida,
} from "@/dominio/conta";

/** Conta de jogo da pessoa; sem `requested`, usa a de menor slot. */
export async function accountForPerson(
	personId: string,
	requested?: string,
): Promise<string> {
	const consulta = requested
		? `?requested=${encodeURIComponent(requested)}`
		: "";
	const { status, json } = await chamar(
		"GET",
		`/portal-persons/${personId}/account${consulta}`,
	);
	if (status === 200) return String(json.id);
	afirmar(
		status === 409,
		"gateway_recusou",
		"não foi possível ler a conta de jogo",
		503,
	);
	afirmar(false, "sem_conta_jogo", "crie uma conta de jogo primeiro", 409);
}

interface GameAccountBruta extends Omit<GameAccount, "createdAt"> {
	created_at: string;
}

export async function listGameAccounts(
	personId: string,
): Promise<GameAccount[]> {
	const rows = await pedirLista<GameAccountBruta>(
		"GET",
		`/portal-persons/${personId}/accounts`,
	);
	return rows.map((row) => ({ ...row, createdAt: new Date(row.created_at) }));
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
	afirmar(
		/^[A-Za-z0-9_.-]{4,16}$/.test(login),
		"login_invalido",
		"login deve ter de 4 a 16 caracteres",
	);
	afirmar(
		input.password.length >= 8,
		"senha_curta",
		"a senha do jogo precisa de ao menos 8 caracteres",
	);
	afirmar(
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

// A sessão revogável é do gateway (`G3`): o portal não lê nem escreve `portal.person_session`.
export async function listSessions(personId: string) {
	return listarSessoesRemotas(personId);
}

export async function revokeSession(
	personId: string,
	sessionId: string,
): Promise<boolean> {
	return revogarSessaoRemotaPorId(personId, sessionId);
}

export async function revokeAllSessions(personId: string): Promise<number> {
	return revogarTodasSessoesRemotas(personId);
}

interface ConsentimentoBruto {
	kind: string;
	version: string;
	granted_at: string;
	revoked_at: string | null;
}

export async function listConsents(personId: string) {
	const rows = await pedirLista<ConsentimentoBruto>(
		"GET",
		`/portal-persons/${personId}/consents`,
	);
	return rows.map((row) => ({
		kind: row.kind,
		version: row.version,
		granted_at: new Date(row.granted_at),
		revoked_at: row.revoked_at ? new Date(row.revoked_at) : null,
	}));
}

/** Consentimento é histórico: aceitar de novo grava versão nova, não sobrescreve a antiga. */
export async function acceptConsent(
	personId: string,
	kind: string,
	version: string,
) {
	afirmar(
		["terms", "privacy"].includes(kind),
		"consentimento_invalido",
		"consentimento desconhecido",
	);
	afirmar(
		version.trim().length > 0,
		"versao_invalida",
		"versão do consentimento ausente",
	);
	const data = await pedir("POST", `/portal-persons/${personId}/consents`, {
		kind,
		version,
	});
	return { created: data.created === true };
}
