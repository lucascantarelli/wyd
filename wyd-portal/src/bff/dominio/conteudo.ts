import { db } from "@/banco/db";

/**
 * Contagem da home. Lê a view de `portal`, nunca `game`: o papel `wyd_portal` não tem `USAGE`
 * no schema de jogo (`P-17`); a view `0037` corre com os direitos do dono e dá forma à leitura.
 */
export async function homeStats() {
  const result = await db().query<{ characters: number; accounts: number; online: number }>(
    `SELECT characters, accounts, online FROM portal.v_home_stats`,
  );
  return { ...result.rows[0], measuredAt: new Date() };
}

export async function listPublicNews(limit = 20) {
  const result = await db().query<{
    id: string;
    slug: string;
    title: string;
    summary: string;
    published_at: Date;
    pinned: boolean;
  }>(
    `SELECT id, slug, title, summary, published_at, pinned
       FROM portal.news
      WHERE status = 'published' AND published_at <= now()
      ORDER BY pinned DESC, published_at DESC
      LIMIT $1`,
    [limit],
  );
  return result.rows;
}

export async function getPublicNews(slug: string) {
  const result = await db().query<{
    slug: string;
    title: string;
    summary: string;
    body_md: string;
    published_at: Date;
  }>(
    `SELECT slug, title, summary, body_md, published_at
       FROM portal.news
      WHERE slug = $1 AND status = 'published' AND published_at <= now()`,
    [slug],
  );
  return result.rows[0] ?? null;
}

export async function rankings(limit = 20) {
  const result = await db().query<{
    id: string;
    name: string;
    class: number;
    level: number;
    exp: string;
    guild_name: string | null;
  }>(
    `SELECT id, name, class, level, exp, guild_name
       FROM portal.v_ranking
      ORDER BY level DESC, exp DESC, name
      LIMIT $1`,
    [limit],
  );
  return result.rows;
}

export async function latestLauncher() {
  const result = await db().query<{
    version: string;
    channel: string;
    manifest_url: string;
    manifest_sha256: string;
    notes_md: string;
    released_at: Date;
  }>(
    `SELECT version, channel, manifest_url, manifest_sha256, notes_md, released_at
       FROM portal.launcher_release
      WHERE status = 'published' AND released_at <= now()
      ORDER BY released_at DESC
      LIMIT 1`,
  );
  return result.rows[0] ?? null;
}

export async function listGuides(category?: string) {
  const result = await db().query<{
    slug: string;
    category: string;
    title: string;
    published_at: Date;
  }>(
    `SELECT slug, category, title, published_at
       FROM portal.guide
      WHERE status = 'published' AND published_at <= now()
        AND ($1::text IS NULL OR category = $1)
      ORDER BY category, title`,
    [category ?? null],
  );
  return result.rows;
}

export async function getGuide(slug: string) {
  const result = await db().query<{
    slug: string;
    category: string;
    title: string;
    body_md: string;
    published_at: Date;
  }>(
    `SELECT slug, category, title, body_md, published_at
       FROM portal.guide
      WHERE slug = $1 AND status = 'published' AND published_at <= now()`,
    [slug],
  );
  return result.rows[0] ?? null;
}

export async function getItemSheet(itemIndex: number) {
  const result = await db().query<{
    item_index: number;
    name: string;
    kind_slug: string | null;
    grade: number;
    effect_names: string[];
    /** Nome do símbolo em `content.item_effect`, na ordem de `effect_names`; sem linha no mapa, o
     *  próprio slug permanece, para nenhum efeito sumir da ficha. */
    effect_labels: string[] | null;
    req_level: number;
    req_str: number;
    req_int: number;
    req_dex: number;
    req_con: number;
    stat_source: string;
  }>(
    `SELECT s.item_index, s.name, s.kind_slug, s.grade, s.effect_names, s.req_level,
            s.req_str, s.req_int, s.req_dex, s.req_con, s.stat_source,
            (SELECT array_agg(coalesce(f.name, u.slug) ORDER BY u.ord)
               FROM unnest(s.effect_names) WITH ORDINALITY AS u(slug, ord)
               LEFT JOIN content.item_effect f ON f.slug = u.slug) AS effect_labels
       FROM content.v_item_sheet s
      WHERE s.item_index = $1`,
    [itemIndex],
  );
  return result.rows[0] ?? null;
}

export async function atlas() {
  const result = await db().query<{
    map_id: number;
    name: string;
    region_id: number | null;
    teleports: { to_map_id: number; to_x: number; to_y: number }[];
  }>(
    `SELECT m.map_id, m.name, m.region_id,
            coalesce(json_agg(json_build_object('to_map_id', t.to_map_id,
              'to_x', t.to_x, 'to_y', t.to_y)) FILTER (WHERE t.id IS NOT NULL), '[]'::json) AS teleports
       FROM content.map_definition m
       LEFT JOIN content.teleport_route t ON t.from_map_id = m.map_id
      GROUP BY m.map_id
      ORDER BY m.map_id`,
  );
  return result.rows;
}

/** Busca pública única: item, guia e mapa; `ILIKE` usa as dobras já indexadas. */
export async function search(term: string) {
  const q = term.trim();
  if (q.length < 2) return { items: [], guides: [], maps: [] };
  const pattern = `%${q}%`;
  const [items, guides, maps] = await Promise.all([
    db().query<{ item_index: number; name: string }>(
      `SELECT item_index, name FROM content.item_catalog
        WHERE enabled AND (name ILIKE $1 OR name_fold LIKE lower($1))
        ORDER BY name LIMIT 20`,
      [pattern],
    ),
    db().query<{ slug: string; title: string }>(
      `SELECT slug, title FROM portal.guide
        WHERE status = 'published' AND title ILIKE $1
        ORDER BY title LIMIT 20`,
      [pattern],
    ),
    db().query<{ map_id: number; name: string }>(
      `SELECT map_id, name FROM content.map_definition
        WHERE name ILIKE $1 ORDER BY name LIMIT 20`,
      [pattern],
    ),
  ]);
  return { items: items.rows, guides: guides.rows, maps: maps.rows };
}
