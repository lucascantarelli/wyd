> Pergunta: "que dado de desenvolvimento entra em `seeds/portal.sql`, `personagens.sql`, `mercado.sql` e `admin.sql`, com vínculo e coerência, para testar o sistema inteiro?"
> Público: desenvolvimento, QA e operação local
> Dono: equipe do `wyd-db` com a curadoria de conteúdo
> Base: `proposta-auditoria-do-banco.md` §9.1, §9.2, §9.3 e §12; `plano-de-dados-e-seeds.md` §1–§4; `plano-migrations.md` §4; DDL de `crates/wyd-db/migrations/`
> Revisado em: 2026-12-13

**Estado:** proposto (2026-12-13). Esta página é o mapeamento dos quatro seeds de ambiente; ela não
contém as linhas, porque o dado só nasce no arquivo `.sql` depois do aceite (`AGENTS.md` §5.1). O que
já existe é `conteudo.sql` (catálogo, mundo, regras e quests), `dev.sql` (canais e `teste01`) e
`staff.sql` (cinco pessoas e contas de jogo) — os três com dado e aplicados pelo `db-init` só com
`WYD_DB_SEED=1` (`V`, 2026-12-13).

## 1. Regra do dado de desenvolvimento

| Regra | Efeito no arquivo |
|---|---|
| Todo dado nasce de uma chave natural, nunca de id fixo | `INSERT … SELECT` por `login`, `slug`, `email`, `name` ou `item_index`; id vem do banco |
| Todo vínculo é declarado por FK ou por `SELECT` da linha dona | personagem aponta para conta; anúncio aponta para personagem e item; notícia aponta para pessoa |
| Campo opcional só fica vazio quando o domínio não tem valor real | `cover_url` e `link_url` recebem URL `https://` de dev; `ends_at` só em leilão |
| Número coerente com o vizinho | carteira = soma do extrato; `bid_count` = lances; `current_bid_id` = maior lance ativo; `fee_amount + net_amount = price_gross` |
| Data dentro da janela de dev (2026-12) e ordem cronológica | `published_at` < `archived_at`; `created_at` ≤ `settled_at` |
| Idempotente por chave natural | `ON CONFLICT` na chave única; rodar duas vezes não duplica e não falha |
| Nada de valor aleatório | nenhum `random()`, `generate_series` com dado inventado, nome sem sentido (`asdf`, `teste2`) |

## 2. Grafo de carga

```text
conteudo.sql  → catálogo, mundo, regras, quests           (já existe)
dev.sql       → canal + pessoa teste01 + conta teste01     (já existe)
staff.sql     → 5 pessoas + 5 contas admin1..admin5        (já existe)
portal.sql    → notícia, banner, guia, launcher, recompensa, donate
personagens.sql → 15 personagens, atributos, skills, itens, guild
mercado.sql   → carteira, anúncio, custódia, lance, transação, avaliação
admin.sql     → fila, idempotência, auditoria, tentativa de login, config
```

A ordem é obrigatória: cada arquivo lê linha do anterior. `portal.sql` lê `staff.sql` (autor das
notícias). `personagens.sql` lê `staff.sql` e `dev.sql` (contas) e `conteudo.sql` (classe, skill e
item). `mercado.sql` lê `personagens.sql` (item e personagem) e `portal.sql` (compra e crédito).
`admin.sql` lê as contas e os personagens.

## 3. `portal.sql` — conteúdo e economia do portal

Autor de todo conteúdo: as cinco pessoas de `staff.sql`, distribuídas por rodízio (`admin1` a `admin5`).
`author_person_id` e `updated_by_person_id` nunca ficam nulos onde há revisor.

| Tabela | Linhas | Dado e vínculo |
|---|---:|---|
| `portal.news` | 8 | 6 `published` (datas de 2026-11-20 a 2026-12-12), 1 `pinned` (manutenção programada), 1 `draft`, 1 `archived` com `archived_at`; `summary` e `body_md` com texto de dev curto e coerente com o título; `cover_url` `https://…` em todas as publicadas |
| `portal.banner` | 4 | um por `slot` (`home_hero`, `home_side`, `login`, `launcher`); `featured_character_id` aponta para personagem de `personagens.sql` nos slots de home; `priority` 10/20/30/40; `enabled` verdadeiro em três e falso em um |
| `portal.guide` | 6 | categorias `iniciante`, `classes`, `refino`, `mercado`, `pvp`, `quests`; 5 `published`, 1 `draft`; `body_md` com passo a passo que cita nome de item e NPC do catálogo |
| `portal.launcher_release` | 3 | canais `stable`, `beta` e `dev`, versões distintas e `sha256` de 64 caracteres hex; a `stable` é a mais antiga que ainda vale |
| `portal.daily_reward_item` | 7 | um por dia 1–7; dia 1 a 5 com `item_index` do catálogo e `qty` 1–3, dia 6 com item melhor, dia 7 com `gold = 50000`; nenhum dia com item e ouro nulos ao mesmo tempo |
| `portal.daily_reward_claim` | 3 | `admin1`/`admin2`/`teste01` resgatando dias diferentes em datas distintas; `reward_item_id` do dia correspondente |
| `portal.donate_shop_item` | 6 | item de catálogo com preço em crédito, dois deles com `item_index` repetido em quantidade diferente; preço coerente com o do `game.item_price` |
| `portal.kingdom_cape_price` | 1 | linha única (`id = 1`), `version = 1`, custo 8/8 |
| `portal.donate_credit` | 4 | crédito para `admin1`, `admin2`, `teste01` e `admin3`, `idempotency_key` distinto por linha |
| `portal.donate_debit` | 3 | débito das mesmas contas, `reason` `shop_purchase`, valor menor que o crédito da conta |

