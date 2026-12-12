//! CLI do `wyd-db`: subcomandos de `provision`.
//!
//! Contrato em `planejamento-0.1.0/wyd-db/src/provision/spec.md` §5 e §6:
//! `render` devolve o texto e, com `--check`, compara com `db/roles.sql`
//! (código 3 na divergência); `plan`/`apply`/`check` leem `WYD_PROVISION_DSN`,
//! devolvem 4 no drift e 2 em configuração/conexão.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::str::FromStr;
use wyd_db::dsn::Dsn;
use wyd_db::migracao::adaptador::fonte_arquivo::FsSource;
use wyd_db::migracao::adaptador::postgres::PgAdapter;
use wyd_db::migracao::configuracao::MigrateConfig;
use wyd_db::provisionamento::adaptador::postgres::PgProvisionAdapter;
use wyd_db::provisionamento::{
    render, run, Command, Drift, DriftKind, ProvisionError, Report, Step,
};

const USO: &str = "\
uso:
  wyd-db provision render [--check] [--file <caminho>]
  wyd-db provision plan|apply|check
  wyd-db migrate up|down

  render        imprime o conteúdo de db/roles.sql
  --check       compara com --file (padrão: db/roles.sql); divergência sai 3
  plan|apply|check  exigem WYD_PROVISION_DSN; drift sai 4
  migrate up|down  exigem WYD_MIGRATE_DSN e WYD_MIGRATIONS_DIR";

const DSN_ENV: &str = "WYD_PROVISION_DSN";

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

