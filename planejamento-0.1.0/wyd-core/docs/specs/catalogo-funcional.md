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
(`verificação links`, que varre `site/**/*.html`) não alcança estas páginas. Quem as confere é
`verificação caminhos`, que exige que toda citação em crase resolva no disco: os caminhos abaixo são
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

### 4.1 Destino de `G-01`–`G-17` na `0.1.0`

O dono do escopo é `wyd-core`, e a fase que o declara é a `C5` do plano de camadas. “Fora do loop”
significa que o G não entra na `C5` e fica no roadmap da família (`0.3.0`–`0.6.0`), como a `C5` diz.

| Grupo | Nome | Destino declarado |
|---|---|---|
| `G-01` | guilda | fora do loop: `0.6.0` (`escopo-da-0-1-0-nos-oito-planos.md` §3.1) |
| `G-02` | guerra e castelo | fora do loop: `0.6.0` (mesma seção) |
| `G-03` | PK, chaos e morte | fora do loop: `0.4.0` (decisão do dono em 2026-12-14) |
| `G-04` | party | fora do loop: sem família no mapa (mesma seção) |
| `G-05` | chat | fora do core: fio e sessão em `wyd-net`/`wyd-server` (`catalogo` §1) |
| `G-06` | trade | fora do loop: `0.5.0` (mesma seção) |
| `G-07` | baú e armazém | fora do loop: `0.5.0` (mesma seção) |
| `G-08` | loja de NPC | fora do loop: `0.5.0` (mesma seção) |
| `G-09` | teleporte e portais | fora do loop: sem família no mapa (mesma seção) |
| `G-10` | colisão e pathfinding | fora do loop: sem família no mapa (mesma seção) |
| `G-11` | clima e ciclo | fora do loop: sem família no mapa (mesma seção) |
| `G-12` | affects | fora do loop: sem família no mapa (mesma seção) |
| `G-13` | montaria | fora do loop: sem família no mapa (mesma seção) |
| `G-14` | fadas e familiares | fora do loop: sem família no mapa (mesma seção) |
| `G-15` | eventos sazonais | fora do loop: `0.6.0` (mesma seção) |
| `G-16` | forja e crafting | fora do loop: sem família no mapa (mesma seção) |
| `G-17` | gema e refino | fora do loop: sem família no mapa (mesma seção) |

O dono de cada página está no cabeçalho `> Dono:` dela, em
`planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/`; `G-05` tem dono `wyd-core` (roteamento) e
`wyd-net`/`wyd-server` (fio e sessão).

#### Decisão registrada — destino de `G-03`

**Resposta do dono (2026-12-14): opção B.** `G-03` vai para `0.4.0` com o combate, e a
`0.1.0` fica sem PK. A opção A (entrar no loop da `C5`) e a opção C (ficar fora do plano ativo)
ficaram fora.

**Consequência registrada:** a `C5` não cresce, a `C1`–`C5` convivem com personagem sem penalidade
de morte, e o save pode precisar de retrabalho na `0.4.0`. `LCORE-08` fica com a fase `0.4.0` pelo mapa de `G-03`, sem fase na `0.1.0`.
