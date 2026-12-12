import { NextResponse } from "next/server";

import {
	body,
	fail,
	sameOrigin,
	sessionOr401,
	str,
} from "@/adaptadores/entrada/http/api";
import {
	listSessions,
	revokeAllSessions,
	revokeSession,
} from "@/aplicacao/caso_de_uso/conta";

export async function GET() {
	const session = await sessionOr401();
	if (session instanceof NextResponse) return session;
	try {
		return NextResponse.json({
			sessions: await listSessions(session.personId),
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
		if (str(data.action) === "revogar-todas") {
			return NextResponse.json({
				revoked: await revokeAllSessions(session.personId),
			});
		}
		const ok = await revokeSession(session.personId, str(data.sessionId));
		return NextResponse.json(
			{ revoked: ok ? 1 : 0 },
			{ status: ok ? 200 : 404 },
		);
	} catch (error) {
		return fail(error);
	}
}
