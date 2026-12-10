> Pergunta: "como todo o portal lê `game` sem que o papel `wyd_portal` tenha `USAGE` no schema do jogo?"
> Público: Desenvolvedor novo e quem opera o banco
> Dono: equipe do `wyd-db`
> Base: `planejamento-0.1.0/wyd-portal/armaria-e-mercado.md` §4; `crates/wyd-db/migrations/0001_bootstrap.sql`; `crates/wyd-db/migrations/0029_views.sql`; `crates/wyd-db/migrations/0037_portal_read_views.sql`
> Revisado em: 2026-12-10

**Estado:** aceito (2026-12-10)

Trigésimo oitavo arquivo da série. Não cria tabela: **dez views** em `portal` sobre `game`, e os dois
`GRANT` que as liberam.

!!! note "Reproduzido em 2026-12-10 com o papel real"
    `/personagem/[id]` estourava `42501 permission denied for schema game`: o BFF lia
    `game.v_character_armory`, `game.v_character_equipment` e `game.v_character_skill` com o papel
    `wyd_portal`, que por contrato não tem `USAGE` em `game` (`P-17`). O E2E não acusava porque o
    `next start` do teste subia com a DSN de superusuário.

    Ao rodar o E2E **com o papel do runtime**, o mesmo `42501` apareceu antes, em
    `/api/conta/personagens`: a lista de contas lia `game.account` e `game.character`. A varredura de
    `wyd-portal/src` mostrou que o problema era o padrão, não a ficha: a armaria, o mercado, a área de
    staff e o painel liam `game` direto. Todas as dez leituras cabem neste arquivo, para o portal
    inteiro passar a depender só de `portal`.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0038` (próximo livre depois de `0037`) |
| Arquivo | `crates/wyd-db/migrations/0038_portal_game_read_views.sql` |
| Schema | views em `portal`, leitura de tabelas e views de `game` |
| Posição | 38 de 38 |
| Depende de | `0001` (schemas e default privileges), `0003`/`0005`/`0006`/`0009`/`0011`/`0029` (tabelas e views de `game` que as views leem) |
| É dependência de | nenhuma migration; o BFF do `wyd-portal` lê as dez views |
| Tabelas criadas | 0 |
| Objetos criados | 10 views, 2 `GRANT` |
| `SCHEMA_VERSION` | **não muda** |

## 2. Por que view em `portal` e não `SELECT` em `game`

A regra é a mesma de `0037`: uma view executa com os direitos do **dono** (`wyd_migrator`), não do
chamador. O `wyd_portal` recebe `SELECT` na view e continua sem `USAGE` em `game`
(`armaria-e-mercado.md` §4).

| Alternativa | Por que não |
|---|---|
| conceder `USAGE` em `game` ao `wyd_portal` | quebra `P-17` e o check do CI que exige `has_schema_privilege('wyd_portal','game','USAGE') = false` |
| mover as leituras para o `wyd-admin` | a ficha pública, a armaria e o painel passariam a depender do papel de escrita de custódia (`ADR-POR-0002`) |
| trocar só `armaria.ts` | o E2E com o papel real reprova em `/api/conta/personagens` antes de chegar à ficha; o padrão continua vivo no mercado, na staff e no painel |
| `SECURITY DEFINER` numa função | exige controle de `search_path` e superfície maior que a de views de colunas fixas |

## 3. O que as views expõem

| View | Colunas | De onde | Quem lê |
|---|---|---|---|
| `v_character_armory` | `character_id`, `name`, `class`, `level`, `tier`, `content_version`, `guild_id`, `guild_name`, `guild_role` | `game.v_character_armory` | `wyd_portal`, `wyd_read` |
| `v_character_equipment` | `character_id`, `slot`, `item_index`, `qty`, `refine`, `ancient`, `gem_effect`, `gem_value`, `flags` | `game.v_character_equipment` (slots 0–15) | `wyd_portal`, `wyd_read` |
| `v_character_skill` | `character_id`, `category`, `skill_index`, `mastery` | `game.v_character_skill` | `wyd_portal`, `wyd_read` |
| `v_account` | `id`, `person_id`, `slot`, `login`, `status`, `role`, `created_at`, `last_login_at` | `game.account` | `wyd_portal` |
| `v_character` | `id`, `account_id`, `slot`, `name`, `class`, `level`, `tier`, `content_version`, `deleted_at` | `game.character` | `wyd_portal`, `wyd_read` |
| `v_character_item` | `character_id`, `slot`, `item_index`, `qty`, `refine`, `ancient`, `gem_effect`, `gem_value`, `flags` | `game.character_item` (slots 0–79) | `wyd_portal`, `wyd_read` |
| `v_account_wallet` | `account_id`, `coin` | `game.account_wallet` | `wyd_portal` |
| `v_account_ledger` | `account_id` | `game.account_ledger` | `wyd_portal` |
| `v_server_channel` | `group_id`, `channel`, `host`, `status_url`, `enabled`, `max_players`, `maintenance`, `role`, `note`, `updated_at` | `game.server_channel` | `wyd_portal`, `wyd_read` |
| `v_admin_stats` | `accounts`, `characters`, `online` | contagens em `game.account`, `game.character` e `game.v_live_session` | `wyd_portal`, `wyd_read` |

Três views ficam **só** com o portal: `login`, `last_login_at`, `coin` e o extrato são pessoais e
`wyd_read` é papel de relatório. As sete restantes vão também para `wyd_read`, como as duas de `0037`.

Nenhuma coluna sensível passa em view pública: sem hash de senha, PIN, token, sessão, e-mail, IP ou
`login_fold`. O recorte de 0–15 barra a mochila na ficha pública; o mercado usa a view completa de
itens, porque a custódia trabalha no slot que o jogador informar.

## 4. Invariantes

| Invariante | Consequência |
|---|---|
| `wyd_portal` não tem `USAGE` em `game` | o check do job `portal` do CI continua verde |
| nenhum `game.` sobra em `wyd-portal/src` | a varredura é conferível por `grep`; sobra vira `42501` no E2E |
| as views são de leitura | nenhum `INSERT`/`UPDATE`/`DELETE` nelas, e o `down` só tem `DROP VIEW` |
| a escrita continua no `wyd-admin` | conta, carteira e canal só são lidos aqui (`ADR-POR-0002`) |
| o E2E sobe com o papel `wyd_portal` | leitura fora do alcance reprova o teste em vez de passar |

## 5. Prova

- **Antes**, com o papel real: as três consultas do `armaria.ts` em `psql` como `wyd_portal`
  devolveram `42501 permission denied for schema game`; o E2E com a DSN de `wyd_portal` reprovou em
  `/api/conta/personagens` com `500` e o log `portal: erro não tratado permission denied for schema game`.
- **Depois**: o mesmo E2E cobre `F1–F11` com o papel real e passa; `/`, `/rankings` e
  `/personagem/[id]` respondem `200`, e `has_schema_privilege('wyd_portal','game','USAGE')` continua `f`.
- `contrato_migrations` exige a série terminando em `0038` e `runner_pg` desfaz e reaplica só esse
  arquivo.

## 6. O que esta página não decide

- Não decide catálogo de item, efeito nem durabilidade: a ficha continua lendo `content`.
- Não decide o filtro da armaria (`RF-POR-022`): categoria, slot, grau, texto e ordem têm dono em
  `WYDPOR-F7.md` §Filtro, e a view só entrega as linhas.
- Não consolida `0029`; a troca de série decide se as views de `game` e de `portal` se juntam.
- Não muda contrato de tela: as colunas são as mesmas que o BFF já pedia.
