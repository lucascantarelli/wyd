import { NextResponse } from "next/server";
import { confirmStaffMfa, requireStaff } from "@/auth/staff";
import {
	body,
	fail,
	sameOrigin,
	sessionOr401,
	str,
} from "@/adaptadores/entrada/http/api";
import { decideDispute } from "@/aplicacao/caso_de_uso/mercado";

export async function POST(
	request: Request,
	context: { params: Promise<{ id: string }> },
) {
	if (!sameOrigin(request))
		return NextResponse.json({ error: "origem inválida" }, { status: 403 });
	const session = await sessionOr401();
	if (session instanceof NextResponse) return session;
	try {
		await requireStaff(session.role);
		await confirmStaffMfa(session.personId, request.headers.get("x-mfa-code"));
		const { id } = await context.params;
		const data = await body(request);
		return NextResponse.json(
			await decideDispute({
				personId: session.personId,
				disputeId: id,
				resolution: str(data.resolution) as
					| "resolvida_comprador"
					| "resolvida_vendedor",
			}),
		);
	} catch (error) {
		return fail(error);
	}
}
