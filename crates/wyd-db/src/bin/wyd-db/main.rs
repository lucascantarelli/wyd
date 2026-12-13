//! CLI do `wyd-db`: subcomandos de `provision`.
//!
//! Contrato em `planejamento-0.1.0/wyd-db/src/provision/spec.md` §5 e §6:
//! `gerar` devolve o texto e, com `--check`, compara com `db/roles.sql`
//! (código 3 na divergência); `plan`/`apply`/`check` leem `WYD_PROVISION_DSN`,
//! devolvem 4 no drift e 2 em configuração/conexão.
//!
//! A leitura de argumentos fica em `cli`; o provisionamento e a formatação do
//! relatório, em `provisionar`. `hash-senha` gera o hash argon2id que o seed do
//! staff recebe do ambiente, sem senha nem hash versionados.

mod cli;
mod provisionar;

use std::process::ExitCode;

use cli::{interpretar, migrar, renderizar};
use provisionar::provisionar;

const USO: &str = "\
uso:
  wyd-db provision render [--check] [--file <caminho>]
  wyd-db provision plan|apply|check
  wyd-db migrate up|down
  wyd-db hash-senha <senha>

  render        imprime o conteúdo de db/roles.sql
  --check       compara com --file (padrão: db/roles.sql); divergência sai 3
  plan|apply|check  exigem WYD_PROVISION_DSN; drift sai 4
  migrate up|down  exigem WYD_MIGRATE_DSN e WYD_MIGRATIONS_DIR
  hash-senha    imprime o hash argon2id da senha (para o seed do staff)";

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args).await {
        Ok(codigo) => ExitCode::from(codigo),
        Err((mensagem, codigo)) => {
            eprintln!("{mensagem}");
            ExitCode::from(codigo)
        }
    }
}

fn hash_de_senha(senha: &str) -> Result<String, (String, u8)> {
    use argon2::password_hash::PasswordHasher;

    argon2::Argon2::default()
        .hash_password(senha.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|erro| (format!("hash-senha: {erro}"), 2))
}

fn imprimir_hash(senha: &str) -> Result<u8, (String, u8)> {
    println!("{}", hash_de_senha(senha)?);
    Ok(0)
}

