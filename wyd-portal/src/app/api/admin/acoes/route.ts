import { randomUUID } from "node:crypto";

import { NextResponse } from "next/server";
import {
	body,
	fail,
	int,
	sameOrigin,
	sessionOr401,
	str,
} from "@/adaptadores/entrada/http/api";
import { adminPost } from "@/adaptadores/saida/admin/cliente";
import { economy } from "@/aplicacao/caso_de_uso/admin";
import { confirmStaffMfa, requireStaff } from "@/auth/staff";
import { afirmar } from "@/dominio/erro";

export async function POST(request: Request) {
	if (!sameOrigin(request))
		return NextResponse.json({ error: "origem inválida" }, { status: 403 });
	const session = await sessionOr401();
	if (session instanceof NextResponse) return session;
	try {
		await requireStaff(session.role);
		await confirmStaffMfa(session.personId, request.headers.get("x-mfa-code"));
		const data = await body(request);
		/* A ação de staff sempre precisa de chave: o gateway recusa sem ela (`ADM_INVALID_HEADER`). */
		const key = request.headers.get("idempotency-key") ?? randomUUID();
		const accountId = str(data.accountId);
		afirmar(/^\d+$/.test(accountId), "conta_invalida", "conta inválida");

		if (str(data.action) === "moderacao") {
			const blocked = data.blocked !== false;
			const reason = str(data.reason).trim();
			afirmar(
				!blocked || reason.length > 0,
				"motivo_obrigatorio",
				"bloqueio sem motivo recusado",
			);
			const result = await adminPost(
				`/accounts/${accountId}/moderation`,
				accountId,
				key ?? "",
				{ blocked, reason: reason || null },
				session.personId,
			);
			return NextResponse.json(result);
		}
		if (str(data.action) === "economia") {
			const delta = int(data.delta);
			afirmar(
				Number.isSafeInteger(delta) && delta !== 0,
				"delta_invalido",
				"delta precisa ser inteiro e diferente de zero",
			);
			const reason = str(data.reason).trim();
			afirmar(
				reason.length > 0,
				"motivo_obrigatorio",
				"motivo do ajuste é obrigatório",
			);
			// O contrato do C4 pede o saldo esperado para a conferência otimista.
			const atual = (await economy()).find(
				(conta) => String(conta.id) === accountId,
			);
			const result = await adminPost(
				`/accounts/${accountId}/wallet-adjustments`,
				accountId,
				key,
				{ delta, reason, expected_coin: atual?.coin ?? 0 },
				session.personId,
			);
			return NextResponse.json(result);
		}
		return NextResponse.json({ error: "ação desconhecida" }, { status: 400 });
	} catch (error) {
		return fail(error);
	}
}
