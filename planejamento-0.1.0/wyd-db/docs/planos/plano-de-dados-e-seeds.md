> Pergunta: "que dado inicial existe, de onde ele vem e como ele muda?"
> Público: Curadoria de conteúdo, arquitetura e operação
> Dono: equipe do `wyd-db` com a curadoria de conteúdo
> Base: `plano-migrations.md` §3–§5; `migrations-checklist.md` §2–§3; `wyd-db-0.1.0.md` §1.2; `lacunas.md` `M19`
> Revisado em: 2026-12-22

**Estado:** proposto (2026-11-22)

O ambiente de desenvolvimento tem **sete seeds** fora da série, todos com dado (`V`, 2026-12-17):
`conteudo.sql` (18.945 linhas), `dev.sql`, `staff.sql`, `portal.sql`, `personagens.sql`, `mercado.sql`
e `admin.sql`. O dado dos quatro de ambiente foi liberado pelo
[`plano-seeds-dev.md`](plano-seeds-dev.md), aceito em 2026-12-13, e é aplicado pelo `db-init` só com
`WYD_DB_SEED=1`. O recorte de mapas/rotas medido no cliente 7662 entrou em `conteudo.sql` em
2026-12-22 (`map_definition` 1, `teleport_route` 2, `content_source` 14, `content_version` 8).

**Verificação 2026-12-17 (`V`):** os sete seeds foram carregados nessa ordem em PostgreSQL 17
descartável com a série `0001`–`0039` aplicada e `cargo test -p wyd-db --test sistema` passou **71/71**
(0 falhas).

A série da `0.1.0` tem **sete datasets de conteúdo**, um por seção de `seeds/conteudo.sql`, e **nenhum
seed de patch**. Seed não é dado de jogador: é o conteúdo que o jogo lê no boot — catálogo, mundo,
regras, quests, eventos, mapas e rotas — reunido em `seeds/conteudo.sql` fora da série de migrations.
Esta página é o plano desses sete datasets; ela **não** contém as linhas, porque o dado vive nos arquivos de `seeds/`
(reconferido em 2026-12-03).

## 1. O que é seed e o que não é

| É seed | Não é seed |
|---|---|
| conteúdo versionado, gravado em `content.*` | estado de jogador, conta, personagem, item possuído |
| arquivo próprio, depois do DDL do domínio | `ALTER TABLE`, patch de dado ou correção incremental |
| dado conferido na fonte, com contagem e `sha256` | linha inventada para “fechar” uma tabela |
| executa uma vez, com `content_version` incrementado | rotina que roda a cada boot |

Os seeds atuais vivem em `crates/wyd-db/seeds/` e são escritos à mão quando a fonte estiver conferida (`plano-migrations.md` §4); patch de dado não faz parte da série de migrations.

## 2. Os sete arquivos de seed

O seed **não mora na série de migrations**: os sete arquivos vivem em `crates/wyd-db/seeds/`, sem marcador `migrate:up` e sem linha no ledger (`V`, 2026-12-14; `ls crates/wyd-db/seeds/`).

| Arquivo | Dataset |
|---|---|
| `seeds/dev.sql` | conta e personagem de desenvolvimento (senha `dev-only`, `M19`) |
| `seeds/staff.sql` | conteúdo inicial de staff |
| `seeds/personagens.sql` | personagens de referência |
| `seeds/conteudo.sql` | conteúdo do jogo: taxonomia, item, skill, mundo, regras, quests, eventos, mapas e rotas |
| `seeds/mercado.sql` | mercado e armaria |
| `seeds/portal.sql` | conteúdo do portal |
| `seeds/admin.sql` | conteúdo do `wyd-admin` |

As contagens que o conteúdo tem de preservar estão em `plano-migrations.md` §4; a forma de cada tabela
é de `ddl-confirmado.md`; o estado de cada arquivo não é deste checklist — a série de migrations não os
inclui. As contagens de `conteudo.sql` foram reconferidas na fonte em 2026-12-03 (`V`,
`docs/planos/registro-de-execucao.md`). O recorte de mapas/rotas (`map_definition` 1 linha,
`teleport_route` 2 linhas, `content_source` 14) foi medido no cliente 7662 em 2026-12-22
(`lacunas.md` §10.6).

## 3. Proveniência e versão

