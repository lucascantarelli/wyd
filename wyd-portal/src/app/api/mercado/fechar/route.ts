import { NextResponse } from "next/server";

import { fail } from "@/adaptadores/entrada/http/api";
import { closeExpired } from "@/aplicacao/caso_de_uso/mercado";

/** Chamado pelo agendador do `wyd-ops` com segredo próprio; não é rota de jogador. */
export async function POST(request: Request) {
	const token = process.env.MARKET_JOB_TOKEN?.trim();
	if (!token || request.headers.get("authorization") !== `Bearer ${token}`) {
		return NextResponse.json({ error: "não autorizado" }, { status: 401 });
	}
	try {
		return NextResponse.json({ closed: await closeExpired() });
	} catch (error) {
		return fail(error);
	}
}
