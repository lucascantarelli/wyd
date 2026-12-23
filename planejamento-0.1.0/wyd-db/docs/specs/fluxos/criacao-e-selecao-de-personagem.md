> Pergunta: "como um personagem nasce, como nome e vaga são reservados e como a sessão passa a apontar para ele?"
> Público: Produto / gestão e arquitetura
> Dono: equipe do `wyd-db`
> Base: `migrations/0006_game_character.md` §3–§7; `migrations/0007_game_session.md` §6.2 e §7; `migrations/0009_game_inventory.md` §4; `guia-desenvolvedor/portas-e-contratos.md` §5; `lacunas.md` `A14`; `lacunas.md` §4.2
> Revisado em: 2026-11-24; adaptador C4 implementado em 2026-12-16; posição separada em 2026-12-22; `last_city` persistida em 2026-12-23 (`0040`)

**Estado:** proposto (2026-11-24); implementação CPSock registrada em 2026-12-20; correções de fio/validação em 2026-12-21

> **Atualização 2026-12-20 (implementação fora do C4):** o CPSock passou a atender
> `CreateCharacter` (0x020F) e `DeleteCharacter` (0x0211) com persistencia no banco.
> `AdaptadorCore::criar_personagem` grava `game.character`, os quatro satelites 1:1, o inventario
> inicial completo (`Equip[0..15]`/`Carry[0..63]`, com `EF_AMOUNT` convertido em `qty` e o kill
> mark 547 no slot 79) e a posição atual (`pos_x`/`pos_y`) e o ponto da Gema Estelar (`recall_x`/`recall_y`) do `BaseMob` (2096/2096), em campos separados, na mesma transação;
> `AdaptadorCore::excluir_personagem` faz soft-delete (`deleted_at = now()`) e libera a sessao viva
> com `released_reason = 'character_deleted'` na mesma transacao. As duas operacoes devolvem a
> lista viva lida na mesma transacao antes do `COMMIT`; falha na leitura desfaz a escrita e
> `excluir_personagem` devolve `StoreError::NotFound` quando nao ha personagem vivo. O `BaseMob`
> real das quatro
> classes fica em `crates/wyd-server/assets/basemob/` e e decodificado em `dominio/basemob.rs`,
> que tambem fornece os scores, ouro, especiais, atalhos, criticos, resistencias e regeneracao
> persistidos. A validacao de slot 0-3, classe 0-3 e nome CP1252 de 1-12 bytes fica no dominio do
> `wyd-server`; a senha da exclusao e conferida em `contas.dev`. O mapa inicial segue implicito no
> canal (`0`), porque `game.character` nao tem `map_id` e o catalogo de mapas e proposta pendente.
> As operacoes continuam fora da UoW do contrato C4; restauracao segue pendente.

> **Atualizacao 2026-12-21:** o nome do jogador vale 1-12 bytes CP1252 (o cliente rejeita
> `strlen > 12` e o `MobName[16]` reserva `[12]=PKPoint`, `[13]=CurKill`, `[14..15]=TotKill` LE).
> `SELCHAR` leva o nome cru; `CNFCharacterLogin` e `CreateMob` levam o nome nos 12 primeiros bytes e
> `[12]=75` (PK neutro; kill mark 547 em `Carry[63]`/slot 79). `SelChar`, `CNFCharacterLogin`
> (base/current) e `CreateMob` enviam `level - 1` no fio, porque o cliente soma 1 na selecao e no
> mundo; `game.character.level` continua 1-based. Prova e decisao em `wyd-server/lacunas.md` §38.

> **Atualizacao 2026-12-22 (conceitos de posição):** a criação CPSock grava `pos_x`/`pos_y`
> (posição atual) e `recall_x`/`recall_y` (ponto da Gema Estelar, `SPX`/`SPY`) a partir de
> `BaseMob.SPX/SPY` (2096/2096), em campos separados (`V`,
> `crates/wyd-server/src/adaptador/saida/postgres/sessao/personagem.rs`; `0029_game_character_save`;
> `0006` §6.1). Os dois pares começam iguais, mas não são o mesmo conceito; a **última cidade** agora
> é `game.character.last_city` (`0040_character_last_city.sql`, `NULL` na criação), atualizada por
> passo/teleporte aceito em `CityLimit` (D5=T1) e usada para o spawn; `ChangeCity` continua apenas log
> (`cidade.rs`).

