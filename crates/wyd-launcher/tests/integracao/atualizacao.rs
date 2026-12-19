//! Download + aplicação do patch (`RF-LCH-003`), do jeito que o botão Atualizar usa.
//!
//! Um servidor HTTP de verdade escuta em `127.0.0.1`: o manifesto declara `url` por arquivo, o
//! [`FonteHttp`] faz a requisição e lê o corpo em blocos, e o `patch::aplicar` confere tamanho e
//! `sha256` antes de escrever. Nada aqui é mock de rede — o caminho é o do launcher, com a única
//! diferença de o manifesto ser montado em memória (a validação de forma recusa `http`, que é o
//! que o teste precisa).

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use wyd_launcher::http::{FonteHttp, Progresso};
use wyd_launcher::manifest::{FileEntry, Manifest};
use wyd_launcher::{aplicar, sha256_hex, PatchError};

const BUILD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// Servidor que responde `caminho -> bytes` e fecha a conexão. Devolve a porta e o log de rotas.
fn servidor(rotas: Vec<(&'static str, Vec<u8>)>) -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta livre");
    let porta = listener.local_addr().expect("endereço").port();
    let mapa: HashMap<String, Vec<u8>> = rotas
        .into_iter()
        .map(|(caminho, bytes)| (caminho.to_string(), bytes))
        .collect();
    let vistos = Arc::new(Mutex::new(Vec::new()));
    let registro = Arc::clone(&vistos);
    thread::spawn(move || {
        for conexao in listener.incoming() {
            let Ok(stream) = conexao else { continue };
            let _ = atender(stream, &mapa, &registro);
        }
    });
    (porta, vistos)
}

fn atender(
    mut stream: TcpStream,
    mapa: &HashMap<String, Vec<u8>>,
    registro: &Arc<Mutex<Vec<String>>>,
) -> std::io::Result<()> {
    let mut leitor = BufReader::new(stream.try_clone()?);
    let mut linha = String::new();
    leitor.read_line(&mut linha)?;
    let caminho = linha.split_whitespace().nth(1).unwrap_or("/").to_string();
    loop {
        let mut cabecalho = String::new();
        if leitor.read_line(&mut cabecalho)? == 0 || cabecalho.trim().is_empty() {
            break;
        }
    }
    registro
        .lock()
        .expect("registro de rotas")
        .push(caminho.clone());
    match mapa.get(&caminho) {
        Some(bytes) => {
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                bytes.len()
            )?;
            stream.write_all(bytes)?;
        }
        None => write!(
            stream,
            "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        )?,
    }
    stream.flush()
}

/// Manifesto com `url` por arquivo, apontando para o servidor de teste.
fn manifesto(base: &str, entradas: &[(&str, &[u8])]) -> Manifest {
    Manifest {
        schema: 1,
        channel: "stable".to_string(),
        version: "1.0.0".to_string(),
        client_build: BUILD.to_string(),
        min_version: "0.9.0".to_string(),
        files: entradas
            .iter()
            .map(|(caminho, bytes)| FileEntry {
                path: (*caminho).to_string(),
                size: bytes.len() as u64,
                sha256: sha256_hex(bytes),
                url: Some(format!("{base}/{caminho}")),
            })
            .collect(),
        key_id: None,
        published_at: None,
    }
}

fn fixtures() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().expect("temporário");
    let raiz = dir.path().join("cliente");
    std::fs::create_dir_all(&raiz).expect("raiz do cliente");
    (dir, raiz)
}

#[test]
fn baixa_pela_url_e_aplica_com_progresso() {
    let tabela = b"tabela de strings nova".to_vec();
    let strdef = b"strdef nova".to_vec();
    let (porta, rotas) = servidor(vec![
        ("/client/UI/tabela.bin", tabela.clone()),
        ("/client/UI/strdef.bin", strdef.clone()),
    ]);
    let base = format!("http://127.0.0.1:{porta}");
    let manifesto = manifesto(
        &base,
        &[
            ("client/UI/tabela.bin", tabela.as_slice()),
            ("client/UI/strdef.bin", strdef.as_slice()),
        ],
    );
    let (_dir, raiz) = fixtures();

    let eventos = Arc::new(Mutex::new(Vec::<Progresso>::new()));
    let coletor = Arc::clone(&eventos);
    let mut fonte = FonteHttp::new(manifesto.files.len())
        .expect("cliente HTTP")
        .com_progresso(move |progresso| {
            coletor.lock().expect("registro").push(progresso);
        });

    let aplicado = aplicar(&manifesto, &mut fonte, &raiz).expect("aplicar");

    assert_eq!(
        aplicado.caminhos,
        vec![
            "client/UI/tabela.bin".to_string(),
            "client/UI/strdef.bin".to_string()
        ]
    );
    assert_eq!(
        std::fs::read(raiz.join("client/UI/tabela.bin")).expect("ler"),
        tabela
    );
    assert_eq!(
        std::fs::read(raiz.join("client/UI/strdef.bin")).expect("ler"),
        strdef
    );

    let rotas = rotas.lock().expect("rotas").clone();
    assert_eq!(
        rotas,
        vec![
            "/client/UI/tabela.bin".to_string(),
            "/client/UI/strdef.bin".to_string()
        ]
    );

    let eventos = eventos.lock().expect("eventos").clone();
    assert!(!eventos.is_empty(), "sem evento de progresso");
    let ultimo = eventos.last().expect("último evento");
    assert_eq!(ultimo.indice, 2);
    assert_eq!(ultimo.total, 2);
    assert_eq!(ultimo.path, "client/UI/strdef.bin");
    // O último evento do arquivo entrega exatamente o tamanho declarado.
    assert_eq!(ultimo.recebidos, ultimo.bytes);
    assert!(eventos
        .iter()
        .any(|evento| evento.indice == 1 && evento.recebidos == 0));
}