async fn executar(args: &[String]) -> Result<u8, (String, u8)> {
    if args.len() == 1 && matches!(args[0].as_str(), "help" | "--help" | "-h") {
        println!("{USO}");
        return Ok(0);
    }
    if args.first().map(String::as_str) == Some("hash-senha") {
        return match args {
            [_, senha] => imprimir_hash(senha),
            _ => Err((format!("uso: wyd-db hash-senha <senha>\n{USO}"), 2)),
        };
    }
    if args.first().map(String::as_str) == Some("migrate") {
        return migrar(&args[1..]).await;
    }
    let (comando, opcoes) = interpretar(args)?;
    match comando.as_str() {
        "render" => renderizar(&opcoes),
        "plan" | "apply" | "check" => provisionar(&comando, &opcoes).await,
        outro => Err((format!("subcomando desconhecido: {outro}\n{USO}"), 2)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::path::Path;
    use wyd_db::provisionamento::{gerar, Plano};

    use cli::comparar;
    use provisionar::{codigo_do_relatorio, formatar_drifts, formatar_relatorio};

    fn args(valores: &[&str]) -> Vec<String> {
        valores.iter().map(|valor| (*valor).to_owned()).collect()
    }

    #[test]
    fn hash_senha_devolve_argon2id_que_confere() {
        use argon2::password_hash::{phc::PasswordHash, PasswordVerifier};

        let saida = hash_de_senha("senha-de-teste").expect("hash");
        let hash = PasswordHash::new(saida.trim()).expect("PHC");
        assert!(saida.starts_with("$argon2id$"), "{saida}");
        assert!(argon2::Argon2::default()
            .verify_password(b"senha-de-teste", &hash)
            .is_ok());
    }

    #[test]
    fn interpreta_render_com_check_e_arquivo() {
        let (comando, opcoes) = interpretar(&args(&[
            "provision",
            "render",
            "--check",
            "--file",
            "saida.sql",
        ]))
        .expect("parse");
        assert_eq!(comando, "render");
        assert!(opcoes.check);
        assert_eq!(opcoes.arquivo.as_deref(), Some(Path::new("saida.sql")));
    }

    #[test]
    fn recusa_comando_ou_opcao_invalida() {
        assert!(interpretar(&args(&["migrate", "status"])).is_err());
        assert!(interpretar(&args(&["provision"])).is_err());
        assert!(interpretar(&args(&["provision", "render", "--file"])).is_err());
    }

    #[test]
    fn render_igual_ao_arquivo_sai_0() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = dir.path().join("roles.sql");
        std::fs::write(&caminho, gerar()).expect("golden");
        assert_eq!(comparar(&gerar(), &caminho).expect("comparação"), 0);
    }

    #[test]
    fn render_divergente_sai_3() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = dir.path().join("roles.sql");
        let mut arquivo = std::fs::File::create(&caminho).expect("arquivo");
        arquivo.write_all(b"outro texto\n").expect("escrita");
        assert_eq!(comparar(&gerar(), &caminho).expect("comparação"), 3);
    }

    #[test]
    fn arquivo_ausente_sai_2() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = dir.path().join("nao-existe.sql");
        assert_eq!(comparar(&gerar(), &caminho).expect_err("erro").1, 2);
    }

    #[test]
    fn drift_sai_4_e_plano_limpo_sai_0() {
        assert_eq!(provisionar::codigo_do_plano(true), 4);
        assert_eq!(provisionar::codigo_do_plano(false), 0);
    }

    #[test]
    fn relatorios_do_provisionamento_sao_distintos_e_sem_segredo() {
        use wyd_db::provisionamento::{Desvio, Etapa};

        let gerar = formatar_relatorio(
            "render",
            &wyd_db::provisionamento::Relatorio::Renderizado(
                "CREATE ROLE wyd_owner NOLOGIN;\n".to_owned(),
            ),
        );
        let plan = formatar_relatorio(
            "plan",
            &wyd_db::provisionamento::Relatorio::Planejado(Plano::new(
                vec![Etapa::CreateRole {
                    name: "wyd_game",
                    login: true,
                }],
                Vec::new(),
            )),
        );
        let check = formatar_relatorio(
            "check",
            &wyd_db::provisionamento::Relatorio::Planejado(Plano::new(
                Vec::new(),
                vec![Desvio::login("wyd_game", true, false)],
            )),
        );
        let apply = formatar_relatorio(
            "apply",
            &wyd_db::provisionamento::Relatorio::Aplicado { steps: 2 },
        );

        let saidas = [&gerar, &plan, &check, &apply];
        for (indice, saida) in saidas.iter().enumerate() {
            assert!(!saida.contains("CREATE ROLE"), "script vazou: {saida}");
            assert!(!saida.contains("postgres://"), "DSN vazou: {saida}");
            assert!(!saida.contains("senha"), "senha vazou: {saida}");
            for (outro, comparada) in saidas.iter().enumerate() {
                if indice != outro {
                    assert_ne!(saida, comparada, "saídas {indice} e {outro} iguais");
                }
            }
        }
        assert!(check.contains("wyd_game"), "{check}");
        assert!(check.contains("esperado true"), "{check}");
        assert!(check.contains("encontrado false"), "{check}");
        assert!(plan.contains("criar wyd_game"), "{plan}");
        let drifts = formatar_drifts(&[Desvio::login("wyd_game", true, false)]);
        assert_eq!(
            drifts,
            "drift: wyd_game login esperado true, encontrado false"
        );
        assert!(!drifts.contains("CREATE ROLE"), "{drifts}");
        assert_eq!(
            codigo_do_relatorio(&wyd_db::provisionamento::Relatorio::Planejado(Plano::new(
                Vec::new(),
                vec![Desvio::login("wyd_game", true, false)]
            ))),
            4
        );
    }
}