Regra de saldo: o crédito de cada conta é sempre maior que o débito, e o saldo do dia é o que
`market_wallet` de `mercado.sql` usa.

## 4. `personagens.sql` — personagens, atributos, skills e itens

| Grupo | Contas | Personagens | Nível | Papel no teste |
|---|---|---:|---:|---|
| Staff | `admin1`–`admin5` | 1 por conta, `slot = 0` | 400, `tier = nightmare` | o pedido de §9.2; nome `[GM] …` |
| Jogador | `teste01` | 4, `slot = 0..3` | 1, 50, 120, 250 | cobre os quatro espaços e as faixas de nível |
| Jogador extra | `admin1` (vaga 2) | 1, `slot = 1` | 60 | prova duas contas e personagem em vaga diferente |

Total: **10 personagens**. Classe por `content.game_class.slug` (`transknight`, `foema`, `huntress`,
`beastmaster`), com `character_skill_mask` 32 bits ligados nos GMs e máscara da classe nos demais.

| Tabela | Linhas | Dado e vínculo |
|---|---:|---|
| `game.character` | 10 | `content_version` = `max(content.content_version)`; `exp` coerente com o nível; `coin` 1.000.000 nos GMs e 10.000–500.000 nos demais; `recall_x`/`recall_y` de um mapa do catálogo |
| `game.character_status` | 10 | `hp_max`/`mp_max` por classe e nível; `hp`/`mp` cheios; `pvp_points` variados (0–500); `regen_*` e `resist_*` com valor de classe |
| `game.character_scores` | 10 | `base_*` iguais a `current_*`; atributos somam o que as skills dão de bônus |
| `game.character_special` | 10 | quatro especiais com valor > 0 nos GMs; zero só onde o teste pede especial vazio |
| `game.character_short_skill` | 10 | quatro atalhos com skill da classe (0–255) |
| `game.character_skill` | ~120 | uma linha por skill da classe ou linhagem que o personagem pode aprender; `level` 1–10 coerente com o nível |
| `game.character_learned_skill` | ~120 | mesma skill de `character_skill`, com o `level` já aprendido |
| `game.character_lineage` | 10 | linhagem de §9.2 nos GMs (`special_magic`, `black_magic`, `nature`, `evocation`, `magic_sword`) |
| `game.character_affect` | 15 | 1–2 efeitos por personagem, com prazo futuro e um expirado para testar limpeza |
| `game.character_chaos` | 10 | valor de 0 a 100; GMs com 0, um jogador no topo |
| `game.character_item` | ~60 | kit de §12: arma de grau 8 da classe com `refine = 11` e gema, conjunto de grau 4 com `refine = 11`, `Brinco_de_Athena` (591) com `refine = 10`, capa, três consumíveis; `slot` sem colisão |
| `game.vault_item` | ~20 | dois itens de reserva por GM e no `teste01`, com `qty` > 1 |
| `game.refine_pity` | 10 | contador por personagem e item, coerente com o kit |
| `game.guild` | 2 | `[GM] Staff` e `Guardiões`, com nível, fama e `master` = personagem de `personagens.sql` |
| `game.guild_member` | 8 | os cinco GMs no primeiro, três jogadores no segundo; um `cargo` por linha |
| `game.guild_relation` | 2 | aliança entre as duas e guerra declarada com guild de fixture, se o `CHECK` permitir |
| `game.guild_tower` | 2 | uma torre por guild com posição e dono |

Regra de item: todo `item_index` existe em `content.item_catalog`; arma e conjunto são os da classe do
personagem; `refine` respeita `content.refine_rate` e `content.accessory_refine_rule`.

## 5. `mercado.sql` — anúncio, custódia e transação

