> Pergunta: "onde o save guarda a versão otimista e a posição, e por que isso vem em arquivo novo?"
> Público: Desenvolvedor novo e quem opera o banco
> Dono: equipe do `wyd-db`
> Base: `docs/specs/fluxos/carregamento-e-save.md` §4–§5; `crates/wyd-db/migrations/0006_game_character.sql`; `docs/roadmap/WYDDB-017.md`
> Revisado em: 2026-12-02

**Estado:** aceito (2026-12-02)

Trigésimo quinto arquivo da série. Não cria tabela: acrescenta a **versão otimista** e a **posição
durável** ao personagem.

!!! note "Decidido em 2026-12-02 (opção A)"
    O dono fechou a lacuna de representação da versão: coluna `version` com CAS, e `pos_x`/`pos_y` na
    mesma migration. A decisão fecha `docs/specs/fluxos/carregamento-e-save.md` §4–§5 e habilita
    `WYDDB-017`.

## 1. Identificação

| Campo | Valor |
|---|---|
| Número | `0035` (próximo livre depois de `0034`) |
| Arquivo | `crates/wyd-db/migrations/0035_game_character_save.sql` |
| Schema | `game` |
| Posição | 35 de 35 |
| Depende de | `0001` (schema e default privileges), `0005` (`game.account_wallet`), `0006` (`game.character`) |
| É dependência de | `0036` em diante, se a série continuar; nenhuma view a lê |
| Tabelas criadas | 0 |
| Objetos criados | 3 colunas, 3 `CHECK` |
| `SCHEMA_VERSION` | **não muda**: continua `53` até a troca de série |

## 2. Por que arquivo novo em vez de editar `0006`

A regra da série (`serie-e-regras.md` §1.2) diz que `ALTER TABLE` não "completa" arquivo anterior. A
exceção foi decidida pelo dono em 2026-12-02 por duas razões medidas:

| Alternativa | Por que não |
|---|---|
| editar `0006_game_character.sql` | muda o checksum de um arquivo que ambientes de teste já aplicaram; o runner recusa a série com `Drift` |
| guardar a versão em `ops` | a versão é do personagem, não de um serviço; chave composta em outra tabela cria escrita em dois lugares sem transação comum |
| usar `updated_at` como versão | `updated_at` é carimbo de trigger; duas escritas no mesmo microssegundo não conflitam (`carregamento-e-save.md` §4) |

A série ainda não está publicada; quando a troca para a série nova acontecer, `0006` e `0035` podem ser
consolidados em um arquivo só, sem mudar o contrato.

## 3. DDL

```sql
-- migrate:up
ALTER TABLE game.character
    ADD COLUMN version BIGINT NOT NULL DEFAULT 0,
    ADD COLUMN pos_x SMALLINT,
    ADD COLUMN pos_y SMALLINT,
    ADD CONSTRAINT ck_character_versao CHECK (version >= 0),
    ADD CONSTRAINT ck_character_posicao CHECK ((pos_x IS NULL) = (pos_y IS NULL)),
    ADD CONSTRAINT ck_character_posicao_faixa CHECK (
        pos_x IS NULL OR (pos_x >= 0 AND pos_y >= 0)
    );

```

## 4. Invariantes

| Invariante | Consequência |
|---|---|
| `version` nasce `0` e só cresce por `version = version + 1` no CAS | duas escritas com a mesma versão esperada nunca sobrescrevem em silêncio |
| `pos_x` e `pos_y` são nulos juntos | meia coordenada não representa lugar nenhum |
| coordenada negativa é recusada | a posição é índice de mapa do cliente 7662, não delta |
| `recall_x`/`recall_y` continuam separados | são a posição da gema estelar, não a posição atual |

`pos_x`/`pos_y` não têm FK para mapa: o mapa do cliente 7662 continua `H` e não é decisão desta série.

## 5. Prova

- `crates/wyd-db/tests/sistema/repo_casos.rs` — `save_grava_tudo_ou_nada` e
  `save_duas_versoes_concorrentes_nao_se_sobrescrevem` exercitam as três colunas em PostgreSQL 17.
- `crates/wyd-db/tests/contrato/contrato_migrations.rs` valida a forma do `down` e a contiguidade.
- Ciclo `up → down → up` do arquivo é exercitado por `reversibilidade_pg` sobre a série viva.

## 6. O que esta página não decide

- Não decide mapa, cena, spawn nem checkpoint periódico de posição.
- Não decide expurgo de versão nem histórico de posição.
- Não consolida `0006` com este arquivo; a consolidação é da troca de série.
