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

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use wyd_server::adaptador::captura::ecap::{
    agora_utc, sha256_hex, verificar as verificar_captura, Resumo,
};

mod adapters;
mod contas;
mod controle;
mod peer_process;

fn flag(args: &[String], nome: &str) -> Option<String> {
    args.iter()
        .position(|a| a == nome)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn posicional(args: &[String]) -> Option<String> {
    args.get(1).filter(|a| !a.starts_with('-')).cloned()
}

fn dois_canais_pedido(args: &[String]) -> bool {
    args.iter().any(|a| a == "--dois-canais")
}

fn dir_sessao(args: &[String]) -> Result<PathBuf, String> {
    if let Some(d) = flag(args, "--session-dir") {
        return Ok(PathBuf::from(d));
    }
    let raiz = flag(args, "--capture-root").ok_or("--capture-root ou --session-dir")?;
    let sessao = flag(args, "--session-id").unwrap_or_else(|| "sessao".into());
    Ok(Path::new(&raiz).join(sessao))
}

fn mesmo_caminho(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(ca), Ok(cb)) => ca == cb,
        _ => a == b,
    }
}

/// Devolve o ID da outra sessão aberta que já registra o mesmo `client_dir`.
fn client_dir_em_outra_sessao(raiz: &Path, sessao: &str, client_dir: &Path) -> Option<String> {
    let entradas = std::fs::read_dir(raiz).ok()?;
    for entrada in entradas.flatten() {
        let dir = entrada.path();
        if dir.file_name().and_then(|n| n.to_str()) == Some(sessao) {
            continue;
        }
        let pares = estado(&dir.join("cli-state.json"));
        let Some(cliente_dir) = campo(&pares, "client_dir")
            .map(|s| json_unesc(&s))
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        if dir.join("ficha.md").exists() {
            continue;
        }
        if mesmo_caminho(Path::new(&cliente_dir), client_dir) {
            let outro = campo(&pares, "session_id")
                .unwrap_or_else(|| entrada.file_name().to_string_lossy().into_owned());
            return Some(outro);
        }
    }
    None
}

fn estado(caminho: &Path) -> Vec<(String, String)> {
    let Ok(texto) = std::fs::read_to_string(caminho) else {
        return Vec::new();
    };
    estado_de_linha(&texto)
}

fn estado_de_linha(linha: &str) -> Vec<(String, String)> {
    let mut pares = Vec::new();
    let mut resto = linha;
    while let Some(inicio) = resto.find('"') {
        let depois = &resto[inicio + 1..];
        let Some(fim) = depois.find('"') else { break };
        let chave = &depois[..fim];
        let apos = &depois[fim + 1..];
        if let Some(v) = apos.strip_prefix(':') {
            if let Some(v) = v.strip_prefix('"') {
                if let Some(f) = v.find('"') {
                    pares.push((chave.to_string(), v[..f].to_string()));
                    resto = &v[f + 1..];
                    continue;
                }
            } else {
                let fimv = v.find([',', '}']).unwrap_or(v.len());
                pares.push((chave.to_string(), v[..fimv].trim().to_string()));
                resto = &v[fimv..];
                continue;
            }
        }
        resto = &depois[fim + 1..];
    }
    pares
}

/// Desfaz o escape de uma string JSON lida por `estado_de_linha` (caminhos do Windows).
fn json_unesc(s: &str) -> String {
    s.replace("\\\\", "\\").replace("\\\"", "\"")
}

fn campo(pares: &[(String, String)], chave: &str) -> Option<String> {
    pares
        .iter()
        .find(|(k, _)| k == chave)
        .map(|(_, v)| v.clone())
}

fn responder(args: &[String], comando: &str) -> Result<String, String> {
    responder_com_config(args, comando, controle::ConfiguracaoControle::padrao())
}

fn responder_com_config(
    args: &[String],
    comando: &str,
    config: controle::ConfiguracaoControle,
) -> Result<String, String> {
    let dir = dir_sessao(args)?;
    let pares = estado(&dir.join("cli-state.json"));
    let endereco = campo(&pares, "control").ok_or("sessão sem canal de controle; rode `start`")?;
    controle::responder(&endereco, comando, config)
        .map_err(|erro| format!("canal de controle {endereco}: {erro}"))
}

fn enviar(args: &[String], comando: &str) -> Result<(), String> {
    let resposta = responder(args, comando)?;
    if !resposta.is_empty() {
        println!("{resposta}");
    }
    Ok(())
}

fn marcas_de_linha(linha: &str) -> Vec<String> {
    let Some(inicio) = linha.find("\"marks\":[") else {
        return Vec::new();
    };
    let resto = &linha[inicio + "\"marks\":[".len()..];
    let Some(fim) = resto.find(']') else {
        return Vec::new();
    };
    resto[..fim]
        .split(',')
        .map(|m| m.trim().trim_matches('"').to_string())
        .filter(|m| !m.is_empty())
        .collect()
}

fn resumo_status(linha: &str) -> String {
    let pares = estado_de_linha(linha);
    let Some(estado) = campo(&pares, "state") else {
        return linha.to_string();
    };
    if campo(&pares, "client_connected").is_none() {
        return format!("state={estado}");
    }
    let v = |chave: &str| campo(&pares, chave).unwrap_or_else(|| "?".into());
    format!(
        "state={} client={} c2s={} s2c={} records={} elapsed_ms={} marks={}",
        estado,
        v("client_connected"),
        v("bytes_c2s"),
        v("bytes_s2c"),
        v("records"),
        v("elapsed_ms"),
        marcas_de_linha(linha).join(",")
    )
}

/// Caminho do `events.jsonl` da sessão, quando já existe.
fn caminho_eventos(args: &[String]) -> Option<PathBuf> {
    let caminho = dir_sessao(args).ok()?.join("events.jsonl");
    caminho.exists().then_some(caminho)
}

fn status(args: &[String]) -> Result<(), String> {
    let linha = responder(args, "status")?;
    if linha.is_empty() {
        return Err("o canal de controle encerrou sem responder ao status".into());
    }
    println!("{}", resumo_status(&linha));
    if let Some(eventos) = caminho_eventos(args) {
        println!("events={}", eventos.display());
    }
    Ok(())
}

/// Argumentos com que o `start` sobe o ECAP (spec §4.5): a identidade do cliente vai no
/// cabeçalho e não há caminho que suba a captura sem ela.
struct SessaoEcap<'a> {
    ecap: &'a Path,
    raiz: &'a str,
    peer: &'a str,
    cenario: &'a str,
    sessao: &'a str,
    listen: &'a str,
    dir: &'a Path,
    cliente: &'a str,
    sha_antes: &'a str,
    tamanho: u64,
    operador: &'a str,
}

