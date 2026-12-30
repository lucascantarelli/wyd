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
personagens.sql → 10 personagens oficiais (mortal + Arch por conta admin), atributos, skills, itens, guild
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

## 4. `personagens.sql` — equipe oficial de testes

Fonte única da equipe: as contas de `WYD_ADMIN_ACCOUNTS` (1–5 logins em `staff.sql`, papel de
`game.account.role = 'moderator'`). Cada conta recebe **dois personagens** nas vagas 0 e 1; as
vagas 2 e 3 ficam **vazias** para `CreateCharacter` e progressão. A conta de desenvolvimento
(`WYD_SERVER_LOGIN_USER`) fica **sem personagens** (os quatro antigos `Aprendiz`, `Cavaleiro`,
`Feiticeira` e `Caçadora` são aposentados por soft-delete).

| Conta | Vaga 0 — Mortal | Vaga 1 — Arch | Mix de linhagens do Arch |
|---|---|---|---|
| `admin1` | `Aegis` (TK, 400) | `AegisArch` (TK, 400) | `magic_sword` + `faith` |
| `admin2` | `Sylph` (Foema, 400) | `SylphArch` (Foema, 400) | `black_magic` + `white_magic` |
| `admin3` | `Fenrir` (BM, 400) | `FenrirArch` (BM, 400) | `nature` + `evocation` |
| `admin4` | `Artemis` (Huntress, 400) | `ArtemisArch` (Huntress, 400) | `survival` + `capture` |
| `admin5` | `Hercules` (TK, 400) | `HerculesArch` (TK, 400) | `special_magic` + `trade` |

As cinco contas cobrem as quatro classes; os Archs recebem todas as linhagens do catálogo habilitado
e **todos** os personagens recebem todas as skills habilitadas de `content.skill_catalog`, com
`learned_skill_mask = 4294967295` e as quatro páginas `character_learned_skill` completas (`255`).

| Tabela | Linhas | Dado e vínculo |
|---|---:|---|
| `game.character` | 10 | `tier` `mortal` (vaga 0) e `arch` (vaga 1), nível 400, `exp = 4000000000`, `coin = 1000000000`, `content_version = max(id)`, `magic = 1000` em Foema/BM |
| `game.character_scores` | 10 | base = corrente, `attack_run = 82`, `direction = 204`, `chaos_rate = 75`, atributos por classe |
| `game.character_status` | 10 | HP/MP máximos e cheios (`60000/25000` TK, `25000/60000` Foema, `40000/45000` BM, `35000/40000` Huntress), `pvp_points = 500`, `regen = 10`, resistências `50` |
| `game.character_special` / `character_short_skill` | 10 + 10 | especiais `1000`; atalhos pelas skills da classe |
| `game.character_skill` | 10 × catálogo habilitado | `mastery = 300` em toda skill habilitada (cobre todas as linhagens, evocações e transformações) |
| `game.character_learned_skill` | 40 | quatro categorias por personagem, máscara `255` |
| `game.character_lineage` | 10 + 1 por Arch | linhagem principal em todos; Arch recebe as demais linhagens do catálogo |
| `game.character_affect` | 3 + 2 × 4 | efeitos `1`/`2` em todos os mortais; efeito expirado (`3`) em `Aegis` |
| `game.character_chaos` | 10 | `cp = 0` |
| `game.character_item` | 289 | Mortal: rosto da classe (1/11/21/31), set Le com elmo (Mortal `3801`–`3805`, Templário `3821`–`3825`, Corvo `3841`–`3845`, Legionário `3861`–`3865`), arma E/Anct grau 8 (`3604` ×2 em 6 e 7 para TK, `3728`, `3764`, `3624`), `591` Brinco_de_Athena e `1771` capa; Arch: rosto evoluído (+5 → 6/16/26/36), slot 1 vazio (Arch não usa elmo; `132`–`136` de Archie não são o set Arch e `3502` Cythera Mística é armadura de Celestial, não elmo), set E de 4 peças sem elmo (Flamejante `1221`–`1224`, Guardiã `1356`–`1359`, Dríade `1515`–`1518`, Rake `1656`–`1659`), arma Arch Anct (`2734` Caliburn em 6 e 7 no TK, `2898` Thrasytes nas demais), `591` e `1771`; refino +11 em set/armas/capa e +10 no `591`, Ancient e gema `4/10` no set/armas; montaria no slot 14: `3988` Klazedale(30dias) só no Mortal de `admin1` (temporária, loja de `Perzen_Mistico` junto de `Esfera_da_Sorte(M)`; o Arch não herda item do Mortal), `3991` Dragão_Vermelho em Foema/BeastMaster e `3990` Tigre_de_Fogo em TK/Huntress — escolha provisória **`H`** até validar dano e dano mágico por montaria, não é a melhor montaria comprovada; mochila 16–29 com todas as montarias/ovos (`2961`, `2960`, `2328`–`2316`) e 30–34 com consumíveis (`401`/`405`/`428`/`4130`/`4144`, `qty = 120` nos consumíveis) |
| `game.refine_pity` | 10 × 8 | `pity = 3` em cada slot refinável (1–6, 11, 15) |
| `game.vault_item` | 5 × 4 | duas pilhas de consumível e duas montarias por conta |
| `game.guild` | 3 | `[GM] Staff`, `Guardiões`, `Mercadores` (sem membros, para relação de guerra) |
| `game.guild_member` | 10 | mortais em `[GM] Staff` (um `leader`), Arch em `Guardiões` |
| `game.guild_relation` / `guild_tower` | 2 / 1 | aliança e guerra; torre da guilda staff |
| `portal.banner` | — | `home_hero` → `Aegis`, `home_side` → `ArtemisArch` |

`teste01` continua existindo (conta de dev e login de ferramentas), sem personagens. O bloco
converge banco antigo fazendo soft-delete dos nomes antigos `[GM] *`/`Guardião`/`Aprendiz`/
`Cavaleiro`/`Feiticeira`/`Caçadora` e de resíduos `AutoTeste`/`CriadoCPS` nas contas oficiais, sem
apagar homônimo de outra conta. `staff.sql` cria `game.account.role = 'moderator'` para as contas
oficiais, permitindo os comandos de GM de teste (`WYD_SERVER_GM_COMMANDS=1`).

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
2. **Equipe oficial (atualizada em 2026-12-29)** — as cinco contas de `WYD_ADMIN_ACCOUNTS`
   têm vaga 0 Mortal e vaga 1 Arch, ambos completos; não há conta extra porque o DDL limita a 5
   contas por pessoa e a lista do `.env` ocupa as cinco vagas. A vaga 1 de `admin1` deixou de ser o
   `Guardião` nível 60.
3. **Terceira guild de dev** — o aceite autorizou. `Mercadores` é a guild de fixture, sem membro,
   usada só na relação de guerra com a guilda do staff.
