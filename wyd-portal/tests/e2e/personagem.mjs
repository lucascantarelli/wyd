import assert from "node:assert/strict";
import { randomBytes } from "node:crypto";

import { Pool } from "pg";

import { request } from "../comum/setup.mjs";

const databaseUrl = process.env.DATABASE_URL;
if (!databaseUrl) {
	console.error("DATABASE_URL é obrigatória");
	process.exit(1);
}

async function main() {
	const adminPort = 38000 + Math.floor(Math.random() * 1000);
	const port = 3200 + Math.floor(Math.random() * 100);
	const { subirServidores } = await import("../comum/setup.mjs");
	const { db: sdb, admin, child } = await subirServidores(adminPort, port);
	const baseUrl = `http://127.0.0.1:${port}`;

	try {
		const stamp = `${Date.now()}-${randomBytes(2).toString("hex")}`;
		const personA = (await sdb.query("SELECT id FROM portal.person LIMIT 1"))
			.rows[0]?.id;
		if (!personA) {
			console.log("e2e personagem: sem pessoa, skip");
			return;
		}

		// Cleanup + create account + character
		await sdb
			.query(
				"DELETE FROM game.character WHERE account_id IN (SELECT id FROM game.account WHERE person_id = $1)",
				[personA],
			)
			.catch(() => {});
		await sdb
			.query(
				"DELETE FROM game.account_wallet WHERE account_id IN (SELECT id FROM game.account WHERE person_id = $1)",
				[personA],
			)
			.catch(() => {});
		await sdb
			.query("DELETE FROM game.account WHERE person_id = $1", [personA])
			.catch(() => {});
		const acct = await sdb.query(
			"INSERT INTO game.account (person_id, slot, login, password_hash, pin_hash) VALUES ($1,1,$2,'$argon2id$v=19$m=65536,t=3,p=4$placeholder$placeholder',NULL) RETURNING id",
			[personA, `char${randomBytes(4).toString("hex")}`],
		);
		const accountId = acct.rows[0].id;
		await sdb.query(
			"INSERT INTO game.account_wallet (account_id, coin) VALUES ($1,0)",
			[accountId],
		);
		const char = await sdb.query(
			"INSERT INTO game.character (account_id, slot, name, class, level, content_version) VALUES ($1,1,$2,1,10,1) RETURNING id",
			[accountId, `Heroi${randomBytes(4).toString("hex")}`],
		);
		const charId = char.rows[0].id;

		// Item catalog setup
		await sdb.query(
			"INSERT INTO content.item_effect (slug, name) VALUES ('ef_ataque','Ataque'),('ef_defesa','Defesa') ON CONFLICT DO NOTHING",
		);
		await sdb.query(
			"INSERT INTO content.item_catalog (item_index, name, kind_slug, grade, effect_names) VALUES (9001,$1,NULL,2,ARRAY['ef_ataque']),(9002,$2,NULL,2,ARRAY['ef_defesa']),(9003,$3,NULL,2,ARRAY['ef_defesa']),(9004,$4,NULL,5,ARRAY['ef_defesa']) ON CONFLICT (item_index) DO UPDATE SET name=EXCLUDED.name, kind_slug=EXCLUDED.kind_slug, grade=EXCLUDED.grade, effect_names=EXCLUDED.effect_names",
			[
				`Espada Teste ${stamp}`,
				`Escudo Teste ${stamp}`,
				`Armadura Teste ${stamp}`,
				`Relíquia ${stamp}`,
			],
		);
		await sdb.query(
			"INSERT INTO game.character_item (character_id, slot, item_index, qty, refine, ancient, gem_effect, gem_value) VALUES ($1,1,9003,1,2,false,0,0),($1,5,9001,1,3,true,3,7),($1,6,77777,1,0,false,0,0),($1,10,9003,1,2,false,0,0),($1,15,9004,1,0,false,0,0)",
			[charId],
		);
		await sdb.query(
			"INSERT INTO game.character_skill (character_id, skill_index, mastery) VALUES ($1,5,120),($1,40,7)",
			[charId],
		);

		const profile = await request(baseUrl, `/personagem/${charId}`);
		assert.equal(
			profile.response.status,
			200,
			`personagem: ${profile.text.slice(0, 200)}`,
		);
		assert.ok(
			profile.text.includes("sem linhagem no catálogo"),
			"skill fora do mapa não recebe nome por dedução",
		);
		assert.ok(
			!profile.text.includes("categoria 0</span>"),
			"o chip não volta a mostrar só o bloco de índice",
		);
		assert.ok(
			!profile.text.includes("coin"),
			"perfil não expõe a coluna de moeda",
		);
		assert.ok(profile.text.includes("vazio"));
		assert.ok(profile.text.includes("não catalogado"));
		assert.ok(
			profile.text.includes("Defesa"),
			"Efeitos mostra o nome do símbodo",
		);
		assert.ok(
			profile.text.includes("Dano, alcance e durabilidade não viram número"),
			"perfil declara dano e alcance como não medidos",
		);
		assert.ok(
			!/<th>Dano<\/th>|<th>Alcance<\/th>/i.test(profile.text),
			"perfil não publica coluna de dano nem de alcance",
		);
		assert.ok(
			!profile.text.includes("ef_defesa"),
			"Efeitos não imprime o slug cru",
		);
		assert.ok(
			profile.text.includes("<th>Grau</th>") &&
				profile.text.includes("<th>Gema</th>"),
			"tabela tem as colunas Grau e Gema",
		);
		assert.ok(
			!/durabilidade<\/th>/i.test(profile.text),
			"perfil não publica durabilidade como número",
		);
		const perfilSemComentario = profile.text.replace(/<!-- -->/g, "");
		assert.match(
			perfilSemComentario,
			/Leitura do banco em \d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2} UTC/,
			"perfil declara o instante da leitura",
		);
		assert.match(
			perfilSemComentario,
			/janela de cache é de 0 s/i,
			"perfil declara a janela de cache",
		);

		const robots = await request(baseUrl, "/robots.txt");
		assert.equal(robots.response.status, 200, "robots.txt responde 200");
		assert.ok(
			robots.text.includes("Disallow: /personagem/"),
			"robots.txt tira o perfil do rastreio",
		);
		assert.match(
			profile.response.headers.get("x-robots-tag") ?? "",
			/noindex/,
			"perfil manda x-robots-tag noindex",
		);
		assert.equal(
			(await request(baseUrl, `/personagem/nao-numerico`)).response.status,
			404,
			"id não numérico não vira listagem",
		);
		assert.equal(
			(await request(baseUrl, `/personagem/999999`)).response.status,
			404,
		);
		const deletedCharRow = await sdb.query(
			"INSERT INTO game.character (account_id, slot, name, class, level, content_version, deleted_at) VALUES ($1, 2, $2, 1, 10, 1, now()) RETURNING id",
			[accountId, `Apagado${randomBytes(4).toString("hex")}`],
		);
		assert.equal(
			(await request(baseUrl, `/personagem/${deletedCharRow.rows[0].id}`))
				.response.status,
			404,
		);
		await sdb
			.query("DELETE FROM game.character WHERE id = $1", [
				deletedCharRow.rows[0].id,
			])
			.catch(() => {});

		// p95 performance
		const amostras = [];
		for (let i = 0; i < 22; i += 1) {
			const ini = performance.now();
			const r = await request(baseUrl, `/personagem/${charId}`);
			const dur = performance.now() - ini;
			assert.equal(r.response.status, 200, "perfil responde 200 na medição");
			if (i >= 2) amostras.push(dur);
		}
		amostras.sort((a, b) => a - b);
		const p95 = amostras[Math.ceil(0.95 * amostras.length) - 1];
		assert.ok(p95 < 1000, `RNF-POR-004: p95 em ${p95.toFixed(1)} ms`);

		// Equipment ordering helpers
		function linhasDoEquipamento(html) {
			const corpo = html.slice(
				html.indexOf("<tbody>"),
				html.indexOf("</tbody>"),
			);
			return [...corpo.matchAll(/<tr[^>]*>([\s\S]*?)<\/tr>/g)].map(
				([li, cont]) => {
					const celulas = [...cont.matchAll(/<td[^>]*>([\s\S]*?)<\/td>/g)].map(
						([, c]) => c,
					);
					return {
						slot: Number(celulas[0]),
						celulas,
						vazio: li.includes("slot-empty"),
					};
				},
			);
		}
		function conferirOrdem(html, opts, rotulo) {
			const linhas = linhasDoEquipamento(html);
			assert.equal(linhas.length, 16, `${rotulo}: a tabela mantém os 16 slots`);
			const slots = linhas.map((l) => l.slot);
			assert.equal(
				new Set(slots).size,
				16,
				`${rotulo}: cada slot aparece uma vez`,
			);
			if (opts.inteira)
				assert.deepEqual(slots, opts.inteira, `${rotulo}: ordem dos 16 slots`);
			if (opts.preenchidos) {
				const comItem = linhas.filter((l) => !l.vazio).map((l) => l.slot);
				assert.deepEqual(
					comItem,
					opts.preenchidos,
					`${rotulo}: ordem dos slots com item`,
				);
			}
			const vazios = linhas.filter((l) => l.vazio).map((l) => l.slot);
			assert.deepEqual(
				vazios,
				[...vazios].sort((a, b) => a - b),
				`${rotulo}: slots vazios em ordem`,
			);
			assert.equal(vazios.length, 11, `${rotulo}: 11 slots vazios`);
		}
		const slotsFiltrados = (html) =>
			linhasDoEquipamento(html).map((l) => l.slot);

		conferirOrdem(
			profile.text,
			{ inteira: [...Array(16).keys()] },
			"sem parâmetro",
		);

		const celulasPorSlot = new Map(
			linhasDoEquipamento(profile.text).map((l) => [l.slot, l.celulas]),
		);
		const textoDaCelula = (slot, idx) =>
			celulasPorSlot
				.get(slot)
				[idx].replace(/<!-- -->/g, "")
				.trim();
		assert.equal(textoDaCelula(1, 3), "2", "slot 1 mostra o grau do catálogo");
		assert.equal(textoDaCelula(1, 4), "—", "slot 1 sem gema mostra travessão");
		assert.equal(
			textoDaCelula(5, 4),
			"gema 3 · 7",
			"slot 5 mostra o índice e o valor da gema",
		);
		assert.equal(
			textoDaCelula(6, 3),
			"—",
			"item fora do catálogo não inventa grau",
		);
		assert.equal(
			textoDaCelula(6, 4),
			"—",
			"item fora do catálogo não inventa gema",
		);

		const porSlot = await request(baseUrl, `/personagem/${charId}?ordem=slot`);
		assert.equal(porSlot.response.status, 200);
		conferirOrdem(
			porSlot.text,
			{ inteira: [...Array(16).keys()] },
			"?ordem=slot",
		);

		const porNome = await request(baseUrl, `/personagem/${charId}?ordem=nome`);
		assert.equal(porNome.response.status, 200);
		conferirOrdem(
			porNome.text,
			{ preenchidos: [6, 1, 10, 5, 15] },
			"?ordem=nome",
		);

		const porRefino = await request(
			baseUrl,
			`/personagem/${charId}?ordem=refino`,
		);
		assert.equal(porRefino.response.status, 200);
		conferirOrdem(
			porRefino.text,
			{ preenchidos: [5, 1, 10, 6, 15] },
			"?ordem=refino",
		);

		// Filters
		const porArmadura = await request(
			baseUrl,
			`/personagem/${charId}?categoria=armadura`,
		);
		assert.equal(porArmadura.response.status, 200);
		assert.deepEqual(
			slotsFiltrados(porArmadura.text),
			[1],
			"?categoria=armadura",
		);
		assert.ok(
			!linhasDoEquipamento(porArmadura.text).some((l) => l.vazio),
			"filtro não enche a tabela de slot vazio",
		);
		assert.ok(
			porArmadura.text.includes("1 de 16 slots"),
			"resumo diz quantos slots casaram",
		);

		const porArma = await request(
			baseUrl,
			`/personagem/${charId}?categoria=arma`,
		);
		assert.equal(porArma.response.status, 200);
		assert.deepEqual(
			slotsFiltrados(porArma.text),
			[5, 6],
			"?categoria=arma mantém o item não catalogado",
		);

		const porAcessorio = await request(
			baseUrl,
			`/personagem/${charId}?categoria=acessorio`,
		);
		assert.equal(porAcessorio.response.status, 200);
		assert.deepEqual(
			slotsFiltrados(porAcessorio.text),
			[10],
			"?categoria=acessorio",
		);

		const armaPorRefino = await request(
			baseUrl,
			`/personagem/${charId}?categoria=arma&ordem=refino`,
		);
		assert.equal(armaPorRefino.response.status, 200);
		assert.deepEqual(
			slotsFiltrados(armaPorRefino.text),
			[5, 6],
			"?categoria=arma&ordem=refino",
		);

		const armaPorNome = await request(
			baseUrl,
			`/personagem/${charId}?categoria=arma&ordem=nome`,
		);
		assert.equal(armaPorNome.response.status, 200);
		assert.deepEqual(
			slotsFiltrados(armaPorNome.text),
			[6, 5],
			"?categoria=arma&ordem=nome inverte a ordem",
		);
		assert.ok(
			armaPorNome.text.includes("2 de 16 slots"),
			"a combinação não perde item",
		);

		const textoCaixaAlta = await request(
			baseUrl,
			`/personagem/${charId}?texto=${encodeURIComponent("ESPADA")}`,
		);
		assert.equal(textoCaixaAlta.response.status, 200);
		assert.deepEqual(
			slotsFiltrados(textoCaixaAlta.text),
			[5],
			"?texto=ESPADA ignora caixa",
		);

		const textoParcial = await request(
			baseUrl,
			`/personagem/${charId}?texto=${encodeURIComponent("armadura")}&ordem=nome`,
		);
		assert.equal(textoParcial.response.status, 200);
		assert.deepEqual(
			slotsFiltrados(textoParcial.text),
			[1, 10],
			"?texto casa os dois itens de mesmo nome",
		);

		const textoComum = await request(
			baseUrl,
			`/personagem/${charId}?texto=${encodeURIComponent("TESTE")}`,
		);
		assert.deepEqual(
			slotsFiltrados(textoComum.text),
			[1, 5, 10],
			"?texto=TESTE casa os três itens catalogados",
		);

		const semResultado = await request(
			baseUrl,
			`/personagem/${charId}?texto=zzz`,
		);
		assert.equal(semResultado.response.status, 200);
		assert.ok(semResultado.text.includes("Nenhum item corresponde ao filtro"));
		assert.deepEqual(
			slotsFiltrados(semResultado.text),
			[],
			"filtro sem resultado não inventa linha",
		);
		assert.ok(
			porArmadura.text.includes("ordem=nome&amp;categoria=armadura"),
			"link de ordem preserva o filtro",
		);

		const categoriaInvalida = await request(
			baseUrl,
			`/personagem/${charId}?categoria=invalida`,
		);
		assert.equal(categoriaInvalida.response.status, 200);
		assert.equal(
			linhasDoEquipamento(categoriaInvalida.text).length,
			16,
			"categoria fora do mapa não filtra",
		);

		// Especial category
		const porEspecial = await request(
			baseUrl,
			`/personagem/${charId}?categoria=especial`,
		);
		assert.equal(porEspecial.response.status, 200);
		assert.deepEqual(
			slotsFiltrados(porEspecial.text),
			[15],
			"?categoria=especial nomeia o slot 15",
		);
		assert.ok(
			porEspecial.text.includes("1 de 16 slots"),
			"o resumo conta a categoria do slot 15",
		);
		assert.ok(
			porEspecial.text.includes("Item especial"),
			"o formulário mostra o rótulo da quarta categoria",
		);

		// Slot and grau filters
		const porSlotFiltro = await request(
			baseUrl,
			`/personagem/${charId}?slot=5`,
		);
		assert.equal(porSlotFiltro.response.status, 200);
		assert.deepEqual(slotsFiltrados(porSlotFiltro.text), [5], "?slot=5");

		const slotForaDoMapa = await request(
			baseUrl,
			`/personagem/${charId}?slot=99`,
		);
		assert.equal(
			linhasDoEquipamento(slotForaDoMapa.text).length,
			16,
			"slot fora de 0–15 não filtra",
		);

		const porGrau = await request(baseUrl, `/personagem/${charId}?grau=2`);
		assert.deepEqual(
			slotsFiltrados(porGrau.text),
			[1, 5, 10],
			"?grau=2 pega os três itens de grau 2",
		);
		assert.ok(
			porGrau.text.includes("3 de 16 slots"),
			"o resumo conta o filtro de grau",
		);

		const slotEGrau = await request(
			baseUrl,
			`/personagem/${charId}?slot=1&grau=2`,
		);
		assert.deepEqual(
			slotsFiltrados(slotEGrau.text),
			[1],
			"slot e grau combinam",
		);

		const slotECategoria = await request(
			baseUrl,
			`/personagem/${charId}?slot=5&categoria=armadura`,
		);
		assert.deepEqual(
			slotsFiltrados(slotECategoria.text),
			[],
			"slot e categoria combinam por AND",
		);

		const grauInvalido = await request(
			baseUrl,
			`/personagem/${charId}?grau=abc`,
		);
		assert.equal(
			linhasDoEquipamento(grauInvalido.text).length,
			16,
			"grau não numérico não filtra",
		);

		// Chip da habilidade
		assert.ok(
			profile.text.includes('<span class="chip">Faith</span>'),
			"chip da habilidade mostra a linhagem do catálogo",
		);

		// robots and x-robots-tag already tested above

		// Cleanup
		await sdb
			.query("DELETE FROM game.character WHERE id = $1", [charId])
			.catch(() => {});
		await sdb
			.query("DELETE FROM game.account WHERE id = $1", [accountId])
			.catch(() => {});
		await sdb
			.query(
				"DELETE FROM content.item_catalog WHERE item_index IN (9001,9002,9003,9004)",
			)
			.catch(() => {});

		console.log("e2e personagem: OK");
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
