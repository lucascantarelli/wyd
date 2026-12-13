import assert from "node:assert/strict";
import { randomBytes, randomUUID } from "node:crypto";

import { cookieOf, post, request, totp } from "../comum/setup.mjs";

const databaseUrl = process.env.DATABASE_URL;
if (!databaseUrl) {
	console.error("DATABASE_URL é obrigatória");
	process.exit(1);
}
process.env.MARKET_JOB_TOKEN =
	process.env.MARKET_JOB_TOKEN ?? `job-${randomBytes(12).toString("hex")}`;
const jobToken = process.env.MARKET_JOB_TOKEN;

async function signup(baseUrl, db, email, password) {
	const reg = await post(baseUrl, "/api/auth/register", {
		email,
		password,
		displayName: email.split("@")[0],
		acceptTerms: true,
		acceptPrivacy: true,
	});
	assert.equal(reg.response.status, 201, `cadastro ${email}: ${reg.text}`);
	await db.query(
		"UPDATE portal.person SET status = 'active', email_verified_at = now() WHERE email_fold = lower($1)",
		[email],
	);
	const login = await post(baseUrl, "/api/auth/login", { email, password });
	assert.equal(login.response.status, 200, `login ${email}: ${login.text}`);
	return cookieOf(login.response);
}

async function main() {
	const adminPort = 38000 + Math.floor(Math.random() * 1000);
	const port = 3200 + Math.floor(Math.random() * 100);
	const { subirServidores } = await import("../comum/setup.mjs");
	const {
		db: sdb,
		admin,
		child,
		mfaKey: mfaKeyHex,
	} = await subirServidores(adminPort, port);
	const baseUrl = `http://127.0.0.1:${port}`;
	const stamp = `${Date.now()}-${randomBytes(2).toString("hex")}`;
	const password = "Senha-forte-2026!";
	const emails = [
		`ma-${stamp}@example.test`,
		`mb-${stamp}@example.test`,
		`mc-${stamp}@example.test`,
	];

	try {
		const _cookieA = await signup(baseUrl, sdb, emails[0], password);
		const cookieB = await signup(baseUrl, sdb, emails[1], password);
		const cookieC = await signup(baseUrl, sdb, emails[2], password);
		const personA = (
			await sdb.query(
				"SELECT id FROM portal.person WHERE email_fold = lower($1)",
				[emails[0]],
			)
		).rows[0].id;

		// Admin setup for personA
		await sdb.query("UPDATE portal.person SET role = 'admin' WHERE id = $1", [
			personA,
		]);
		const mfaKey = Buffer.from(mfaKeyHex, "hex");
		const { createCipheriv } = await import("node:crypto");
		function seal(v) {
			const iv = randomBytes(12);
			const c = createCipheriv("aes-256-gcm", mfaKey, iv);
			const ct = Buffer.concat([c.update(v, "utf8"), c.final()]);
			return Buffer.concat([iv, c.getAuthTag(), ct]);
		}
		await sdb.query(
			"INSERT INTO portal.person_authenticator (person_id, secret_encrypted, confirmed_at) VALUES ($1,$2,now())",
			[personA, seal("JBSWY3DPEHPK3PXP")],
		);
		const cookieA2 = await (async () => {
			const l = await post(baseUrl, "/api/auth/login", {
				email: emails[0],
				password,
			});
			return cookieOf(l.response);
		})();

		// Create accounts
		async function mkAcct(personId, login) {
			await sdb
				.query(
					"DELETE FROM game.character WHERE account_id IN (SELECT id FROM game.account WHERE person_id=$1)",
					[personId],
				)
				.catch(() => {});
			await sdb
				.query(
					"DELETE FROM game.account_wallet WHERE account_id IN (SELECT id FROM game.account WHERE person_id=$1)",
					[personId],
				)
				.catch(() => {});
			await sdb
				.query("DELETE FROM game.account WHERE person_id=$1", [personId])
				.catch(() => {});
			const r = await sdb.query(
				"INSERT INTO game.account (person_id,slot,login,password_hash,pin_hash) VALUES ($1,1,$2,'$argon2id$v=19$m=65536,t=3,p=4$placeholder$placeholder',NULL) RETURNING id",
				[personId, login],
			);
			await sdb.query(
				"INSERT INTO game.account_wallet (account_id,coin) VALUES ($1,0)",
				[r.rows[0].id],
			);
			return r.rows[0].id;
		}
		const personB = (
			await sdb.query(
				"SELECT id FROM portal.person WHERE email_fold = lower($1)",
				[emails[1]],
			)
		).rows[0].id;
		const personC = (
			await sdb.query(
				"SELECT id FROM portal.person WHERE email_fold = lower($1)",
				[emails[2]],
			)
		).rows[0].id;
		const accountA = await mkAcct(personA, `va${stamp.slice(-4)}`);
		const accountB = await mkAcct(personB, `vb${stamp.slice(-4)}`);
		const accountC = await mkAcct(personC, `vc${stamp.slice(-4)}`);

		async function mkChar(accountId, name, slot = 1) {
			const r = await sdb.query(
				"INSERT INTO game.character (account_id,slot,name,class,level,content_version) VALUES ($1,$2,$3,1,10,1) RETURNING id",
				[accountId, slot, name],
			);
			return r.rows[0].id;
		}
		const sellerChar = await mkChar(accountA, `Vendedor${stamp.slice(-4)}`);
		const buyerChar = await mkChar(accountB, `Comprador${stamp.slice(-4)}`);
		const rivalChar = await mkChar(accountC, `Rival${stamp.slice(-4)}`);

		// Item catalog
		await sdb.query(
			"INSERT INTO content.item_effect (slug,name) VALUES ('ef_ataque','Ataque'),('ef_defesa','Defesa') ON CONFLICT DO NOTHING",
		);
		await sdb.query(
			"INSERT INTO content.item_catalog (item_index,name,kind_slug,grade,effect_names) VALUES (9001,$1,NULL,2,ARRAY['ef_ataque']),(9002,$2,NULL,2,ARRAY['ef_defesa']) ON CONFLICT (item_index) DO UPDATE SET name=EXCLUDED.name, kind_slug=EXCLUDED.kind_slug, grade=EXCLUDED.grade, effect_names=EXCLUDED.effect_names",
			[`Espada Teste ${stamp}`, `Escudo Teste ${stamp}`],
		);
		await sdb.query(
			"INSERT INTO game.character_item (character_id,slot,item_index,qty) VALUES ($1,5,9001,1),($2,3,9002,1),($3,7,9002,1),($3,8,9002,1),($1,9,9002,1)",
			[sellerChar, rivalChar, sellerChar],
		);

		// Wallet balances for B and C
		for (const [acct, amt, tag] of [
			[accountB, 100000, "b"],
			[accountC, 100000, "c"],
		]) {
			await sdb.query(
				"INSERT INTO portal.market_wallet (account_id,balance) VALUES ($1,$2) ON CONFLICT (account_id) DO UPDATE SET balance=$2",
				[acct, amt],
			);
			await sdb.query(
				"INSERT INTO portal.market_ledger (account_id,kind,amount,balance_after,idempotency_key) VALUES ($1,'recarga',$2,$2,$3)",
				[acct, amt, `seed-${tag}-${stamp}`],
			);
		}

		const mfa = totp("JBSWY3DPEHPK3PXP");
		const P = (path, body, opts = {}) =>
			post(baseUrl, path, body, {
				headers: {
					...(opts.cookie ? { cookie: opts.cookie } : {}),
					...(opts.mfa ? { "x-mfa-code": opts.mfa } : {}),
					...(opts.key ? { "idempotency-key": opts.key } : {}),
					...(opts.hdr ?? {}),
				},
			});
		const R = (path, opts = {}) =>
			request(baseUrl, path, {
				headers: {
					...(opts.cookie ? { cookie: opts.cookie } : {}),
					...(opts.hdr ?? {}),
				},
			});

		/** Aviso do tipo e item pedidos, com o valor da referência. */
		function avisoContexto(items, kind, itemName) {
			const item = items.find(
				(row) => row.kind === kind && row.item_name === itemName,
			);
			assert.ok(item, `aviso ${kind} de ${itemName} ausente`);
			assert.match(item.amount, /^\d+$/, `${kind} sem amount`);
			return item;
		}

		// F8
		const listingKey = randomUUID();
		const listing = await P(
			"/api/mercado/anuncios",
			{
				accountId: accountA,
				characterId: sellerChar,
				slot: 5,
				itemIndex: 9001,
				qty: 1,
				price: 1000,
				kind: "venda",
			},
			{ cookie: cookieA2, key: listingKey },
		);
		assert.equal(listing.response.status, 201, listing.text);
		const repeated = await P(
			"/api/mercado/anuncios",
			{
				accountId: accountA,
				characterId: sellerChar,
				slot: 5,
				itemIndex: 9001,
				qty: 1,
				price: 1000,
				kind: "venda",
			},
			{ cookie: cookieA2, key: listingKey },
		);
		assert.equal(repeated.response.status, 200);
		assert.equal(repeated.data.id, listing.data.id);
		const custodia = await sdb.query(
			"SELECT e.idempotency_key FROM game.market_escrow e JOIN portal.market_listing l ON l.escrow_ref = e.id WHERE l.id = $1",
			[listing.data.id],
		);
		assert.equal(custodia.rowCount, 1, "custódia grava uma linha por anúncio");
		assert.equal(custodia.rows[0].idempotency_key, listingKey);

		const selfBuy = await P(
			`/api/mercado/anuncios/${listing.data.id}/comprar`,
			{ accountId: accountA, characterId: sellerChar },
			{ cookie: cookieA2, key: randomUUID() },
		);
		assert.equal(selfBuy.response.status, 409);

		const buyKey = randomUUID();
		const purchase = await P(
			`/api/mercado/anuncios/${listing.data.id}/comprar`,
			{ accountId: accountB, characterId: buyerChar },
			{ cookie: cookieB, key: buyKey },
		);
		assert.equal(purchase.response.status, 200, purchase.text);
		assert.equal(purchase.data.gross, 1000);
		assert.equal(
			purchase.data.fee + purchase.data.net,
			purchase.data.gross,
			"taxa + líquido = bruto",
		);

		const repeatedBuy = await P(
			`/api/mercado/anuncios/${listing.data.id}/comprar`,
			{ accountId: accountB, characterId: buyerChar },
			{ cookie: cookieB, key: buyKey },
		);
		assert.equal(repeatedBuy.response.status, 200);
		assert.equal(repeatedBuy.data.reused, true);

		const buyerWallet = await R("/mercado/carteira", { cookie: cookieB });
		assert.ok(buyerWallet.text.includes("99.000"));
		const sellerWallet = await R("/mercado/carteira", { cookie: cookieA2 });
		assert.ok(sellerWallet.text.includes("950"));
		const entregue = await sdb.query(
			"SELECT e.state FROM game.market_escrow e JOIN portal.market_listing l ON l.escrow_ref = e.id WHERE l.id = $1",
			[listing.data.id],
		);
		assert.equal(
			entregue.rows[0].state,
			"entregue",
			"compra entrega o item pela custódia",
		);

		const ledgerVsBalance = await sdb.query(
			`SELECT (SELECT coalesce(sum(amount),0) FROM portal.market_ledger WHERE account_id=$1)::text AS soma,(SELECT coalesce(balance,0) FROM portal.market_wallet WHERE account_id=$1)::text AS saldo`,
			[accountB],
		);
		assert.equal(
			ledgerVsBalance.rows[0].soma,
			ledgerVsBalance.rows[0].saldo,
			"saldo confere com a soma do ledger",
		);

		// Limit of active listings
		const limite = await sdb.query(
			`INSERT INTO portal.market_listing (seller_account_id,character_id,item_index,kind,price,fee_bps,status,escrow_ref) SELECT $1,$2,9002,'venda',100,0,'ativo',9000000+g FROM generate_series(1,50) g RETURNING id`,
			[accountC, rivalChar],
		);
		const overLimit = await P(
			"/api/mercado/anuncios",
			{
				accountId: accountC,
				characterId: rivalChar,
				slot: 3,
				itemIndex: 9002,
				qty: 1,
				price: 100,
				kind: "venda",
			},
			{ cookie: cookieC, key: randomUUID() },
		);
		// O gateway recusa o limite como conflito de estado (`409 ADM_CONFLICT`), não como `429`.
		assert.equal(
			overLimit.response.status,
			409,
			"limite de anúncios ativos é recusado no servidor",
		);
		await sdb.query(
			"DELETE FROM portal.market_listing WHERE id=ANY($1::bigint[])",
			[limite.rows.map((r) => r.id)],
		);

		// F9
		const auction = await P(
			"/api/mercado/anuncios",
			{
				accountId: accountA,
				characterId: sellerChar,
				slot: 7,
				itemIndex: 9002,
				qty: 1,
				price: 2000,
				kind: "leilao",
				endsAt: new Date(Date.now() + 60000).toISOString(),
			},
			{ cookie: cookieA2, key: randomUUID() },
		);
		assert.equal(auction.response.status, 201, auction.text);
		const bid1 = await P(
			`/api/mercado/anuncios/${auction.data.id}/lance`,
			{ accountId: accountB, amount: 2100 },
			{ cookie: cookieB, key: randomUUID() },
		);
		assert.equal(bid1.response.status, 201, bid1.text);
		const lowBid = await P(
			`/api/mercado/anuncios/${auction.data.id}/lance`,
			{ accountId: accountC, amount: 2100 },
			{ cookie: cookieC, key: randomUUID() },
		);
		assert.equal(lowBid.response.status, 409);
		const bid2 = await P(
			`/api/mercado/anuncios/${auction.data.id}/lance`,
			{ accountId: accountC, amount: 2500 },
			{ cookie: cookieC, key: randomUUID() },
		);
		assert.equal(bid2.response.status, 201, bid2.text);
		const refunded = await R("/mercado/carteira", { cookie: cookieB });
		assert.ok(
			refunded.text.includes("99.000"),
			"perdedor recebe a reserva de volta",
		);

		const noBid = await P(
			"/api/mercado/anuncios",
			{
				accountId: accountA,
				characterId: sellerChar,
				slot: 8,
				itemIndex: 9002,
				qty: 1,
				price: 3000,
				kind: "leilao",
				endsAt: new Date(Date.now() + 60000).toISOString(),
			},
			{ cookie: cookieA2, key: randomUUID() },
		);
		assert.equal(noBid.response.status, 201, noBid.text);

		await sdb.query(
			"UPDATE portal.market_listing SET ends_at = now() - interval '1 second' WHERE id = $1",
			[auction.data.id],
		);
		const lateBid = await P(
			`/api/mercado/anuncios/${auction.data.id}/lance`,
			{ accountId: accountB, amount: 9999 },
			{ cookie: cookieB, key: randomUUID() },
		);
		assert.equal(
			lateBid.response.status,
			409,
			"lance depois de ends_at é recusado",
		);

		await sdb.query(
			"UPDATE portal.market_listing SET ends_at = now() - interval '1 second' WHERE id = ANY($1::bigint[]) AND kind = 'leilao'",
			[[auction.data.id, noBid.data.id]],
		);
		const close1 = await P(
			"/api/mercado/fechar",
			{},
			{ hdr: { authorization: `Bearer ${jobToken}` } },
		);
		const close2 = await P(
			"/api/mercado/fechar",
			{},
			{ hdr: { authorization: `Bearer ${jobToken}` } },
		);
		assert.equal(close1.response.status, 200, close1.text);
		assert.equal(close2.response.status, 200);
		const closedTx = await sdb.query(
			"SELECT count(*)::int AS n FROM portal.market_transaction WHERE listing_id = $1",
			[auction.data.id],
		);
		assert.equal(
			closedTx.rows[0].n,
			1,
			"fechar duas vezes não cobra duas vezes",
		);
		const leilaoFechado = await sdb.query(
			"SELECT e.state FROM game.market_escrow e JOIN portal.market_listing l ON l.escrow_ref = e.id WHERE l.id = $1",
			[auction.data.id],
		);
		assert.equal(
			leilaoFechado.rows[0].state,
			"entregue",
			"vencedor do leilão recebe o item",
		);
		const semLance = await sdb.query(
			"SELECT e.state FROM game.market_escrow e JOIN portal.market_listing l ON l.escrow_ref = e.id WHERE l.id = $1",
			[noBid.data.id],
		);
		assert.equal(
			semLance.rows[0].state,
			"devolvido",
			"leilão sem lance devolve a custódia",
		);

		// F10
		// Need a transaction first - purchase created one
		const txId = purchase.data.transactionId;
		const review = await P(
			"/api/mercado/avaliacoes",
			{ transactionId: txId, rating: 5, comment: "ok" },
			{ cookie: cookieB },
		);
		assert.equal(review.response.status, 201, review.text);
		const sellerReview = await P(
			"/api/mercado/avaliacoes",
			{ transactionId: txId, rating: 1 },
			{ cookie: cookieA2 },
		);
		// O gateway recusa o autor que não é o comprador como conflito (`409`), conforme o contrato.
		assert.equal(
			sellerReview.response.status,
			409,
			"só o comprador avalia a transação",
		);
		const visible = await sdb.query(
			"SELECT rating_count FROM portal.market_reputation WHERE account_id = $1",
			[accountA],
		);
		assert.equal(
			visible.rows[0].rating_count,
			1,
			"agregado conta a avaliação visível",
		);
		const duplicateReview = await P(
			"/api/mercado/avaliacoes",
			{ transactionId: txId, rating: 4 },
			{ cookie: cookieB },
		);
		assert.equal(duplicateReview.response.status, 409);
		const hidden = await P(
			`/api/mercado/avaliacoes/${review.data.id}/ocultar`,
			{ hidden: true },
			{ cookie: cookieA2, mfa },
		);
		assert.equal(hidden.response.status, 200, hidden.text);
		const reputation = await sdb.query(
			"SELECT rating_count FROM portal.market_reputation WHERE account_id = $1",
			[accountA],
		);
		assert.equal(
			reputation.rows[0].rating_count,
			0,
			"avaliação oculta não soma",
		);
		const notices = await R("/api/mercado/notificacoes", { cookie: cookieB });
		assert.ok(notices.data.unread >= 1);
		const compraNotice = avisoContexto(
			notices.data.items,
			"arrematado",
			`Espada Teste ${stamp}`,
		);
		assert.equal(compraNotice.amount, "1000");
		const compradorPage = await R("/mercado/notificacoes", { cookie: cookieB });
		assert.ok(
			compradorPage.text.includes(
				`Você arrematou o item: Espada Teste ${stamp}`,
			),
			"texto do aviso usa o nome do item",
		);
		await P("/api/mercado/notificacoes", {}, { cookie: cookieB });
		assert.equal(
			(await R("/api/mercado/notificacoes", { cookie: cookieB })).data.unread,
			0,
		);
		const sellerNotices = await R("/api/mercado/notificacoes", {
			cookie: cookieA2,
		});
		assert.ok(sellerNotices.data.unread >= 1, "cada parte tem o próprio aviso");
		const vendaNotice = avisoContexto(
			sellerNotices.data.items,
			"vendido",
			`Espada Teste ${stamp}`,
		);
		assert.equal(vendaNotice.amount, "1000");
		const vendedorPage = await R("/mercado/notificacoes", { cookie: cookieA2 });
		assert.ok(
			vendedorPage.text.includes(`Você vendeu o item: Espada Teste ${stamp}`),
			"texto da venda usa o nome do item",
		);

		// F11
		const outsider = await P(
			"/api/mercado/disputas",
			{
				transactionId: txId,
				reasonCode: "outro",
				description: "não sou parte",
			},
			{ cookie: cookieC },
		);
		// Quem não é parte da transação é recusado como conflito (`409`), como no gateway.
		assert.equal(outsider.response.status, 409);
		const dispute = await P(
			"/api/mercado/disputas",
			{
				transactionId: txId,
				reasonCode: "divergente",
				description: "item divergente do anúncio",
			},
			{ cookie: cookieB },
		);
		assert.equal(dispute.response.status, 201, dispute.text);
		const aberturaNotices = await R("/api/mercado/notificacoes", {
			cookie: cookieA2,
		});
		const aberturaNotice = avisoContexto(
			aberturaNotices.data.items,
			"disputa_aberta",
			`Espada Teste ${stamp}`,
		);
		assert.equal(aberturaNotice.amount, "1000");
		const aberturaPage = await R("/mercado/notificacoes", {
			cookie: cookieA2,
		});
		assert.ok(
			aberturaPage.text.includes(`Disputa aberta: Espada Teste ${stamp}`),
			"texto da disputa usa o nome do item",
		);
		const duplicateDispute = await P(
			"/api/mercado/disputas",
			{
				transactionId: txId,
				reasonCode: "outro",
				description: "repetida, deve recusar",
			},
			{ cookie: cookieB },
		);
		assert.equal(duplicateDispute.response.status, 409);
		const memberMarket = await R("/admin/mercado", { cookie: cookieC });
		assert.equal(memberMarket.response.status, 403);
		const decided = await P(
			`/api/mercado/disputas/${dispute.data.id}/decidir`,
			{ resolution: "resolvida_vendedor" },
			{ cookie: cookieA2, mfa },
		);
		assert.equal(decided.response.status, 200, decided.text);
		const decisionAudit = await sdb.query(
			"SELECT 1 FROM ops.audit_log WHERE action = 'market.dispute.decide' AND target = $1",
			[`dispute:${dispute.data.id}`],
		);
		assert.equal(decisionAudit.rowCount, 1);
		const noMfa = await P(
			`/api/mercado/disputas/${dispute.data.id}/decidir`,
			{ resolution: "resolvida_vendedor" },
			{ cookie: cookieA2 },
		);
		assert.equal(noMfa.response.status, 401);

		// Bid limit
		await sdb.query(
			"INSERT INTO game.character_item (character_id,slot,item_index,qty) VALUES ($1,9,9002,1) ON CONFLICT (character_id, slot) DO NOTHING",
			[sellerChar],
		);
		const leilaoDoLimite = await P(
			"/api/mercado/anuncios",
			{
				accountId: accountA,
				characterId: sellerChar,
				slot: 9,
				itemIndex: 9002,
				qty: 1,
				price: 5000,
				kind: "leilao",
				endsAt: new Date(Date.now() + 3600000).toISOString(),
			},
			{ cookie: cookieA2, key: randomUUID() },
		);
		assert.equal(leilaoDoLimite.response.status, 201, leilaoDoLimite.text);
		const vinteLeiloes = await sdb.query(
			`INSERT INTO portal.market_listing (seller_account_id,character_id,item_index,kind,price,fee_bps,status,escrow_ref,ends_at) SELECT $1,$2,9002,'leilao',100,0,'ativo',9100000+g,now()+interval '1 hour' FROM generate_series(1,20) g RETURNING id`,
			[accountA, sellerChar],
		);
		await sdb.query(
			`INSERT INTO portal.market_bid (listing_id,bidder_account_id,amount,status) SELECT id,$1,100,'ativo' FROM portal.market_listing WHERE id=ANY($2::bigint[])`,
			[accountC, vinteLeiloes.rows.map((r) => r.id)],
		);
		const lanceDemais = await P(
			`/api/mercado/anuncios/${leilaoDoLimite.data.id}/lance`,
			{ accountId: accountC, amount: 6000 },
			{ cookie: cookieC, key: randomUUID() },
		);
		assert.equal(
			lanceDemais.response.status,
			409,
			"limite de lances por minuto é recusado no servidor",
		);
		await sdb.query(
			"DELETE FROM portal.market_bid WHERE listing_id=ANY($1::bigint[])",
			[vinteLeiloes.rows.map((r) => r.id)],
		);
		await sdb.query(
			"DELETE FROM portal.market_listing WHERE id=ANY($1::bigint[])",
			[vinteLeiloes.rows.map((r) => r.id)],
		);

		// Cycle test
		await sdb.query(
			"INSERT INTO game.character_item (character_id,slot,item_index,qty) VALUES ($1,3,9002,1) ON CONFLICT (character_id, slot) DO NOTHING",
			[buyerChar],
		);
		const relist = await P(
			"/api/mercado/anuncios",
			{
				accountId: accountB,
				characterId: buyerChar,
				slot: 3,
				itemIndex: 9002,
				qty: 1,
				price: 1000,
				kind: "venda",
			},
			{ cookie: cookieB, key: randomUUID() },
		);
		assert.equal(relist.response.status, 201, relist.text);
		const cycle = await P(
			`/api/mercado/anuncios/${relist.data.id}/comprar`,
			{ accountId: accountA, characterId: sellerChar },
			{ cookie: cookieA2, key: randomUUID() },
		);
		assert.equal(
			cycle.response.status,
			409,
			"ciclo de transferência entre as mesmas contas é recusado",
		);

		// Refund dispute
		const second = await P(
			`/api/mercado/anuncios/${relist.data.id}/comprar`,
			{ accountId: accountC, characterId: rivalChar },
			{ cookie: cookieC, key: randomUUID() },
		);
		assert.equal(second.response.status, 200, second.text);
		const saldoAntes = await sdb.query(
			"SELECT coalesce(sum(amount),0)::text AS s FROM portal.market_ledger WHERE account_id=$1",
			[accountC],
		);
		const refundDispute = await P(
			"/api/mercado/disputas",
			{
				transactionId: second.data.transactionId,
				reasonCode: "nao_recebido",
				description: "item não chegou",
			},
			{ cookie: cookieC },
		);
		assert.equal(refundDispute.response.status, 201, refundDispute.text);
		const refundDecision = await P(
			`/api/mercado/disputas/${refundDispute.data.id}/decidir`,
			{ resolution: "resolvida_comprador" },
			{ cookie: cookieA2, mfa },
		);
		assert.equal(refundDecision.response.status, 200, refundDecision.text);
		const saldoDepois = await sdb.query(
			"SELECT coalesce(sum(amount),0)::text AS s FROM portal.market_ledger WHERE account_id=$1",
			[accountC],
		);
		assert.ok(
			Number(saldoDepois.rows[0].s) > Number(saldoAntes.rows[0].s),
			"desfecho devolve o valor ao comprador",
		);
		const refundNotices = await R("/api/mercado/notificacoes", {
			cookie: cookieC,
		});
		assert.ok(
			JSON.stringify(refundNotices.data).includes("disputa_decidida"),
			"desfecho notifica a parte",
		);

		// Cleanup
		await sdb
			.query("DELETE FROM portal.person WHERE email_fold = ANY($1::text[])", [
				emails,
			])
			.catch(() => {});
		console.log("e2e mercado: OK");
	} finally {
		child.kill();
		admin.close();
		await sdb.end();
	}
}

main().catch((e) => {
	console.error(e);
	process.exit(1);
});
