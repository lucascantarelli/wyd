import {
	db,
	firstRow,
	withTransaction,
} from "@/adaptadores/saida/banco/adapter";

import { assert } from "@/dominio/erro";
import { bumpReputation, move, notify } from "./comum";

export async function openDispute(input: {
	accountId: string;
	transactionId: string;
	reasonCode: string;
	description: string;
}) {
	assert(
		["nao_recebido", "divergente", "cobranca_indevida", "outro"].includes(
			input.reasonCode,
		),
		"motivo_invalido",
		"motivo da disputa inválido",
	);
	assert(
		input.description.trim().length >= 10,
		"descricao_curta",
		"descreva a disputa com ao menos 10 caracteres",
	);
	return withTransaction(async (client) => {
		const tx = await client.query<{
			buyer_account_id: string;
			seller_account_id: string;
			listing_id: string;
		}>(
			"SELECT buyer_account_id, seller_account_id, listing_id FROM portal.market_transaction WHERE id = $1",
			[input.transactionId],
		);
		const row = tx.rows[0];
		assert(row, "transacao_ausente", "transação não encontrada", 404);
		assert(
			[row.buyer_account_id, row.seller_account_id].includes(input.accountId),
			"sem_permissao",
			"somente as partes abrem disputa",
			403,
		);
		const open = await client.query(
			"SELECT 1 FROM portal.market_dispute WHERE transaction_id = $1 AND state IN ('aberta','em_analise')",
			[input.transactionId],
		);
		assert(
			open.rowCount === 0,
			"disputa_duplicada",
			"já existe disputa aberta para a transação",
			409,
		);
		const inserted = await client.query<{ id: string }>(
			`INSERT INTO portal.market_dispute (transaction_id, opened_by_account_id, reason_code, description)
       VALUES ($1,$2,$3,$4) RETURNING id`,
			[
				input.transactionId,
				input.accountId,
				input.reasonCode,
				input.description.trim(),
			],
		);
		await client.query(
			"UPDATE portal.market_listing SET status = 'disputa' WHERE id = $1",
			[row.listing_id],
		);
		await bumpReputation(client, row.seller_account_id, true);
		await notify(
			client,
			row.buyer_account_id,
			"disputa_aberta",
			"disputa",
			firstRow(inserted.rows).id,
		);
		await notify(
			client,
			row.seller_account_id,
			"disputa_aberta",
			"disputa",
			firstRow(inserted.rows).id,
		);
		return { id: firstRow(inserted.rows).id };
	});
}

export async function decideDispute(input: {
	personId: string;
	disputeId: string;
	resolution: "resolvida_comprador" | "resolvida_vendedor";
}) {
	assert(
		["resolvida_comprador", "resolvida_vendedor"].includes(input.resolution),
		"desfecho_invalido",
		"desfecho inválido",
	);
	return withTransaction(async (client) => {
		const found = await client.query<{
			id: string;
			transaction_id: string;
			state: string;
			opened_by_account_id: string;
		}>("SELECT * FROM portal.market_dispute WHERE id = $1 FOR UPDATE", [
			input.disputeId,
		]);
		const dispute = found.rows[0]!;
		assert(dispute, "disputa_ausente", "disputa não encontrada", 404);
		assert(
			["aberta", "em_analise"].includes(dispute.state),
			"disputa_fechada",
			"disputa já decidida",
			409,
		);
		const tx = await client.query<{
			buyer_account_id: string;
			seller_account_id: string;
			price_gross: string;
			fee_amount: string;
			net_amount: string;
			listing_id: string;
		}>("SELECT * FROM portal.market_transaction WHERE id = $1", [
			dispute.transaction_id,
		]);
		const row = firstRow(tx.rows);
		if (input.resolution === "resolvida_comprador") {
			await move(
				client,
				row.seller_account_id,
				-Number(row.net_amount),
				"estorno",
				`dispute-${dispute.id}:seller`,
				{ kind: "disputa", id: dispute.id },
			);
			await move(
				client,
				row.buyer_account_id,
				Number(row.price_gross),
				"estorno",
				`dispute-${dispute.id}:buyer`,
				{ kind: "disputa", id: dispute.id },
			);
		}
		await client.query(
			`UPDATE portal.market_dispute
          SET state = $2, resolution = $2, decided_by_person_id = $3, updated_at = now()
        WHERE id = $1`,
			[dispute.id, input.resolution, input.personId],
		);
		await client.query(
			`INSERT INTO ops.audit_log (actor_kind, actor_id, actor_ref, action, target, detail)
       VALUES ('person', $1::bigint, NULL, 'market.dispute.decide', $2, $3)`,
			[input.personId, `dispute:${dispute.id}`, input.resolution],
		);
		await notify(
			client,
			row.buyer_account_id,
			"disputa_decidida",
			"disputa",
			dispute.id,
		);
		await notify(
			client,
			row.seller_account_id,
			"disputa_decidida",
			"disputa",
			dispute.id,
		);
		return { state: input.resolution };
	});
}

export async function disputes(accountId?: string) {
	const result = await db().query(
		`SELECT d.id, d.transaction_id, d.reason_code, d.state, d.resolution, d.created_at,
            d.opened_by_account_id, t.price_gross
       FROM portal.market_dispute d
       JOIN portal.market_transaction t ON t.id = d.transaction_id
      WHERE $1::bigint IS NULL OR $1 IN (t.buyer_account_id, t.seller_account_id)
      ORDER BY d.created_at DESC`,
		[accountId ?? null],
	);
	return result.rows;
}

export async function staffAudit(limit = 100) {
	const result = await db().query(
		"SELECT id, occurred_at, actor_kind, actor_id, action, target, detail FROM ops.audit_log ORDER BY id DESC LIMIT $1",
		[limit],
	);
	return result.rows;
}