async fn executar(args: &[String]) -> Result<u8, (String, u8)> {
    if args.len() == 1 && matches!(args[0].as_str(), "help" | "--help" | "-h") {
        println!("{USO}");
        return Ok(0);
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

#[derive(Debug, Default, PartialEq, Eq)]
struct Opcoes {
    check: bool,
    arquivo: Option<PathBuf>,
    livres: Vec<String>,
}

fn interpretar(args: &[String]) -> Result<(String, Opcoes), (String, u8)> {
    let Some((primeiro, resto)) = args.split_first() else {
        return Err((USO.to_owned(), 2));
    };
    if primeiro != "provision" {
        return Err((format!("comando desconhecido: {primeiro}\n{USO}"), 2));
    }
    let Some((comando, opcoes)) = resto.split_first() else {
        return Err((USO.to_owned(), 2));
    };

    let mut lidas = Opcoes::default();
    let mut indice = 0;
    while indice < opcoes.len() {
        match opcoes[indice].as_str() {
            "--check" => lidas.check = true,
            "--file" => {
                indice += 1;
                let Some(caminho) = opcoes.get(indice) else {
                    return Err((format!("--file exige um caminho\n{USO}"), 2));
                };
                lidas.arquivo = Some(PathBuf::from(caminho));
            }
            outro => lidas.livres.push(outro.to_owned()),
        }
        indice += 1;
    }
    Ok((comando.clone(), lidas))
}

fn renderizar(opcoes: &Opcoes) -> Result<u8, (String, u8)> {
    if !opcoes.livres.is_empty() {
        return Err((
            format!("argumento inesperado: {}\n{USO}", opcoes.livres[0]),
            2,
        ));
    }
    let texto = render();
    if !opcoes.check {
        print!("{texto}");
        return Ok(0);
    }
    let caminho = opcoes
        .arquivo
        .clone()
        .unwrap_or_else(|| PathBuf::from("db/roles.sql"));
    comparar(&texto, &caminho)
}

fn comparar(texto: &str, caminho: &Path) -> Result<u8, (String, u8)> {
    match std::fs::read_to_string(caminho) {
        Ok(atual) if atual == texto => Ok(0),
        Ok(_) => {
            eprintln!(
                "{} diverge de render(); rode sem --check para gerar",
                caminho.display()
            );
            Ok(3)
        }
        Err(erro) => Err((format!("não leu {}: {erro}", caminho.display()), 2)),
    }
}

/// Aplica ou reverte a série com o runner real (ledger + advisory lock).
///
/// `WYD_MIGRATE_ALLOW_SUPERUSER=1` é o opt-out explícito do preflight de papel, usado só
/// no bootstrap de dev, em que a DSN é o superusuário do container descartável.
async fn migrar(args: &[String]) -> Result<u8, (String, u8)> {
    let acao = match args {
        [acao] if acao == "up" || acao == "down" => acao.as_str(),
        _ => return Err((format!("uso: wyd-db migrate up|down\n{USO}"), 2)),
    };
    let cru = std::env::var("WYD_MIGRATE_DSN").map_err(|_| {
        (
            "variável de ambiente ausente: WYD_MIGRATE_DSN".to_owned(),
            2,
        )
    })?;
    let dsn = Dsn::from_str(&cru).map_err(|erro| (format!("DSN inválida: {erro}"), 2))?;
    let dir = std::env::var("WYD_MIGRATIONS_DIR").unwrap_or_else(|_| "migrations".to_owned());
    let mut config = MigrateConfig::new(dsn, PathBuf::from(dir));
    if std::env::var("WYD_MIGRATE_ALLOW_SUPERUSER").as_deref() == Ok("1") {
        config = config.with_allow_superuser(true);
    }
    let adapter = PgAdapter::from_config(&config)
        .await
        .map_err(|erro| (format!("conexão: {erro}"), 2))?;
    let fonte = FsSource::new(config.dir().to_path_buf());
    let comando = if acao == "up" {
        wyd_db::migracao::Command::Apply { dry_run: false }
    } else {
        wyd_db::migracao::Command::Down {
            to: wyd_db::migracao::DownTo::Empty,
        }
    };
    let resultado = wyd_db::migracao::run(comando, &adapter, &fonte).await;
    adapter.close().await;
    match resultado {
        Ok(relatorio) => {
            println!(
                "migrate: {} aplicada(s), {} pulada(s), {} pendente(s)",
                relatorio.applied.len(),
                relatorio.skipped,
                relatorio.pending
            );
            Ok(0)
        }
        Err(erro) => Err((format!("migrate: {erro}"), 2)),
    }
}

async fn provisionar(comando: &str, opcoes: &Opcoes) -> Result<u8, (String, u8)> {
    if opcoes.check || opcoes.arquivo.is_some() || !opcoes.livres.is_empty() {
        return Err((format!("{comando} não aceita opções\n{USO}"), 2));
    }
    let cru = std::env::var(DSN_ENV)
        .map_err(|_| (format!("variável de ambiente ausente: {DSN_ENV}"), 2))?;
    let dsn = Dsn::from_str(&cru).map_err(|erro| (format!("DSN inválida: {erro}"), 2))?;
    let adapter = PgProvisionAdapter::from_dsn(&dsn)
        .await
        .map_err(|erro| (format!("{erro}"), 2))?;

    let escolhido = match comando {
        "plan" => Command::Plan,
        "apply" => Command::Apply,
        _ => Command::Check,
    };
    let resultado = run(escolhido, &adapter).await;
    let codigo = match resultado {
        Ok(relatorio) => {
            println!("{}", formatar_relatorio(comando, &relatorio));
            codigo_do_relatorio(&relatorio)
        }
        Err(erro @ ProvisionError::Drift(_)) => {
            if let ProvisionError::Drift(drifts) = &erro {
                println!("{}", formatar_drifts(drifts));
            }
            erro.exit_code()
        }
        Err(erro) => {
            eprintln!("{erro}");
            erro.exit_code()
        }
    };
    adapter.close().await;
    Ok(codigo)
}

/// Formata o relatório do provisionamento sem carregar DSN, senha ou o script.
///
/// `render` não imprime o texto: quem quiser o arquivo roda sem `--check` ou
/// usa `--file`; o relatório só confirma o que foi feito.
fn formatar_relatorio(comando: &str, relatorio: &Report) -> String {
    match relatorio {
        Report::Rendered(_) => format!("{comando}: texto de db/roles.sql gerado"),
        Report::Planned(plano) => {
            let mut linhas = vec![format!(
                "{comando}: {} passo(s), {} drift(s)",
                plano.steps.len(),
                plano.drifts.len()
            )];
            linhas.extend(plano.steps.iter().map(descrever_passo));
            linhas.extend(
                plano
                    .drifts
                    .iter()
                    .map(|drift| format!("drift: {}", descrever_drift(drift))),
            );
            linhas.join("\n")
        }
        Report::Applied { steps } => format!("{comando}: {steps} passo(s) aplicado(s)"),
        _ => format!("{comando}: sem alteração"),
    }
}

/// Lista os drifts por papel, sem o `Debug` do vetor e sem mascarar o tipo.
fn formatar_drifts(drifts: &[Drift]) -> String {
    let mut linhas: Vec<String> = drifts
        .iter()
        .map(|drift| format!("drift: {}", descrever_drift(drift)))
        .collect();
    if linhas.is_empty() {
        linhas.push("drift: nenhum".to_owned());
    }
    linhas.join("\n")
}

fn descrever_passo(passo: &Step) -> String {
    match passo {
        Step::CreateRole { name, login } => format!("criar {name} (login: {login})"),
        Step::GrantMembership { owner, member } => format!("conceder {owner} a {member}"),
        _ => "passo desconhecido".to_owned(),
    }
}

fn descrever_drift(drift: &Drift) -> String {
    match &drift.kind {
        DriftKind::Login { expected, found } => {
            format!(
                "{} login esperado {expected}, encontrado {found}",
                drift.role
            )
        }
        DriftKind::MissingMembership { owner } => {
            format!("{} sem membership de {owner}", drift.role)
        }
        _ => format!("{} divergente", drift.role),
    }
}

fn codigo_do_relatorio(relatorio: &Report) -> u8 {
    match relatorio {
        Report::Planned(plano) => codigo_do_plano(plano.has_drift()),
        _ => 0,
    }
}

fn codigo_do_plano(tem_drift: bool) -> u8 {
    if tem_drift {
        4
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use wyd_db::provisionamento::Plan;

    fn args(valores: &[&str]) -> Vec<String> {
        valores.iter().map(|valor| (*valor).to_owned()).collect()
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
        std::fs::write(&caminho, render()).expect("golden");
        assert_eq!(comparar(&render(), &caminho).expect("comparação"), 0);
    }

    #[test]
    fn render_divergente_sai_3() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = dir.path().join("roles.sql");
        let mut arquivo = std::fs::File::create(&caminho).expect("arquivo");
        arquivo.write_all(b"outro texto\n").expect("escrita");
        assert_eq!(comparar(&render(), &caminho).expect("comparação"), 3);
    }

    #[test]
    fn arquivo_ausente_sai_2() {
        let dir = tempfile::tempdir().expect("tempdir");
        let caminho = dir.path().join("nao-existe.sql");
        assert_eq!(comparar(&render(), &caminho).expect_err("erro").1, 2);
    }

    #[test]
    fn drift_sai_4_e_plano_limpo_sai_0() {
        assert_eq!(codigo_do_plano(true), 4);
        assert_eq!(codigo_do_plano(false), 0);
    }

    #[test]
    fn relatorios_do_provisionamento_sao_distintos_e_sem_segredo() {
        let render = formatar_relatorio(
            "render",
            &Report::Rendered("CREATE ROLE wyd_owner NOLOGIN;\n".to_owned()),
        );
        let plan = formatar_relatorio(
            "plan",
            &Report::Planned(Plan::new(
                vec![Step::CreateRole {
                    name: "wyd_game",
                    login: true,
                }],
                Vec::new(),
            )),
        );
        let check = formatar_relatorio(
            "check",
            &Report::Planned(Plan::new(
                Vec::new(),
                vec![Drift::login("wyd_game", true, false)],
            )),
        );
        let apply = formatar_relatorio("apply", &Report::Applied { steps: 2 });

        let saidas = [&render, &plan, &check, &apply];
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
        let drifts = formatar_drifts(&[Drift::login("wyd_game", true, false)]);
        assert_eq!(
            drifts,
            "drift: wyd_game login esperado true, encontrado false"
        );
        assert!(!drifts.contains("CREATE ROLE"), "{drifts}");
        assert_eq!(
            codigo_do_relatorio(&Report::Planned(Plan::new(
                Vec::new(),
                vec![Drift::login("wyd_game", true, false)]
            ))),
            4
        );
    }
}
