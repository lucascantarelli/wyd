> Pergunta: "o que o arquivo `0022_game_quests_events.sql` cria, que estado de jogador ele guarda e como eu reverto?"
> Público: desenvolvimento e arquitetura de schema
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0022_game_quests_events.sql` (lido em 2026-12-14)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0022` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0022_game_quests_events.sql` |
| Schema | `game` (7 tabelas) |
| Posição | 22 de 38 (`V`) |
| Depende de | `0006` (`game.character`), `0010` (`game.guild`), `0011` (`game.city`), `0021` (`content.quest`, `content.world_event`, `content.arena`) |
| É dependência de | nada na série |
| Tabelas criadas | 7 |
| Índices criados | 9 |
| Triggers criados | 0 |

O cabeçalho do `.sql` ainda diz `0022_game_quests_events` (`V`, linha 1). Vale o nome do arquivo, `0022_game_quests_events.sql`.

## 2. O que o `up` cria

Estado de jogador para quest, evento, Kefra, castelo e arena:

| Tabela | Guarda |
|---|---|
| `character_quest` | passo, progresso e datas de início e conclusão por personagem e quest |
| `event_participation` | histórico de participação por evento, com personagem, guilda, resultado e placar |
| `kefra_state` | linha única (`id = 1`) com último abate, próximo nascimento, contagem e guilda |
| `castle_state` | linha única (`id = 1`) com guilda dona, cidade, ouro do cofre e datas |
| `arena_match` | partida de arena: início, fim e time vencedor |
| `arena_round` | round da partida: número, datas, vencedor e desempate |
| `arena_score` | placar por round e personagem: time, abates, assistências, dano e mortes |

Índices: `ix_character_quest_quest`, `ix_event_participation_event`, `ix_event_participation_character`, `ix_event_participation_guild`, `ix_kefra_state_guild`, `ix_castle_state_guild`, `ix_castle_state_cidade`, `ix_arena_match_arena` e `ix_arena_score_character`.

## 3. Contratos que o arquivo fixa

- Apagar personagem apaga progresso, placar e participação dele (`CASCADE`). Apagar a **quest**, o **evento** ou a **arena** do conteúdo é recusado (`RESTRICT`): tirar conteúdo não apaga histórico de jogador.
- Apagar guilda ou personagem deixa `event_participation`, `kefra_state` e `castle_state` com a referência nula, sem perder a linha.
- `kefra_state` e `castle_state` só aceitam `id = 1`: são linhas únicas de estado.
- `character_quest.completed_at` não pode ser anterior a `started_at`; `arena_match` e `arena_round` seguem a mesma regra.
- `arena_round.round_no` entre 1 e 9; `winner_team` só `1` ou `2`.
- `arena_score` usa FK composta `(match_id, round_no)`: o placar não aponta para round de outra partida.

## 4. O `down`

O `down` derruba as 7 tabelas em ordem inversa: `arena_score`, `arena_round`, `arena_match`, `castle_state`, `kefra_state`, `event_participation`, `character_quest`. O dado se perde.

## 5. Permissões

Nenhum `GRANT`/`REVOKE` novo. Escreve só o servidor, pelo default privilege de `0001`; o portal lê pelas views de `portal` (`0031`/`0032`).

## 6. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SELECT count(*) FROM information_schema.tables WHERE table_schema = 'game';` antes e depois: a diferença é 7.
2. `INSERT` em `kefra_state` com `id = 2` → `23514`.
3. `INSERT` em `arena_score` com par `(match_id, round_no)` inexistente → `23503`.
4. `DELETE` em `content.quest` com progresso em `character_quest` → `23503`.
5. `DELETE` no personagem: `character_quest` e `arena_score` caem; `event_participation` perde a referência e fica.

## 7. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| Definição das quests, eventos e arenas | `0021_content_quests_events.sql` |
| Quando o evento começa e quem vence | runtime do servidor |
| Retenção do histórico de evento | `proposta-retencao-pendente.md`; não há expurgo aqui |
| Prêmio de arena e cofre do castelo | runtime; o banco guarda o placar e o saldo |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
