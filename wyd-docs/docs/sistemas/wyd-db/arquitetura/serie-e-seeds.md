> Pergunta: "como a série de migrations e os seeds estão organizados, o que pode entrar em cada um e como provar que estão íntegros?"
> Público: arquitetura, desenvolvimento, QA e operação do `wyd-db`
> Dono: equipe do `wyd-db`

**Estado:** aceito.
os caminhos de planejamento são citados em `code span` e não são publicados.

## 1. Separação entre estrutura e dado

A regra é uma só: **a série cria e altera estrutura; o dado de referência e de desenvolvimento mora
em `crates/wyd-db/seeds/`**. Na data da análise, seis arquivos de conteúdo (19.119 linhas) estavam
dentro da série; eles saíram na fase `B3` e a série ficou só com estrutura.

| Elemento | Regra |
|---|---|
| numeração | `NNNN_slug.sql`, contígua, `0001` em diante; a série atual tem 40 arquivos |
| versão | `SCHEMA_VERSION` em `crates/wyd-db/src/lib.rs` igual ao maior número da série; o contrato compara os dois |
| ledger | `schema_migrations` com versão, slug, checksum e `applied_at`; checksum cobre `up` e `down` |
| reversão | todo arquivo tem `down`; o ciclo `up → down → up` é provado por `reversibilidade_pg` |
| conteúdo | catálogo, mundo e quests entram por seed versionado, com `ON CONFLICT` por chave natural |
| compatibilidade | nenhuma com cliente existente em produção; não há banco em produção na `0.1.0` |

O contrato do runner (ledger, checksum, transação por arquivo, lock de sessão, `down` obrigatório)
está em [`migracoes.md`](migracoes.md). A página por arquivo de migration continua em
`planejamento-0.1.0/wyd-db/migrations/`; o passo a passo de uma migration nova está em
[`../guia-desenvolvedor/como-adicionar-migration.md`](../guia-desenvolvedor/como-adicionar-migration.md).

## 2. Partição dos seeds

Sete arquivos em `crates/wyd-db/seeds/`:

| Arquivo | Conteúdo | Regra de idempotência |
|---|---|---|
| `dev.sql` | canais, sessão e o mínimo para subir | chave natural e identidade estável da conta de dev (troca de login atualiza a mesma conta); roda sempre |
| `staff.sql` | pessoas de staff, contas de jogo e carteira de dev | lê `WYD_ADMIN_ACCOUNTS`; sem login fixo |
| `personagens.sql` | personagem, atributos, status, skills, linhagem e equipamento | chave natural; roda sempre |
| `conteudo.sql` | catálogo de itens, skills, mundo, NPCs e quests | só roda quando `content_version` **e** `item_catalog` estão vazios; sem marcador de `migrate:down` |
| `mercado.sql` | anúncio, custódia, lance, transação, disputa e carteira | repõe custódia por anúncio e remove órfão |
| `portal.sql` | notícia, guia, launcher, recompensa diária, perfil e consentimento | completa por chave natural |
| `admin.sql` | fila, idempotência, auditoria e configuração de exemplo | completa por chave natural |

Cada arquivo roda em ordem, não depende de id mágico e não guarda segredo: senha e PIN chegam como
hash `argon2id` calculado pelo `db-init` a partir do `.env`. A variação de contas vem de ambiente
(`WYD_SERVER_LOGIN_USER` para a conta de desenvolvimento e `WYD_ADMIN_ACCOUNTS` para o staff); o
`db-init` de desenvolvimento liga o seed por `WYD_DB_SEED=1` no override.

Um banco que trocou `WYD_SERVER_LOGIN_USER` com a seed antiga pode ter a pessoa de fixture no login
antigo e uma pessoa/conta vazia, sobra da seed antiga, no e-mail/login novo. Nesse caso o `dev.sql`
reconhece a pessoa de fixture, falha antes de qualquer escrita e mostra os ids em conflito. A seed
não apaga nem mescla pessoa/conta: o operador confere as linhas, remove ou renomeia a sobra em
transação própria e reaplica as seeds.

