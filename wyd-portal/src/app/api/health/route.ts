import { fail, ok } from "@/adaptadores/entrada/http/http";
import { chamar } from "@/adaptadores/saida/gateway/portal";

export const dynamic = "force-dynamic";

export async function GET() {
	try {
		// `/ready` do gateway faz um `SELECT` real: é a sonda que prova o banco, não o BFF.
		const { status } = await chamar("GET", "/ready");
		if (status !== 200) return fail(503, "banco indisponível");
		return ok({ ok: true, service: "wyd-portal" });
	} catch {
		return fail(503, "banco indisponível");
	}
}
