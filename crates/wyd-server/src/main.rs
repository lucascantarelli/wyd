//! Composition root mínimo do `wyd-server`.
//!
//! Um processo = um canal (`LSRV-01`/`LSRV-02`). O processo lê
//! `WYD_SERVER_GROUP_ID` e `WYD_SERVER_CHANNEL` e abre as sondas no bind
//! `WYD_SERVER_HEALTH_BIND`; o Compose sobe dois containers com a mesma imagem,
//! cada um com a sua identidade e o seu endereço.
//!
//! O login CPSock da etapa 0 do `EPROD` sobe no bind `WYD_SERVER_CPSOCK_BIND`
//! (padrão `127.0.0.1:8281`, a porta que o cliente 7662 disca) e autentica contra
//! `WYD_SERVER_ACCOUNTS` (arquivo `login:hash-argon2id`; padrão
//! `crates/wyd-server/contas.dev`, relativo à raiz do repositório).
//! `--hash-senha <senha>` imprime o hash para esse arquivo e encerra.
//!
//! A ordem do bootstrap mora em [`wyd_server::bootstrap::processo::subir`]; aqui só se traduz o
//! desfecho para código de saída: `Ok` é 0, `Err` carrega o código do passo que falhou.

use std::process::ExitCode;

fn main() -> ExitCode {
    match wyd_server::bootstrap::processo::subir() {
        Ok(()) => ExitCode::SUCCESS,
        Err(codigo) => codigo,
    }
}
