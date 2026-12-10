import type { MetadataRoute } from "next";

/**
 * O perfil público não é diretório: ele existe para quem já tem o id do personagem, e o ranking é a
 * única superfície de listagem (`rankings(50)`). Sem esta regra, um buscador segue os links do
 * ranking e indexa `/personagem/1..N`, o que transforma a rota em catálogo de quem tem o quê. A
 * decisão de 2026-12-11 está em `planejamento-0.1.0/wyd-portal/docs/roadmap/WYDPOR-F7.md` §Perfil
 * não é diretório. `robots.txt` só vale para rastreador que obedece; o cabeçalho `x-robots-tag` em
 * `next.config.mjs` repete a regra na própria resposta.
 */
export default function robots(): MetadataRoute.Robots {
  return {
    rules: [{ userAgent: "*", allow: "/", disallow: ["/personagem/"] }],
  };
}
