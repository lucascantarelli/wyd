import { NextResponse } from "next/server";

import {
	body,
	fail,
	sameOrigin,
	sessionOr401,
	str,
} from "@/adaptadores/entrada/http/api";
import { accountForPerson } from "@/aplicacao/caso_de_uso/conta";
import { openDispute } from "@/aplicacao/caso_de_uso/mercado";

export async function POST(request: Request) {
	if (!sameOrigin(request))
		return NextResponse.json({ error: "origem inválida" }, { status: 403 });
	const session = await sessionOr401();
	if (session instanceof NextResponse) return session;
	try {
		const data = await body(request);
		return NextResponse.json(
			await openDispute({
				accountId: await accountForPerson(
					session.personId,
					str(data.accountId) || undefined,
				),
				transactionId: str(data.transactionId),
				reasonCode: str(data.reasonCode),
				description: str(data.description),
			}),
			{ status: 201 },
		);
	} catch (error) {
		return fail(error);
	}
}
