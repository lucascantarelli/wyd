import { NextResponse } from "next/server";

import {
	body,
	fail,
	int,
	sameOrigin,
	sessionOr401,
	str,
} from "@/adaptadores/entrada/http/api";
import { accountForPerson } from "@/aplicacao/caso_de_uso/conta";
import { bid } from "@/aplicacao/caso_de_uso/mercado";

export async function POST(
	request: Request,
	context: { params: Promise<{ id: string }> },
) {
	if (!sameOrigin(request))
		return NextResponse.json({ error: "origem inválida" }, { status: 403 });
	const session = await sessionOr401();
	if (session instanceof NextResponse) return session;
	try {
		const { id } = await context.params;
		const data = await body(request);
		const accountId = await accountForPerson(
			session.personId,
			str(data.accountId) || undefined,
		);
		return NextResponse.json(
			await bid({
				accountId,
				listingId: id,
				amount: int(data.amount),
				idempotencyKey: request.headers.get("idempotency-key"),
			}),
			{ status: 201 },
		);
	} catch (error) {
		return fail(error);
	}
}
