import { fail, ok } from "@/adaptadores/entrada/http/http";
import { db } from "@/adaptadores/saida/banco/adapter";

export const dynamic = "force-dynamic";

export async function GET() {
	try {
		await db().query("SELECT 1");
		return ok({ ok: true, service: "wyd-portal" });
	} catch {
		return fail(503, "banco indisponível");
	}
}
