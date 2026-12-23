> Pergunta: "que dado de desenvolvimento entra em `seeds/portal.sql`, `personagens.sql`, `mercado.sql` e `admin.sql`, com vínculo e coerência, para testar o sistema inteiro?"
> Público: desenvolvimento, QA e operação local
> Dono: equipe do `wyd-db` com a curadoria de conteúdo
> Base: `proposta-auditoria-do-banco.md` §9.1, §9.2, §9.3 e §12; `plano-de-dados-e-seeds.md` §1–§4; `plano-migrations.md` §4; DDL de `crates/wyd-db/migrations/`
> Revisado em: 2026-12-23

**Estado:** aceito (2026-12-13); correção factual do kit inicial em 2026-12-21 (`V`, `lacunas.md` §38), curva de EXP/status dos personagens de nível alto no mesmo dia (`V`, `progressao.md` §7 e `classes.md` §1.1), alinhamento do Aprendiz ao personagem inicial sem skills em 2026-12-22 (`lacunas.md` §42), convergência idempotente do seed em 2026-12-23 e verificação automatizada de seeds em 2026-12-23 (`make db-seeds-check`, `V`). O aceite liberou os quatro arquivos, já escritos em
`crates/wyd-db/seeds/` e aplicados pelo `db-init` só com `WYD_DB_SEED=1` (`V`, 2026-12-13).
`conteudo.sql` (catálogo, mundo, regras, quests, mapas e rotas), `dev.sql` (canais e a conta de teste de
`WYD_SERVER_LOGIN_USER`) e `staff.sql` (uma pessoa e 1–5 contas de jogo, lidas do `.env`) continuam
sendo a base; os quatro seeds de ambiente leem essa base. Login, senhas e PINs dos seeds vêm do
`.env` via `db-init`; os seeds versionados não guardam hash literal de credencial.
Onde o DDL limita o volume previsto (canal do launcher, torre de guilda, formato de skill aprendida),
valem as linhas deste documento já ajustadas ao DDL.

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
conteudo.sql  → catálogo, mundo, regras, quests, mapas/rotas (já existe)
dev.sql       → canal + pessoa/conta de WYD_SERVER_LOGIN_USER (já existe; hashes do .env)
staff.sql     → 1 pessoa (.env) + N contas admin1..adminN   (já existe; hashes do .env)
portal.sql    → notícia, banner, guia, launcher, recompensa, donate
personagens.sql → 10 personagens, atributos, skills, itens, guild
mercado.sql   → carteira, anúncio, custódia, lance, transação, avaliação
admin.sql     → fila, idempotência, auditoria, tentativa de login, config
```

A ordem é obrigatória: cada arquivo lê linha do anterior. `portal.sql` lê `staff.sql` (autor das
notícias). `personagens.sql` lê `staff.sql` e `dev.sql` (contas) e `conteudo.sql` (classe, skill e
item). `mercado.sql` lê `personagens.sql` (item e personagem) e `portal.sql` (compra e crédito).
`admin.sql` lê as contas e os personagens. `conteudo.sql` inclui o recorte mínimo de mapas e rotas
medido no cliente 7662 em 2026-12-22: 1 mapa (`map_id = 0`, `Armia`), 2 rotas recíprocas `0→0` e
duas linhas novas em `content_source`, com `content_version = 8`.

## 3. `portal.sql` — conteúdo e economia do portal

Autor de todo conteúdo: a pessoa de `staff.sql` (a mesma para todo o conteúdo).
`author_person_id` e `updated_by_person_id` nunca ficam nulos onde há revisor.

| Tabela | Linhas | Dado e vínculo |
|---|---:|---|
| `portal.news` | 8 | 6 `published` (uma fixada, manutenção programada; datas de 2026-11-20 a 2026-12-12), 1 `draft`, 1 `archived` com `archived_at`; `summary` e `body_md` com texto de dev curto e coerente com o título; `cover_url` `https://…` em todas as publicadas |
| `portal.banner` | 4 | um por `slot` (`home_hero`, `home_side`, `login`, `launcher`); `featured_character_id` nasce nulo e o fim de `personagens.sql` preenche os dois slots de home (a ordem de carga é portal antes de personagens); `priority` 10/20/30/40; `enabled` verdadeiro em três e falso em um |
| `portal.guide` | 6 | categorias `iniciante`, `classes`, `refino`, `mercado`, `pvp`, `quests`; 5 `published`, 1 `draft`; `body_md` com passo a passo que cita nome de item e NPC do catálogo |
| `portal.launcher_release` | 3 | canais `stable` e `beta` (o `CHECK` do DDL não aceita `dev`): `stable` publicada, `stable` em rascunho e `beta` publicada, versões distintas e `sha256` de 64 caracteres hex |
| `portal.daily_reward_item` | 7 | um por dia 1–7; dia 1 a 5 com `item_index` do catálogo e `qty` 1–3, dia 6 com item melhor, dia 7 com `gold = 50000`; nenhum dia com item e ouro nulos ao mesmo tempo |
| `portal.daily_reward_claim` | 3 | `admin1`/`admin2`/`teste01` resgatando dias diferentes em datas distintas; `reward_item_id` do dia correspondente |
| `portal.donate_shop_item` | 6 | item de catálogo com preço em crédito; duração só nos itens de 30 dias (`game.item_price` não é semeado) |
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
| Jogador extra | `admin1` (personagem em vaga 1) | 1, `slot = 1` | 60 | prova dois personagens na mesma conta |

