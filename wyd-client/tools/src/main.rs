//! `wyd-captura` — CLI de captura da Parte B (`endpoint-de-captura.md` §6).
//!
//! `start` sobe o binário `wyd-capture-endpoint` (loopback-only) e, sem `--peer`, sobe também o
//! `wyd-peer-a1`, lendo a porta efêmera do `ready` (o `--peer` continua como override). Opcionalmente
//! adapta o `serverlist.bin`/`sn.bin` do cliente 7662 para o ECAP em loopback na porta fixa 8281
//! (`--adapter serverlist-7662`, `LCLI-04`; outro IP de loopback, como `127.0.0.2`, via `--listen`
//! atende um segundo cliente com seu próprio `serverlist.bin`; `--dois-canais` grava o canal 1 em
//! `127.0.0.1` e o canal 2 em `127.0.0.2` para a troca de canal) e grava o estado da sessão; `restore` repõe os originais com
//! conferência de `SHA-256`;
//! `mark`, `status`, `stop` e `abort` falam com o canal de controle loopback — `status` imprime o
//! estado vivo (cliente conectado, bytes por sentido, marcas e tempo decorrido); `verify` lê e
//! valida o `capture.wydcap`. Nenhum comando envia bytes ao cliente ou interpreta o protocolo.
//!
//! `contas` lê o `.env` e grava `contas.seed`/`contas.dev` (`login:senha_hash:pin_hash`, argon2id)
//! a partir de `WYD_SERVER_LOGIN_*` e `WYD_ADMIN_ACCOUNTS*`; `--check` confere os dois arquivos
//! contra o `.env` sem imprimir senha nem PIN.
//!
//! `start` mede `SHA-256` e tamanho do cliente **antes** de abrir a sessão (spec §4.5) e os envia no
//! cabeçalho do bruto. `stop`/`abort` medem de novo, gravam `capture.sha256`, escrevem a `ficha.md`
//! da sessão (§4.3 e §6.3) e **repõem** `serverlist.bin`/`sn.bin` do backup — o cliente não fica
//! apontando para `127.0.0.1` se o operador esquecer `restore`. `client_changed=true` fica na ficha.
//! `start` acompanha o ECAP até ele encerrar e faz esse mesmo fechamento: timeout `sem_cliente`,
//! `E_PEER` ou queda do ECAP também restauram o cliente, sem depender do `stop`.

#![deny(missing_docs)]

mod adapters;
mod canal;
mod contas;
mod controle;
mod fechar;
mod ficha;
mod peer_process;
mod sessao;
mod start;

#[cfg(test)]
mod testes;

use std::process::ExitCode;

use crate::canal::{enviar, status};
use crate::fechar::{encerrar_sessao, restaurar, verificar};
use crate::sessao::posicional;
use crate::start::iniciar;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let Some(cmd) = posicional(&args) else {
        eprintln!(
            "uso: wyd-captura start|mark|stop|status|abort|restore|verify|contas [--capture-root R] [--session-id S]\n\
             contas --env .env --out-dir <diretório> [--check] gera/confere contas.seed e contas.dev a partir do .env\n\
             start sem --peer sobe wyd-peer-a1 (--peer-bin ou WYD_PEER_BIN; padrão: ao lado do --ecap)"
        );
        return ExitCode::from(2);
    };
    let resultado = match cmd.as_str() {
        "start" => iniciar(&args),
        "restore" => restaurar(&args),
        "mark" => {
            let nome = args
                .get(2)
                .filter(|a| !a.starts_with('-'))
                .cloned()
                .ok_or("mark exige o nome do evento");
            match nome {
                Ok(n) => enviar(&args, &format!("mark {n}")),
                Err(e) => Err(e.into()),
            }
        }
        "status" => status(&args),
        "stop" => encerrar_sessao(&args, "stop"),
        "abort" => encerrar_sessao(&args, "abort"),
        "verify" => match verificar(&args) {
            Ok(true) => return ExitCode::SUCCESS,
            Ok(false) => return ExitCode::from(3),
            Err(e) => Err(e),
        },
        "contas" => contas::executar(&args),
        outro => Err(format!("comando desconhecido: {outro}")),
    };
    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("E_CLI: {e}");
            ExitCode::FAILURE
        }
    }
}
