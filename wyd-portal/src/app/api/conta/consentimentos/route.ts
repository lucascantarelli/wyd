import { NextResponse } from "next/server";

import {
	body,
	fail,
	sameOrigin,
	sessionOr401,
	str,
} from "@/adaptadores/entrada/http/api";
import { acceptConsent, listConsents } from "@/aplicacao/caso_de_uso/conta";
import { termsVersion } from "@/infra/env";

export async function GET() {
	const session = await sessionOr401();
	if (session instanceof NextResponse) return session;
	try {
		return NextResponse.json({
			consents: await listConsents(session.personId),
			currentVersion: termsVersion(),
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
		const result = await acceptConsent(
			session.personId,
			str(data.kind),
			str(data.version) || termsVersion(),
		);
		return NextResponse.json(result, { status: result.created ? 201 : 200 });
	} catch (error) {
		return fail(error);
	}
}
