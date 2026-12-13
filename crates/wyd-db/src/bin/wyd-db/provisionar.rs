//! Provisionamento `plan`/`apply`/`check` e formatação do relatório.

use std::str::FromStr;
use wyd_db::dsn::Dsn;
use wyd_db::provisionamento::adaptador::postgres::PgProvisionAdapter;
use wyd_db::provisionamento::{run, Command, Drift, DriftKind, ProvisionError, Report, Step};

use crate::cli::Opcoes;
use crate::USO;

const DSN_ENV: &str = "WYD_PROVISION_DSN";

pub(super) async fn provisionar(comando: &str, opcoes: &Opcoes) -> Result<u8, (String, u8)> {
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
pub(super) fn formatar_relatorio(comando: &str, relatorio: &Report) -> String {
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
pub(super) fn formatar_drifts(drifts: &[Drift]) -> String {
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

pub(super) fn codigo_do_relatorio(relatorio: &Report) -> u8 {
    match relatorio {
        Report::Planned(plano) => codigo_do_plano(plano.has_drift()),
        _ => 0,
    }
}

pub(super) fn codigo_do_plano(tem_drift: bool) -> u8 {
    if tem_drift {
        4
    } else {
        0
    }
}
