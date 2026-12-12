//! Composition root do `wyd-admin`: delega ao bootstrap.

use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    wyd_admin::bootstrap::processo::subir().await
}
