//! Alvo `reversibilidade_pg` — o ciclo `up → down → up` da série, em PostgreSQL 17.
//!
//! Contrato: `planejamento-0.1.0/wyd-db/migrations/serie-e-regras.md` §1.3, §6 critério 8 e §9
//! (`Q-SERIE-1 = B`, decidida em 2026-11-25), com `ADR-DB-0002` mantida. Este alvo é a prova que
//! faltava: nenhuma migration da série depende de reversão manual não executada.
//!
//! A separação dos blocos é **textual**, não por `file::parse`. O alvo prova o **SQL** da série, não o
//! parser: os nomes já parseiam desde `Q-SEP-1` = A′ (`serie-e-regras.md` §9.1), e a porta do runner é
//! provada por `runner_pg`. Separação textual também mantém este alvo independente de `Slug`.
//!
//! A base local preparada vem de `WYD_DB_TEST_URL` (TCP) ou de `WYD_DB_TEST_CONTAINER` (`docker
//! exec`), com os papéis de `db/roles.sql` criados. Cada teste roda numa única transação: desfaz a
//! série até o vazio, aplica os 43 `up`, grava dado real em duas tabelas, aplica os 43 `down` em
//! ordem decrescente, confere que os quatro schemas sumiram, reaplica os 43 `up` e compara o
//! inventário de objetos com o do primeiro `up`, que tem de ser idêntico. O `ROLLBACK` no fim
//! devolve a base ao estado anterior: nenhuma base é criada, removida ou esvaziada.

#[path = "../comum/mod.rs"]
mod comum;

use std::path::{Path, PathBuf};
use wyd_db::migracao::serie::arquivo::{parse, FileError};

const ESQUEMAS: &str = "'content', 'game', 'portal', 'ops'";

const INVENTARIO: &str = r#"
SELECT coalesce(string_agg(linha, chr(10) ORDER BY linha), '')
FROM (
    SELECT format('table %s.%s', n.nspname, c.relname) AS linha
      FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
     WHERE n.nspname IN (SCHEMAS) AND c.relkind IN ('r', 'p')
    UNION ALL
    SELECT format('view %s.%s', n.nspname, c.relname)
      FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
     WHERE n.nspname IN (SCHEMAS) AND c.relkind = 'v'
    UNION ALL
    SELECT format('sequence %s.%s', n.nspname, c.relname)
      FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
     WHERE n.nspname IN (SCHEMAS) AND c.relkind = 'S'
    UNION ALL
    SELECT format('index %s.%s', n.nspname, c.relname)
      FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
     WHERE n.nspname IN (SCHEMAS) AND c.relkind IN ('i', 'I')
    UNION ALL
    SELECT format('function %s.%s', n.nspname, p.proname)
      FROM pg_proc p JOIN pg_namespace n ON n.oid = p.pronamespace
     WHERE n.nspname IN (SCHEMAS)
    UNION ALL
    SELECT format('trigger %s.%s.%s', n.nspname, c.relname, t.tgname)
      FROM pg_trigger t
      JOIN pg_class c ON c.oid = t.tgrelid
      JOIN pg_namespace n ON n.oid = c.relnamespace
     WHERE n.nspname IN (SCHEMAS) AND NOT t.tgisinternal
    UNION ALL
    SELECT format('constraint %s.%s.%s', n.nspname, c.relname, con.conname)
      FROM pg_constraint con
      JOIN pg_class c ON c.oid = con.conrelid
      JOIN pg_namespace n ON n.oid = c.relnamespace
     WHERE n.nspname IN (SCHEMAS)
) AS objetos
"#;

/// Um arquivo da série com os dois blocos já separados.
struct Arquivo {
    nome: String,
    versao: u32,
    up: String,
    down: String,
}

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations")
}

/// Lê a série materializada, em ordem de nome (= ordem de versão numérica de 4 dígitos).
fn serie() -> Vec<Arquivo> {
    let mut caminhos: Vec<PathBuf> = std::fs::read_dir(raiz())
        .expect("diretório de migrations")
        .map(|entrada| entrada.expect("entrada do diretório").path())
        .filter(|caminho| {
            caminho
                .extension()
                .is_some_and(|extensao| extensao == "sql")
        })
        .collect();
    caminhos.sort();
    caminhos.into_iter().map(ler).collect()
}