Este fluxo tem duas metades com níveis de fechamento diferentes. **Criação** tem DDL fechado e nenhuma
operação de contrato: não existe `CreateCharacter` em C4 (o CPSock usa metodo proprio do `AdaptadorCore` desde 2026-12-20). **Seleção** tem a operação `SelectCharacter`
fechada em C4, mas a autoridade sobre “o personagem pertence à mesma conta” é do adapter, não de uma
constraint. A página descreve só o que essas duas fontes decidem; a rota, a tela e o protocolo que
disparam a criação não estão decididos aqui.

## Níveis de afirmação

| Nível | O que cobre nesta página | Fonte local |
|---|---|---|
| `V` | coluna, `CHECK`, índice, FK e operação C4 já fechados | `0006`, `0007`, `portas-e-contratos.md` §5, 2026-11-24 |
| `P` | operação ou efeito planejado que ainda não existe | roadmap e C4, quando a fonte declara planejamento |
| `H` | lacuna nomeada, sem decisão | `lacunas.md` e dicionário, item citado |
| sem marca | comportamento do PostgreSQL | `padrao-banco.md` §13 |

## Atores e gatilho

| Ator | Gatilho | Resultado | Limite da fonte |
|---|---|---|---|
| Conta de jogo (`game.account`) | criação de uma linha de personagem | linha em `game.character`; na criação CPSock/AdaptadorCore, satélites, inventário, posição atual (`pos_x`/`pos_y`) e ponto da Gema Estelar (`recall_x`/`recall_y`) são gravados na mesma transação | o schema não cria satélites por gatilho; C4 não tem operação de criação |
| Pessoa autenticada, via cliente 7662 | sessão de jogo aberta | `game.session` nasce com `character_id` nulo | o handshake é do fluxo de login, não desta página |
| `wyd-core` | seleção do personagem | `SelectCharacter` grava `character_id` na sessão viva | a operação é C4; `AdaptadorCore` em `crates/wyd-db/src/adaptador/postgres/core_repository/` a executa desde 2026-12-16 |

## 1. Criação — o que o schema fixa

```mermaid
sequenceDiagram
    participant Q as solicitante (rota não decidida)
    participant A as adapter / SQL
    participant D as PostgreSQL
    Q->>A: pedido de criação (forma não decidida)
    A->>D: INSERT game.character (account_id, slot, name, content_version)
    D-->>A: id gerado ou 23503/23505/23514
    A-->>Q: resultado (forma não decidida)
```

1. `account_id` é obrigatório e precisa existir em `game.account`; a FK é `ON DELETE CASCADE`, então
   apagar a conta leva os personagens junto (`fk_character_account`, `0006` §4). O fluxo de exclusão de
   conta não é desta página.
2. `slot` é `SMALLINT` obrigatório e o `CHECK` aceita **0–3** (`ck_character_vaga`). O índice
   `ux_character_vaga` é único por `(account_id, slot)` **apenas entre vivos**
   (`WHERE deleted_at IS NULL`). Não há regra fechada de “menor vaga livre” para personagem; essa
   política não é a mesma da vaga de conta (`RN-DB-001`) e não é afirmada aqui.
3. `name` é obrigatório, com `btrim` entre 1 e 16 caracteres (`ck_character_nome`). `name_fold` é
   gerado por `lower(btrim(name))`; `ux_character_nome` é único entre vivos. “Kersef”, “ kersef ” e
   “KERSEF” colidem no índice.
4. `class` tem default `0` e `CHECK` 0–5 (`ck_character_classe`); `level` default `1` e `CHECK` 1–400
   (`ck_character_nivel`); `tier` default `'mortal'` e `CHECK` na lista de seis valores
   (`ck_character_tier`). `exp`, `coin`, `magic` e os bônus começam em zero por default do DDL.
5. `content_version` é obrigatório e tem FK para `content.content_version`
   (`fk_character_content_version`). Não há default: a linha de versão precisa existir antes do
   `INSERT`.
6. `created_at` e `updated_at` usam `now()`; `deleted_at` nasce nulo. O `CHECK`
   `ck_character_exclusao` exige `deleted_at >= created_at` quando preenchido.

