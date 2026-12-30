-- 0043_character_arch: vínculo Mortal ↔ Arch e nome compartilhado entre os dois.
--
-- O Arch oficial é outro personagem com o mesmo nome, na vaga 1, da mesma conta,
-- ligado ao Mortal por `arch_of_id` (`planejamento-0.1.0/wyd/classes.md` §4 e
-- `progressao.md` §6). O índice único antigo por nome impedia as duas linhas
-- vivas; a unicidade agora fica no índice parcial `ux_character_nome` sobre as
-- linhas Mortal (sem `arch_of_id`).
--
-- O nome é reservado pela linha Mortal enquanto ela está viva (`deleted_at IS NULL`)
-- ou enquanto existe um Arch vivo vinculado (`tem_arch_vivo`). Assim o soft-delete
-- do Mortal não libera o nome enquanto o Arch estiver vivo. O Arch tem o mesmo nome
-- e a mesma conta do Mortal (gatilho) e fica fora de `ux_character_nome`; o índice
-- único `ux_character_nome_arch` continua impedindo dois Arch vivos com o mesmo
-- nome. A unicidade é física, vale em qualquer nível de isolamento e em transações
-- concorrentes, sem depender de advisory lock nem de snapshot de leitura.
--
-- A FK usa `ON DELETE NO ACTION`: apagar fisicamente o Mortal com Arch vinculado
-- falha em vez de deixar o Arch sem vínculo (ou de apagar o Arch por cascata);
-- apagar a conta apaga as duas linhas na mesma instrução e continua permitido.

-- migrate:up
ALTER TABLE game.character
    ADD COLUMN arch_of_id BIGINT,
    ADD COLUMN tem_arch_vivo BOOLEAN NOT NULL DEFAULT false,
    ADD CONSTRAINT fk_character_arch_mortal FOREIGN KEY (arch_of_id)
        REFERENCES game.character (id) ON UPDATE RESTRICT ON DELETE NO ACTION;

DROP INDEX game.ux_character_nome;
CREATE UNIQUE INDEX ux_character_nome ON game.character (name_fold)
    WHERE arch_of_id IS NULL AND (deleted_at IS NULL OR tem_arch_vivo);
CREATE UNIQUE INDEX ux_character_nome_arch ON game.character (name_fold)
    WHERE deleted_at IS NULL AND arch_of_id IS NOT NULL;

-- Garante que o Arch só aponta para um Mortal da mesma conta e com o mesmo nome
-- e impede que o Mortal vinculado mude nome ou conta enquanto houver Arch vivo.
CREATE OR REPLACE FUNCTION game.fn_character_arch_vinculo() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    nome_fold TEXT;
    mortal RECORD;
BEGIN
    -- Atualização interna de `tem_arch_vivo` feita pelo gatilho de flag.
    IF TG_OP = 'UPDATE' AND pg_trigger_depth() > 1
       AND NEW.name IS NOT DISTINCT FROM OLD.name
       AND NEW.account_id IS NOT DISTINCT FROM OLD.account_id
       AND NEW.arch_of_id IS NOT DISTINCT FROM OLD.arch_of_id
       AND NEW.deleted_at IS NOT DISTINCT FROM OLD.deleted_at
    THEN
        RETURN NEW;
    END IF;
    nome_fold := lower(btrim(NEW.name));

    IF NEW.arch_of_id IS NOT NULL THEN
        NEW.tem_arch_vivo := false;
        SELECT c.account_id, c.name_fold, c.arch_of_id AS pai_arch_of_id
          INTO mortal
          FROM game.character c
         WHERE c.id = NEW.arch_of_id;
        IF NOT FOUND
           OR mortal.pai_arch_of_id IS NOT NULL
           OR mortal.account_id IS DISTINCT FROM NEW.account_id
           OR mortal.name_fold IS DISTINCT FROM nome_fold
        THEN
            RAISE EXCEPTION 'Arch precisa ter mesmo nome e conta do Mortal vinculado'
                USING ERRCODE = '23514', CONSTRAINT = 'ck_character_arch_vinculo';
        END IF;
        RETURN NEW;
    END IF;

    IF TG_OP = 'INSERT' THEN
        NEW.tem_arch_vivo := false;
        RETURN NEW;
    END IF;

    -- Mortal no topo da transação: a flag é mantida apenas pelo gatilho de Arch.
    NEW.tem_arch_vivo := OLD.tem_arch_vivo;
    IF nome_fold IS DISTINCT FROM lower(btrim(OLD.name))
       OR NEW.account_id IS DISTINCT FROM OLD.account_id
    THEN
        IF EXISTS (
            SELECT 1 FROM game.character a
             WHERE a.arch_of_id = OLD.id
               AND a.deleted_at IS NULL
        ) THEN
            RAISE EXCEPTION 'Mortal com Arch vivo não pode mudar nome ou conta'
                USING ERRCODE = '23514', CONSTRAINT = 'ck_character_arch_vinculo';
        END IF;
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER trg_character_arch_vinculo
    BEFORE INSERT OR UPDATE OF name, account_id, arch_of_id, deleted_at, tem_arch_vivo
    ON game.character
    FOR EACH ROW EXECUTE FUNCTION game.fn_character_arch_vinculo();

