import { fail, ok } from "@/adaptadores/entrada/http/http";
import { revokeCurrentSession } from "@/auth/session";

export const dynamic = "force-dynamic";

export async function POST() {
	try {
		await revokeCurrentSession();
		return ok({ ok: true, redirect: "/" });
	} catch (error) {
		console.error("portal: falha no logout", error);
		return fail(503, "serviço indisponível; tente novamente");
	}
}