## 3. Dados de personagem do staff

A análise fixou o conjunto de desenvolvimento em `planejamento-0.1.0/wyd-db/docs/planos/análise-revisao-de-migrations.md`
§9.2 e §12; o seed `staff.sql` e o `personagens.sql` executam essa forma:

| Campo | Valor | Razão |
|---|---|---|
| nível máximo | `400` | teto de `ck_character_nivel` |
| `exp` no nível 400 | `0` | acima do teto o jogo não consome `exp`; o `CHECK` exige `>= 0` |
| `tier` | `nightmare` | topo de `ck_character_tier` |
| ouro | `1.000.000` | carteira e personagem |
| máscara de skills | `4294967295` | teto de `ck_character_skill_mask` (32 bits); personagem pronto para teste |
| linhagem | `special_magic`, `black_magic`, `nature`, `evocation`, `magic_sword` | valores fechados de `content.skill_lineage`; "Trans" e "Sobrevivência" foram mapeados para `special_magic` e `nature` |
| montaria e familiar | fora | `content.item_catalog` não tem `kind_slug` para eles |
| termo de uso | reusa o termo e a versão do portal | decisão `LLCH-06` |

Valores de senha e PIN de desenvolvimento são variáveis (`WYD_SEED_STAFF_PASSWORD`,
`WYD_SEED_STAFF_PIN`), com padrão local declarado em `planejamento-0.1.0/wyd-db/docs/planos/análise-revisao-de-migrations.md`
§12. **Nenhum hash ou texto de senha é versionado em arquivo de seed.**

## 4. Segurança e retenção

| Item | Estado |
|---|---|
| papéis | seis (`wyd_owner`, `wyd_migrator`, `wyd_game`, `wyd_portal`, `wyd_admin`, `wyd_read`), sem membership |
| escrita do portal | `INSERT` em `portal`, sem `USAGE` em `game`, provado por `42501` no E2E |
| leitura do admin | `SELECT` em `portal` e `content` por `GRANT` próprio |
| auditoria | append-only; `UPDATE`/`DELETE` revogados |
| segredo | DSN e token por ambiente; `Debug` redigido; seed sem segredo real |
| retenção | entrega 90 dias; auditoria 180 dias |
| dado pessoal | e-mail, hash de senha e PIN ficam em `portal`; retenção e expurgo em `planejamento-0.1.0/wyd-db/proposta-dados-pessoais-e-retencao.md` |

## 5. Como provar

| Verificação | Comando ou alvo | O que prova |
|---|---|---|
| série completa | `cargo test -p wyd-db --test contrato` | `SCHEMA_VERSION` e topo da série |
| aplicação e ledger | `cargo test -p wyd-db --test sistema` | aplicação em PostgreSQL 17 e estado do ledger |
| ida e volta | `cargo test -p wyd-db --test reversibilidade` | `up → down → up` em banco separado |
| seeds | `cargo test -p wyd-db --test sistema` (`seeds_pg`) | contagens reconciliadas: 3.220 itens, 154 skills, 52 regiões, 6.113 NPCs, 6.704 `npc_shop_item`, 159 `level_item` |
| auditoria executável | `crates/wyd-db/scripts/auditoria.sql` | ledger em 39, 110 tabelas, FKs validadas, PK em toda tabela, grants e contagens |
| cobertura de consultas | `crates/wyd-db/scripts/explain_cobertura.py` | 67 leituras distintas, 0 falhas de `PREPARE`/`EXPLAIN` |
| deploy local | pendente (`P`) | não há alvo `make` nem script para validar volume novo + 39 migrations + sete seeds com admin e portal no ar; `make docker-deploy-local` apenas constrói, sobe o `db` e roda o `db-init` |

As contagens de seed vêm de `planejamento-0.1.0/GAP_INVENTORY.md`; o dono do
número é o próprio seed carregado e o teste `seeds_pg`.
