import { registerPerson } from "@/auth/auth";
import { isProduction } from "@/bff/env";
import { fail, ok, readJson } from "@/bff/http";
import { fieldErrors, registerSchema } from "@/auth/validation";

export const dynamic = "force-dynamic";

function isUniqueViolation(error: unknown): boolean {
  return (
    typeof error === "object" &&
    error !== null &&
    "code" in error &&
    (error as { code?: string }).code === "23505"
  );
}

export async function POST(request: Request) {
  const body = await readJson(request);
  const parsed = registerSchema.safeParse(body);
  if (!parsed.success) {
    return fail(422, "dados inválidos", { fields: fieldErrors(parsed.error) });
  }

  try {
    const created = await registerPerson(parsed.data);
    return ok(
      {
        ok: true,
        message: "cadastro criado; confirme o e-mail para ativar a conta",
        // O transporte de e-mail é uma fatia posterior. Em desenvolvimento o token volta para
        // fechar o fluxo local; em produção ele nunca sai do servidor.
        verificationToken: isProduction() ? undefined : created.verificationToken,
      },
      201,
    );
  } catch (error) {
    if (isUniqueViolation(error)) {
      return fail(409, "este e-mail já está cadastrado");
    }
    console.error("portal: falha no cadastro", error);
    return fail(503, "serviço indisponível; tente novamente");
  }
}