fn ler(caminho: PathBuf) -> Arquivo {
    let nome = caminho
        .file_name()
        .and_then(|nome| nome.to_str())
        .expect("nome do arquivo")
        .to_owned();
    let conteudo = std::fs::read_to_string(&caminho)
        .unwrap_or_else(|erro| panic!("leitura de {nome}: {erro}"))
        .replace("\r\n", "\n");
    assert_eq!(
        conteudo.matches("-- migrate:up").count(),
        1,
        "{nome} precisa de exatamente um `-- migrate:up`"
    );
    assert_eq!(
        conteudo.matches("-- migrate:down").count(),
        1,
        "{nome} precisa de exatamente um `-- migrate:down`"
    );
    let (_, apos_up) = conteudo
        .split_once("-- migrate:up")
        .unwrap_or_else(|| panic!("{nome} não tem `-- migrate:up`"));
    let (up, down) = apos_up
        .split_once("-- migrate:down")
        .unwrap_or_else(|| panic!("{nome} não tem `-- migrate:down`"));
    let versao = nome
        .get(..4)
        .and_then(|prefixo| prefixo.parse::<u32>().ok())
        .unwrap_or_else(|| panic!("{nome} não começa com 4 dígitos"));
    Arquivo {
        nome,
        versao,
        up: up.to_owned(),
        down: down.to_owned(),
    }
}

/// Roteiro de uma transação PostgreSQL, executado num único `psql`.
struct Transacao {
    sql: String,
    consultas: Vec<String>,
    ultima_migracao: String,
}

impl Transacao {
    fn nova() -> Self {
        Self {
            sql: String::from("BEGIN;\n"),
            consultas: Vec::new(),
            ultima_migracao: String::new(),
        }
    }

    fn sql(&mut self, sql: &str) {
        self.sql.push_str(sql);
        if !self.sql.ends_with('\n') {
            self.sql.push('\n');
        }
    }

    /// Aplica um dos blocos em ordem de série (`reverso` usa a ordem decrescente do `down`).
    fn aplicar(&mut self, arquivos: &[&Arquivo], usar_up: bool) {
        for arquivo in arquivos {
            let (parte, sql) = if usar_up {
                ("up", &arquivo.up)
            } else {
                ("down", &arquivo.down)
            };
            self.ultima_migracao = format!("`{parte}` de {}", arquivo.nome);
            self.sql.push_str(&format!(
                "\\echo __WYD_MIGRACAO__ {}\n",
                self.ultima_migracao
            ));
            self.sql(sql);
        }
    }

    /// Agenda uma consulta e devolve o índice do valor na saída de `executar`.
    fn consulta(&mut self, sql: &str) -> usize {
        let indice = self.consultas.len();
        let marca = format!("__WYD_RES_{indice}");
        self.sql.push_str(&format!(
            "\\echo {marca}_INICIO\n{sql};\n\\echo {marca}_FIM\n"
        ));
        self.consultas.push(marca);
        indice
    }

    fn executar(mut self) -> Vec<String> {
        self.sql.push_str("ROLLBACK;\n");
        let (sucesso, texto) = comum::psql(&self.sql);
        assert!(
            sucesso,
            "roteiro SQL falhou depois de {}; veio:\n{texto}",
            self.ultima_migracao
        );
        self.consultas
            .iter()
            .map(|marca| {
                let inicio = format!("{marca}_INICIO");
                let fim = format!("{marca}_FIM");
                let (_, resto) = texto
                    .split_once(&inicio)
                    .unwrap_or_else(|| panic!("marcador `{inicio}` ausente; veio:\n{texto}"));
                let (valor, _) = resto
                    .split_once(&fim)
                    .unwrap_or_else(|| panic!("marcador `{fim}` ausente; veio:\n{texto}"));
                valor.trim().to_string()
            })
            .collect()
    }
}

#[test]
fn todo_arquivo_da_serie_tem_up_e_down_nao_vazios() {
    let arquivos = serie();
    assert!(!arquivos.is_empty(), "nenhum arquivo em `migrations/`");
    for arquivo in &arquivos {
        assert!(
            !arquivo.up.trim().is_empty(),
            "{} tem `up` vazio",
            arquivo.nome
        );
        assert!(
            !arquivo.down.trim().is_empty(),
            "{} tem `down` vazio",
            arquivo.nome
        );
    }
    let mut versoes: Vec<u32> = arquivos.iter().map(|arquivo| arquivo.versao).collect();
    versoes.sort_unstable();
    versoes.dedup();
    assert_eq!(
        versoes.len(),
        arquivos.len(),
        "duas migrations compartilham a mesma versão"
    );
}

