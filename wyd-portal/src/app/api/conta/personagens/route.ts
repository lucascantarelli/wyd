import { NextResponse } from "next/server";

import {
	body,
	fail,
	sameOrigin,
	sessionOr401,
	str,
} from "@/adaptadores/entrada/http/api";
import {
	createGameAccount,
	listGameAccounts,
} from "@/aplicacao/caso_de_uso/conta";

export async function GET() {
	const session = await sessionOr401();
	if (session instanceof NextResponse) return session;
	try {
		return NextResponse.json({
			accounts: await listGameAccounts(session.personId),
		});
	} catch (error) {
		return fail(error);
	}
}

export async function POST(request: Request) {
	if (!sameOrigin(request))
		return NextResponse.json({ error: "origem inválida" }, { status: 403 });
	const session = await sessionOr401();
	if (session instanceof NextResponse) return session;
	try {
		const data = await body(request);
		const account = await createGameAccount({
			personId: session.personId,
			login: str(data.login),
			password: str(data.password),
			pin: str(data.pin),
			idempotencyKey:
				request.headers.get("idempotency-key") ?? crypto.randomUUID(),
		});
		return NextResponse.json({ account }, { status: 201 });
	} catch (error) {
		return fail(error);
	}
}
