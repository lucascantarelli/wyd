import { fail, ok, readJson } from "@/adaptadores/entrada/http/http";
import { registerPerson } from "@/auth/auth";
import { errosDeCampo, esquemaCadastro } from "@/auth/validation";
import { DomainError } from "@/dominio/erro";
import { isProduction } from "@/infra/env";

export const dynamic = "force-dynamic";

export async function POST(request: Request) {
	const body = await readJson(request);
	const parsed = esquemaCadastro.safeParse(body);
	if (!parsed.success) {
		return fail(422, "dados inválidos", { fields: errosDeCampo(parsed.error) });
	}

	try {
		const created = await registerPerson(parsed.data);
		return ok(
			{
				ok: true,
				message: "cadastro criado; confirme o e-mail para ativar a conta",
				// O transporte de e-mail é uma fatia posterior. Em desenvolvimento o token volta para
				// fechar o fluxo local; em produção ele nunca sai do servidor.
				verificationToken: isProduction()
					? undefined
					: created.verificationToken,
			},
			201,
		);
	} catch (error) {
		// O gateway traduz a chave única do banco; o BFF não vê mais SQLSTATE.
		if (error instanceof DomainError && error.code === "email_em_uso") {
			return fail(409, "este e-mail já está cadastrado");
		}
		console.error("portal: falha no cadastro", error);
		return fail(503, "serviço indisponível; tente novamente");
	}
}