/// Mede a forma do nome: `_` no slug funciona, hífen no slug não (`serie-e-regras.md` §9.1).
///
/// O separador `-` é aceito, mas o que vem depois dele é validado como `Slug` (`[a-z0-9_]`); por
/// isso `0001-bootstrap` passa e `0002-ops-audit` não. A decisão entre renomear a série ou aceitar
/// `-` no `Slug` é do dono — este teste fixa o comportamento atual para a mudança ser notada.
#[test]
fn parser_aceita_underscore_e_recusa_hifen_no_slug() {
    const CORPO: &str = "-- migrate:up\nSELECT 1;\n-- migrate:down\nSELECT 1;\n";
    let com_underscore = parse("0035_novo_arquivo", CORPO).expect("slug com `_` deveria parsear");
    assert_eq!(com_underscore.slug.as_str(), "novo_arquivo");
    assert!(
        parse("0001-bootstrap", CORPO).is_ok(),
        "slug de uma palavra deveria parsear"
    );
    assert!(
        matches!(
            parse("0035-novo-arquivo", CORPO),
            Err(FileError::BadSlug(_))
        ),
        "`Slug` recusa `-`; se isto passar a `Ok`, a decisão de §9.1 mudou"
    );
}

#[test]
fn ciclo_up_down_up_em_pg17() {
    let arquivos = serie();
    let ordem: Vec<&Arquivo> = arquivos.iter().collect();
    let reverso: Vec<&Arquivo> = arquivos.iter().rev().collect();

    let mut tx = Transacao::nova();
    tx.aplicar(&reverso, false);
    let inicial = tx.consulta(&format!(
        "SELECT count(*) FROM pg_namespace WHERE nspname IN ({ESQUEMAS})"
    ));

    tx.aplicar(&ordem, true);
    let primeiro = tx.consulta(&INVENTARIO.replace("SCHEMAS", ESQUEMAS));

    // Dado real antes da reversão: prova que o `down` não depende de tabela vazia.
    tx.sql(
        r#"
INSERT INTO portal.person (email, password_hash)
    VALUES ('reversibilidade@test.local',
            '$argon2id$v=19$m=8,t=1,p=1$c2FsdGQ$Zml4dHVyZQ');
INSERT INTO content.game_system (slug, name) VALUES ('reversibilidade', 'Reversibilidade');
"#,
    );

    tx.aplicar(&reverso, false);
    let restantes = tx.consulta(&format!(
        "SELECT count(*) FROM pg_namespace WHERE nspname IN ({ESQUEMAS})"
    ));

    tx.aplicar(&ordem, true);
    let segundo = tx.consulta(&INVENTARIO.replace("SCHEMAS", ESQUEMAS));

    let valores = tx.executar();
    assert_eq!(
        valores[inicial], "0",
        "o `down` da série precisa partir do vazio dentro da transação"
    );
    assert!(
        valores[primeiro].lines().count() > 100,
        "inventário pequeno demais para ser a série: {}",
        valores[primeiro]
    );
    assert_eq!(
        valores[restantes], "0",
        "o `down` de 0001 tem de deixar os quatro schemas ausentes (§6, critério 8)"
    );
    assert_eq!(
        valores[segundo], valores[primeiro],
        "o segundo `up` tem de reproduzir o schema do primeiro"
    );
}

