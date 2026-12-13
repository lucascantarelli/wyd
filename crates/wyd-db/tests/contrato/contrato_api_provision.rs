//! Alvo `contrato_api_provision` — congela a fachada pública de `provision`.
//!
//! Escopo (`WYDDB-003`): `Comando`, `Relatorio` e `executar<B>`, mais as regras de
//! `gerar` (texto puro), `plan`/`check` (sem `Aplicador`) e `apply` (um script).
//! O adapter PostgreSQL, o golden e o CLI ficam fora desta issue.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use wyd_db::provisionamento::dominio::observado::PapelObservado;
use wyd_db::provisionamento::porta::{Aplicador, Catalogo, ErroAplicador, ErroCatalogo};
use wyd_db::provisionamento::{executar, gerar, Comando, Relatorio};

#[derive(Default)]
struct Fake {
    catalog_calls: AtomicUsize,
    script_calls: AtomicUsize,
    script: Mutex<Option<String>>,
}

impl Catalogo for Fake {
    async fn observed(&self) -> Result<Vec<PapelObservado>, ErroCatalogo> {
        self.catalog_calls.fetch_add(1, Ordering::SeqCst);
        Ok(Vec::new())
    }
}

impl Aplicador for Fake {
    async fn apply(&self, sql: &str) -> Result<(), ErroAplicador> {
        self.script_calls.fetch_add(1, Ordering::SeqCst);
        *self.script.lock().expect("mutex") = Some(sql.to_owned());
        Ok(())
    }
}

impl Fake {
    fn catalog_calls(&self) -> usize {
        self.catalog_calls.load(Ordering::SeqCst)
    }

    fn script_calls(&self) -> usize {
        self.script_calls.load(Ordering::SeqCst)
    }

    fn sent_script(&self) -> Option<String> {
        self.script.lock().expect("mutex").clone()
    }
}

#[tokio::test]
async fn render_devolve_texto_sem_tocar_o_backend() {
    let fake = Fake::default();
    let report = executar(Comando::Gerar, &fake).await.expect("gerar");

    let Relatorio::Renderizado(sql) = report else {
        panic!("Render devolveu outra variante de Relatorio");
    };
    assert!(sql.starts_with("-- db/roles.sql"));
    assert!(sql.contains("CREATE ROLE wyd_owner NOLOGIN;"));
    assert!(sql.contains("CREATE ROLE wyd_migrator LOGIN;"));
    assert!(sql.contains("GRANT wyd_owner TO wyd_migrator;"));
    assert!(sql.contains("REVOKE CREATE ON SCHEMA public FROM PUBLIC;"));
    assert!(!sql.contains("PASSWORD"));
    assert!(!sql.contains('\r'));
    assert_eq!(sql, gerar());
    assert_eq!(fake.catalog_calls(), 0);
    assert_eq!(fake.script_calls(), 0);
}

#[tokio::test]
async fn plan_e_check_leem_o_catalogo_e_nunca_o_script() {
    let fake = Fake::default();

    let report = executar(Comando::Plano, &fake).await.expect("plan");
    let Relatorio::Planejado(plano) = report else {
        panic!("Plano devolveu outra variante de Relatorio");
    };
    assert_eq!(plano.steps.len(), 7);
    assert!(plano.drifts.is_empty());

    let report = executar(Comando::Conferir, &fake).await.expect("check");
    assert!(matches!(report, Relatorio::Planejado(_)));

    assert_eq!(fake.catalog_calls(), 2);
    assert_eq!(fake.script_calls(), 0);
}

#[tokio::test]
async fn apply_entrega_o_texto_de_render_uma_vez() {
    let fake = Fake::default();
    let report = executar(Comando::Aplicar, &fake).await.expect("apply");

    assert!(matches!(report, Relatorio::Aplicado { steps: 7 }));
    assert_eq!(fake.catalog_calls(), 1);
    assert_eq!(fake.script_calls(), 1);
    assert_eq!(fake.sent_script().as_deref(), Some(gerar().as_str()));
}
