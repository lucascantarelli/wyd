import { db } from "@/adaptadores/saida/banco/adapter";
import { openTotpSecret, verifyTotp } from "@/auth/totp";
import { DomainError } from "@/dominio/erro";

export async function requireStaff(role: string) {
	if (role !== "admin" && role !== "moderator") {
		throw new DomainError("sem_permissao", "acesso restrito à equipe", 403);
	}
}

/**
 * Ação de staff exige sessão de staff **e** código TOTP vivo. O passo aceito é gravado para
 * que o mesmo código não valha duas vezes.
 */
export async function confirmStaffMfa(
	personId: string,
	code: string | null,
): Promise<void> {
	if (!code || !/^\d{6}$/.test(code)) {
		throw new DomainError(
			"mfa_obrigatorio",
			"código do autenticador obrigatório",
			401,
		);
	}
	const result = await db().query<{
		id: string;
		secret_encrypted: Buffer;
		last_used_step: string | null;
	}>(
		`SELECT id, secret_encrypted, last_used_step
       FROM portal.person_authenticator
      WHERE person_id = $1 AND kind = 'totp' AND revoked_at IS NULL AND confirmed_at IS NOT NULL`,
		[personId],
	);
	const row = result.rows[0];
	if (!row)
		throw new DomainError("mfa_nao_inscrito", "autenticador não inscrito", 401);

	const step = verifyTotp(openTotpSecret(row.secret_encrypted), code);
	if (step === null)
		throw new DomainError(
			"mfa_invalido",
			"código do autenticador inválido",
			401,
		);
	if (
		process.env.MFA_ALLOW_REPLAY !== "1" &&
		row.last_used_step &&
		step <= Number(row.last_used_step)
	) {
		throw new DomainError("mfa_replay", "código já utilizado", 401);
	}
	await db().query(
		"UPDATE portal.person_authenticator SET last_used_step = $2 WHERE id = $1",
		[row.id, step],
	);
}
