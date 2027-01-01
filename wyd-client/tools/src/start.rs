//! `start`: sobe o ECAP (e o peer quando necessário), grava o estado da sessão e espera o fim.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use wyd_server::adaptador::captura::ecap::agora_utc;

use crate::adapters;
use crate::fechar::fechar_sessao;
use crate::peer_process;
use crate::sessao::{
    campo, client_dir_em_outra_sessao, dois_canais_pedido, estado_da_sessao, estado_de_linha, flag,
    hash_cliente, json_unesc, EstadoDaSessao,
};

/// Argumentos com que o `start` sobe o ECAP (spec §4.5): a identidade do cliente vai no
/// cabeçalho e não há caminho que suba a captura sem ela.
pub(crate) struct SessaoEcap<'a> {
    pub(crate) ecap: &'a Path,
    pub(crate) raiz: &'a str,
    pub(crate) peer: &'a str,
    pub(crate) cenario: &'a str,
    pub(crate) sessao: &'a str,
    pub(crate) listen: &'a str,
    pub(crate) dir: &'a Path,
    pub(crate) cliente: &'a str,
    pub(crate) sha_antes: &'a str,
    pub(crate) tamanho: u64,
    pub(crate) operador: &'a str,
}

pub(crate) fn comando_do_ecap(s: &SessaoEcap<'_>) -> Command {
    let mut cmd = Command::new(s.ecap);
    cmd.arg("--capture-root")
        .arg(s.raiz)
        .arg("--peer")
        .arg(s.peer)
        .arg("--scenario")
        .arg(s.cenario)
        .arg("--session-id")
        .arg(s.sessao)
        .arg("--listen")
        .arg(s.listen)
        .arg("--control")
        .arg("127.0.0.1:0")
        .arg("--events")
        .arg(s.dir.join("events.jsonl"))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    cmd.arg("--client")
        .arg(s.cliente)
        .arg("--client-sha256")
        .arg(s.sha_antes)
        .arg("--client-size")
        .arg(s.tamanho.to_string())
        .arg("--operator")
        .arg(s.operador);
    cmd
}