#[test]
fn bytes_divergentes_recusam_o_patch_sem_escrever() {
    // Mesmo tamanho, bytes diferentes: passa na conferência de tamanho e reprova no `sha256`.
    let declarado = b"conteudo declarado".to_vec();
    let (porta, _rotas) = servidor(vec![(
        "/client/UI/tabela.bin",
        b"conteudo adulterad".to_vec(),
    )]);
    let base = format!("http://127.0.0.1:{porta}");
    let manifesto = manifesto(&base, &[("client/UI/tabela.bin", declarado.as_slice())]);
    let (_dir, raiz) = fixtures();

    let mut fonte = FonteHttp::new(1).expect("cliente HTTP");
    let erro = aplicar(&manifesto, &mut fonte, &raiz).expect_err("recusar");

    assert!(matches!(erro, PatchError::Hash { .. }), "erro: {erro}");
    assert!(!raiz.join("client").exists(), "nada deveria ser escrito");
}

#[test]
fn arquivo_sem_url_e_recusado_com_o_caminho() {
    let bytes = b"x";
    let mut manifesto = manifesto("http://127.0.0.1:9", &[("client/a.bin", bytes.as_slice())]);
    manifesto.files[0].url = None;
    let (_dir, raiz) = fixtures();

    let mut fonte = FonteHttp::new(1).expect("cliente HTTP");
    let erro = aplicar(&manifesto, &mut fonte, &raiz).expect_err("recusar");
    let texto = erro.to_string();
    assert!(matches!(erro, PatchError::Fonte { .. }), "erro: {texto}");
    assert!(texto.contains("client/a.bin"), "texto: {texto}");
    assert!(texto.contains("sem url"), "texto: {texto}");
    assert!(!raiz.join("client").exists());
}

#[test]
fn http_fora_de_loopback_e_recusado_antes_da_rede() {
    let bytes = b"x";
    let manifesto = manifesto(
        "http://exemplo.invalid",
        &[("client/a.bin", bytes.as_slice())],
    );
    let (_dir, raiz) = fixtures();

    let mut fonte = FonteHttp::new(1).expect("cliente HTTP");
    let erro = aplicar(&manifesto, &mut fonte, &raiz).expect_err("recusar");
    assert!(matches!(erro, PatchError::Fonte { .. }), "erro: {erro}");
    assert!(erro.to_string().contains("esperado https"), "erro: {erro}");
}

#[test]
fn resposta_404_vira_erro_da_fonte() {
    let declarado = b"qualquer".to_vec();
    let (porta, _rotas) = servidor(vec![]);
    let base = format!("http://127.0.0.1:{porta}");
    let manifesto = manifesto(&base, &[("client/ausente.bin", declarado.as_slice())]);
    let (_dir, raiz) = fixtures();

    let mut fonte = FonteHttp::new(1).expect("cliente HTTP");
    let erro = aplicar(&manifesto, &mut fonte, &raiz).expect_err("recusar");
    assert!(error_contem(&erro, "404"), "erro: {erro}");
}

#[test]
fn corpo_acima_do_tamanho_declarado_e_recusado_como_erro_da_fonte() {
    let declarado = b"abc".to_vec();
    let enviado = vec![b'x'; 64 * 1024];
    let (porta, _rotas) = servidor(vec![("/client/UI/tabela.bin", enviado)]);
    let base = format!("http://127.0.0.1:{porta}");
    let manifesto = manifesto(&base, &[("client/UI/tabela.bin", declarado.as_slice())]);
    let (_dir, raiz) = fixtures();

    let mut fonte = FonteHttp::new(1).expect("cliente HTTP");
    let erro = aplicar(&manifesto, &mut fonte, &raiz).expect_err("recusar");

    assert!(
        matches!(&erro, PatchError::Fonte { fonte, .. } if fonte.kind() == std::io::ErrorKind::InvalidData),
        "erro: {erro}"
    );
    let texto = erro.to_string();
    assert!(texto.contains("3 bytes declarados"), "erro: {texto}");
    assert!(texto.contains("client/UI/tabela.bin"), "erro: {texto}");
    assert!(!raiz.join("client").exists(), "nada deveria ser escrito");
}

#[test]
fn tempo_limite_curto_reprova_sem_travar() {
    // Servidor que aceita e nunca responde: o cliente desiste no tempo limite.
    let listener = TcpListener::bind("127.0.0.1:0").expect("porta livre");
    let porta = listener.local_addr().expect("endereço").port();
    thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buffer = [0u8; 128];
            while matches!(stream.read(&mut buffer), Ok(n) if n > 0) {}
        }
    });

    let declarado = b"nunca chega".to_vec();
    let base = format!("http://127.0.0.1:{porta}");
    let manifesto = manifesto(&base, &[("client/a.bin", declarado.as_slice())]);
    let (_dir, raiz) = fixtures();

    let mut fonte = FonteHttp::com_tempo_limite(1, Duration::from_millis(150)).expect("cliente");
    let erro = aplicar(&manifesto, &mut fonte, &raiz).expect_err("estourar");
    assert!(matches!(erro, PatchError::Fonte { .. }), "erro: {erro}");
}

/// O texto do erro de fonte carrega a mensagem de I/O como texto, então a checagem é textual.
fn error_contem(erro: &PatchError, agulha: &str) -> bool {
    erro.to_string().contains(agulha)
}