**O que o DDL não fixa.** Os quatro satélites (`character_status`, `character_scores`,
`character_special`, `character_short_skill`) não são criados por gatilho e não são obrigatórios pela
chave estrangeira do pai. A fonte não decide se a criação grava esses quatro registros, em que ordem, nem
em que transação. `character_item`, `vault_item` e `refine_pity` (`0009`) também não recebem linha por
gatilho; o kit inicial (BaseMob, quantidades e kill mark) é decisão do CPSock/AdaptadorCore
registrada em `criacao-e-selecao-de-personagem.md` a partir de `planejamento-0.1.0/wyd/classes.md` §1.2.
A criação pelo CPSock desde 2026-12-20 grava os quatro satélites, o inventário, a posição atual
(`pos_x`/`pos_y`) e o ponto da Gema Estelar (`recall_x`/`recall_y`) na mesma transação.

## 2. Criação — recusas do banco

| Situação | Objeto | Resultado |
|---|---|---|
| conta inexistente | `fk_character_account` | `23503` |
| `content_version` inexistente | `fk_character_content_version` | `23503` |
| vaga fora de 0–3 | `ck_character_vaga` | `23514` |
| nome vazio, só espaços ou acima de 16 após `btrim` | `ck_character_nome` | `23514` |
| classe fora de 0–5 | `ck_character_classe` | `23514` |
| nível fora de 1–400 | `ck_character_nivel` | `23514` |
| `tier` fora dos seis valores | `ck_character_tier` | `23514` |
| nome já usado por personagem vivo | `ux_character_nome` | `23505` |
| vaga já usada por personagem vivo da mesma conta | `ux_character_vaga` | `23505` |
| `deleted_at` anterior a `created_at` | `ck_character_exclusao` | `23514` |

No adaptador PostgreSQL (`wyd-db`), `ux_character_nome` mapeia para
`InvariantViolation::CharacterNameTaken` e `ux_character_vaga` para
`InvariantViolation::CharacterSlotTaken` (2026-12-20).

Essas recusas são do banco. Elas não substituem a validação de produto sobre nome, classe, conteúdo ou
disponibilidade de vaga; nenhuma dessas políticas foi decidida nesta página.

## 3. Seleção — a sessão nasce sem personagem

```mermaid
sequenceDiagram
    participant C as cliente 7662
    participant S as wyd-server / core
    participant D as PostgreSQL
    C->>S: login aceito
    S->>D: INSERT game.session (... character_id nulo)
    D-->>S: sessão viva, sem personagem
    C->>S: escolha de personagem (forma não decidida)
    S->>D: UoW SelectCharacter + commit
    D-->>S: character_id gravado ou erro tipado
```

`game.session.character_id` é anulável (`0007` §6.2). A operação C4 `SelectCharacter` só grava quando a
sessão está **viva**, **ainda sem personagem**, **pertence à conta** e o personagem **não está excluído**;
em qualquer outro caso a operação falha sem escrita (`VersionConflict`/`InvariantViolation`, conforme
C4). O contrato não define uma operação para trocar o personagem de uma sessão já selecionada.

A unicidade de personagem vivo por sessão é do índice parcial
`ux_session_viva_por_personagem (character_id) WHERE released_at IS NULL AND character_id IS NOT NULL`
(`0007` §5). Duas sessões vivas apontando para o mesmo personagem recebem `23505`.

**Limite importante.** O schema **não** tem uma constraint que compare `game.session.account_id` com
`game.character.account_id`; a FK de `character_id` só verifica que o personagem existe. A obrigação de
“mesma conta” é explicitamente do contrato C4 e precisa ser aplicada pelo adapter. Chamar
`SelectCharacter` diretamente no banco não prova essa regra.

Para leitura, `load_character(character_id, account_id)` devolve `None` quando o personagem é de outra
conta ou está excluído; a ausência não vira erro (`portas-e-contratos.md` §5). A seleção não carrega
inventário: C4 não tem `load_inventory`, e `0009` não define um contrato de carga.

## 4. Recusas da seleção

