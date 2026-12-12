import { db, withTransaction } from "@/adaptadores/saida/banco/adapter";
import { assert } from "@/dominio/erro";

export {
	canalLauncherValido,
	hashSha256Valido,
	idValido,
	manifestoHttpsValido,
	versaoSemverValida,
} from "@/dominio/cms";

export async function listAllNews() {
	const result = await db().query(
		`SELECT id, slug, title, status, pinned, published_at, updated_at
       FROM portal.news ORDER BY updated_at DESC LIMIT 100`,
	);
	return result.rows;
}

export async function setNewsStatus(id: string, publish: boolean) {
	assert(/^\d+$/.test(id), "id_invalido", "notícia inválida");
	const result = await db().query(
		`UPDATE portal.news
        SET status = CASE WHEN $2 THEN 'published' ELSE 'draft' END,
            published_at = CASE WHEN $2 THEN coalesce(published_at, now()) ELSE NULL END,
            pinned = CASE WHEN $2 THEN pinned ELSE false END,
            updated_at = now()
      WHERE id = $1 AND status <> 'archived'
      RETURNING id, slug, status, published_at`,
		[id, publish],
	);
	assert(result.rows[0], "noticia_ausente", "notícia não encontrada", 404);
	return result.rows[0];
}

export async function listAllGuides() {
	const result = await db().query(
		`SELECT id, slug, category, title, status, published_at, updated_at
       FROM portal.guide ORDER BY updated_at DESC LIMIT 100`,
	);
	return result.rows;
}

export async function setGuideStatus(id: string, publish: boolean) {
	assert(/^\d+$/.test(id), "id_invalido", "guia inválido");
	const result = await db().query(
		`UPDATE portal.guide
        SET status = CASE WHEN $2 THEN 'published' ELSE 'draft' END,
            published_at = CASE WHEN $2 THEN coalesce(published_at, now()) ELSE NULL END,
            updated_at = now()
      WHERE id = $1 AND status <> 'archived'
      RETURNING id, slug, status, published_at`,
		[id, publish],
	);
	assert(result.rows[0], "guia_ausente", "guia não encontrado", 404);
	return result.rows[0];
}

export async function listReleases() {
	const result = await db().query(
		`SELECT id, channel, version, manifest_url, manifest_sha256, status, released_at, revoked_at
       FROM portal.launcher_release ORDER BY created_at DESC LIMIT 50`,
	);
	return result.rows;
}

/** Só publica manifesto HTTPS com SHA-256 de 64 hex; sem os dois, a versão fica draft. */
export async function publishRelease(input: {
	channel: "stable" | "beta";
	version: string;
	manifestUrl: string;
	manifestSha256: string;
	notesMd?: string;
	personId: string;
}) {
	assert(
		input.channel === "stable" || input.channel === "beta",
		"canal_invalido",
		"canal do launcher inválido",
	);
	assert(
		/^\d+\.\d+\.\d+(-[a-z0-9.]+)?$/.test(input.version),
		"versao_invalida",
		"versão semver inválida",
	);
	assert(
		/^https:\/\//.test(input.manifestUrl),
		"manifesto_inseguro",
		"manifesto precisa de HTTPS",
	);
	assert(
		/^[0-9a-f]{64}$/.test(input.manifestSha256),
		"hash_invalido",
		"SHA-256 do manifesto inválido",
	);
	return withTransaction(async (client) => {
		await client.query(
			"UPDATE portal.launcher_release SET status = 'revoked', revoked_at = now() WHERE channel = $1 AND status = 'published' AND version <> $2",
			[input.channel, input.version],
		);
		const existing = await client.query<{ id: string }>(
			"SELECT id FROM portal.launcher_release WHERE channel = $1 AND version = $2",
			[input.channel, input.version],
		);
		const result = existing.rows[0]
			? await client.query(
					`UPDATE portal.launcher_release
              SET manifest_url = $3, manifest_sha256 = $4, notes_md = $5, status = 'published',
                  released_at = now(), revoked_at = NULL, published_by_person_id = $6, updated_at = now()
            WHERE id = $1 AND channel = $2
            RETURNING id, version, channel, status`,
					[
						existing.rows[0].id,
						input.channel,
						input.manifestUrl,
						input.manifestSha256,
						input.notesMd?.slice(0, 20_000) ?? "",
						input.personId,
					],
				)
			: await client.query(
					`INSERT INTO portal.launcher_release
             (channel, version, manifest_url, manifest_sha256, notes_md, status, released_at, published_by_person_id)
           VALUES ($1,$2,$3,$4,$5,'published',now(),$6)
           RETURNING id, version, channel, status`,
					[
						input.channel,
						input.version,
						input.manifestUrl,
						input.manifestSha256,
						input.notesMd?.slice(0, 20_000) ?? "",
						input.personId,
					],
				);
		return result.rows[0];
	});
}
