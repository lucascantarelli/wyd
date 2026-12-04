import { NextResponse } from "next/server";

import { adminPost } from "@/admin/client";
import { body, fail, int, sameOrigin, sessionOr401, str } from "@/bff/api";
import { confirmStaffMfa, requireStaff } from "@/auth/staff";
import { assert } from "@/bff/dominio/erros";

export async function POST(request: Request) {
  if (!sameOrigin(request)) return NextResponse.json({ error: "origem inválida" }, { status: 403 });
  const session = await sessionOr401();
  if (session instanceof NextResponse) return session;
  try {
    await requireStaff(session.role);
    await confirmStaffMfa(session.personId, request.headers.get("x-mfa-code"));
    const data = await body(request);
    const key = request.headers.get("idempotency-key");
    const accountId = str(data.accountId);
    assert(/^\d+$/.test(accountId), "conta_invalida", "conta inválida");

    if (str(data.action) === "moderacao") {
      const blocked = data.blocked !== false;
      const reason = str(data.reason).trim();
      assert(!blocked || reason.length > 0, "motivo_obrigatorio", "bloqueio sem motivo recusado");
      const result = await adminPost(
        `/accounts/${accountId}/moderation`,
        accountId,
        key ?? "",
        { blocked, reason: reason || null },
        session.personId,
      );
      return NextResponse.json(result);
    }
    if (str(data.action) === "economia") {
      const delta = int(data.delta);
      assert(Number.isSafeInteger(delta) && delta !== 0, "delta_invalido", "delta precisa ser inteiro e diferente de zero");
      const reason = str(data.reason).trim();
      assert(reason.length > 0, "motivo_obrigatorio", "motivo do ajuste é obrigatório");
      const result = await adminPost(
        `/accounts/${accountId}/wallet-adjustments`,
        accountId,
        key ?? "",
        { delta, reason },
        session.personId,
      );
      return NextResponse.json(result);
    }
    return NextResponse.json({ error: "ação desconhecida" }, { status: 400 });
  } catch (error) {
    return fail(error);
  }
}
