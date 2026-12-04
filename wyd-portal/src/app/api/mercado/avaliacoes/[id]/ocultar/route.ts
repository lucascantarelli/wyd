import { NextResponse } from "next/server";

import { body, fail, sameOrigin, sessionOr401 } from "@/bff/api";
import { confirmStaffMfa, requireStaff } from "@/auth/staff";
import { hideReview } from "@/bff/dominio/mercado";

export async function POST(request: Request, context: { params: Promise<{ id: string }> }) {
  if (!sameOrigin(request)) return NextResponse.json({ error: "origem inválida" }, { status: 403 });
  const session = await sessionOr401();
  if (session instanceof NextResponse) return session;
  try {
    await requireStaff(session.role);
    await confirmStaffMfa(session.personId, request.headers.get("x-mfa-code"));
    const { id } = await context.params;
    const data = await body(request);
    return NextResponse.json(await hideReview(id, data.hidden !== false));
  } catch (error) {
    return fail(error);
  }
}
