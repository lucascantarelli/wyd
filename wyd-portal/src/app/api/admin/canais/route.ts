import { NextResponse } from "next/server";
import { confirmStaffMfa, requireStaff } from "@/auth/staff";
import {
	body,
	fail,
	int,
	sameOrigin,
	sessionOr401,
	str,
} from "@/adaptadores/entrada/http/api";
import { updateChannel } from "@/aplicacao/caso_de_uso/admin";

export async function POST(request: Request) {
	if (!sameOrigin(request))
		return NextResponse.json({ error: "origem inválida" }, { status: 403 });
	const session = await sessionOr401();
	if (session instanceof NextResponse) return session;
	try {
		await requireStaff(session.role);
		await confirmStaffMfa(session.personId, request.headers.get("x-mfa-code"));
		const idempotencyKey = request.headers.get("idempotency-key");
		if (!idempotencyKey) {
			return NextResponse.json(
				{ error: "Idempotency-Key é obrigatório" },
				{ status: 400 },
			);
		}
		const data = await body(request);
		return NextResponse.json(
			await updateChannel({
				personId: session.personId,
				groupId: int(data.groupId),
				channel: int(data.channel),
				enabled: Boolean(data.enabled),
				maintenance: Boolean(data.maintenance),
				note: str(data.note),
				idempotencyKey,
			}),
		);
	} catch (error) {
		return fail(error);
	}
}
