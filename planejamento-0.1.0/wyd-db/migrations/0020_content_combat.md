> Pergunta: "o que o arquivo `0020_content_combat.sql` cria, o que ele não decide e como eu reverto?"
> Público: desenvolvimento e arquitetura de schema
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0020_content_combat.sql` (lido em 2026-12-14)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0020` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0020_content_combat.sql` |
| Schema | `content` (4 tabelas) |
| Posição | 20 de 38 (`V`) |
| Depende de | `0016` (`content.npc_template`), `0014` (`content.item_catalog`), `0001` |
| É dependência de | nada na série |
| Tabelas criadas | 4 |
| Índices criados | 2 |
| Triggers criados | 0 |

O cabeçalho do `.sql` ainda diz `0020_content_combat` (`V`, linha 1). Vale o nome do arquivo, `0020_content_combat.sql`.

## 2. O que o `up` cria

| Tabela | Guarda |
|---|---|
| `mob_template_stat` | nível, vida, ataque, defesa, absorção, ataque e defesa mágica, EXP e faixa de ouro por template |
| `mob_template_equip` | item equipado por template e slot 0–15 |
| `drop_rate_override` | peso de drop por template e item, com quantidade mínima e máxima |
| `content_rate_override` | multiplicador em bps por família: `exp`, `drop`, `gold`, `skill_point` |

Índices: `ix_mob_template_equip_item` e `ix_drop_rate_override_item` (as FKs de item ficam fora do prefixo da PK).

## 3. Contratos que o arquivo fixa

- `mob_template_stat.level` entre 1 e 400; `max_hp > 0`; EXP e ouro não negativos; `gold_max >= gold_min`.
- Apagar o template apaga stats e equipamento (`ON DELETE CASCADE`); apagar o item citado em drop ou equipamento é recusado (`RESTRICT`).
- `drop_rate_override.weight > 0` e é **peso relativo** no sorteio de 1 a 1.000.000, não probabilidade absoluta.
- `mob_template_equip.slot` entre 0 e 15.
- `content_rate_override` aceita `0` a `1.000.000` bps; `10000` = 100%.

## 4. O `down`

O `down` derruba as 4 tabelas em ordem inversa, sem `CASCADE`.

## 5. Permissões

Nenhum `GRANT`/`REVOKE`: base seed-only, leitura pelo default privilege de `0001`.

## 6. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SELECT count(*) FROM information_schema.tables WHERE table_schema = 'content';` antes e depois: a diferença é 4.
2. `INSERT` em `drop_rate_override` com `weight = 0` → `23514`.
3. `INSERT` em `mob_template_stat` com `gold_max < gold_min` → `23514`.
4. `DELETE` em `content.item_catalog` citado por `drop_rate_override` → `23503` (a regra de drop não some em silêncio).
5. `DELETE` no template → as linhas de stats, equipamento e drop caem junto.

## 7. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| Os números de cada template | seed do `wyd-db` |
| Fórmula de dano, cura e resistência | `wyd-core`/`wyd-sim`; o banco guarda número |
| Ordem do sorteio de drop e o gerador aleatório | `wyd-sim` |
| Cálculo final de EXP e ouro com multiplicador | runtime do servidor |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
