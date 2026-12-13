import { fail, ok, readJson } from "@/adaptadores/entrada/http/http";
import { requestPasswordReset } from "@/auth/auth";
import { errosDeCampo, esquemaRecuperacao } from "@/auth/validation";
import { isProduction } from "@/infra/env";

export const dynamic = "force-dynamic";

export async function POST(request: Request) {
	const parsed = esquemaRecuperacao.safeParse(await readJson(request));
	if (!parsed.success) {
		return fail(422, "dados inválidos", { fields: errosDeCampo(parsed.error) });
	}

	try {
		const token = await requestPasswordReset(parsed.data.email);
		return ok(
			{
				ok: true,
				message: "se o e-mail existir, enviaremos as instruções",
				// Sem transporte de e-mail na F0: o token só aparece no ambiente local.
				resetToken: isProduction() ? undefined : (token ?? undefined),
			},
			202,
		);
	} catch (error) {
		console.error("portal: falha na recuperação", error);
		// A resposta continua genérica: não confirma existência nem expõe a falha interna.
		return ok(
			{ ok: true, message: "se o e-mail existir, enviaremos as instruções" },
			202,
		);
	}
}
