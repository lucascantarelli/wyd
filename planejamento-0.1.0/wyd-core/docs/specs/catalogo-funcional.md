# Catálogo funcional — sistemas de jogo

> Pergunta: "quais sistemas de jogo (guerras, mobs, NPCs, canais, skills, classes, quests, armas, armaduras, lojas, mercado, crafting, magias, poções, pets, montarias) estão mapeados e quem é o dono?"
> Público: Produto, arquitetura e desenvolvimento
> Dono: `wyd-core` (modelo) + `wyd-db` (catálogo/dicionário)
> Base: `wyd-docs/docs/sistemas/wyd-db/dicionario-dados/dominio-catalogo.md`; `wyd-core-0.1.0.md`; `wyd-portal/docs/arquitetura/...`
> Revisado em: 2026-11-25

**Estado:** proposto (2026-11-25). Catálogo é dono do `wyd-db`; esta página é o mapa de fronteira.

## 1. Dono por área

| Área | Dono do modelo | Dono do catálogo/dado | Estado |
|---|---|---|---|
| Guerra / PvP / canal | `wyd-core` | `wyd-db` (tabelas `game.*`) | proposto |
| Mobs / NPCs / IA | `wyd-core` | `wyd-db` | proposto |
| Classes / skills / feitiços | `wyd-core`/`wyd-sim` | `wyd-db` | proposto |
| Quests | `wyd-core` | `wyd-db` | proposto |
| Armas / armaduras / itens | `wyd-core` | `wyd-db` (domínio-catalogo) | proposto |
| Lojas / mercado / crafting | `wyd-core`/`wyd-portal` | `wyd-db` | proposto |
| Poções / buffs | `wyd-core`/`wyd-sim` | `wyd-db` | proposto |
| Pets / companheiros / montarias | `wyd-core` | `wyd-db` | proposto |
| Canais / chat | `wyd-net`/`wyd-server` | `wyd-db` | proposto |

## 2. Fonte de verdade

- Catálogo de itens: `wyd-docs/docs/sistemas/wyd-db/dicionario-dados/dominio-catalogo.md`.
- Fórmulas/curvas: `wyd-sim` (determinísticas, com `stat_source`).
- Captura do cliente 7662: `wyd-client` (`LCLI-02`/`LCLI-03`).

## 3. O que esta página não cobre

- Números de balanceamento (dono: `wyd-sim`, com fixture capturada).
- Conteúdo seedado (depende de curadoria, `pedido-de-curadoria-dos-seeds.md`).

## 4. Especificações aceitas por grupo (`V`, 2026-12-07)

Cada grupo `G-01`–`G-20` tem página própria `aceito`; esta é a entrada de navegação.

`planejamento-0.1.0/` não é publicado (decisão `LPDOC-08`), então o verificador de links do site
(`gate check links`, que varre `site/**/*.html`) não alcança estas páginas. Quem as confere é
`gate check caminhos`, que exige que toda citação em crase resolva no disco: os caminhos abaixo são
escritos da raiz do repositório justamente para caírem nessa medição.

| Grupo | Página |
|---|---|
| `G-01` | `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-01-guilda.md` |
| `G-02` | `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-02-guerra-e-castelo.md` |
| `G-03` | `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-03-pk-chaos-e-morte.md` |
| `G-04` | `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-04-party.md` |
| `G-05` | `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-05-chat.md` |
| `G-06` | `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-06-trade.md` |
| `G-07` | `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-07-bau-e-armazem.md` |
| `G-08` | `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-08-loja-de-npc.md` |
| `G-09` | `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-09-teleporte-e-portais.md` |
| `G-10` | `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-10-colisao-e-pathfinding.md` |
| `G-11` | `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-11-clima-e-ciclo.md` |
| `G-12` | `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-12-affects.md` |
| `G-13` | `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-13-montaria.md` |
| `G-14` | `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-14-fadas-e-familiares.md` |
| `G-15` | `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-15-eventos-sazonais.md` |
| `G-16` | `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-16-forja-e-crafting.md` |
| `G-17` | `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-17-gema-e-refino.md` |
| `G-18` | `planejamento-0.1.0/wyd-portal/docs/specs/g-18-ranking-e-cash-shop.md` |
| `G-19` | `planejamento-0.1.0/wyd-launcher/docs/specs/g-19-aceite-de-termos-e-atalho.md` |
| `G-20` | `planejamento-0.1.0/wyd-sim/docs/specs/g-20-rng-de-paridade.md` |