-- Mantém `tem_arch_vivo` do Mortal em sincronia com a existência de Arch vivo.
CREATE OR REPLACE FUNCTION game.fn_character_arch_flag() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    mortal_antigo BIGINT;
    mortal_novo BIGINT;
    vivo BOOLEAN;
BEGIN
    IF TG_OP = 'INSERT' THEN
        IF NEW.arch_of_id IS NULL THEN
            RETURN NULL;
        END IF;
        mortal_novo := NEW.arch_of_id;
    ELSIF TG_OP = 'DELETE' THEN
        IF OLD.arch_of_id IS NULL THEN
            RETURN NULL;
        END IF;
        mortal_antigo := OLD.arch_of_id;
    ELSE
        IF OLD.arch_of_id IS NULL AND NEW.arch_of_id IS NULL THEN
            RETURN NULL;
        END IF;
        IF OLD.deleted_at IS NOT DISTINCT FROM NEW.deleted_at
           AND OLD.arch_of_id IS NOT DISTINCT FROM NEW.arch_of_id
           AND OLD.account_id IS NOT DISTINCT FROM NEW.account_id
           AND OLD.name IS NOT DISTINCT FROM NEW.name
        THEN
            RETURN NULL;
        END IF;
        mortal_antigo := OLD.arch_of_id;
        mortal_novo := NEW.arch_of_id;
    END IF;

    IF mortal_antigo IS NOT NULL THEN
        SELECT EXISTS (
            SELECT 1 FROM game.character a
             WHERE a.arch_of_id = mortal_antigo
               AND a.deleted_at IS NULL
        ) INTO vivo;
        UPDATE game.character SET tem_arch_vivo = vivo
         WHERE id = mortal_antigo AND tem_arch_vivo IS DISTINCT FROM vivo;
    END IF;
    IF mortal_novo IS NOT NULL AND mortal_novo IS DISTINCT FROM mortal_antigo THEN
        SELECT EXISTS (
            SELECT 1 FROM game.character a
             WHERE a.arch_of_id = mortal_novo
               AND a.deleted_at IS NULL
        ) INTO vivo;
        UPDATE game.character SET tem_arch_vivo = vivo
         WHERE id = mortal_novo AND tem_arch_vivo IS DISTINCT FROM vivo;
    END IF;
    RETURN NULL;
END;
$$;

CREATE TRIGGER trg_character_arch_flag
    AFTER INSERT OR UPDATE OF arch_of_id, deleted_at, account_id, name OR DELETE
    ON game.character
    FOR EACH ROW EXECUTE FUNCTION game.fn_character_arch_flag();

-- migrate:down
-- O índice antigo `ux_character_nome` não aceita dois personagens vivos com o mesmo nome.
-- Para restaurar a forma anterior sem apagar histórico, os Arch vinculados vivos que colidem
-- com um Mortal vivo são soft-deletados (`deleted_at = now()`); o Mortal permanece vivo e todo
-- o resto dos dados fica igual. O vínculo `arch_of_id` é descartado com a coluna e não é
-- reconstruído automaticamente por um `up` posterior.
DROP TRIGGER trg_character_arch_flag ON game.character;
DROP FUNCTION game.fn_character_arch_flag();
DROP TRIGGER trg_character_arch_vinculo ON game.character;
DROP FUNCTION game.fn_character_arch_vinculo();
UPDATE game.character a
   SET deleted_at = now()
 WHERE a.deleted_at IS NULL
   AND a.arch_of_id IS NOT NULL
   AND EXISTS (
       SELECT 1
         FROM game.character m
        WHERE m.deleted_at IS NULL
          AND m.arch_of_id IS NULL
          AND m.name_fold = a.name_fold
   );
DROP INDEX game.ux_character_nome_arch;
DROP INDEX game.ux_character_nome;
CREATE UNIQUE INDEX ux_character_nome ON game.character (name_fold)
    WHERE deleted_at IS NULL;
ALTER TABLE game.character
    DROP CONSTRAINT fk_character_arch_mortal,
    DROP COLUMN tem_arch_vivo,
    DROP COLUMN arch_of_id;
