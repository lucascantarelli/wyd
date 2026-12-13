import {
	clientIp,
	fail,
	ok,
	readJson,
	userAgent,
} from "@/adaptadores/entrada/http/http";
import { authenticate } from "@/auth/auth";
import { createSession } from "@/auth/session";
import { errosDeCampo, esquemaLogin } from "@/auth/validation";

export const dynamic = "force-dynamic";

export async function POST(request: Request) {
	const parsed = esquemaLogin.safeParse(await readJson(request));
	if (!parsed.success) {
		return fail(422, "dados inválidos", { fields: errosDeCampo(parsed.error) });
	}

	try {
		const result = await authenticate(
			parsed.data.email,
			parsed.data.password,
			clientIp(request),
		);
		if (!result.ok) {
			if (result.reason === "pending") {
				return fail(403, "confirme seu e-mail antes de entrar", {
					code: "pending",
				});
			}
			if (result.reason === "locked") {
				return fail(
					429,
					"muitas tentativas; tente novamente em alguns minutos",
				);
			}
			// Conta inexistente, senha errada e conta bloqueada compartilham a mesma resposta.
			return fail(401, "e-mail ou senha inválidos");
		}

		await createSession(
			result.person.id,
			clientIp(request),
			userAgent(request),
		);
		return ok({ ok: true, redirect: "/conta" });
	} catch (error) {
		console.error("portal: falha no login", error);
		return fail(503, "serviço indisponível; tente novamente");
	}
}