| Mecanismo | Regra | Fonte |
|---|---|---|
| `content_source` | cada dataset grava `path`, `sha256`, `size_bytes` e `row_count`; a proveniência acompanha o seed | `plano-migrations.md` §4 |
| `content_version` | incrementa **uma vez por seed aplicado**; fecha em **8** na `0.1.0` (mapas/rotas em 2026-12-22) | `plano-migrations.md` §4 e §7 |
| idempotência | `ON CONFLICT DO NOTHING` **só** onde o dataset é reaplicável; o seed roda uma vez | `plano-migrations.md` §4 |
| ordem | os sete datasets de conteúdo vivem em `seeds/conteudo.sql`, fora da série; o `db-init` aplica `conteudo.sql` antes dos seis seeds de ambiente | `plano-seeds-dev.md` §2; `wyd-ops/scripts/db-init.sh` |
| contagem | 3.220 itens, 55 efeitos, 154 skills (63 com linhagem), 1.991 templates, 6.100 NPCs, 6.706 lojas, 161 `level_item`, 52 regiões, 49 itens de chão, 14 passos de refino, 4 gemas, 4 cidades, 2 arenas, 3 eventos, 1 mapa, 2 rotas | `plano-migrations.md` §4 |

`sha256` e `row_count` são a prova de que o arquivo veio da fonte certa e não foi editado depois. Um
seed sem esses dois valores é linha sem procedência, e a verificação de conteúdo reprova.
`content_source` tem **14** linhas no seed atual: as 12 anteriores mais `client/UI/UIString.txt` e
`client/minimap.dat` (dataset de mapas/rotas, 2026-12-22, `row_count` 1 e 2).

## 4. Dado de jogo × configuração do dono

| Tipo | Exemplo | Onde mora | Quem escreve |
|---|---|---|---|
| conteúdo | item, skill, NPC, mapa, quest, evento | `content.*`, por `seeds/conteudo.sql` | curadoria, via seed fora da série |
| configuração do ambiente | canal (`grupo`, `host`, `maintenance`), DSN, topologia | `game.server_channel` e ambiente | operação, fora do seed |
| dado de desenvolvimento | conta de teste, senha `dev-only` (`M19`) | `seeds/dev.sql` | desenvolvedor, só em desenvolvimento |
| dado de jogador | conta real, personagem, item possuído, saldo | `game`/`portal`, em runtime | jogo e portal, nunca seed |

`game.server_channel` é semeado só em desenvolvimento por `seeds/dev.sql`; o host real de cada canal
continua dado de operação por ambiente (`plano-migrations.md` §3.2). O seed de desenvolvimento usa a
senha fixa `dev-only`, decidida em `M19`, e ela **nunca** vale fora de desenvolvimento.

## 5. Como atualizar

**Antes de aplicar:** corrigir o dado **na origem**, recontar, regravar o `sha256` e só então
reescrever o arquivo — o seed não corrige conteúdo por cima. Um erro de desenho antes do `apply` é
reescrita do arquivo; depois do `apply`, o arquivo é imutável (`plano-migrations.md` §2) e a mudança
vira arquivo novo.

**Depois de aplicar:** não existe seed de patch nem edição de arquivo aplicado. A atualização é um
lote novo, com o delta nomeado; **o formato desse lote não está decidido** nesta página. O que a
série garante é a imutabilidade e o drift acusado pelo ledger (`src/migrate/spec.md` §4).

## 6. Como reverter

| Situação | Caminho | Limite |
|---|---|---|
| desenvolvimento, antes de o dado valer | `down` do próprio arquivo, na mesma transação, derrubando o que o `up` criou | não devolve conteúdo sobrescrito por outro seed |
| produção | restore do backup verificado, com a janela da página de implantação | perde o que foi escrito depois do backup |
| patch de conteúdo | não existe | a série nova não tem `seed_correcao_*` |

O `down` de seed é de **desenvolvimento**; em produção o plano A é restore, não `down`
([`plano-de-implantacao.md`](plano-de-implantacao.md) §Rollback).

## 7. O que nunca entra em produção
**Sem arquivo no repositório:** `resources/accounts.json` — caminho planejado (ou nome de referência citado como referência); nenhum desses arquivos está versionado hoje.

- **Dado de jogador real**, conta, personagem ou saldo — o seed é conteúdo, não carga de base.
- **Senha ou segredo real**: a única senha de seed é `dev-only`, e só em desenvolvimento.
- **Fixture, conta de teste ou `resources/accounts.json`** — são de teste, não de catálogo.
- **Seed de patch** ou linha escrita para “fazer a contagem fechar”.
- **Arquivo sem `content_source`**: sem `path`, `sha256` e `row_count`, não há como provar a origem.

## 8. O que não está decidido

- **Os sete seeds:** escritos com o dado de origem reconferido em `wyd_legacy`; nenhum valor foi
  inventado e cada diferença de contagem está nomeada no cabeçalho do arquivo. O pedido de curadoria
  antigo (`pedido-de-curadoria-dos-seeds.md`) é **histórico**: os seis arquivos que ele pedia saíram da
  série em `B3`.
- **Atualização pós-`apply`:** o formato do lote de atualização de conteúdo não está decidido.
- **Contagens medidas:** as da §2 são as da fonte em 2026-11-08/15; o valor final só vale depois de
  recontado na fonte e gravado no seed.
