//! Casos de `status`, `apply` e `down`.

use super::*;
use crate::migracao::DownTo;

#[tokio::test]
async fn status_on_virgin_db_lists_all_pending_without_prepare() {
    let backend = FakeBackend::new();
    let source = StaticSource {
        files: vec![arquivo(1, "um"), arquivo(2, "dois")],
    };
    let report = run(Command::Status { check: false }, &backend, &source)
        .await
        .expect("status");
    assert_eq!(report.pending, 2);
    assert!(report.applied.is_empty());
    assert_eq!(backend.estado().await.prepared, 0);
}

#[tokio::test]
async fn apply_is_noop_when_up_to_date() {
    let backend = FakeBackend::new();
    backend.estado().await.applied = vec![aplicada(1, "um"), aplicada(2, "dois")];
    let source = StaticSource {
        files: vec![arquivo(1, "um"), arquivo(2, "dois")],
    };
    let report = run(Command::Apply { dry_run: false }, &backend, &source)
        .await
        .expect("apply");
    assert!(report.applied.is_empty());
    assert_eq!(report.skipped, 2);
    assert_eq!(report.pending, 0);
    assert_eq!(backend.estado().await.begins, 0);
    assert_eq!(backend.estado().await.prepared, 1);
}

#[tokio::test]
async fn dry_run_lists_plan_without_lock_or_prepare() {
    let backend = FakeBackend::new();
    let source = StaticSource {
        files: vec![arquivo(1, "um"), arquivo(2, "dois")],
    };
    let report = run(Command::Apply { dry_run: true }, &backend, &source)
        .await
        .expect("dry-run");
    assert_eq!(report.pending, 2);
    assert!(report.applied.is_empty());
    assert_eq!(backend.estado().await.locks, 0);
    assert_eq!(backend.estado().await.prepared, 0);
    assert!(backend.estado().await.applied.is_empty());
}

#[tokio::test]
async fn status_check_fails_with_drift_but_does_not_prepare() {
    let backend = FakeBackend::new();
    let mut alterada = aplicada(1, "um");
    alterada.checksum = Checksum::of(b"outro");
    backend.estado().await.applied = vec![alterada];
    let source = StaticSource {
        files: vec![arquivo(1, "um")],
    };
    let erro = run(Command::Status { check: true }, &backend, &source)
        .await
        .expect_err("check");
    assert!(matches!(erro, MigrateError::Drift(_)));
    assert_eq!(erro.exit_code(), 4);
    assert_eq!(backend.estado().await.prepared, 0);
}

#[tokio::test]
async fn apply_executes_only_pending_in_ascending_order() {
    let backend = FakeBackend::new();
    backend.estado().await.applied = vec![aplicada(1, "um")];
    let source = StaticSource {
        files: vec![arquivo(1, "um"), arquivo(2, "dois"), arquivo(3, "tres")],
    };
    let report = run(Command::Apply { dry_run: false }, &backend, &source)
        .await
        .expect("apply");
    assert_eq!(
        report.applied,
        vec![Version::new(2).expect("2"), Version::new(3).expect("3")]
    );
    assert_eq!(backend.estado().await.applied.len(), 3);
    assert_eq!(backend.estado().await.begins, 2);
}

#[tokio::test]
async fn drift_blocks_apply_before_any_begin() {
    let backend = FakeBackend::new();
    let mut alterada = aplicada(1, "um");
    alterada.checksum = Checksum::of(b"outro");
    backend.estado().await.applied = vec![alterada];
    let source = StaticSource {
        files: vec![arquivo(1, "um"), arquivo(2, "dois")],
    };
    let erro = run(Command::Apply { dry_run: false }, &backend, &source)
        .await
        .expect_err("drift");
    assert!(matches!(erro, MigrateError::Drift(_)));
    assert_eq!(erro.exit_code(), 4);
    assert_eq!(backend.estado().await.begins, 0);
    assert_eq!(backend.estado().await.prepared, 1);
}

#[tokio::test]
async fn down_reverse_order_and_empty() {
    let backend = FakeBackend::new();
    backend.estado().await.applied = vec![aplicada(1, "um"), aplicada(2, "dois")];
    let source = StaticSource {
        files: vec![arquivo(1, "um"), arquivo(2, "dois")],
    };
    let report = run(
        Command::Down {
            to: DownTo::Version(Version::new(1).expect("1")),
        },
        &backend,
        &source,
    )
    .await
    .expect("down até 1");
    assert_eq!(report.applied, vec![Version::new(2).expect("2")]);
    assert_eq!(backend.estado().await.applied.len(), 1);
    assert_eq!(
        backend.estado().await.forgets,
        vec![Version::new(2).expect("2")]
    );
}

#[tokio::test]
async fn down_to_empty_removes_every_applied_row_in_reverse_order() {
    let backend = FakeBackend::new();
    backend.estado().await.applied = vec![aplicada(1, "um"), aplicada(2, "dois")];
    let source = StaticSource {
        files: vec![arquivo(1, "um"), arquivo(2, "dois")],
    };
    let report = run(Command::Down { to: DownTo::Empty }, &backend, &source)
        .await
        .expect("down vazio");
    assert_eq!(
        report.applied,
        vec![Version::new(2).expect("2"), Version::new(1).expect("1")]
    );
    assert_eq!(report.skipped, 0);
    assert_eq!(report.pending, 2);
    assert!(backend.estado().await.applied.is_empty());
}

#[tokio::test]
async fn failure_stops_at_first_error_and_keeps_previous_commit() {
    let backend = FakeBackend::new();
    backend.estado().await.fail_on_run = Some(2);
    let source = StaticSource {
        files: vec![arquivo(1, "um"), arquivo(2, "dois"), arquivo(3, "tres")],
    };
    let erro = run(Command::Apply { dry_run: false }, &backend, &source)
        .await
        .expect_err("falha");
    assert!(matches!(erro, MigrateError::Sql { version, .. } if version.get() == 2));
    assert_eq!(backend.estado().await.applied.len(), 1);
    assert_eq!(backend.estado().await.begins, 2);
    assert_eq!(backend.estado().await.runs, 2);
}

#[tokio::test]
async fn wrong_role_and_busy_lock_are_rejected_before_work() {
    let mut backend = FakeBackend::new();
    backend.role = "postgres".to_owned();
    let source = StaticSource {
        files: vec![arquivo(1, "um")],
    };
    let erro = run(Command::Status { check: false }, &backend, &source)
        .await
        .expect_err("papel");
    assert!(matches!(erro, MigrateError::WrongRole { .. }));
    assert_eq!(backend.estado().await.prepared, 0);

    let backend = FakeBackend::new();
    backend.estado().await.busy = true;
    let erro = run(Command::Apply { dry_run: false }, &backend, &source)
        .await
        .expect_err("lock");
    assert!(matches!(erro, MigrateError::LockBusy { .. }));
    assert_eq!(erro.exit_code(), 3);
    assert_eq!(backend.estado().await.begins, 0);
}
