//! Alvo `contrato_api_migrate` — congela a fachada pública de `migrate`.
//!
//! Escopo (`WYDDB-002`): `Comando`, `Alvo`, `Relatorio` e `executar`. O contrato é de
//! compilação, não de execução: remover ou renomear variante/campo público
//! quebra este alvo; `#[non_exhaustive]` permite acrescentar sem quebrar. Nada
//! aqui abre conexão nem executa `executar`.

use std::time::Duration;
use wyd_db::migracao::erro::ErroMigracao;
use wyd_db::migracao::porta::{
    ArquivoCarregado, ErroFonte, ErroHistorico, ErroSql, ErroTrava, EstadoServidor,
    ExecutorMigracao, Fonte, Historico, TransacaoMigracao, Trava,
};
use wyd_db::migracao::serie::aplicada::MigracaoAplicada;
use wyd_db::migracao::serie::arquivo::MigracaoArquivo;
use wyd_db::migracao::serie::plano::Desvio;
use wyd_db::migracao::serie::soma_verificacao::SomaVerificacao;
use wyd_db::migracao::serie::sql::Sql;
use wyd_db::migracao::serie::versao::Versao;
use wyd_db::migracao::{executar, Alvo, Comando, Relatorio};

/// Congela as variantes de `Comando`, as duas formas de `Alvo` e os tipos dos
/// campos que carregam: `check`/`dry_run` são `bool` e `to` não tem `force`.
fn congelar_command(command: Comando) {
    match command {
        Comando::Situacao { check } => {
            let _: bool = check;
        }
        Comando::Aplicar { dry_run } => {
            let _: bool = dry_run;
        }
        Comando::Reverter { to } => match to {
            Alvo::Vazia => {}
            Alvo::Versao(version) => {
                let _: Versao = version;
            }
            _ => panic!("Alvo ganhou variante sem atualizar o contrato"),
        },
        _ => panic!("Comando ganhou variante sem atualizar o contrato"),
    }
}

/// Compila `executar` e o retorno `Result<Relatorio, ErroMigracao>`. Não é pollada,
/// então nenhuma porta é chamada.
async fn chamar_run() -> Result<Relatorio, ErroMigracao> {
    executar(
        Comando::Situacao { check: false },
        &FakeBackend,
        &FakeSource,
    )
    .await
}

struct FakeBackend;

impl Historico for FakeBackend {
    async fn applied(&self) -> Result<Vec<MigracaoAplicada>, ErroHistorico> {
        Ok(Vec::new())
    }
}

impl ExecutorMigracao for FakeBackend {
    type Txn = FakeTxn;

    async fn prepare(&self) -> Result<(), ErroHistorico> {
        Ok(())
    }

    async fn begin(&self) -> Result<Self::Txn, ErroSql> {
        Ok(FakeTxn)
    }

    async fn server_info(&self) -> Result<EstadoServidor, ErroSql> {
        Err(ErroSql::Server {
            sqlstate: None,
            message: "fake de contrato".to_owned(),
        })
    }

    fn allows_superuser(&self) -> bool {
        false
    }
}

impl Trava for FakeBackend {
    async fn acquire(&self, _timeout: Duration) -> Result<(), ErroTrava> {
        Ok(())
    }
}

struct FakeTxn;

impl TransacaoMigracao for FakeTxn {
    async fn executar(&mut self, _sql: &Sql) -> Result<(), ErroSql> {
        Ok(())
    }

    async fn record(
        &mut self,
        _migration: &MigracaoArquivo,
        _checksum: SomaVerificacao,
    ) -> Result<(), ErroSql> {
        Ok(())
    }

    async fn forget(&mut self, _version: Versao) -> Result<(), ErroSql> {
        Ok(())
    }

    async fn commit(self) -> Result<(), ErroSql> {
        Ok(())
    }
}

struct FakeSource;

impl Fonte for FakeSource {
    async fn load(&self) -> Result<Vec<ArquivoCarregado>, ErroFonte> {
        Ok(Vec::new())
    }
}

#[test]
fn contrato_publico_de_migrate_compila() {
    congelar_command(Comando::Situacao { check: false });
    congelar_command(Comando::Aplicar { dry_run: true });
    congelar_command(Comando::Reverter { to: Alvo::Vazia });
    congelar_command(Comando::Reverter {
        to: Alvo::Versao(Versao::new(1).expect("versão 1")),
    });

    // `Relatorio` é `#[non_exhaustive]` sem construtor público: os campos e seus
    // tipos são congelados por acesso, num item anônimo que não gera código.
    const _: fn(&Relatorio) = |report| {
        let _: &Vec<Versao> = &report.applied;
        let _: &usize = &report.skipped;
        let _: &usize = &report.pending;
        let _: &Vec<Desvio> = &report.findings;
    };

    // Constrói o future de `chamar_run` sem pollá-lo; `executar` não é executado.
    let _pendente = chamar_run();
}