fn comando_do_ecap(s: &SessaoEcap<'_>) -> Command {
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

/// Campos que o `cli-state.json` da sessão publica para os comandos seguintes lerem.
struct EstadoDaSessao<'a> {
    pid: u32,
    listen: &'a str,
    controle: &'a str,
    captura: &'a str,
    eventos: &'a str,
    sessao: &'a str,
    cliente: &'a str,
    sha_antes: &'a str,
    tamanho: u64,
    peer: &'a str,
    peer_pid: u32,
    peer_spawned: bool,
    operador: &'a str,
    cenario: &'a str,
    inicio_utc: &'a str,
    adaptador: &'a str,
    preparo: Option<&'a adapters::Preparo>,
}

fn estado_da_sessao(e: &EstadoDaSessao<'_>) -> String {
    let texto = |f: fn(&adapters::Preparo) -> String| e.preparo.map(f).unwrap_or_default();
    format!(
        concat!(
            "{{\"pid\":{},\"listen\":\"{}\",\"control\":\"{}\",\"capture\":\"{}\",",
            "\"events\":\"{}\",\"session_id\":\"{}\",\"client\":\"{}\",",
            "\"client_sha256\":\"{}\",\"client_size\":{},\"peer\":\"{}\",",
            "\"peer_pid\":{},\"peer_spawned\":{},",
            "\"operator\":\"{}\",\"scenario\":\"{}\",\"started_at_utc\":\"{}\",",
            "\"adapter\":\"{}\",",
            "\"client_dir\":\"{}\",\"backup\":\"{}\",",
            "\"serverlist_sha256_antes\":\"{}\",\"serverlist_sha256_depois\":\"{}\",",
            "\"sn_sha256_antes\":\"{}\",\"sn_sha256_depois\":\"{}\"}}"
        ),
        e.pid,
        json_str(e.listen),
        json_str(e.controle),
        json_str(e.captura),
        json_str(e.eventos),
        json_str(e.sessao),
        json_str(e.cliente),
        json_str(e.sha_antes),
        e.tamanho,
        json_str(e.peer),
        e.peer_pid,
        e.peer_spawned,
        json_str(e.operador),
        json_str(e.cenario),
        json_str(e.inicio_utc),
        json_str(e.adaptador),
        texto(|p| p.client_dir.display().to_string()),
        texto(|p| p.backup_dir.display().to_string()),
        texto(|p| p.serverlist_sha256_antes.clone()),
        texto(|p| p.serverlist_sha256_depois.clone()),
        texto(|p| p.sn_sha256_antes.clone()),
        texto(|p| p.sn_sha256_depois.clone())
    )
}

