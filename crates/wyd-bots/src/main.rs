//! CLI mínima dos bots: delega a composição ao bootstrap.

use std::process::ExitCode;

fn main() -> ExitCode {
    wyd_bots::bootstrap::processo::executar()
}