/// O `down` da `0043` com um Mortal e um Arch vivos na mesma conta e com o mesmo nome:
/// o vínculo `arch_of_id` é descartado, mas o registro do Arch não se perde; ele recebe
/// `deleted_at` para o índice antigo `ux_character_nome` voltar a ser único entre vivos.
#[test]
fn down_0043_soft_deleta_arch_vivo_que_colide_com_mortal() {
    let arquivos = serie();
    let ordem: Vec<&Arquivo> = arquivos.iter().collect();
    let reverso: Vec<&Arquivo> = arquivos.iter().rev().collect();

    let mut tx = Transacao::nova();
    tx.aplicar(&reverso, false);
    let inicial = tx.consulta(&format!(
        "SELECT count(*) FROM pg_namespace WHERE nspname IN ({ESQUEMAS})"
    ));

    tx.aplicar(&ordem, true);
    tx.sql(
        r#"
INSERT INTO content.content_version (id, version) VALUES (1, 43);
INSERT INTO portal.person (email, password_hash)
    VALUES ('down0043@test.local',
            '$argon2id$v=19$m=8,t=1,p=1$c2FsdGQ$Zml4dHVyZQ');
INSERT INTO game.account (person_id, slot, login, password_hash)
SELECT p.id, 1, 'down0043',
       '$argon2id$v=19$m=8,t=1,p=1$c2FsdGQ$Zml4dHVyZQ'
  FROM portal.person p WHERE p.email_fold = 'down0043@test.local';
INSERT INTO game.character
    (account_id, slot, name, tier, level, exp, coin, magic, learned_skill_mask, content_version)
SELECT a.id, 0, 'Compartilhado', 'mortal', 400, 4000000000, 1000000000, 0, 0, 1
  FROM game.account a JOIN portal.person p ON p.id = a.person_id
 WHERE p.email_fold = 'down0043@test.local';
INSERT INTO game.character
    (account_id, slot, name, tier, level, exp, coin, magic, learned_skill_mask,
     content_version, arch_of_id)
SELECT m.account_id, 1, m.name, 'arch', m.level, m.exp, m.coin, 0, 0, 1, m.id
  FROM game.character m
 WHERE m.name_fold = 'compartilhado' AND m.deleted_at IS NULL;
"#,
    );
    let vivos = tx.consulta(
        "SELECT count(*) FROM game.character WHERE deleted_at IS NULL AND name_fold = 'compartilhado'",
    );
    let contas = tx.consulta(
        "SELECT count(DISTINCT account_id) FROM game.character WHERE deleted_at IS NULL AND name_fold = 'compartilhado'",
    );

    let m43 = arquivos
        .iter()
        .find(|arquivo| arquivo.versao == 43)
        .expect("migration 0043");
    tx.aplicar(&[m43], false);

    let total = tx.consulta("SELECT count(*) FROM game.character");
    let vivos_depois =
        tx.consulta("SELECT slot || ':' || tier FROM game.character WHERE deleted_at IS NULL");
    let arch = tx.consulta(
        "SELECT slot || ':' || tier || ':' || (deleted_at IS NOT NULL)::text || ':' || name FROM game.character WHERE tier = 'arch'",
    );
    let coluna_arch = tx.consulta(
        "SELECT count(*) FROM information_schema.columns WHERE table_schema = 'game' AND table_name = 'character' AND column_name = 'arch_of_id'",
    );
    let indices = tx.consulta(
        "SELECT to_regclass('game.ux_character_nome') IS NOT NULL AND to_regclass('game.ux_character_nome_arch') IS NULL",
    );
    let gatilhos = tx.consulta(
        "SELECT count(*) FROM pg_trigger WHERE tgname IN ('trg_character_arch_vinculo', 'trg_character_arch_flag')",
    );
    let funcoes = tx.consulta(
        "SELECT count(*) FROM pg_proc p JOIN pg_namespace n ON n.oid = p.pronamespace WHERE n.nspname = 'game' AND p.proname IN ('fn_character_arch_vinculo', 'fn_character_arch_flag')",
    );
    let coluna_flag = tx.consulta(
        "SELECT count(*) FROM information_schema.columns WHERE table_schema = 'game' AND table_name = 'character' AND column_name = 'tem_arch_vivo'",
    );

    let restantes: Vec<&Arquivo> = arquivos.iter().rev().filter(|a| a.versao != 43).collect();
    tx.aplicar(&restantes, false);
    let fim = tx.consulta(&format!(
        "SELECT count(*) FROM pg_namespace WHERE nspname IN ({ESQUEMAS})"
    ));

    let valores = tx.executar();
    assert_eq!(
        valores[inicial], "0",
        "o `down` da série precisa partir do vazio dentro da transação"
    );
    assert_eq!(
        valores[vivos], "2",
        "o cenário precisa começar com Mortal e Arch vivos"
    );
    assert_eq!(
        valores[contas], "1",
        "o Mortal e o Arch vivos precisam estar na mesma conta"
    );
    assert_eq!(
        valores[total], "2",
        "o `down` não pode apagar o registro do Arch"
    );
    assert_eq!(
        valores[vivos_depois], "0:mortal",
        "só o Mortal pode continuar vivo"
    );
    assert_eq!(
        valores[arch], "1:arch:true:Compartilhado",
        "o Arch vira soft-delete e preserva nome e dados"
    );
    assert_eq!(
        valores[coluna_arch], "0",
        "o `down` precisa remover a coluna de vínculo"
    );
    assert_eq!(
        valores[indices], "t",
        "o `down` precisa restaurar o índice único antigo e remover o índice dos Arch"
    );
    assert_eq!(
        valores[gatilhos], "0",
        "o `down` precisa remover os gatilhos do vínculo Mortal/Arch"
    );
    assert_eq!(
        valores[funcoes], "0",
        "o `down` precisa remover as funções dos gatilhos do vínculo Mortal/Arch"
    );
    assert_eq!(
        valores[coluna_flag], "0",
        "o `down` precisa remover a coluna de reserva de nome"
    );
    assert_eq!(
        valores[fim], "0",
        "o `down` tem de deixar os quatro schemas ausentes"
    );
}
