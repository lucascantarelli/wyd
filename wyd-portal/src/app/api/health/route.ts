import { db } from "@/banco/db";
import { fail, ok } from "@/bff/http";

export const dynamic = "force-dynamic";

export async function GET() {
  try {
    await db().query("SELECT 1");
    return ok({ ok: true, service: "wyd-portal" });
  } catch {
    return fail(503, "banco indisponível");
  }
}