| Situação | Onde falha | Efeito |
|---|---|---|
| sessão inexistente | C4 | `NotFound`; nada é gravado |
| sessão já liberada | C4 | `VersionConflict`; nada é gravado |
| sessão já tem `character_id` | C4 | `VersionConflict`; não troca o personagem |
| personagem de outra conta | C4 | `InvariantViolation`; nada é gravado |
| personagem com `deleted_at` preenchido | C4 | `InvariantViolation`; nada é gravado |
| segunda sessão viva para o mesmo personagem | `ux_session_viva_por_personagem` | `23505`; a segunda seleção não passa |
| remoção física de personagem referenciado por sessão | `fk_session_character` (`RESTRICT`) | `23503`; o schema prefere bloquear a remoção |

## 5. Transação e fronteira

| Escrita | Fronteira fechada? | Fonte |
|---|---|---|
| criação de `game.character` | **sim no CPSock**: `AdaptadorCore::criar_personagem` é uma transação única desde 2026-12-20, fora da UoW do C4; o DDL isolado só define a linha | `lacunas.md` §30 |
| criação dos quatro satélites | **sim na criação CPSock**: `status`, `scores`, `special` e `short_skill` entram na mesma transação | `lacunas.md` §30 |
| inventário inicial | **sim na criação CPSock**: `Equip`/`Carry` do `BaseMob`, `qty` de `EF_AMOUNT` e kill mark 547 em slot 79 | `lacunas.md` §30, `classes.md` §1.2 |
| seleção | **sim**: `SelectCharacter` é uma operação de UoW; `commit` é a única porta de escrita, e uma falha desfaz a UoW inteira | C4, `LCORE-04` |

## 6. Dependências externas e lacunas declaradas

| Item | Por que não está nesta página | Dono / dependência |
|---|---|---|
| versão inicial de `content.content_version` | `0006` exige a versão semeada por `0016` antes da criação; o seed está bloqueado | curadoria + cliente 7662 medido (`0016-seed-taxonomy`) |
| significado de `class` 0–5 | o mapa classe → nome vem de `content.game_class`; a correspondência numérica é do cliente | catálogo/conteúdo, `H` |
| operação, rota e tela de criação | C4 cobre sessão e seleção, não criação | produto + arquitetura, onda 3 |
| satélites e inventário iniciais | o schema não os cria por gatilho; o CPSock/AdaptadorCore grava o `BaseMob` real (incluindo `qty` e kill mark) na criação desde 2026-12-20 | `lacunas.md` §30 |
| política de nome e vaga | o DDL impõe faixa e unicidade; não há regra de menor vaga, reserva ou palavra proibida para personagem | produto |
| mapa explícito | `pos_x`/`pos_y` (posição atual) e `recall_x`/`recall_y` (ponto da Gema Estelar, `SPX`/`SPY`) são gravados de `BaseMob.SPX/SPY` (2096/2096); `game.character.last_city` (`0040`, `NULL` na criação) guarda a última cidade, mas ainda não há `map_id` explícito; o mapa inicial continua implícito no canal (`0`) | schema de mapa futuro, declarado em `carregamento-e-save.md`; `last_city` fechada em `0040` |
| restauração de personagem apagado | `A14` decide soft-delete, não um fluxo de restauração | produto + arquitetura |

## Rastreabilidade

Nenhum `RF-DB` cobre personagem: os requisitos de personagem, inventário e economia não foram
levantados como `R` (`requisitos-funcionais.md` §“O que este recorte não cobre”). Esta página se apoia em:

| Fonte | O que ela sustenta |
|---|---|
| `0006_game_character.md` §4–§7 | colunas, defaults, `CHECK`s, índices e FKs da criação e do soft-delete |
| `0007_game_session.md` §6.2 e §7 | `character_id` anulável e unicidade da sessão viva por personagem |
| `portas-e-contratos.md` §5 / `LCORE-04` | `SelectCharacter`, `load_character` e a fronteira de transação |
| `lacunas.md` `A14` | soft-delete derruba a sessão e registra `character_deleted` |
| `RN-DB-002` | uma sessão viva por conta e por personagem, garantida por índice |

## O que esta página não decide

- Não cria endpoint, mensagem de protocolo, tela ou fluxo de UX para criação ou seleção.
- Não cria tabela, coluna, índice, gatilho ou operação de UoW; nenhuma linha de SQL é executada.
- Não define coluna `map_id` nem catálogo de mapas; o mapa inicial explícito segue fora do schema.
- Não define a política de escolha de vaga, o catálogo de classes ou a versão de conteúdo a usar.
- Não trata restauração, exclusão física, transferência de personagem entre contas ou item/refino.
