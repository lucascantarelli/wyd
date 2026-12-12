import { NextResponse } from "next/server";

export const NO_STORE = { "cache-control": "no-store" } as const;

export function ok<T extends Record<string, unknown>>(
	body: T,
	status = 200,
): NextResponse {
	return NextResponse.json(body, { status, headers: NO_STORE });
}

export function fail(
	status: number,
	error: string,
	extra?: Record<string, unknown>,
): NextResponse {
	return NextResponse.json({ error, ...extra }, { status, headers: NO_STORE });
}

export async function readJson(request: Request): Promise<unknown | null> {
	try {
		return await request.json();
	} catch {
		return null;
	}
}

/** O IP vem do proxy local; nunca é confiado para autorização, só para auditoria. */
export function clientIp(request: Request): string | null {
	const forwarded = request.headers
		.get("x-forwarded-for")
		?.split(",")[0]
		?.trim();
	return forwarded || null;
}

export function userAgent(request: Request): string {
	return request.headers.get("user-agent") ?? "";
}