Total: **10 personagens**. Classe por `content.game_class.slug` (`transknight`, `foema`, `huntress`,
`beastmaster`), com `learned_skill_mask` 32 bits ligados nos GMs, máscara da classe nos demais
e zero no Aprendiz (personagem inicial sem skills).

| Tabela | Linhas | Dado e vínculo |
|---|---:|---|
| `game.character` | 10 | `content_version` = `max(id)` de `content.content_version` (a FK aponta para o `id` da linha única); `exp` = limiar cumulativo oficial `g_pNextLevel[level - 1]` (`Basedef.cpp:625`): Aprendiz nível 1 `0`, Cavaleiro 50 `568215`, Feiticeira 120 `14764995`, Caçadora 250 `164046770`, Guardião 60 `1068035`, GMs nível 400 `4000000000` (teto `g_pNextLevel[400]` = `4100000000`); `coin` 1.000.000 nos GMs e 10.000–500.000 nos demais; `recall_x`/`recall_y` e `pos_x`/`pos_y` de um mapa do catálogo (Aprendiz em 2096/2096, como o `BaseMob`); `magic` = `1000` em Foema e BeastMaster (classes 1 e 2) e `0` nas demais classes |
| `game.character_status` | 10 | `hp_max`/`mp_max` por `BASE_GetHpMp` (`Basedef.cpp:1214`) com a classe, o nível e os atributos do seed: `BaseHP + (Con − BaseCon) × 2 + nível × HP/nível` (idem MP com `Int`); resultados: Aprendiz 83/46, Cavaleiro 270/127, Feiticeira 230/549, Caçadora 749/412, Guardião 170/207, GMs Artur 1554/617, Selene 602/1669, Brutus 680/1023, Diana 1149/622 e Merlin 602/1669; `hp`/`mp` cheios; Aprendiz nível 1 com a ficha do `BaseMob` (HP 83/MP 46, `resist_* = -11`, `regen_* = 0`, `pvp_points = 0`); `pvp_points` variados (0–500) nos demais; `regen_*` e `resist_*` com valor de classe |
| `game.character_scores` | 10 | `base_*` iguais a `current_*`, como o save grava no primeiro login; todos com `attack_run = 82`, `direction = 204`, `chaos_rate = 75` (template); Aprendiz com a ficha `BaseMob` (AC 4, Damage 5, FOR/INT/DES/CON 8/4/7/6) |
| `game.character_special` | 10 | quatro especiais com valor > 0 nos GMs; zero só onde o teste pede especial vazio |
| `game.character_short_skill` | 10 | quatro atalhos com skill da classe (0–255); o Aprendiz fica com 255 nos quatro slots, como a criação CPSock |
| `game.character_skill` | 164 | uma linha por skill de catálogo da classe dos personagens de teste, com `mastery` coerente com o nível; o Aprendiz não tem linhas |
| `game.character_learned_skill` | 36 | quatro linhas por personagem de teste (categorias 0–3), com a máscara de páginas conforme o nível; a skill em si fica em `character_skill`; o Aprendiz não tem linhas |
| `game.character_lineage` | 10 | linhagem de §9.2 nos GMs (`special_magic`, `black_magic`, `nature`, `evocation`, `magic_sword`) |
| `game.character_affect` | 15 | 1–2 efeitos por personagem, com prazo futuro e um expirado para testar limpeza |
| `game.character_chaos` | 10 | valor de 0 a 75 (faixa do `CHECK`); GMs com 0, um jogador no topo |
| `game.character_item` | 130 | 12 itens por mortal e 14 por GM, nos slots reais do cliente (`TMFieldScene.cpp:1627-1733`): 0 rosto (`Equip[0]`: 1/11/21/31), 1 capacete, 2 armadura, 3 calça, 4 luva, 5 bota, 6 arma (`Equip[6]`), 11 brinco (`Brinco_de_Athena`, 591; só GMs, `refine = 10`), 15 capa (572; só GMs, sem refino), 16/17 pilhas 401/406 do `BaseMob` (`qty = 120`), 18/19 itens 4130/4144 do `BaseMob` e 79 kill mark 547 (`Carry[63]`); mortais usam o conjunto inicial por classe (`TK 1103..861`, `FM 1251..816`, `BM 1403..861`, `HT 1553..816`), GMs usam 1225..1229, arma de grau 8 da classe (`2730/2858/2610/2550`), `refine = 11` em capacete..arma (1..6), Ancient e gema (`gem_effect = 1`, `gem_value = 10`) só na arma |
| `game.vault_item` | 12 | duas pilhas por conta (seis contas), com `qty` > 1 |
| `game.refine_pity` | 10 | contador por personagem no slot 6 (arma), coerente com o kit; `pity = 3` nos GMs e 0 nos mortais |
| `game.guild` | 3 | `[GM] Staff`, `Guardiões` e a terceira de fixture, `Mercadores`; o DDL só tem nome, e o mestre é o `leader` de `guild_member` |
| `game.guild_member` | 8 | os cinco GMs no primeiro, três jogadores no segundo; um `cargo` por linha e um `leader` por guilda |
| `game.guild_relation` | 2 | aliança entre as duas guildas de dev e guerra contra `Mercadores` |
| `game.guild_tower` | 1 | o DDL é linha única (`id = 1`); a torre fica com a guilda do staff |

