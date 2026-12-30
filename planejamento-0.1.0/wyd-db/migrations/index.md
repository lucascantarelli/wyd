# Migrations — índice

> Navegação da pasta. O estado da série é de [`../migrations-checklist.md`](../migrations-checklist.md);
> este índice não copia nem resume estado.
>
> Nota transversal: [`serie-e-regras.md`](serie-e-regras.md) — ordem, ledger, idempotência e drift.

**Estado:** aceito (2026-12-17; `0040` em 2026-12-23). A série real é a de `crates/wyd-db/migrations/`: **40 arquivos**
(`0001_bootstrap.sql` a `0040_character_last_city.sql`, `V` em 2026-12-23). O DDL mora em
[`../ddl-confirmado.md`](../ddl-confirmado.md).

## 1. Páginas por arquivo

Existe uma página por arquivo da série, com o mesmo nome do `.sql`. A página nasce do arquivo real; ela
não descreve a numeração anterior.

| Arquivo | Página |
|---|---|
| `0001_bootstrap.sql` | [0001 — bootstrap](0001_bootstrap.md) |
| `0002_ops_audit.sql` | [0002 — auditoria e configuração](0002_ops_audit.md) |
| `0003_portal_person.sql` | [0003 — pessoa do portal](0003_portal_person.md) |
| `0004_portal_access.sql` | [0004 — acesso ao portal](0004_portal_access.md) |
| `0005_game_account.sql` | [0005 — conta de jogo](0005_game_account.md) |
| `0006_game_character.sql` | [0006 — personagem](0006_game_character.md) |
| `0007_game_session.sql` | [0007 — sessão e canal](0007_game_session.md) |
| `0008_game_skills.sql` | [0008 — habilidades](0008_game_skills.md) |
| `0009_game_inventory.sql` | [0009 — inventário](0009_game_inventory.md) |
| `0010_game_guild.sql` | [0010 — guilda](0010_game_guild.md) |
| `0011_game_economy.sql` | [0011 — economia](0011_game_economy.md) |
| `0012_ops_delivery.sql` | [0012 — entrega e fila](0012_ops_delivery.md) |
| `0013_content_taxonomy.sql` | [0013 — taxonomia de conteúdo](0013_content_taxonomy.md) |
| `0014_content_item.sql` | [0014 — item](0014_content_item.md) |
| `0015_content_skill.sql` | [0015 — skill](0015_content_skill.md) |
| `0016_content_world.sql` | [0016 — mundo do cliente](0016_content_world.md) |
| `0017_content_rules.sql` | [0017 — regras de refino e composição](0017_content_rules.md) |
| `0018_content_overrides.sql` | [0018 — edição do staff](0018_content_overrides.md) |
| `0019_content_maps.sql` | [0019 — mapa e teleporte](0019_content_maps.md) |
| `0020_content_combat.sql` | [0020 — combate e drop](0020_content_combat.md) |
| `0021_content_quests_events.sql` | [0021 — quest, evento e arena](0021_content_quests_events.md) |
| `0022_game_quests_events.sql` | [0022 — progresso, Kefra, castelo e arena](0022_game_quests_events.md) |
| `0023_views.sql` | [0023 — views de leitura](0023_views.md) |
| `0024_portal_content.sql` | [0024 — notícia, banner, guia e release](0024_portal_content.md) |
| `0025_portal_mfa.sql` | [0025 — segundo fator](0025_portal_mfa.md) |
| `0026_admin_grants.sql` | [0026 — privilégios do admin](0026_admin_grants.md) |
| `0027_ops_idempotency.sql` | [0027 — idempotência do admin](0027_ops_idempotency.md) |
| `0028_portal_market.sql` | [0028 — mercado e custódia](0028_portal_market.md) |
| `0029_game_character_save.sql` | [0029 — versão e posição do personagem](0029_game_character_save.md) |
| `0030_admin_conta.sql` | [0030 — conta de jogo pelo admin](0030_admin_conta.md) |
| `0031_portal_read_views.sql` | [0031 — home e ranking do portal](0031_portal_read_views.md) |
| `0032_portal_game_read_views.sql` | [0032 — leitura de `game` pelo portal](0032_portal_game_read_views.md) |
| `0033_gateway_read_grants.sql` | [0033 — leitura do gateway](0033_gateway_read_grants.md) |
| `0034_custodia_listing_ref.sql` | [0034 — índice de custódia](0034_custodia_listing_ref.md) |
| `0035_sessao_portal.sql` | [0035 — sessão do portal](0035_sessao_portal.md) |
| `0036_portal_gateway.sql` | [0036 — escrita do gateway no portal](0036_portal_gateway.md) |
| `0037_portal_consent_rotacao.sql` | [0037 — rotação de consentimento](0037_portal_consent_rotacao.md) |
| `0038_market_listing_vendedor_criado.sql` | [0038 — índice do vendedor](0038_market_listing_vendedor_criado.md) |
| `0039_channel_handoff.sql` | [0039 — consumo durável da troca de canal](0039_channel_handoff.md) |
| `0040_character_last_city.sql` | [0040 — última cidade do personagem](0040_character_last_city.md) |
| `0041_character_kill_streaks.sql` | [0041 — streaks PvP no chaos](0041_character_kill_streaks.md) |
| `0042_level_item_claim.sql` | [0042 — prêmio de nível entregue uma vez](0042_level_item_claim.md) |
| `0043_character_arch.sql` | [0043 — vínculo Mortal ↔ Arch](0043_character_arch.md) |

## 2. Páginas regeradas em 2026-12-14

As páginas de `0016` a `0038` foram escritas de novo a partir do `.sql` real, uma por arquivo, com o
mesmo nome. Antes, elas descreviam a numeração anterior à renumeração de 2026-12-12 e citavam nomes que não existem em `crates/wyd-db/migrations/` — por exemplo, `0019_content_world.md` (nome histórico; a página do mundo é hoje [0016](0016_content_world.md)) e `0032_admin_grants.md` (nome histórico; hoje [0026](0026_admin_grants.md)).

A regra vale para o futuro: página de migration nasce só quando o `.sql` daquele número existe, com o
mesmo nome, e descreve o arquivo real. O registro da remoção das páginas antigas está em
o corte documental.

## 3. Resíduo conhecido no cabeçalho do `.sql`

Vários `.sql` ainda abrem com o número antigo no comentário (por exemplo, `0016_content_world.sql` diz `0019_content_world`, nome histórico; a página atual é [0016](0016_content_world.md)). O nome do arquivo e a posição na série são os corretos; só o comentário está
velho. Cada página afetada registra o resíduo na §1. Como o arquivo aplicado é imutável
([`serie-e-regras.md`](serie-e-regras.md) §2.2), a correção não pode ser edição do arquivo já aplicado:
ela espera a troca de série ou um arquivo novo.
