import { fail, ok, readJson } from "@/adaptadores/entrada/http/http";
import { resetPassword } from "@/auth/auth";
import { errosDeCampo, esquemaRedefinicao } from "@/auth/validation";

export const dynamic = "force-dynamic";

export async function POST(request: Request) {
	const parsed = esquemaRedefinicao.safeParse(await readJson(request));
	if (!parsed.success) {
		return fail(422, "dados inválidos", { fields: errosDeCampo(parsed.error) });
	}

	try {
		const changed = await resetPassword(
			parsed.data.token,
			parsed.data.password,
		);
		if (!changed) {
			return fail(400, "token inválido, expirado ou já utilizado");
		}
		return ok({ ok: true, message: "senha alterada; entre com a nova senha" });
	} catch (error) {
		console.error("portal: falha na redefinição", error);
		return fail(503, "serviço indisponível; tente novamente");
	}
}
