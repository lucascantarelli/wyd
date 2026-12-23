> Pergunta: "o que o arquivo `0029_game_character_save.sql` acrescenta ao personagem e como eu reverto?"
> Público: desenvolvimento do servidor e do banco
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0029_game_character_save.sql` (lido em 2026-12-14)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Página gerada do `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0029` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0029_game_character_save.sql` |
| Schema | `game` (altera `game.character`) |
| Posição | 29 de 38 (`V`) |
| Depende de | `0006` (`game.character`) |
| É dependência de | o save do personagem (`WYDDB-017`) |
| Tabelas criadas | 0 |
| Colunas acrescentadas | 3 (`version`, `pos_x`, `pos_y`) |
| Restrições acrescentadas | 3 |

Este é o único arquivo da série com `ALTER TABLE`. A regra "série de instalação, sem `ALTER` corretivo" é de `plano-migrations.md` §2; aqui o `ALTER` **é** o conteúdo da versão, não remendo de arquivo anterior.

O cabeçalho do `.sql` ainda diz `0029_game_character_save` e cita `0029_game_character_save.md` (`V`, linhas 1 e 6). Vale o nome do arquivo, `0029_game_character_save.sql`.

## 2. O que o `up` acrescenta

| Coluna | Tipo | Papel |
|---|---|---|
| `version` | `BIGINT NOT NULL DEFAULT 0` | versão otimista; a escrita usa CAS |
| `pos_x` | `SMALLINT` | posição atual em X (distinta de `recall_x`/`recall_y`, Gema Estelar, e de última cidade) |
| `pos_y` | `SMALLINT` | posição atual em Y (distinta de `recall_x`/`recall_y`, Gema Estelar, e de última cidade) |

Restrições:

- `ck_character_versao`: `version >= 0`.
- `ck_character_posicao`: `(pos_x IS NULL) = (pos_y IS NULL)` — meia coordenada não representa lugar.
- `ck_character_posicao_faixa`: ou as duas coordenadas são nulas, ou as duas são não negativas.

Decisão de origem: opção A do questionário de save, de 2026-12-02 (`V`, comentário do arquivo).

## 3. O `down`

O `down` é exato: derruba as três restrições e depois as três colunas, nesta ordem. As colunas levam a versão e a posição gravadas.

## 4. Permissões

Nenhum `GRANT`/`REVOKE`. A escrita continua do servidor, pelo privilégio que `0006` já define.

## 5. Como provar

Nenhum comando desta seção foi executado nesta rodada (`P`).

1. `SELECT column_name, data_type, is_nullable, column_default FROM information_schema.columns WHERE table_schema = 'game' AND table_name = 'character' AND column_name IN ('version','pos_x','pos_y');` → 3 linhas.
2. `UPDATE game.character SET version = version + 1 WHERE id = $1 AND version = $2;` → 1 linha quando a versão confere, 0 quando não.
3. `INSERT`/`UPDATE` com `pos_x` preenchido e `pos_y` nulo → `23514` em `ck_character_posicao`.
4. `UPDATE` com `version = -1` → `23514`.
5. Aplicar o `down` e repetir 1 → 0 linhas.

## 6. O que este arquivo não decide

| Assunto | Onde fecha |
|---|---|
| Tamanho do lote de save e ordem das tabelas | `WYDDB-017` e `fluxo-de-dados.md` |
| Como o servidor trata conflito de versão (retry, erro) | runtime do servidor |
| Faixa máxima de coordenada | loader do cliente; o banco só recusa negativo |
| Gravar posição no carregamento | runtime, não banco |

*Página de planejamento. O `.sql` existe; nenhum comando foi executado nesta rodada.*