O Aprendiz (personagem inicial) espelha a criação CPSock: `learned_skill_mask = 0`, `character_short_skill`
com `255` nos quatro slots e nenhuma linha em `character_skill`/`character_learned_skill`; assim a barra
nasce vazia e a janela de skills não mostra skill aprendida. No bloco de skills, o seed também
converge um banco antigo atualizando `learned_skill_mask` e os atalhos do Aprendiz e apagando as
linhas dele em `character_skill`/`character_learned_skill`. As seções de personagem de
`personagens.sql` usam a tabela temporária `seed_personagem` (conta, vaga e nome da linha semeada
ativa), em vez de casar só por nome: scores, status, especiais/atalhos, skills, linhagem, efeitos,
caos, itens, piedade de refino, guildas e banner atingem só as linhas semeadas, não um homônimo de
jogador. Em banco novo essas instruções não mudam valores. Os vínculos de personagem em
`mercado.sql` (anúncio), `admin.sql` (fila de entrega) e `dev.sql` (reconhecimento da pessoa de
dev) usam a mesma identidade de conta, vaga e nome ativos: um homônimo de jogador em outra conta ou
vaga não recebe o anúncio, a entrega nem é confundido com a pessoa de dev.

Regra de item: todo `item_index` existe em `content.item_catalog`; arma e conjunto são os da classe do
personagem; `refine` respeita `content.refine_rate` e `content.accessory_refine_rule`.

## 5. `mercado.sql` — anúncio, custódia e transação

| Tabela | Linhas | Dado e vínculo |
|---|---:|---|
| `portal.market_fee_rule` | 2 | taxa 500 bps desde 2026-11-01 e 300 bps desde 2026-12-01, `created_by_person_id` de `admin1` |
| `portal.market_wallet` | 6 | as cinco contas de staff e `teste01`; saldo igual ao crédito de `donate_credit` menos o débito de `donate_debit`, mais a venda do extrato (`teste01`, 1.500) |
| `portal.market_ledger` | 13 | recarga (de `donate_credit`), compra, venda, taxa e retenção; `balance_after` é o saldo depois da linha, na ordem de `created_at` |
| `game.market_escrow` | 10 | uma linha por anúncio, inclusive o cancelado (devolvido) e o em disputa (entregue) |
| `portal.market_listing` | 10 | 6 `venda` (3 `ativo`, 1 `vendido`, 1 `cancelado`, 1 `disputa`) e 4 `leilao` (3 `ativo` com `ends_at` futuro, 1 `vendido`); `fee_bps` da regra vigente; `escrow_ref` preenchido em todo `ativo`; `character_id` do dono |
| `portal.market_bid` | 8 | lances nos três leilões ativos, dois lances no mais caro; `bidder_account_id` diferente do vendedor; `current_bid_id` e `bid_count` do anúncio batem |
| `portal.market_transaction` | 3 | as duas vendas e o leilão encerrado; `fee_amount + net_amount = price_gross`; `idempotency_key` distinto |
| `portal.market_review` | 3 | uma por transação, nota 3–5, comentário de dev; `reviewer_account_id` é o comprador |
| `portal.market_reputation` | 6 | uma por conta de dev, com zero onde não há transação; média das notas e contagem |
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
| `ops.config_revision` | 2 | duas revisões aplicadas, com autor (o DDL não tem estado de rascunho) |
| `ops.config_change` | 6 | mudanças de taxa de refino e de drop nas duas revisões, com valor antigo e novo |