pub(crate) fn iniciar(args: &[String]) -> Result<(), String> {
    let raiz = flag(args, "--capture-root").ok_or("--capture-root é obrigatório")?;
    let sessao = flag(args, "--session-id").unwrap_or_else(|| "sessao".into());
    let ecap = flag(args, "--ecap")
        .or_else(|| std::env::var("WYD_ECAP_BIN").ok())
        .ok_or("informe --ecap <binário> ou WYD_ECAP_BIN")?;
    let dir = Path::new(&raiz).join(&sessao);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // Captura existente não é sobrescrita: o ECAP recusa de novo, mas aqui a falha é imediata.
    let captura_existente = dir.join("capture.wydcap");
    if captura_existente.exists() {
        return Err(format!(
            "já existe captura em {}; não sobrescrevo",
            captura_existente.display()
        ));
    }

    // Identidade da build antes do primeiro byte (§4.5): sem ela, a captura não fica amarrada a
    // um alvo e não serve de prova.
    let cliente = flag(args, "--client").ok_or("--client é obrigatório")?;
    let (sha_antes, tamanho) = hash_cliente(Path::new(&cliente))?;
    let operador = flag(args, "--operator").unwrap_or_else(|| "operador".into());
    let cenario = flag(args, "--scenario").unwrap_or_else(|| "A1".into());
    // O cliente 7662 disca 8281 fixo da célula do canal: a escuta do ECAP acompanha.
    let listen = flag(args, "--listen")
        .unwrap_or_else(|| format!("127.0.0.1:{}", adapters::PORTA_DO_CLIENTE));
    let adaptador = flag(args, "--adapter");
    let dois_canais = dois_canais_pedido(args);
    let canal2_host = flag(args, "--canal2-host");
    if dois_canais && adaptador.is_none() {
        return Err("--dois-canais exige --adapter serverlist-7662".into());
    }
    if dois_canais && canal2_host.is_some() {
        return Err("--dois-canais e --canal2-host são exclusivos".into());
    }
    let dir_cliente = if let Some(nome) = adaptador.as_deref() {
        if nome != adapters::ADAPTADOR {
            return Err(format!("adaptador desconhecido: {nome}"));
        }
        adapters::validar_listen(&listen)?;
        let dir_cliente = flag(args, "--client-dir")
            .map(PathBuf::from)
            .or_else(|| Path::new(&cliente).parent().map(Path::to_path_buf))
            .ok_or("--client-dir não pôde ser inferido de --client")?;
        adapters::validar_client_dir(&dir_cliente)?;
        if let Some(outro) = client_dir_em_outra_sessao(Path::new(&raiz), &sessao, &dir_cliente) {
            return Err(format!(
                "{}: --client-dir compartilhado entre duas sessões (já está na sessão {outro}); cada sessão precisa de um client-dir próprio para o backup não gravar serverlist.bin já apontando para loopback",
                dir_cliente.display()
            ));
        }
        Some(dir_cliente)
    } else {
        None
    };
    // Sem `--peer`, o peer sobe aqui e a porta efêmera vem do `ready`: o operador não abre outra
    // janela nem copia endereço. `--peer` continua sendo o override para um peer já em execução.
    let mut peer_filho = None;
    let peer = match flag(args, "--peer") {
        Some(p) => p,
        None => {
            let programa = flag(args, "--peer-bin")
                .or_else(|| std::env::var(peer_process::ENV_BIN).ok())
                .map(PathBuf::from)
                .unwrap_or_else(|| peer_process::binario_ao_lado(Path::new(&ecap)));
            let criado = peer_process::subir(&programa)?;
            let endereco = criado.listen.clone();
            println!("{{\"event\":\"peer_started\",\"peer\":\"{endereco}\"}}");
            peer_filho = Some(criado.child);
            endereco
        }
    };
    let mut cmd = comando_do_ecap(&SessaoEcap {
        ecap: Path::new(&ecap),
        raiz: &raiz,
        peer: &peer,
        cenario: &cenario,
        sessao: &sessao,
        listen: &listen,
        dir: &dir,
        cliente: &cliente,
        sha_antes: &sha_antes,
        tamanho,
        operador: &operador,
    });
    let mut filho = match cmd.spawn() {
        Ok(f) => f,
        Err(e) => {
            if let Some(mut p) = peer_filho.take() {
                let _ = p.kill();
            }
            return Err(format!("{ecap}: {e}"));
        }
    };
    let Some(stdout) = filho.stdout.take() else {
        let _ = filho.kill();
        if let Some(mut p) = peer_filho.take() {
            let _ = p.kill();
        }
        return Err("sem stdout do ECAP".into());
    };
    let mut leitor = BufReader::new(stdout);
    let mut linha = String::new();
    loop {
        linha.clear();
        let n = leitor.read_line(&mut linha).map_err(|e| e.to_string())?;
        if n == 0 {
            if let Some(mut p) = peer_filho.take() {
                let _ = p.kill();
            }
            return Err("ECAP encerrou sem `ready`".into());
        }
        if linha.contains("\"ready\"") {
            break;
        }
    }
    let pares = estado_de_linha(&linha);
    let controle = campo(&pares, "control").unwrap_or_default();
    let captura = json_unesc(&campo(&pares, "capture").unwrap_or_default());
    let listen_efetivo = campo(&pares, "listen").unwrap_or_default();
    let eventos = dir.join("events.jsonl").display().to_string();
    let preparo = match adaptador.as_deref() {
        Some(_) => {
            let dir_cliente = dir_cliente
                .as_deref()
                .ok_or("--client-dir não pôde ser inferido de --client")?;
            let resultado = adapters::host_do_listen(&listen_efetivo).and_then(|host| {
                if dois_canais {
                    adapters::preparar_dois_canais(dir_cliente, &dir.join("originais"), &host)
                } else if let Some(c2) = canal2_host.as_deref() {
                    adapters::preparar_troca_canal(dir_cliente, &dir.join("originais"), &host, c2)
                } else {
                    adapters::preparar(dir_cliente, &dir.join("originais"), &host)
                }
            });
            match resultado {
                Ok(p) => Some(p),
                Err(e) => {
                    let _ = filho.kill();
                    if let Some(mut p) = peer_filho.take() {
                        let _ = p.kill();
                    }
                    return Err(e);
                }
            }
        }
        None => None,
    };
    let inicio_utc = agora_utc();
    let estado_json = estado_da_sessao(&EstadoDaSessao {
        pid: filho.id(),
        listen: &listen_efetivo,
        controle: &controle,
        captura: &captura,
        eventos: &eventos,
        sessao: &sessao,
        cliente: &cliente,
        sha_antes: &sha_antes,
        tamanho,
        peer: &peer,
        peer_pid: peer_filho.as_ref().map(|p| p.id()).unwrap_or(0),
        peer_spawned: peer_filho.is_some(),
        operador: &operador,
        cenario: &cenario,
        inicio_utc: &inicio_utc,
        adaptador: adaptador.as_deref().unwrap_or(""),
        preparo: preparo.as_ref(),
    });
    std::fs::write(dir.join("cli-state.json"), estado_json).map_err(|e| e.to_string())?;
    if let Some(p) = &preparo {
        println!(
            "{{\"event\":\"adapted\",\"serverlist_sha256\":\"{}\",\"sn_sha256\":\"{}\"}}",
            p.serverlist_sha256_depois, p.sn_sha256_depois
        );
    }
    print!("{linha}");
    println!(
        "{{\"event\":\"started\",\"pid\":{},\"session_dir\":\"{}\"}}",
        filho.id(),
        dir.display()
    );
    // O ECAP é filho desta CLI. Se ele encerrar sozinho — timeout `sem_cliente`, `E_PEER` ou
    // queda — ninguém fecharia a sessão, e `serverlist.bin`/`sn.bin` ficariam apontando para o
    // loopback, envenenando o backup da sessão seguinte. Esperar aqui garante o mesmo
    // fechamento do `stop`, com a restauração.
    fechar_quando_o_ecap_sair(&mut filho, args)
}

/// Espera o ECAP encerrar e fecha a sessão pelo caminho do `stop` (restauração incluída).
pub(crate) fn fechar_quando_o_ecap_sair(
    filho: &mut std::process::Child,
    args: &[String],
) -> Result<(), String> {
    let status = filho.wait().map_err(|e| format!("ECAP: {e}"))?;
    eprintln!("event=end ecap_exit={status}");
    fechar_sessao(args)
}
