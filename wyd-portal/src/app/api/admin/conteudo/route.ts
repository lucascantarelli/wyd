import { NextResponse } from "next/server";
import { confirmStaffMfa, requireStaff } from "@/auth/staff";
import {
	body,
	fail,
	sameOrigin,
	sessionOr401,
	str,
} from "@/adaptadores/entrada/http/api";
import {
	publishRelease,
	setGuideStatus,
	setNewsStatus,
} from "@/aplicacao/caso_de_uso/cms";

export async function POST(request: Request) {
	if (!sameOrigin(request))
		return NextResponse.json({ error: "origem inválida" }, { status: 403 });
	const session = await sessionOr401();
	if (session instanceof NextResponse) return session;
	try {
		await requireStaff(session.role);
		await confirmStaffMfa(session.personId, request.headers.get("x-mfa-code"));
		const data = await body(request);
		const action = str(data.action);
		if (action === "noticia")
			return NextResponse.json(
				await setNewsStatus(str(data.id), Boolean(data.publish)),
			);
		if (action === "guia")
			return NextResponse.json(
				await setGuideStatus(str(data.id), Boolean(data.publish)),
			);
		if (action === "launcher") {
			return NextResponse.json(
				await publishRelease({
					channel: str(data.channel) === "beta" ? "beta" : "stable",
					version: str(data.version),
					manifestUrl: str(data.manifestUrl),
					manifestSha256: str(data.manifestSha256),
					notesMd: str(data.notesMd),
					personId: session.personId,
				}),
				{ status: 201 },
			);
		}
		return NextResponse.json({ error: "ação desconhecida" }, { status: 400 });
	} catch (error) {
		return fail(error);
	}
}