## 7. Coerência que a verificação confere (`make db-seeds-check`)

| Consulta | Esperado |
|---|---|
| `select count(*) from portal.news where author_person_id is null` | 0 |
| `select count(*) from portal.banner where featured_character_id is not null and not exists (select 1 from game.character c where c.id = featured_character_id)` | 0 |
| `select count(*) from portal.market_listing where status = 'ativo' and escrow_ref is null` | 0 |
| `select count(*) from portal.market_transaction where fee_amount + net_amount <> price_gross` | 0 |
| `select count(*) from game.character_item i where not exists (select 1 from content.item_catalog c where c.item_index = i.item_index)` | 0 |
| `select a.id from game.account a join portal.market_wallet w on w.account_id = a.id where w.balance <> (select coalesce(sum(l.amount), 0) from portal.market_ledger l where l.account_id = a.id)` | 0 linhas |
| `select count(*) from game.character where content_version <> (select max(id) from content.content_version)` | 0 |

Rodar os quatro seeds de ambiente duas vezes no mesmo banco: a segunda execução não insere linha e
não falha.

As consultas acima são executáveis manualmente num banco semeado com
`psql "$WYD_DB_URL" -Atc "<consulta>"`; todas devem retornar `0` ou nenhuma linha. A verificação
repetível é `make db-seeds-check`, que executa `wyd-ops/scripts/ci/seeds-aceite.sh` (`V`,
2026-12-23): sobe um PostgreSQL descartável local com `initdb`/`pg_ctl` em socket sem TCP, cria
os papéis e o estado de `public` do contrato de provisionamento, aplica as 39 migrations como
`wyd_migrator`, aplica os sete seeds, reaplica os quatro seeds de ambiente, compara a contagem
de todas as tabelas de `content`, `game`, `portal` e `ops` e exige zero nas consultas acima.
Os padrões de ambiente são fixtures de aceite (`WYD_SERVER_LOGIN_USER=teste01`,
`WYD_ADMIN_EMAIL=staff@test.invalid`, `WYD_ADMIN_ACCOUNTS=["admin1","admin2","admin3","admin4","admin5"]`
e hashes argon2id sem senha real), sobrescrevíveis pelo ambiente; o script exige `initdb`,
`pg_ctl`, `createdb`, `psql` e `awk` no `PATH`, não depende de Docker, não altera CI e remove o
cluster descartável ao final. Execução local em 2026-12-23: `seeds-aceite: OK (modo local) — 7
consultas em 0 e contagens estáveis na segunda execução`.

## 8. O que não entra

- Conta, personagem ou saldo real; e-mail de pessoa real.
- Senha ou PIN em texto; só hash argon2id. `db-init` calcula os hashes de `dev.sql` e `staff.sql`
  a partir do `.env` (`WYD_SERVER_LOGIN_*` e `WYD_ADMIN_*`); os seeds não guardam hash literal de
  credencial.
- Item fora do catálogo, skill fora da classe, data de produção.
- Linha escrita só para fechar contagem, ou dado de outro ambiente copiado.

## 9. Decisões do aceite

1. **Aceite dado em 2026-12-13** — os quatro arquivos estão escritos e o `db-init` os aplica na
   ordem `portal → personagens → mercado → admin` quando `WYD_DB_SEED=1`.
2. **Personagem extra de `admin1`** — o aceite autorizou. Entra em `personagens.sql` na vaga 1
de personagem da conta `admin1`; não há segunda conta, porque o DDL limita a 5 contas por pessoa e a
lista do `.env` ocupa as cinco vagas.
3. **Terceira guild de dev** — o aceite autorizou. `Mercadores` é a guild de fixture, sem membro,
   usada só na relação de guerra com a guilda do staff.
