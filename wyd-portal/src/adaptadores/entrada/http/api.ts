import { NextResponse } from "next/server";

import { getSession, type Session } from "@/auth/session";
import { DomainError } from "@/dominio/erro";

export async function sessionOr401(): Promise<Session | NextResponse> {
	const session = await getSession();
	if (!session) {
		return NextResponse.json(
			{ error: "autenticação necessária" },
			{ status: 401 },
		);
	}
	return session;
}

export function isResponse(value: unknown): value is NextResponse {
	return value instanceof NextResponse;
}

export async function body(request: Request): Promise<Record<string, unknown>> {
	try {
		const data = await request.json();
		return data && typeof data === "object"
			? (data as Record<string, unknown>)
			: {};
	} catch {
		throw new DomainError("json_invalido", "corpo JSON inválido");
	}
}

export function fail(error: unknown) {
	if (error instanceof DomainError) {
		return NextResponse.json(
			{ error: error.message, code: error.code },
			{ status: error.status },
		);
	}
	console.error(
		"portal: erro não tratado",
		error instanceof Error ? error.message : "desconhecido",
	);
	return NextResponse.json({ error: "erro interno" }, { status: 500 });
}

/** O Next normaliza `127.0.0.1` para `localhost`; os dois são o mesmo host local. */
function hostLocal(hostname: string): string {
	const semColchetes = hostname.replace(/^\[|\]$/g, "");
	return semColchetes === "127.0.0.1" ||
		semColchetes === "::1" ||
		semColchetes === "0.0.0.0"
		? "localhost"
		: semColchetes;
}

/** Toda mutação exige a mesma origem: cookie de sessão sozinho não protege contra CSRF. */
export function sameOrigin(request: Request): boolean {
	const origin = request.headers.get("origin");
	if (!origin) return true;
	try {
		const de = new URL(origin);
		const para = new URL(request.url);
		return (
			hostLocal(de.hostname) === hostLocal(para.hostname) &&
			de.port === para.port
		);
	} catch {
		return false;
	}
}

export function int(value: unknown, fallback?: number): number {
	const parsed =
		typeof value === "number" ? value : Number(String(value ?? ""));
	return Number.isSafeInteger(parsed) ? parsed : (fallback ?? NaN);
}

export function str(value: unknown): string {
	return typeof value === "string" ? value : "";
}
