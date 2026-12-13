//! Leitura de argumentos, `gerar` e `migrate` do binário.

use std::path::{Path, PathBuf};
use std::str::FromStr;
use wyd_db::dsn::Dsn;
use wyd_db::migracao::adaptador::fonte_arquivo::FonteArquivo;
use wyd_db::migracao::adaptador::postgres::AdaptadorPostgres;
use wyd_db::migracao::configuracao::ConfiguracaoMigracao;

use crate::USO;

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Opcoes {
    pub(super) check: bool,
    pub(super) arquivo: Option<PathBuf>,
    pub(super) livres: Vec<String>,
}

pub(super) fn interpretar(args: &[String]) -> Result<(String, Opcoes), (String, u8)> {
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

pub(super) fn renderizar(opcoes: &Opcoes) -> Result<u8, (String, u8)> {
    if !opcoes.livres.is_empty() {
        return Err((
            format!("argumento inesperado: {}\n{USO}", opcoes.livres[0]),
            2,
        ));
    }
    let texto = wyd_db::provisionamento::gerar();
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

pub(super) fn comparar(texto: &str, caminho: &Path) -> Result<u8, (String, u8)> {
    match std::fs::read_to_string(caminho) {
        Ok(atual) if atual == texto => Ok(0),
        Ok(_) => {
            eprintln!(
                "{} diverge de gerar(); rode sem --check para renderizar",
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
pub(super) async fn migrar(args: &[String]) -> Result<u8, (String, u8)> {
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
    let mut config = ConfiguracaoMigracao::new(dsn, PathBuf::from(dir));
    if std::env::var("WYD_MIGRATE_ALLOW_SUPERUSER").as_deref() == Ok("1") {
        config = config.with_allow_superuser(true);
    }
    let adapter = AdaptadorPostgres::from_config(&config)
        .await
        .map_err(|erro| (format!("conexão: {erro}"), 2))?;
    let fonte = FonteArquivo::new(config.dir().to_path_buf());
    let comando = if acao == "up" {
        wyd_db::migracao::Comando::Aplicar { dry_run: false }
    } else {
        wyd_db::migracao::Comando::Reverter {
            to: wyd_db::migracao::Alvo::Vazia,
        }
    };
    let resultado = wyd_db::migracao::executar(comando, &adapter, &fonte).await;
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
