> Pergunta: "como o personagem selecionado chega ao core, o que é gravado e onde o save em lote ainda depende de decisão?"
> Público: Desenvolvedor novo e arquitetura
> Dono: equipe do `wyd-db`
> Base: `guia-desenvolvedor/portas-e-contratos.md` §5; `migrations/0006_game_character.md` §4–§6; `migrations/0007_game_session.md` §6.2; `migrations/0009_game_inventory.md` §4; issue [#98](https://github.com/lucascantarelli/wyd/issues/98); `../../arquitetura/fronteira-hot-cold.md` §3–§4
> Revisado em: 2026-12-02; adaptador C4 remedido em 2026-12-16; posição atual, Gema Estelar e última cidade separadas em 2026-12-22; `last_city` persistida em 2026-12-23 (`0040`)

**Estado:** aceito (2026-12-02) — versão otimista e posição decididas em 2026-12-02 (opção A); save em
lote implementado em `adaptador/postgres/gateway/salvar_personagem/` e na migration
`0029_game_character_save.sql`; adaptador PostgreSQL da porta C4 implementado em 2026-12-16 em
`crates/wyd-db/src/adaptador/postgres/core_repository/`.

Carga e save são operações de **C4**, não de SQL solto: o core lê por `load_session` e
`load_character`, altera estado em memória e grava somente por `commit(UnitOfWork)`. O save em lote é
`WYDDB-017` e foi implementado em 2026-12-02. A posição atual é durável eventual e ganhou colunas
próprias (`pos_x`/`pos_y`) na `0029_game_character_save.sql`, separadas de `recall_x`/`recall_y`, que
são o ponto da Gema Estelar (`0006` §6.1). **Última cidade** ganhou campo próprio: `game.character.last_city`
(`0040_character_last_city.sql`, `SMALLINT NULL`, `CHECK` 0–4/NULL), lida em `PersonagemResumo` e
gravada pela operação C4 `SaveCharacterPosition` quando o personagem está dentro de um `CityLimit`
(D5=T1); `NULL` mantém `pos_x`/`pos_y` na entrada. O `ChangeCity` do CPSock continua apenas log
(`cidade.rs`), sem mudar cena, `Merchant` ou posição. A operação `SaveCharacterPosition` da UoW grava
posição e `last_city` do personagem selecionado no checkpoint de release; o `SaveCharacterPosition`
recusa posição inválida com `InvariantViolation::InvalidPosition`. A decisão e a prova estão em
[`lacunas.md`](../../../lacunas.md) §11, `migrations/0040_character_last_city.md` e
`planejamento-0.1.0/wyd-server/lacunas.md` §43.

## Níveis de afirmação

| Nível | O que cobre nesta página | Fonte local |
|---|---|---|
| `V` | DDL, colunas e operações C4 existentes | `0006`, `0007`, `0009`, `portas-e-contratos.md` §5 |
| `P` | flush de shutdown e checkpoint periódico de posição | `WYDDB-021`; `LCORE-02` |
| `V` | representação da versão otimista (`version` + CAS) e posição atual (`pos_x`/`pos_y`) | `0029`; decisão de 2026-12-02 |
| `H` | conjunto completo de campos que a regra do primeiro domínio exigir | lacuna declarada nesta página |
| sem marca | comportamento do PostgreSQL | `padrao-banco.md` §13 |

## Atores e gatilho

| Ator | Gatilho | Resultado | Fonte |
|---|---|---|---|
| `wyd-core` | sessão viva e personagem selecionado | chama `load_character` pela porta C4 | C4 |
| `CoreRepository` (adapter no `wyd-db`) | leitura ou `commit` | devolve snapshot, `CommitReceipt` ou erro tipado | C4 |
| `wyd-server` | release da sessão ou shutdown | checkpoint de posição no release; flush no shutdown é DoD planejado | `LCORE-02`, `WYDDB-017` |

## 1. Sequência de contrato

```mermaid
sequenceDiagram
    participant C as wyd-core
    participant R as CoreRepository
    participant D as PostgreSQL
    C->>R: load_session(session_id)
    R->>D: leitura escopada
    D-->>R: linha ou ausência
    R-->>C: Option<SessionSnapshot> ou erro
    C->>R: load_character(character_id, account_id)
    R->>D: leitura escopada à conta
    D-->>R: linha ou ausência
    R-->>C: Option<CharacterSnapshot> ou erro
    C->>C: altera estado em memória
    C->>R: commit(UnitOfWork)
    R->>D: abre, aplica na ordem, commit ou rollback
    D-->>R: confirmação ou falha
    R-->>C: CommitReceipt ou erro tipado
```

As duas leituras são **independentes**: C4 diz que elas não abrem uma transação longa nem garantem um
snapshot comum entre as chamadas. A ausência é `None`, nunca erro; o core decide se ela significa sessão
inexistente, personagem de outra conta ou personagem excluído.

## 2. O que a carga devolve

| Operação | Entrada | Saída fechada | Limite |
|---|---|---|---|
| `load_session` | identificador da sessão | `Option<SessionSnapshot>` ou erro tipado | o snapshot contém `session_id`, `account_id`, `character_id`, `group_id`, `channel`, `client_version`, `opened_at`, `released_at` e `released_reason` |
| `load_character` | identificador do personagem e da conta | `Option<CharacterSnapshot>` ou erro tipado | leitura escopada à conta; outra conta ou excluído é `None` |

`CharacterSnapshot` contém, por contrato, `character_id`, `account_id`, `deleted_at`, `content_version`
e “os campos de estado que a regra do primeiro domínio exigir”. O contrato **não enumera** esses campos
adicionais; esta página não os inventa nem copia todas as colunas de `0006`. `CharacterSnapshot` não é
uma entidade lazy nem um registro de tabela.

`SessionSnapshot` é a fotografia da sessão, mas não é um join com o personagem. `SelectCharacter` é uma
operação de escrita separada; a leitura do personagem não altera `game.session`.

## 3. Carga e seleção na fronteira

1. A sessão nasce com `character_id` nulo (`0007` §6.2). A seleção usa `SelectCharacter`, que grava o
   personagem somente se a sessão está viva, sem personagem, da mesma conta e o personagem não está
   excluído.
2. `load_character` recebe `character_id` **e** `account_id`; a conta faz parte da chave de leitura, não
   é só um filtro opcional. Personagem de outra conta é `None`.
3. A leitura não devolve linha crua nem SQLSTATE ao core; o adapter mapeia constraint e erro para
   `NotFound`, `VersionConflict`, `InvariantViolation`, `Unavailable` ou `CommitUncertain`.
4. A primeira fatia usa uma operação de escrita por comando, mas a UoW aceita mais de uma quando a
   atomicidade é necessária. O `wyd-db` é dono da transação; o core é dono da ordem e do conteúdo.
5. O adapter do contrato C4 está implementado em `crates/wyd-db/src/adaptador/postgres/core_repository/`
   (`AdaptadorCore`): `load_session`/`load_character` usam o SQL de `adaptador/postgres/{sessao,personagem}/`;
   `commit` abre uma transação e aplica `OpenSession`/`OpenSessionWithHandoff`/`SelectCharacter`/`ReleaseSession`/`SaveCharacterPosition`
   na ordem, com rollback total em falha (13 cenários em `tests/sistema/core_repository.rs`, incluindo o handoff atômico desde 2026-12-17).
   O save em lote continua em `adaptador/postgres/gateway/salvar_personagem/` (`WYDDB-017`).

## 4. Save em lote — planejado, não fechado

`WYDDB-017` planeja `transfer/save/` com **uma transação por lote**, **versão otimista** e erro que
nomeia o personagem sem expor PII. O DoD planejado inclui provar que um lote grava todos os campos ou
nenhum, que duas versões concorrentes não se sobrescrevem em silêncio e que o shutdown chama o flush.

O que a fonte **não** decide:

| Assunto | Estado | Consequência |
|---|---|---|
| tamanho do lote | fora de escopo por falta de medição | nenhum número é fixado |
| timeout | fora de escopo | o chamador passa o valor já configurado; o crate não fixa limiar |
| política de retry | fora de escopo | não há retry automático decidido |
| representação da versão otimista | **decidida em 2026-12-02** | coluna `version BIGINT` com CAS `WHERE version = $esperada`; `updated_at` continua carimbo de trigger |
| transação do save | decidida | uma transação por lote em `transfer/save/`, provada em `repo_pg` |
| flush no shutdown | decidido | `transfer/save/` para de aceitar, drena e só então fecha; provado em `repo_pg` |

`updated_at` **não** é versão: duas escritas no mesmo microssegundo não conflitariam. A decisão de
2026-12-02 acrescentou a coluna em `0029` (`migrations/0029_game_character_save.md` §2), com o
`down` correspondente, em vez de editar `0006` e mudar o checksum de ambiente já migrado.

## 5. Classificação do estado e posição

`LCORE-02` classifica:

| Classe | Exemplos | Quando grava |
|---|---|---|
| durável crítico | identidade, sessão, personagem, inventário, economia, progressão, quests e auditoria | antes do ack que depende do estado; falha impede o ack |
| durável eventual | posição e cena do personagem | aplicação em memória no passo; checkpoint no release da sessão; sem checkpoint periódico na primeira fatia |
| memória | buffers, caches, entidades, derivados e `content_version` | não grava; reconstrói ou descarta |

**Posição hoje.** `game.character` tem `pos_x`/`pos_y` desde `0029`, nulos juntos, separados de
`recall_x`/`recall_y` (posição da gema estelar, `0006` §6.1). O save grava a posição na mesma transação
do estado e do CAS. O checkpoint no release da sessão é durável eventual; o checkpoint periódico
continua fora da primeira fatia (`LCORE-02`).

O `CharacterSnapshot` contém `content_version`, mas C4 não define o que fazer quando a versão do
personagem diverge da versão vigente do catálogo. Essa regra não está nesta página.

## 6. Inventário não é carga desta porta

`LCORE-02` classifica inventário como durável crítico, mas C4 não expõe `load_inventory` nem uma
operação de save de item. `0009` tem `character_item` (slots 0–79), `vault_item` (slots 0–127) e
`refine_pity` (contador 0–20 por personagem/slot), mas essas tabelas não são tocadas por
`load_character` no contrato fechado.

Consequência: a página **não** afirma que o login carrega inventário, que o save em lote inclui item ou
que o fechamento da sessão grava item. O contrato dessa parte ainda não existe.

## 7. Tabelas e fronteira

| Tabela | Operação nesta porta | Fonte |
|---|---|---|
| `game.session` | leitura em `load_session`; escrita por `SelectCharacter`/`ReleaseSession` | `0007` |
| `game.character` | leitura em `load_character`; escrita por UoW de personagem; `SaveCharacterPosition` grava `pos_x`/`pos_y` | `0006`, `0029` |
| `game.character_status`, `character_scores`, `character_special`, `character_short_skill` | o conjunto incluído no snapshot não está fechado | `0006`; lacuna declarada |
| `game.character_item`, `vault_item`, `refine_pity` | fora de C4; sem `load_inventory` ou save de item | `0009` |
| `content.content_version` | o snapshot carrega o identificador; não há operação de conteúdo nesta porta | `0001`/`0016` |

A escrita continua separada por papel: o jogo escreve `game`; o portal não escreve `game`. O detalhe da
fronteira hot/cold fica em `../../arquitetura/fronteira-hot-cold.md`.

## 8. Falhas previstas

| Falha | Onde aparece | Efeito |
|---|---|---|
| sessão ou personagem ausente | C4 | `None`; o core decide o significado |
| personagem de outra conta ou excluído | C4 | `None` na leitura; `InvariantViolation` na seleção |
| estado esperado divergiu | C4 | `VersionConflict`; recarrega e decide de novo |
| constraint de escrita | C4/adapter | `InvariantViolation`; nada é gravado |
| conexão, timeout ou conflito antes do commit | C4 | `Unavailable` com `retryable`; não há retry automático |
| commit aplicado sem resposta | C4 | `CommitUncertain`; nova leitura obrigatória, nunca reenvio cego |
| duas versões concorrentes no save | `transfer/save/` | a segunda recebe `VersionConflict { expected, actual }` e o banco mantém a primeira (`repo_pg`) |
| lote grande demais | `WYDDB-017` | risco declarado; não há tamanho medido |
| shutdown com lote em memória | `WYDDB-017` | DoD exige flush; implementação não existe |

## 9. Dependências externas e lacunas declaradas

| Item | Tipo | Por que não está fechado | Dono / marco |
|---|---|---|---|
| adaptador C4 | interna | implementado em 2026-12-16 em `adaptador/postgres/core_repository/` (leitura, commit transacional, idempotência, posição e mapeamento tipado), com 13 cenários em `tests/sistema/core_repository.rs` | fechada para C4 (`WYDDB-016`) |
| conjunto exato de `CharacterSnapshot` | interna | “campos que a regra do primeiro domínio exigir” não enumerado; o snapshot carrega as colunas de `0006`/`0029` | `wyd-core` + `wyd-db` |
| versão otimista | schema | resolvida em 2026-12-02: `version` com CAS (`0029`) | fechada |
| posição, cena e última cidade | schema | posição atual resolvida em `0029` (`pos_x`/`pos_y`); `recall_x`/`recall_y` são o ponto da Gema Estelar (`0006` §6.1); **última cidade** resolvida em `0040` (`last_city`, `CHECK` 0–4/NULL); **cena** continua sem coluna | schema de mapa futuro, `LCORE-02`; `last_city` fechada |
| carga e save de inventário | contrato | C4 não tem operação de item | `wyd-core` + `wyd-db`, onda 3 |
| `content_version` divergente | regra de jogo | C4 não define o comportamento | produto + arquitetura |
| tamanho, timeout e retry do lote | medição | `WYDDB-017` os deixa fora de escopo | `WYDDB-017` |
| cliente 7662 | externa | não é necessário para a porta C4, mas condiciona conteúdo, posição e catálogo | frente `wyd-client` |

## Rastreabilidade

| Fonte | O que sustenta |
|---|---|
| `LCORE-02` / `LCORE-04` | classificação durável × memória, porta C4 e `commit` como única escrita |
| `portas-e-contratos.md` §5 | operações, snapshots, erros e proibições da porta |
| `0006` §6.1 | presença de `recall_x`/`recall_y` (ponto da Gema Estelar) e ausência de mapa/posição atual no DDL original |
| `0029_game_character_save.md` §2 | `version` com CAS e `pos_x`/`pos_y` (posição atual) |
| `0007` §6.2 | `character_id` anulável e vínculo com a sessão |
| `0009` §4 | inventário, baú e piedade fora de C4 |
| `WYDDB-017` / `WYDDB-021` | save em lote, transação, versão otimista e flush de shutdown, implementados em 2026-12-02 |
| `RN-DB-002` | uma sessão viva por conta e por personagem |
| `A14` | personagem apagado encerra a sessão com `character_deleted` |

Nenhum `RF-DB` cobre carga e save: requisitos de personagem e inventário não foram levantados como `R`.

## O que esta página não decide

- Não enumera os campos de `CharacterSnapshot` que o contrato deixa para “a regra do primeiro domínio”.
- Não define tamanho de lote, timeout de produção, política de retry nem checkpoint periódico.
- Não decide cena, mapa, regra de spawn ou restauração; a posição atual é só `pos_x`/`pos_y` (`0029`), separada de `recall` (`0006`) e de `last_city` (`0040`).
- Não afirma que inventário é carregado ou salvo por esta porta.
- Não define spawn, mapa inicial, regra de `content_version` divergente ou restauração de personagem.
