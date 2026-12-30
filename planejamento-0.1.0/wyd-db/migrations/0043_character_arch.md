> Pergunta: "o que o arquivo `0043_character_arch.sql` muda no vínculo Mortal ↔ Arch e como eu reverto?"
> Público: desenvolvimento do servidor e do banco
> Dono: equipe do `wyd-db`
> Base: `crates/wyd-db/migrations/0043_character_arch.sql` (lido em 2026-12-30)
> Revisado em: 2026-12-30

**Estado:** aceito (2026-12-30), decisão de `planejamento-0.1.0/wyd-server/lacunas.md` §49 e
`planejamento-0.1.0/wyd/classes.md` §4: o Arch oficial é outra linha viva de `game.character`, na
vaga 1 da mesma conta, com o mesmo nome do Mortal e ligada por `arch_of_id`. Página escrita contra
o `.sql` real, com o mesmo nome do arquivo.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0043` (`V`) |
| Arquivo | `crates/wyd-db/migrations/0043_character_arch.sql` |
| Schema | `game` (altera `game.character` e cria funções/gatilhos) |
| Posição | 43 de 43 — último da série (`V`) |
| Depende de | `0006` (`game.character` e o índice único de nome) |
| É dependência de | nada na série |
| Tabelas criadas | 0 |
| Colunas acrescentadas | 2 (`arch_of_id`, `tem_arch_vivo`) |
| Índices | 2 parciais novos (`ux_character_nome`, `ux_character_nome_arch`), substituindo o antigo `ux_character_nome` |
| Funções e gatilhos | 2 funções (`fn_character_arch_vinculo`, `fn_character_arch_flag`) e 2 gatilhos (`trg_character_arch_vinculo`, `trg_character_arch_flag`) |
| `SCHEMA_VERSION` | `43` (topo da série) |

## 2. O que o `up` acrescenta

O `up` adiciona `arch_of_id BIGINT` (FK para `game.character(id)`, `ON UPDATE RESTRICT ON DELETE
NO ACTION`) e `tem_arch_vivo BOOLEAN NOT NULL DEFAULT false` em `game.character`. Em seguida troca
o índice único antigo por dois índices parciais:

- `ux_character_nome` sobre `name_fold` para `arch_of_id IS NULL AND (deleted_at IS NULL OR
  tem_arch_vivo)`: o Mortal reserva o nome enquanto está vivo ou enquanto existe Arch vivo
  vinculado;
- `ux_character_nome_arch` sobre `name_fold` para `deleted_at IS NULL AND arch_of_id IS NOT NULL`:
  impede dois Arch vivos com o mesmo nome.

Os gatilhos mantêm a regra sem depender de snapshot de leitura:

- `trg_character_arch_vinculo` (`BEFORE INSERT OR UPDATE OF name, account_id, arch_of_id,
  deleted_at, tem_arch_vivo`): exige que o Arch tenha o mesmo nome e a mesma conta do Mortal
  vinculado, que o pai não seja outro Arch, e impede que o Mortal com Arch vivo mude nome ou conta;
- `trg_character_arch_flag` (`AFTER INSERT OR UPDATE OF arch_of_id, deleted_at, account_id, name
  OR DELETE`): mantém `tem_arch_vivo` do Mortal conforme exista Arch vivo vinculado.

O `ON DELETE NO ACTION` da FK impede apagar fisicamente o Mortal enquanto existir Arch vinculado
(vivo ou soft-deletado); apagar a conta remove as duas linhas na mesma instrução e continua
permitido.

## 3. O `down`

O `down` remove gatilhos e funções, faz soft-delete (`deleted_at = now()`) do Arch vivo que colide
com um Mortal vivo da mesma `name_fold`, remove os dois índices parciais, recria o índice antigo
`ux_character_nome` sobre `name_fold` para `deleted_at IS NULL`, e por fim remove a FK e as duas
colunas (`tem_arch_vivo`, `arch_of_id`).

O Arch colidente não é apagado: mantém nome e dados com `deleted_at` preenchido, para o índice
antigo aceitar a convivência com o Mortal vivo. O vínculo `arch_of_id` é descartado com a coluna e
não é reconstruído por um `up` posterior.

## 4. Verificação

- `cargo test -p wyd-db --test contrato` (série viva contígua de `0001` a `0043`,
  `SCHEMA_VERSION=43`).
- `cargo test -p wyd-db --test reversibilidade` cobre o ciclo da série e
  `down_0043_soft_deleta_arch_vivo_que_colide_com_mortal` (Mortal e Arch vivos na mesma conta e com
  o mesmo nome; só o Mortal continua vivo, o Arch vira soft-delete, colunas, gatilhos, funções e
  índices são restaurados) em transação com `ROLLBACK` sobre base preparada.
- `cargo test -p wyd-db --test sistema` cobre os gatilhos, o índice parcial e o fluxo de
  `criar_arch`; `cargo test -p wyd-server --features pg --test sistema arch` cobre o fluxo
  CPSock/NPC, consumo e atomicidade (ver `planejamento-0.1.0/wyd-server/lacunas.md` §49).
