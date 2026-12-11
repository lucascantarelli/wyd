import { NextResponse } from "next/server";

import { fail, sameOrigin, sessionOr401 } from "@/bff/api";
import { accountForPerson } from "@/bff/dominio/conta";
import { markNotificationsRead, notifications } from "@/bff/dominio/mercado";

export async function GET() {
	const session = await sessionOr401();
	if (session instanceof NextResponse) return session;
	try {
		return NextResponse.json(
			await notifications(await accountForPerson(session.personId)),
		);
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
		return NextResponse.json({
			read: await markNotificationsRead(
				await accountForPerson(session.personId),
			),
		});
	} catch (error) {
		return fail(error);
	}
}