| Tabela | Linhas | Dado e vínculo |
|---|---:|---|
| `portal.market_fee_rule` | 2 | taxa 500 bps desde 2026-11-01 e 300 bps desde 2026-12-01, `created_by_person_id` de `admin1` |
| `portal.market_wallet` | 6 | as cinco contas de staff e `teste01`; saldo igual ao crédito de `donate_credit` menos o débito de `donate_debit` |
| `portal.market_ledger` | 12 | recarga (de `donate_credit`), compra, venda, taxa e retenção; `balance_after` é o saldo depois da linha, na ordem de `created_at` |
| `game.market_escrow` | 10 | uma linha por anúncio ativo ou vendido, com item e dono do anúncio |
| `portal.market_listing` | 10 | 6 `venda` (4 `ativo`, 1 `vendido`, 1 `cancelado`) e 4 `leilao` (3 `ativo` com `ends_at` futuro, 1 `expirado`); `fee_bps` da regra vigente; `escrow_ref` preenchido em todo `ativo`; `character_id` do dono |
| `portal.market_bid` | 8 | lances nos três leilões ativos, dois lances no mais caro; `bidder_account_id` diferente do vendedor; `current_bid_id` e `bid_count` do anúncio batem |
| `portal.market_transaction` | 3 | o anúncio `vendido` e dois leilões encerrados; `fee_amount + net_amount = price_gross`; `idempotency_key` distinto |
| `portal.market_review` | 3 | uma por transação, nota 4–5, comentário de dev; `reviewer_account_id` é o comprador |
| `portal.market_reputation` | 6 | uma por conta com transação, média das notas e contagem |
| `portal.market_notification` | 6 | aviso de lance, de venda e de disputa para as contas envolvidas; `read_at` nulo em dois |
| `portal.market_dispute` | 1 | uma transação com disputa aberta, motivo e prazo |

Regra de ouro: nenhum anúncio `ativo` sem custódia; nenhum lance sem anúncio `leilao`; toda transação
tem comprador e vendedor distintos, e o saldo de cada conta fecha com o extrato.

## 6. `admin.sql` — operação do gateway

| Tabela | Linhas | Dado e vínculo |
|---|---:|---|
| `ops.delivery_queue` | 10 | item entregue, pendente e falho para `admin1`–`admin3` e `teste01`, com `character_id` e `account_id` coerentes |
| `ops.idempotency_record` | 5 | cinco chaves de ação do `wyd-admin`, três concluídas e duas em andamento |
| `ops.audit_log` | 20 | um evento por GM (login, edição de notícia, banimento, ajuste de saldo, entrega); `actor_kind`/`actor_id` do staff |
| `ops.login_attempt` | 8 | falhas em `teste01` e em login inexistente, com IP de loopback e data recente |
| `ops.config_revision` | 2 | revisão 1 aplicada e 2 em rascunho, com autor |
| `ops.config_change` | 6 | mudanças de taxa de refino e de drop nas duas revisões, com valor antigo e novo |

## 7. Coerência que o gate confere

| Consulta | Esperado |
|---|---|
| `select count(*) from portal.news where author_person_id is null` | 0 |
| `select count(*) from portal.banner where featured_character_id is not null and not exists (select 1 from game.character c where c.id = featured_character_id)` | 0 |
| `select count(*) from portal.market_listing where status = 'ativo' and escrow_ref is null` | 0 |
| `select count(*) from portal.market_transaction where fee_amount + net_amount <> price_gross` | 0 |
| `select count(*) from game.character_item i where not exists (select 1 from content.item_catalog c where c.item_index = i.item_index)` | 0 |
| `select a.id from game.account a join portal.market_wallet w on w.account_id = a.id where w.balance <> (select coalesce(sum(l.amount), 0) from portal.market_ledger l where l.account_id = a.id)` | 0 linhas |
| `select count(*) from game.character where content_version <> (select max(content_version) from content.content_version)` | 0 |

Rodar o arquivo duas vezes no mesmo banco: a segunda execução não insere linha e não falha.

## 8. O que não entra

- Conta, personagem ou saldo real; e-mail de pessoa real.
- Senha ou PIN em texto; só hash argon2id, como em `dev.sql` e `staff.sql`.
- Item fora do catálogo, skill fora da classe, data de produção.
- Linha escrita só para fechar contagem, ou dado de outro ambiente copiado.

## 9. O que falta decidir antes de escrever

1. **Aceite desta página** — é o que libera os quatro arquivos (`AGENTS.md` §5.1).
2. **Cinco pessoas com duas contas** — §12 linha 12 fixa uma conta por pessoa; o cenário de
   personagem extra em `admin1` exige uma segunda conta. A troca muda o bloco de `staff.sql`.
3. **Guild de fixture** — `guild_relation` pede uma segunda guild que não é do staff; ou entra uma
   terceira guild de dev, ou o arquivo fica com uma relação só.
