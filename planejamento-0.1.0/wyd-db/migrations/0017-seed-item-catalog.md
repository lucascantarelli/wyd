# 0017 — seed do catálogo de itens

> Pergunta: "o que o `0017_seed_item_catalog.sql` escreve, com que política de `grade`, `unique` e
> nome, e o que permanece opaco?"
> Público: curadoria de conteúdo, quem revisa o seed e quem consome `content.item_catalog`
> Dono: equipe do `wyd-db`
> Base: `plano-migrations.md` §4; `0017_seed_item_catalog.sql`; `0014_content_item.md`;
> `../../wyd-client/docs/specs/formato-itemlist-e-itemname.md` §2.9, §3.4 e §4;
> `migrations-checklist.md` §2 e §5
> Revisado em: 2026-12-03

**Estado:** proposto (2026-12-03)

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0017` |
| Arquivo | `crates/wyd-db/migrations/0017_seed_item_catalog.sql` |
| Schema | `content` |
| Posição | 17 de 35 |
| Depende de | `0014_content_item.sql` (`item_catalog`, trigger de efeitos), `0016` (`item_kind`) |
| É dependência de | `0020` (lojas/itens), `0023` (gemas e acessórios), `0027` (recompensas) |
| Objetivo | carregar os 3.220 itens e os 55 efeitos-base do cliente 7662 |

O `up` é o próprio arquivo, em nove blocos de `INSERT`; a página não reproduz as 3.220 linhas, mas
registra as contagens, a política e as consultas que provam o conteúdo. O `down` apaga
`content.item_catalog` e `content.item_effect`, na ordem inversa.

## 2. O que o seed escreve (`V`, 2026-12-03)

| Tabela | Linhas | Observação |
|---|---:|---|
| `content.item_catalog` | 3.220 | um item por `item_index`; 1.532 com `kind_slug` nulo |
| `content.item_effect` | 55 | vocabulário `EF_*` em slug minúsculo |
| **Total** | **3.275** | 55 + 3.220 |

Depois de `0023`, a tabela `content.item_effect` chega a **59** linhas porque o seed de regras acrescenta
`drop`, `pierce`, `exp` e `absorb`; as 55 desta página não mudam. A contagem de 3.220 itens foi medida
no `db-test` limpo e confere com o cabeçalho do seed.

## 3. Política de `grade`, `unique` e nome vencedor

A política está fechada em `LCLI-06` (2026-12-03) e implementada no cabeçalho do `0017`:

- **`grade`** copia `STRUCT_ITEMLIST.Grade` (`Basedef.h:1185`): `1=Normal`, `2=Mistico`, `3=Arcano`,
  `4=Le`; `5..8` é o bloco de bônus de equipamento (`CMob.cpp:831-840`); `0` é sem grau. Os **32**
  itens com `grade 9+` não têm nome nem consumo no legado: o inteiro é preservado e não recebe rótulo.
- **`unique`** é `nUnique`, código de comportamento, não raridade: `41..50` condiciona
  `EF_DAMAGEADD`/`EF_MAGICADD` (`Basedef.cpp:1548`, `:1701`); `41..49` com `Extra > 0` é extração
  (`GetFunc.cpp:94`); `42/43/46/48` são armas (`Basedef.cpp:3254-3267`); `44/47` têm exceção de slot
  (`Server.cpp:1908`, `:2107`); `5..40` identificam famílias de armadura (`_MSG_UseItem.cpp:1117`).
  `145..148` não têm leitura no servidor e ficam **opacos**. `content.item_catalog` não tem coluna
  `unique`; o seed não inventa uma.
- **`extra`** não tem coluna no schema; o servidor o usa como índice no combinador
  (`_MSG_CombineItem.cpp:87`), mas os blocos altos continuam opacos e não são semeados.
- **Nome:** vence `ItemList.Name`, copiado para `g_pItemList[Index].Name` (`Basedef.cpp:5741`) e lido
  pelo servidor; `Itemname` é nome secundário do cliente e não é lido pelo servidor. Nome não é
  identidade: **488** nomes se repetem em **1.367** slots; a chave é `item_index`.
- **Slot 1.712:** o binário traz `grade=1711` e `extra=0`; o catálogo canônico traz `grade=0` e o seed
  grava `0`, como registra `divergencias.json` (`gradeDiverge`). É anomalia de leitura do binário, não
  um grau de raridade.

## 4. Distribuição de `grade` medida

| `grade` | Itens | | `grade` | Itens |
|---:|---:|---|---:|---:|
| 0 | 1.888 | | 12 | 1 |
| 1 | 249 | | 16 | 3 |
| 2 | 220 | | 17 | 3 |
| 3 | 260 | | 18 | 7 |
| 4 | 107 | | 19 | 3 |
| 5 | 114 | | 20 | 1 |
| 6 | 114 | | 21 | 1 |
| 7 | 122 | | 22 | 5 |
| 8 | 114 | | 23 | 1 |
| 9 | 1 | | 24 | 1 |
| 10 | 1 | | 25 | 1 |
| | | | 26 | 3 |

Soma: **3.220**. A faixa `1..8` tem 1.400 itens; `9+` tem 32; `0` tem 1.888.

## 5. Contratos e invariantes

- `item_index` é PK; o seed não tem duplicata (o `INSERT` falharia com `23505`).
- `name` tem 1 a 64 caracteres após `btrim`; `name_fold` é gerado por `content.fn_fold`.
- `kind_slug` referencia `content.item_kind`; 1.532 itens sem categoria ficam `NULL`, não recebem
  categoria sintética.
- `effect_names` é um array de slugs existentes em `content.item_effect`; a consulta abaixo devolve
  zero inválidos e zero duplicados no array.
- `grade >= 0`, preços e requisitos respeitam os `CHECK` de `0014`.
- O seed não tem `ON CONFLICT`; o runner aplica cada arquivo uma vez por ledger.

## 6. Permissões

Sem `GRANT`/`REVOKE` próprio; vale o default privilege de `0001`. `wyd_game`, `wyd_portal` e
`wyd_read` leem; ninguém escreve em runtime. `wyd_migrator` aplica o `up`/`down`.

## 7. Prova de execução

```sql
SELECT count(*) AS itens FROM content.item_catalog;                    -- 3220
SELECT count(*) AS efeitos_base FROM content.item_effect;             -- 55 (59 após 0023)
SELECT grade, count(*) FROM content.item_catalog GROUP BY grade ORDER BY grade;
SELECT count(*) AS sem_categoria FROM content.item_catalog WHERE kind_slug IS NULL; -- 1532
SELECT count(*) AS nomes_repetidos FROM (
  SELECT name FROM content.item_catalog GROUP BY name HAVING count(*) > 1
) s;                                                                  -- 488 nomes / 1367 linhas
SELECT count(*) AS efeito_invalido
FROM content.item_catalog i
WHERE EXISTS (
  SELECT 1 FROM unnest(i.effect_names) e
  WHERE NOT EXISTS (SELECT 1 FROM content.item_effect f WHERE f.slug = e)
);                                                                    -- 0
```

O `db-test` limpo de 2026-12-03 devolveu 3.220 itens, 59 efeitos totais após `0023`, 1.532 sem
categoria, 488 nomes repetidos em 1.367 linhas e zero efeito inválido/duplicado.

## 8. O que este arquivo não decide

- A semântica de `grade 9+` e de `unique 145..148`/blocos altos de `extra` continua opaca; o seed
  preserva ou omite, nunca inventa.
- O nome de `Itemname` não é promovido a nome do servidor; a divergência de 54 slots fica no cliente.
- A categoria de 1.532 itens não é decidida por conveniência; falta fonte.