fn iniciar(args: &[String]) -> Result<(), String> {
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
    if dois_canais && adaptador.is_none() {
        return Err("--dois-canais exige --adapter serverlist-7662".into());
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
fn fechar_quando_o_ecap_sair(
    filho: &mut std::process::Child,
    args: &[String],
) -> Result<(), String> {
    let status = filho.wait().map_err(|e| format!("ECAP: {e}"))?;
    eprintln!("event=end ecap_exit={status}");
    fechar_sessao(args)
}

/// Escapa uma string para JSON (caminhos do Windows e aspas).
fn json_str(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// `SHA-256` de um arquivo em hexadecimal minúsculo.
fn sha256_arquivo(caminho: &Path) -> std::io::Result<String> {
    let bytes = std::fs::read(caminho)?;
    Ok(sha256_hex(&bytes))
}

/// `SHA-256` e tamanho do cliente, medidos no arquivo.
fn hash_cliente(caminho: &Path) -> Result<(String, u64), String> {
    let tamanho = std::fs::metadata(caminho)
        .map_err(|e| format!("{}: {e}", caminho.display()))?
        .len();
    let sha = sha256_arquivo(caminho).map_err(|e| format!("{}: {e}", caminho.display()))?;
    Ok((sha, tamanho))
}

/// Envia `stop`/`abort` e fecha a sessão: `capture.sha256`, `ficha.md`, `client_changed` e a
/// restauração do cliente.
///
/// O fechamento roda mesmo quando o canal de controle já morreu (`abort` depois de queda do ECAP),
/// porque é ele quem repõe `serverlist.bin`/`sn.bin`; o erro do envio é devolvido depois.
fn encerrar_sessao(args: &[String], comando: &str) -> Result<(), String> {
    let envio = enviar(args, comando);
    let fechamento = fechar_sessao(args);
    match (envio, fechamento) {
        (_, Err(e)) => Err(e),
        (Err(e), Ok(())) => Err(format!(
            "sessão fechada e cliente restaurado, mas o ECAP não respondeu ao {comando}: {e}"
        )),
        (Ok(()), Ok(())) => Ok(()),
    }
}

/// Repõe `serverlist.bin`/`sn.bin` quando a sessão adaptou o cliente.
///
/// `None` quando não houve adaptador (nada a repor). O `Err` é devolvido para o chamador falhar
/// alto: um cliente que continua apontando para `127.0.0.1` não pode passar em silêncio.
fn restaurar_automatico(
    dir: &Path,
    pares: &[(String, String)],
) -> Option<Result<Vec<(String, String)>, String>> {
    let cliente_dir = campo(pares, "client_dir")
        .map(|s| json_unesc(&s))
        .filter(|s| !s.is_empty())?;
    let backup = dir.join("originais");
    if !backup.join("sha256.txt").exists() {
        return None;
    }
    Some(adapters::restaurar(Path::new(&cliente_dir), &backup))
}

fn fechar_sessao(args: &[String]) -> Result<(), String> {
    let dir = dir_sessao(args)?;
    let pares = estado(&dir.join("cli-state.json"));
    // Restaura antes de olhar o bruto: `abort` com captura truncada ou ECAP morto também repõe o
    // cliente, que é o que não pode ficar pendurado no loopback.
    let restauracao = restaurar_automatico(&dir, &pares);
    let restauracao_resumo = match &restauracao {
        None => "não (sessão sem adaptador)".to_string(),
        Some(Ok(itens)) => {
            for (nome, sha) in itens {
                println!("restored={nome} sha256={sha}");
            }
            format!(
                "sim: {}",
                itens
                    .iter()
                    .map(|(nome, _)| nome.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        }
        Some(Err(e)) => {
            eprintln!("E_RESTORE: restauração automática falhou: {e}");
            format!("falhou: {e}")
        }
    };
    let v = |c: &str| campo(&pares, c).map(|s| json_unesc(&s)).unwrap_or_default();
    // Peer iniciado pelo `start` não fica vivo depois da sessão: o PID está no estado.
    if v("peer_spawned") == "true" {
        if let Ok(pid) = v("peer_pid").parse() {
            peer_process::encerrar(pid);
        }
    }
    let capturado = PathBuf::from(v("capture"));
    if !capturado.exists() {
        return Err(format!("captura ausente: {}", capturado.display()));
    }
    // Só fecha sessão com `END` legível: arquivo truncado não vira artefato.
    let resumo =
        verificar_captura(&capturado).map_err(|e| format!("{}: {e}", capturado.display()))?;
    let sha_captura = sha256_arquivo(&capturado).map_err(|e| e.to_string())?;
    std::fs::write(
        dir.join("capture.sha256"),
        format!("{sha_captura}  capture.wydcap\n"),
    )
    .map_err(|e| e.to_string())?;

    let caminho_cliente = v("client");
    let sha_antes = v("client_sha256");
    let (sha_depois, tamanho_depois) = if caminho_cliente.is_empty() {
        (String::new(), 0)
    } else {
        hash_cliente(Path::new(&caminho_cliente))?
    };
    let mudou = !sha_antes.is_empty() && sha_antes != sha_depois;
    escrever_ficha(
        &dir,
        &pares,
        &Fechamento {
            resumo: &resumo,
            sha_captura: &sha_captura,
            sha_depois: &sha_depois,
            tamanho_depois,
            mudou,
            restauracao: &restauracao_resumo,
        },
    )?;
    println!(
        "capture={} complete={} reason={} records={} c2s={} s2c={} client_changed={} sha256={}",
        capturado.display(),
        resumo.completo,
        resumo.motivo,
        resumo.registros,
        resumo.bytes_c2s,
        resumo.bytes_s2c,
        mudou,
        sha_captura
    );
    if let Some(Err(e)) = &restauracao {
        return Err(format!(
            "captura fechada, mas o cliente continua adaptado: {e}"
        ));
    }
    Ok(())
}

/// O que o fecho mediu, para a `ficha.md` (spec §6.3).
struct Fechamento<'a> {
    resumo: &'a Resumo,
    sha_captura: &'a str,
    sha_depois: &'a str,
    tamanho_depois: u64,
    mudou: bool,
    restauracao: &'a str,
}

/// Escreve a `ficha.md` da sessão, fora do repositório (spec §6.3).
fn escrever_ficha(
    dir: &Path,
    pares: &[(String, String)],
    fechamento: &Fechamento<'_>,
) -> Result<(), String> {
    let resumo = fechamento.resumo;
    let v = |c: &str| campo(pares, c).map(|s| json_unesc(&s)).unwrap_or_default();
    let marcas = if resumo.marcas.is_empty() {
        "(nenhuma)".to_string()
    } else {
        resumo.marcas.join(", ")
    };
    // Linha por marca para o operador preencher o que a tela mostrava; a CLI não sabe o que
    // apareceu no cliente e não inventa.
    let tabela_marcas = if resumo.marcas.is_empty() {
        "| (nenhuma) |  |  |".to_string()
    } else {
        resumo
            .marcas
            .iter()
            .map(|m| format!("| `{m}` |  |  |"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let medido = if resumo.completo {
        "- `handshake_end` e byte nos dois sentidos registrados: a captura é completa; falta a segunda leitura.\n"
    } else {
        "- Sem `handshake_end` ou sem byte nos dois sentidos, a captura é registro e não prova do handshake.\n"
    };
    let texto = format!(
        "# Ficha de captura — sessão {sessao}\n\n\
         > Gerada pela CLI `wyd-captura`. O bruto fica fora do repositório (spec §4.4); nenhum\n\
         > conteúdo do cliente é copiado para o repositório.\n\n\
         | Campo | Valor |\n|---|---|\n\
         | Sessão | {sessao} |\n\
         | Início (UTC) | {inicio} |\n\
         | Cenário | {cenario} |\n\
         | Operador | {operador} |\n\
         | Peer | {peer} |\n\
         | Escuta | {listen} |\n\
         | Cliente | {cliente} |\n\
         | SHA-256 do cliente (antes) | {sha_antes} |\n\
         | SHA-256 do cliente (depois) | {sha_depois} |\n\
         | Tamanho do cliente (depois) | {tamanho_depois} |\n\
         | `client_changed` | {mudou} |\n\
         | Restauração automática | {restauracao} |\n\
         | Bruto | {capturado} |\n\
         | SHA-256 do bruto | {sha_captura} |\n\
         | Completa | {completo} |\n\
         | Motivo | {motivo} |\n\
         | Registros | {registros} |\n\
         | Bytes cliente→servidor | {c2s} |\n\
         | Bytes servidor→cliente | {s2c} |\n\
         | Marcas | {marcas} |\n\
         | Descarte do bruto | 30 dias após a segunda leitura (data: ________) |\n\
         | Frame anonimizado | ________ (o destino em `tests/golden/` é planejamento) |\n\n\
         ## Passos do operador (preencher)\n\n\
         | Marca | O que a tela mostrava | Texto literal (quando houver) |\n\
         |---|---|---|\n\
         {tabela_marcas}\n\n\
         ## O que não foi medido\n\n\
         {medido}\
         - A segunda leitura por QA designado não foi feita; quem capturou não assina a própria captura.\n\
         - O bruto contém bytes de fio e metadados; anonimização e golden são o passo seguinte.\n\n\
         ## Segunda leitura\n\n\
         | Campo | Valor |\n|---|---|\n\
         | Quem conferiu (QA) | ________ |\n\
         | Quando (UTC) | ________ |\n\
         | O que refez | ________ |\n\
         | ID do golden | ________ (só na aceitação) |\n",
        sha_captura = fechamento.sha_captura,
        sha_depois = fechamento.sha_depois,
        tamanho_depois = fechamento.tamanho_depois,
        mudou = fechamento.mudou,
        restauracao = fechamento.restauracao,
        sessao = v("session_id"),
        inicio = v("started_at_utc"),
        cenario = v("scenario"),
        operador = v("operator"),
        peer = v("peer"),
        listen = v("listen"),
        cliente = v("client"),
        sha_antes = v("client_sha256"),
        capturado = v("capture"),
        completo = resumo.completo,
        motivo = resumo.motivo,
        registros = resumo.registros,
        c2s = resumo.bytes_c2s,
        s2c = resumo.bytes_s2c,
        tabela_marcas = tabela_marcas,
        medido = medido,
    );
    std::fs::write(dir.join("ficha.md"), texto).map_err(|e| e.to_string())
}

/// Repõe `serverlist.bin`/`sn.bin` do backup da sessão e confere o `SHA-256` de antes.
fn restaurar(args: &[String]) -> Result<(), String> {
    let dir = dir_sessao(args)?;
    let pares = estado(&dir.join("cli-state.json"));
    let cliente_dir = campo(&pares, "client_dir")
        .map(|s| json_unesc(&s))
        .filter(|s| !s.is_empty())
        .ok_or("sessão sem adaptador; nada a restaurar")?;
    let restaurados = adapters::restaurar(Path::new(&cliente_dir), &dir.join("originais"))?;
    for (nome, sha) in restaurados {
        println!("restored={nome} sha256={sha}");
    }
    Ok(())
}

fn verificar(args: &[String]) -> Result<bool, String> {
    let caminho = if let Some(c) = flag(args, "--capture") {
        PathBuf::from(c)
    } else {
        dir_sessao(args)?.join("capture.wydcap")
    };
    match verificar_captura(&caminho) {
        Ok(r) => {
            let mut linha = format!(
                "capture={} complete={} reason={} records={} c2s={} s2c={} marks={}",
                caminho.display(),
                r.completo,
                r.motivo,
                r.registros,
                r.bytes_c2s,
                r.bytes_s2c,
                r.marcas.join(",")
            );
            if let Some(eventos) = caminho_eventos(args) {
                linha.push_str(&format!(" events={}", eventos.display()));
            }
            println!("{linha}");
            Ok(r.completo)
        }
        Err(e) => {
            eprintln!("E_CAPTURE: {}: {e}", caminho.display());
            Ok(false)
        }
    }
}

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

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;
    use std::time::Duration;

    #[test]
    fn le_estado_da_sessao() {
        let pares = estado_de_linha(
            "{\"pid\":7,\"listen\":\"127.0.0.1:5555\",\"control\":\"127.0.0.1:5556\",\"capture\":\"C:\\cap\\capture.wydcap\"}",
        );
        assert_eq!(campo(&pares, "pid").as_deref(), Some("7"));
        assert_eq!(campo(&pares, "control").as_deref(), Some("127.0.0.1:5556"));
        assert!(campo(&pares, "ausente").is_none());
    }

    #[test]
    fn reconhece_flag_de_dois_canais() {
        assert!(dois_canais_pedido(&[
            "wyd-captura".into(),
            "start".into(),
            "--dois-canais".into()
        ]));
        assert!(!dois_canais_pedido(&["wyd-captura".into(), "start".into()]));
    }

    #[test]
    fn le_status_vivo_do_canal_de_controle() {
        let linha = concat!(
            "{\"event\":\"status\",\"state\":\"proxying\",\"client_connected\":true,",
            "\"bytes_c2s\":4,\"bytes_s2c\":9,\"records\":6,",
            "\"marks\":[\"capture_start\",\"client_connected\"],",
            "\"elapsed_ms\":1200,\"session_id\":\"s1\",\"capture\":\"C:\\cap\\capture.wydcap\"}"
        );
        assert_eq!(
            resumo_status(linha),
            "state=proxying client=true c2s=4 s2c=9 records=6 elapsed_ms=1200 \
             marks=capture_start,client_connected"
        );
        assert_eq!(
            marcas_de_linha("{\"event\":\"status\",\"state\":\"closed\"}"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn desfaz_escape_de_caminho_do_windows() {
        assert_eq!(
            json_unesc(r"C:\\cap\\capture.wydcap"),
            r"C:\cap\capture.wydcap"
        );
        assert_eq!(json_unesc("127.0.0.1:5555"), "127.0.0.1:5555");
    }

    #[test]
    fn encontra_o_arquivo_de_eventos_da_sessao() {
        let dir = std::env::temp_dir().join(format!("wyd-captura-estado-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let args = vec![
            "wyd-captura".to_string(),
            "status".to_string(),
            "--session-dir".to_string(),
            dir.display().to_string(),
        ];
        assert!(caminho_eventos(&args).is_none());
        std::fs::write(dir.join("events.jsonl"), "").unwrap();
        let achado = caminho_eventos(&args).unwrap();
        assert!(achado.ends_with("events.jsonl"));
        assert!(achado.starts_with(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn exige_caminho_de_sessao() {
        let args = vec!["wyd-captura".to_string(), "stop".to_string()];
        assert!(dir_sessao(&args).is_err());
        let sessao = std::env::temp_dir().join("wyd-captura-sessao").join("s1");
        let args = vec![
            "wyd-captura".to_string(),
            "stop".to_string(),
            "--session-dir".to_string(),
            sessao.display().to_string(),
        ];
        let dir = dir_sessao(&args).unwrap();
        assert!(dir.ends_with("s1"));
    }

    #[test]
    fn hash_cliente_mede_tamanho_e_sha() {
        let dir = std::env::temp_dir().join(format!("wyd-captura-hash-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let caminho = dir.join("WYD.exe");
        std::fs::write(&caminho, b"build-7662").unwrap();

        let (sha, tamanho) = hash_cliente(&caminho).unwrap();
        assert_eq!(tamanho, 10);
        assert_eq!(sha.len(), 64);
        assert!(sha.chars().all(|c| c.is_ascii_hexdigit()));
        assert!(hash_cliente(&dir.join("ausente.exe")).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn fechar_sessao_grava_sha256_e_ficha() {
        use wyd_server::adaptador::captura::ecap::{wydcap, Cabecalho, Gravador};

        let dir = std::env::temp_dir().join(format!("wyd-captura-ficha-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let cliente = dir.join("WYD.exe");
        std::fs::write(&cliente, b"build-7662").unwrap();
        let (sha, tamanho) = hash_cliente(&cliente).unwrap();

        let caminho = dir.join("capture.wydcap");
        let cabecalho = Cabecalho {
            session_id: "s1".into(),
            scenario: "A1".into(),
            started_at_utc: "2026-12-03T00:00:00Z".into(),
            client_path: cliente.display().to_string(),
            client_sha256: sha.clone(),
            client_size: tamanho,
            ecap_version: "0.1.0".into(),
            peer_kind: "A".into(),
            peer_endpoint: "127.0.0.1:9000".into(),
            listen_endpoint: "127.0.0.1:1234".into(),
            operator: "op".into(),
            capture_tool_version: "0.1.0".into(),
        };
        let mut g = Gravador::criar(&caminho, &cabecalho).unwrap();
        g.marca("capture_start").unwrap();
        g.dado(wydcap::DIR_C2S, b"a").unwrap();
        g.dado(wydcap::DIR_S2C, b"b").unwrap();
        g.marca("handshake_end").unwrap();
        g.marca("capture_stop").unwrap();
        g.fim(true, "stop", &sha).unwrap();
        drop(g);

        let estado_json = format!(
            concat!(
                "{{\"capture\":\"{}\",\"client\":\"{}\",\"client_sha256\":\"{}\",",
                "\"peer\":\"127.0.0.1:9000\",\"operator\":\"op\",",
                "\"scenario\":\"A1\",\"started_at_utc\":\"2026-12-04T15:00:00Z\",",
                "\"session_id\":\"s1\"}}"
            ),
            json_str(&caminho.display().to_string()),
            json_str(&cliente.display().to_string()),
            sha
        );
        std::fs::write(dir.join("cli-state.json"), estado_json).unwrap();

        let args = vec![
            "wyd-captura".to_string(),
            "stop".to_string(),
            "--session-dir".to_string(),
            dir.display().to_string(),
        ];
        fechar_sessao(&args).unwrap();

        let sha_gravado = std::fs::read_to_string(dir.join("capture.sha256")).unwrap();
        assert!(sha_gravado.starts_with(&sha_arquivo(&caminho).unwrap()));
        assert!(sha_gravado.contains("capture.wydcap"));

        let ficha = std::fs::read_to_string(dir.join("ficha.md")).unwrap();
        for esperado in [
            "sessão s1",
            &sha[..],
            "| `client_changed` | false |",
            "handshake_end",
            "capture_start, handshake_end, capture_stop",
            "| Início (UTC) | 2026-12-04T15:00:00Z |",
            "## Passos do operador (preencher)",
            "| `handshake_end` |  |  |",
            "segunda leitura",
        ] {
            assert!(ficha.contains(esperado), "faltou {esperado:?} em:\n{ficha}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Cliente mínimo com `serverlist.bin`/`sn.bin` reais do formato do launcher.
    fn cliente_para_adaptar(dir: &Path) -> PathBuf {
        use wyd_launcher::serverlist::{build, build_sn, Entrada};
        let cliente_dir = dir.join("cliente");
        std::fs::create_dir_all(&cliente_dir).unwrap();
        let bin = build(&[
            Entrada {
                grupo: 1,
                canal: 0,
                endereco: "http://10.0.0.9/serv00.htm".into(),
            },
            Entrada {
                grupo: 1,
                canal: 1,
                endereco: "10.0.0.9".into(),
            },
            Entrada {
                grupo: 2,
                canal: 1,
                endereco: "10.0.0.8".into(),
            },
        ])
        .unwrap();
        std::fs::write(cliente_dir.join("serverlist.bin"), bin).unwrap();
        let mut nomes = std::collections::BTreeMap::new();
        nomes.insert(1usize, "WYD".to_string());
        std::fs::write(
            cliente_dir.join("sn.bin"),
            build_sn(&[1], None, &nomes).unwrap(),
        )
        .unwrap();
        cliente_dir
    }

    /// Sessão fechável: `WYD.exe` medido, bruto com `END` e `cli-state.json` com o adaptador.
    fn sessao_capturada(dir: &Path, cliente_dir: &Path, control: &str) {
        use wyd_server::adaptador::captura::ecap::{wydcap, Cabecalho, Gravador};

        let cliente = dir.join("WYD.exe");
        std::fs::write(&cliente, b"build-7662").unwrap();
        let (sha, tamanho) = hash_cliente(&cliente).unwrap();
        let caminho = dir.join("capture.wydcap");
        let cabecalho = Cabecalho {
            session_id: "s1".into(),
            scenario: "A1".into(),
            started_at_utc: "2026-12-03T00:00:00Z".into(),
            client_path: cliente.display().to_string(),
            client_sha256: sha.clone(),
            client_size: tamanho,
            ecap_version: "0.1.0".into(),
            peer_kind: "A".into(),
            peer_endpoint: "127.0.0.1:9000".into(),
            listen_endpoint: "127.0.0.1:8281".into(),
            operator: "op".into(),
            capture_tool_version: "0.1.0".into(),
        };
        let mut g = Gravador::criar(&caminho, &cabecalho).unwrap();
        g.marca("capture_start").unwrap();
        g.dado(wydcap::DIR_C2S, b"a").unwrap();
        g.dado(wydcap::DIR_S2C, b"b").unwrap();
        g.marca("capture_stop").unwrap();
        g.fim(true, "stop", &sha).unwrap();
        drop(g);
        let estado_json = format!(
            concat!(
                "{{\"capture\":\"{}\",\"client\":\"{}\",\"client_sha256\":\"{}\",",
                "\"control\":\"{}\",\"client_dir\":\"{}\",",
                "\"peer\":\"127.0.0.1:9000\",\"operator\":\"op\",",
                "\"scenario\":\"A1\",\"started_at_utc\":\"2026-12-04T15:00:00Z\",",
                "\"session_id\":\"s1\"}}"
            ),
            json_str(&caminho.display().to_string()),
            json_str(&cliente.display().to_string()),
            sha,
            json_str(control),
            json_str(&cliente_dir.display().to_string())
        );
        std::fs::write(dir.join("cli-state.json"), estado_json).unwrap();
    }

    #[test]
    fn restore_repoe_o_cliente_da_sessao() {
        let dir =
            std::env::temp_dir().join(format!("wyd-captura-restore-ok-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let cliente_dir = cliente_para_adaptar(&dir);
        let original = sha_arquivo(&cliente_dir.join("serverlist.bin")).unwrap();
        adapters::preparar(&cliente_dir, &dir.join("originais"), "127.0.0.1").unwrap();
        std::fs::write(
            dir.join("cli-state.json"),
            format!(
                "{{\"client_dir\":\"{}\"}}",
                json_str(&cliente_dir.display().to_string())
            ),
        )
        .unwrap();

        restaurar(&args_da_sessao(&dir, "restore")).unwrap();
        assert_eq!(
            sha_arquivo(&cliente_dir.join("serverlist.bin")).unwrap(),
            original
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn mark_imprime_o_ack_do_canal_de_controle() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let control = listener.local_addr().unwrap().to_string();
        let servidor = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut pedido = String::new();
            let _ = BufReader::new(&s).read_line(&mut pedido);
            s.write_all(b"ok\n").unwrap();
            pedido
        });

        let dir = std::env::temp_dir().join(format!("wyd-captura-mark-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("cli-state.json"),
            format!("{{\"control\":\"{control}\"}}"),
        )
        .unwrap();

        enviar(&args_da_sessao(&dir, "mark"), "mark capture_start").unwrap();
        assert_eq!(servidor.join().unwrap().trim_end(), "mark capture_start");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn responder_reprova_canal_de_controle_sem_resposta_no_prazo() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let control = listener.local_addr().unwrap().to_string();
        let (liberar, espera) = std::sync::mpsc::channel();
        let servidor = std::thread::spawn(move || {
            let (s, _) = listener.accept().unwrap();
            let mut pedido = String::new();
            let _ = BufReader::new(&s).read_line(&mut pedido);
            let _ = espera.recv_timeout(Duration::from_secs(2));
        });

        let dir = std::env::temp_dir().join(format!("wyd-captura-prazo-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("cli-state.json"),
            format!("{{\"control\":\"{control}\"}}"),
        )
        .unwrap();

        let config = controle::ConfiguracaoControle {
            prazo_leitura: Duration::from_millis(50),
            prazo_total: Duration::from_secs(1),
            ..controle::ConfiguracaoControle::padrao()
        };
        let erro =
            responder_com_config(&args_da_sessao(&dir, "status"), "status", config).unwrap_err();
        assert!(erro.contains("canal de controle"), "erro: {erro}");
        assert!(erro.contains(&control), "erro: {erro}");
        assert!(erro.contains("prazo de leitura esgotado"), "erro: {erro}");
        let _ = liberar.send(());
        servidor.join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn responder_reprova_canal_de_controle_morto() {
        let porta = {
            let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            l.local_addr().unwrap().port()
        };
        let dir = std::env::temp_dir().join(format!("wyd-captura-morto-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("cli-state.json"),
            format!("{{\"control\":\"127.0.0.1:{porta}\"}}"),
        )
        .unwrap();

        let erro = responder(&args_da_sessao(&dir, "status"), "status").unwrap_err();
        assert!(erro.contains(&porta.to_string()), "erro: {erro}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn argumentos(cmd: &Command) -> Vec<String> {
        cmd.get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect()
    }

    fn valor_de(args: &[String], nome: &str) -> Option<String> {
        let i = args.iter().position(|a| a == nome)?;
        args.get(i + 1).cloned()
    }

    #[test]
    fn comando_do_ecap_leva_identidade_e_enderecos() {
        let dir = PathBuf::from("/cap/s1");
        let cmd = comando_do_ecap(&SessaoEcap {
            ecap: Path::new("/bin/wyd-capture-endpoint"),
            raiz: "/cap",
            peer: "127.0.0.1:9000",
            cenario: "A1",
            sessao: "s1",
            listen: "127.0.0.1:8281",
            dir: &dir,
            cliente: "/cliente/WYD.exe",
            sha_antes: "abc123",
            tamanho: 42,
            operador: "op",
        });

        let args = argumentos(&cmd);
        assert_eq!(valor_de(&args, "--capture-root").as_deref(), Some("/cap"));
        assert_eq!(valor_de(&args, "--peer").as_deref(), Some("127.0.0.1:9000"));
        assert_eq!(valor_de(&args, "--scenario").as_deref(), Some("A1"));
        assert_eq!(valor_de(&args, "--session-id").as_deref(), Some("s1"));
        assert_eq!(
            valor_de(&args, "--listen").as_deref(),
            Some("127.0.0.1:8281")
        );
        assert_eq!(valor_de(&args, "--control").as_deref(), Some("127.0.0.1:0"));
        assert_eq!(
            valor_de(&args, "--client").as_deref(),
            Some("/cliente/WYD.exe")
        );
        assert_eq!(
            valor_de(&args, "--client-sha256").as_deref(),
            Some("abc123")
        );
        assert_eq!(valor_de(&args, "--client-size").as_deref(), Some("42"));
        assert_eq!(valor_de(&args, "--operator").as_deref(), Some("op"));
        let eventos = valor_de(&args, "--events").expect("events");
        assert!(eventos.ends_with("events.jsonl"), "events: {eventos}");
    }

    #[test]
    fn estado_da_sessao_publica_os_campos_do_contrato() {
        let preparo = adapters::Preparo {
            client_dir: PathBuf::from("/cliente"),
            backup_dir: PathBuf::from("/cap/s1/originais"),
            serverlist_sha256_antes: "a1".into(),
            serverlist_sha256_depois: "d1".into(),
            sn_sha256_antes: "a2".into(),
            sn_sha256_depois: "d2".into(),
        };
        let json = estado_da_sessao(&EstadoDaSessao {
            pid: 7,
            listen: "127.0.0.1:8281",
            controle: "127.0.0.1:5556",
            captura: "/cap/s1/capture.wydcap",
            eventos: "/cap/s1/events.jsonl",
            sessao: "s1",
            cliente: "/cliente/WYD.exe",
            sha_antes: "abc123",
            tamanho: 42,
            peer: "127.0.0.1:9000",
            peer_pid: 99,
            peer_spawned: true,
            operador: "op",
            cenario: "A1",
            inicio_utc: "2026-12-04T15:00:00Z",
            adaptador: adapters::ADAPTADOR,
            preparo: Some(&preparo),
        });

        let pares = estado_de_linha(&json);
        assert_eq!(campo(&pares, "pid").as_deref(), Some("7"));
        assert_eq!(campo(&pares, "control").as_deref(), Some("127.0.0.1:5556"));
        assert_eq!(
            campo(&pares, "capture").as_deref(),
            Some("/cap/s1/capture.wydcap")
        );
        assert_eq!(campo(&pares, "peer_pid").as_deref(), Some("99"));
        assert_eq!(campo(&pares, "peer_spawned").as_deref(), Some("true"));
        assert_eq!(
            campo(&pares, "adapter").as_deref(),
            Some(adapters::ADAPTADOR)
        );
        assert_eq!(campo(&pares, "client_dir").as_deref(), Some("/cliente"));
        assert_eq!(
            campo(&pares, "backup").as_deref(),
            Some("/cap/s1/originais")
        );
        assert_eq!(
            campo(&pares, "serverlist_sha256_depois").as_deref(),
            Some("d1")
        );
        assert_eq!(campo(&pares, "sn_sha256_antes").as_deref(), Some("a2"));
        // O caminho gravado passa por `json_str` e volta por `json_unesc`.
        assert_eq!(
            json_unesc(&campo(&pares, "client").unwrap()),
            "/cliente/WYD.exe"
        );
    }

    #[test]
    fn estado_da_sessao_sem_adaptador_deixa_campos_vazios() {
        let json = estado_da_sessao(&EstadoDaSessao {
            pid: 1,
            listen: "127.0.0.1:8281",
            controle: "127.0.0.1:5556",
            captura: "/cap/capture.wydcap",
            eventos: "/cap/events.jsonl",
            sessao: "sessao",
            cliente: "",
            sha_antes: "",
            tamanho: 0,
            peer: "127.0.0.1:9000",
            peer_pid: 0,
            peer_spawned: false,
            operador: "operador",
            cenario: "A1",
            inicio_utc: "2026-12-04T15:00:00Z",
            adaptador: "",
            preparo: None,
        });
        let pares = estado_de_linha(&json);
        assert_eq!(campo(&pares, "peer_spawned").as_deref(), Some("false"));
        assert_eq!(campo(&pares, "adapter").as_deref(), Some(""));
        assert_eq!(campo(&pares, "client_dir").as_deref(), Some(""));
        assert_eq!(campo(&pares, "sn_sha256_depois").as_deref(), Some(""));
    }

    #[test]
    fn start_exige_raiz_e_ecap_antes_de_tocar_em_processo() {
        let sem_raiz = vec!["wyd-captura".to_string(), "start".to_string()];
        let erro = iniciar(&sem_raiz).unwrap_err();
        assert!(erro.contains("--capture-root"), "erro: {erro}");

        let sem_ecap = vec![
            "wyd-captura".to_string(),
            "start".to_string(),
            "--capture-root".to_string(),
            std::env::temp_dir().display().to_string(),
        ];
        let erro = iniciar(&sem_ecap).unwrap_err();
        assert!(erro.contains("--ecap"), "erro: {erro}");
    }

    #[test]
    fn start_recusa_captura_existente_e_cliente_ausente() {
        let raiz = std::env::temp_dir().join(format!("wyd-captura-start-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&raiz);
        std::fs::create_dir_all(raiz.join("sessao")).unwrap();

        let args = vec![
            "wyd-captura".to_string(),
            "start".to_string(),
            "--capture-root".to_string(),
            raiz.display().to_string(),
            "--ecap".to_string(),
            "/bin/ecap".to_string(),
        ];
        let erro = iniciar(&args).unwrap_err();
        assert!(erro.contains("--client é obrigatório"), "erro: {erro}");

        std::fs::write(raiz.join("sessao/capture.wydcap"), b"antigo").unwrap();
        let erro = iniciar(&args).unwrap_err();
        assert!(erro.contains("já existe captura"), "erro: {erro}");
        let _ = std::fs::remove_dir_all(&raiz);
    }

    #[test]
    fn start_recusa_client_dir_ja_adaptado_ou_compartilhado_entre_sessoes() {
        let raiz =
            std::env::temp_dir().join(format!("wyd-captura-clientdir-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&raiz);
        std::fs::create_dir_all(&raiz).unwrap();
        let cliente_dir = cliente_para_adaptar(&raiz);
        let cliente = cliente_dir.join("WYD.exe");
        std::fs::write(&cliente, b"build-7662").unwrap();
        let base = |sessao: &str| {
            vec![
                "wyd-captura".to_string(),
                "start".to_string(),
                "--capture-root".to_string(),
                raiz.display().to_string(),
                "--session-id".to_string(),
                sessao.to_string(),
                "--client".to_string(),
                cliente.display().to_string(),
                "--client-dir".to_string(),
                cliente_dir.display().to_string(),
                "--adapter".to_string(),
                adapters::ADAPTADOR.to_string(),
                "--peer".to_string(),
                "127.0.0.1:9".to_string(),
                "--ecap".to_string(),
                "nao-existe".to_string(),
            ]
        };

        let sessao_aberta = raiz.join("s1");
        std::fs::create_dir_all(&sessao_aberta).unwrap();
        std::fs::write(
            sessao_aberta.join("cli-state.json"),
            format!(
                "{{\"session_id\":\"s1\",\"client_dir\":\"{}\"}}",
                json_str(&cliente_dir.display().to_string())
            ),
        )
        .unwrap();
        let erro = iniciar(&base("s2")).unwrap_err();
        assert!(
            erro.contains("compartilhado entre duas sessões"),
            "erro: {erro}"
        );

        adapters::preparar(&cliente_dir, &raiz.join("originais"), "127.0.0.1").unwrap();
        let erro = iniciar(&base("s3")).unwrap_err();
        assert!(erro.contains("já adaptado"), "erro: {erro}");
        let _ = std::fs::remove_dir_all(&raiz);
    }

    #[test]
    fn start_recusa_adaptador_desconhecido_e_listen_fora_do_padrao() {
        let raiz = std::env::temp_dir().join(format!("wyd-captura-adapter-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&raiz);
        std::fs::create_dir_all(&raiz).unwrap();
        let cliente = raiz.join("WYD.exe");
        std::fs::write(&cliente, b"build-7662").unwrap();
        let base = vec![
            "wyd-captura".to_string(),
            "start".to_string(),
            "--capture-root".to_string(),
            raiz.display().to_string(),
            "--ecap".to_string(),
            "/bin/ecap".to_string(),
            "--client".to_string(),
            cliente.display().to_string(),
        ];

        let mut desconhecido = base.clone();
        desconhecido.push("--adapter".to_string());
        desconhecido.push("outro".to_string());
        let erro = iniciar(&desconhecido).unwrap_err();
        assert!(erro.contains("adaptador desconhecido"), "erro: {erro}");

        let mut porta_errada = base.clone();
        porta_errada.push("--adapter".to_string());
        porta_errada.push(adapters::ADAPTADOR.to_string());
        porta_errada.push("--listen".to_string());
        porta_errada.push("127.0.0.1:9999".to_string());
        let erro = iniciar(&porta_errada).unwrap_err();
        assert!(erro.contains("8281"), "erro: {erro}");
        let _ = std::fs::remove_dir_all(&raiz);
    }

    #[test]
    fn verify_aceita_bruto_completo_e_reprova_arquivo_ausente() {
        let dir = std::env::temp_dir().join(format!("wyd-captura-verify-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let cliente = dir.join("WYD.exe");
        std::fs::write(&cliente, b"build-7662").unwrap();
        let (sha, tamanho) = hash_cliente(&cliente).unwrap();
        let caminho = dir.join("capture.wydcap");
        {
            use wyd_server::adaptador::captura::ecap::{Cabecalho, Gravador};
            let cabecalho = Cabecalho {
                session_id: "s1".into(),
                scenario: "A1".into(),
                started_at_utc: "2026-12-03T00:00:00Z".into(),
                client_path: cliente.display().to_string(),
                client_sha256: sha.clone(),
                client_size: tamanho,
                ecap_version: "0.1.0".into(),
                peer_kind: "A".into(),
                peer_endpoint: "127.0.0.1:9000".into(),
                listen_endpoint: "127.0.0.1:8281".into(),
                operator: "op".into(),
                capture_tool_version: "0.1.0".into(),
            };
            let mut g = Gravador::criar(&caminho, &cabecalho).unwrap();
            g.marca("capture_start").unwrap();
            g.marca("capture_stop").unwrap();
            g.fim(true, "stop", &sha).unwrap();
        }

        let args = vec![
            "wyd-captura".to_string(),
            "verify".to_string(),
            "--capture".to_string(),
            caminho.display().to_string(),
        ];
        assert!(verificar(&args).unwrap());

        let ausente = vec![
            "wyd-captura".to_string(),
            "verify".to_string(),
            "--capture".to_string(),
            dir.join("nao-existe.wydcap").display().to_string(),
        ];
        assert!(!verificar(&ausente).unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn restore_recusa_sessao_sem_adaptador() {
        let dir = std::env::temp_dir().join(format!("wyd-captura-restore-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("cli-state.json"),
            "{\"session_id\":\"s1\",\"capture\":\"/cap/capture.wydcap\"}",
        )
        .unwrap();

        let erro = restaurar(&args_da_sessao(&dir, "restore")).unwrap_err();
        assert!(erro.contains("sem adaptador"), "erro: {erro}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn status_le_a_linha_do_canal_de_controle() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let control = listener.local_addr().unwrap().to_string();
        let servidor = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut pedido = String::new();
            let _ = BufReader::new(&s).read_line(&mut pedido);
            s.write_all(b"{\"event\":\"status\",\"state\":\"closed\"}\n")
                .unwrap();
            pedido
        });

        let dir = std::env::temp_dir().join(format!("wyd-captura-status-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("cli-state.json"),
            format!("{{\"control\":\"{control}\"}}"),
        )
        .unwrap();

        status(&args_da_sessao(&dir, "status")).unwrap();
        let pedido = servidor.join().unwrap();
        assert_eq!(pedido.trim_end(), "status");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn status_reprova_sessao_sem_canal_de_controle() {
        let dir = std::env::temp_dir().join(format!("wyd-captura-semcanal-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let erro = status(&args_da_sessao(&dir, "status")).unwrap_err();
        assert!(erro.contains("canal de controle"), "erro: {erro}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn args_da_sessao(dir: &Path, comando: &str) -> Vec<String> {
        vec![
            "wyd-captura".to_string(),
            comando.to_string(),
            "--session-dir".to_string(),
            dir.display().to_string(),
        ]
    }

    #[test]
    fn stop_restaura_serverlist_e_sn_do_backup() {
        let dir = std::env::temp_dir().join(format!("wyd-captura-restaura-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let cliente_dir = cliente_para_adaptar(&dir);
        let original = sha_arquivo(&cliente_dir.join("serverlist.bin")).unwrap();
        let original_sn = sha_arquivo(&cliente_dir.join("sn.bin")).unwrap();

        let p = adapters::preparar(&cliente_dir, &dir.join("originais"), "127.0.0.1").unwrap();
        assert_ne!(
            sha_arquivo(&cliente_dir.join("serverlist.bin")).unwrap(),
            original,
            "o adaptador precisa ter mudado o serverlist"
        );
        sessao_capturada(&dir, &cliente_dir, "127.0.0.1:1");

        fechar_sessao(&args_da_sessao(&dir, "stop")).unwrap();

        assert_eq!(
            sha_arquivo(&cliente_dir.join("serverlist.bin")).unwrap(),
            original
        );
        assert_eq!(
            sha_arquivo(&cliente_dir.join("sn.bin")).unwrap(),
            original_sn
        );
        assert_eq!(p.serverlist_sha256_antes, original);
        let ficha = std::fs::read_to_string(dir.join("ficha.md")).unwrap();
        assert!(
            ficha.contains("| Restauração automática | sim: serverlist.bin, sn.bin |"),
            "faltou a restauração na ficha:\n{ficha}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Filho que termina sozinho: é o que o `start` vê quando o ECAP fecha por timeout.
    fn filho_que_encerra() -> std::process::Child {
        #[cfg(windows)]
        {
            std::process::Command::new("cmd")
                .args(["/C", "exit 0"])
                .spawn()
                .unwrap()
        }
        #[cfg(not(windows))]
        {
            std::process::Command::new("sh")
                .args(["-c", "exit 0"])
                .spawn()
                .unwrap()
        }
    }

    #[test]
    fn timeout_do_ecap_fecha_e_restaura_o_cliente() {
        // Timeout (`sem_cliente`) = ECAP encerra sozinho, sem `stop`: o `start` tem de fechar a
        // sessão e repor os originais, senão o backup da sessão seguinte nasce do arquivo adaptado.
        let dir = std::env::temp_dir().join(format!("wyd-captura-timeout-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let cliente_dir = cliente_para_adaptar(&dir);
        let original = sha_arquivo(&cliente_dir.join("serverlist.bin")).unwrap();
        let original_sn = sha_arquivo(&cliente_dir.join("sn.bin")).unwrap();

        adapters::preparar(&cliente_dir, &dir.join("originais"), "127.0.0.1").unwrap();
        assert_ne!(
            sha_arquivo(&cliente_dir.join("serverlist.bin")).unwrap(),
            original,
            "o adaptador precisa ter mudado o serverlist"
        );
        sessao_capturada(&dir, &cliente_dir, "127.0.0.1:1");

        let mut filho = filho_que_encerra();
        fechar_quando_o_ecap_sair(&mut filho, &args_da_sessao(&dir, "start")).unwrap();

        assert_eq!(
            sha_arquivo(&cliente_dir.join("serverlist.bin")).unwrap(),
            original,
            "o fechamento por timeout tem de repor o hash de antes"
        );
        assert_eq!(
            sha_arquivo(&cliente_dir.join("sn.bin")).unwrap(),
            original_sn
        );
        let ficha = std::fs::read_to_string(dir.join("ficha.md")).unwrap();
        assert!(
            ficha.contains("| Restauração automática | sim: serverlist.bin, sn.bin |"),
            "faltou a restauração na ficha:\n{ficha}"
        );
        assert!(dir.join("capture.sha256").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn abort_restaura_o_cliente_mesmo_sem_ecap() {
        let dir = std::env::temp_dir().join(format!("wyd-captura-abort-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let cliente_dir = cliente_para_adaptar(&dir);
        let original = sha_arquivo(&cliente_dir.join("serverlist.bin")).unwrap();
        adapters::preparar(&cliente_dir, &dir.join("originais"), "127.0.0.1").unwrap();

        // Porta loopback que ninguém escuta: o canal de controle está morto, como depois de uma queda.
        let porta = {
            let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            l.local_addr().unwrap().port()
        };
        sessao_capturada(&dir, &cliente_dir, &format!("127.0.0.1:{porta}"));

        let erro = encerrar_sessao(&args_da_sessao(&dir, "abort"), "abort").unwrap_err();
        assert!(erro.contains("ECAP"), "erro inesperado: {erro}");
        assert_eq!(
            sha_arquivo(&cliente_dir.join("serverlist.bin")).unwrap(),
            original,
            "abort sem ECAP ainda precisa repor o serverlist"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn sha_arquivo(caminho: &Path) -> Result<String, String> {
        sha256_arquivo(caminho).map_err(|e| e.to_string())
    }
}
