import { verifyEmail } from "@/auth/auth";
import { fail, ok, readJson } from "@/bff/http";
import { fieldErrors, verifySchema } from "@/auth/validation";

export const dynamic = "force-dynamic";

export async function POST(request: Request) {
  const parsed = verifySchema.safeParse(await readJson(request));
  if (!parsed.success) {
    return fail(422, "token inválido", { fields: fieldErrors(parsed.error) });
  }

  try {
    const verified = await verifyEmail(parsed.data.token);
    if (!verified) {
      return fail(400, "token inválido, expirado ou já utilizado");
    }
    return ok({ ok: true, message: "e-mail confirmado; entre na sua conta" });
  } catch (error) {
    console.error("portal: falha na verificação", error);
    return fail(503, "serviço indisponível; tente novamente");
  }
}
