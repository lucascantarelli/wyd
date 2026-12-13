//! Casos de log: evento por arquivo, resumo e ausência de segredo.

use super::*;
use crate::migracao::aplicacao::eventos::Resumo;

#[derive(Default)]
struct EventosTeste {
    arquivos: Vec<(Versao, String, std::time::Duration)>,
    erros: Vec<(Versao, String)>,
    resumos: Vec<Resumo>,
}

struct LogDeTeste {
    eventos: std::sync::Mutex<EventosTeste>,
}

impl LogDeTeste {
    fn new() -> Self {
        Self {
            eventos: std::sync::Mutex::new(EventosTeste::default()),
        }
    }
}

impl Eventos for LogDeTeste {
    fn arquivo(&self, versao: Versao, slug: &Slug, elapsed: std::time::Duration) {
        self.eventos.lock().expect("log").arquivos.push((
            versao,
            slug.as_str().to_owned(),
            elapsed,
        ));
    }

    fn erro(&self, versao: Versao, slug: &Slug) {
        self.eventos
            .lock()
            .expect("log")
            .erros
            .push((versao, slug.as_str().to_owned()));
    }

    fn resumo(&self, resumo: &Resumo) {
        self.eventos.lock().expect("log").resumos.push(*resumo);
    }
}

#[tokio::test]
async fn log_emite_um_evento_por_arquivo_e_um_resumo_final() {
    let backend = FakeBackend::new();
    let source = StaticSource {
        files: vec![arquivo(1, "um"), arquivo(2, "dois")],
    };
    let log = LogDeTeste::new();
    let report = run_com(Comando::Aplicar { dry_run: false }, &backend, &source, &log)
        .await
        .expect("apply");
    let eventos = log.eventos.lock().expect("log");
    assert_eq!(eventos.arquivos.len(), 2, "um evento por arquivo");
    assert_eq!(eventos.arquivos[0].0.get(), 1);
    assert_eq!(eventos.arquivos[0].1, "um");
    assert_eq!(eventos.arquivos[1].0.get(), 2);
    assert_eq!(eventos.arquivos[1].1, "dois");
    assert!(eventos.erros.is_empty());
    assert_eq!(eventos.resumos.len(), 1, "um resumo final");
    let resumo = eventos.resumos[0];
    assert_eq!(resumo.applied, report.applied.len());
    assert_eq!(resumo.drifts.total, 0);
    assert!(resumo.lock_wait.is_some(), "apply toma o lock");
    let evento = format!("{resumo:?}");
    assert!(!evento.contains("SELECT"), "sem SQL");
    assert!(!evento.contains("postgres://"), "sem DSN");
    assert!(!evento.contains("segredo"), "sem senha");
}

#[tokio::test]
async fn status_e_apply_calculam_o_mesmo_drift() {
    let backend = FakeBackend::new();
    let mut alterada = aplicada(1, "um");
    alterada.checksum = SomaVerificacao::of(b"outro");
    backend.estado().await.applied = vec![alterada];
    let source = StaticSource {
        files: vec![arquivo(1, "um")],
    };
    let status = executar(Comando::Situacao { check: false }, &backend, &source)
        .await
        .expect("status");
    let erro = executar(Comando::Aplicar { dry_run: false }, &backend, &source)
        .await
        .expect_err("apply");
    let ErroMigracao::Desvio(findings) = erro else {
        panic!("esperava Desvio");
    };
    assert_eq!(status.findings, findings, "mesmo cálculo nos dois comandos");
    assert_eq!(status.drift_counts().total, findings.len());
}

#[tokio::test]
async fn log_de_erro_usa_o_mesmo_identificador_do_display() {
    let backend = FakeBackend::new();
    backend.estado().await.fail_on_run = Some(2);
    let source = StaticSource {
        files: vec![arquivo(1, "um"), arquivo(2, "dois")],
    };
    let log = LogDeTeste::new();
    let erro = run_com(Comando::Aplicar { dry_run: false }, &backend, &source, &log)
        .await
        .expect_err("falha");
    let eventos = log.eventos.lock().expect("log");
    assert_eq!(eventos.erros.len(), 1);
    assert_eq!(eventos.erros[0].0.get(), 2);
    assert_eq!(eventos.erros[0].1, "dois");
    assert!(eventos.resumos.is_empty(), "falha não emite resumo");
    let texto = erro.to_string();
    assert!(
        texto.contains(&format!("{}_dois", eventos.erros[0].0)),
        "{texto}"
    );
    assert!(!texto.contains("SELECT 2"), "sem SQL: {texto}");
}

#[tokio::test]
async fn status_nao_espera_lock_e_conta_drift_por_tipo() {
    let backend = FakeBackend::new();
    let mut alterada = aplicada(1, "um");
    alterada.checksum = SomaVerificacao::of(b"outro");
    backend.estado().await.applied = vec![alterada, aplicada(2, "antigo")];
    let source = StaticSource {
        files: vec![arquivo(1, "um"), arquivo(2, "dois")],
    };
    let log = LogDeTeste::new();
    let report = run_com(Comando::Situacao { check: false }, &backend, &source, &log)
        .await
        .expect("status");
    let counts = report.drift_counts();
    assert_eq!(counts.checksum, 1);
    assert_eq!(counts.slug, 1);
    assert_eq!(counts.missing_file, 0);
    assert_eq!(counts.total, 2);
    assert_eq!(report.lock_wait, None);
    let eventos = log.eventos.lock().expect("log");
    assert_eq!(eventos.resumos.len(), 1);
    assert_eq!(eventos.resumos[0].drifts.total, 2);
    assert!(eventos.resumos[0].lock_wait.is_none());
    assert!(
        !format!("{:?}", eventos.resumos[0]).contains("dois"),
        "resumo não lista arquivos"
    );
}
