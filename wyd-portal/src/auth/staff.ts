import { chamar, pedir } from "@/adaptadores/saida/gateway/portal";
import { openTotpSecret, verifyTotp } from "@/auth/totp";
import { DomainError } from "@/dominio/erro";

export async function requireStaff(role: string) {
	if (role !== "admin" && role !== "moderator") {
		throw new DomainError("sem_permissao", "acesso restrito à equipe", 403);
	}
}

/**
 * Ação de staff exige sessão de staff **e** código TOTP vivo. O passo aceito é gravado no
 * gateway (`G5`) para que o mesmo código não valha duas vezes.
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
	const { status, json } = await chamar(
		"GET",
		`/portal-persons/${personId}/authenticator`,
	);
	if (status === 404) {
		throw new DomainError("mfa_nao_inscrito", "autenticador não inscrito", 401);
	}
	if (status !== 200) {
		throw new DomainError(
			"gateway_recusou",
			"não foi possível ler o autenticador",
			503,
		);
	}
	const row = (json.data ?? json) as {
		id: string;
		secret_base64: string;
		last_used_step: string | null;
	};
	const step = verifyTotp(
		openTotpSecret(Buffer.from(row.secret_base64, "base64")),
		code,
	);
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
	await pedir("PUT", `/portal-persons/${personId}/authenticator/step`, {
		authenticator_id: Number(row.id),
		step,
	});
}
