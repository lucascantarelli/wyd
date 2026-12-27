use super::*;
use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;

fn atender<F>(servidor: F) -> (String, mpsc::Sender<()>, thread::JoinHandle<()>)
where
    F: FnOnce(&mut TcpStream) + Send + 'static,
{
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endereco = listener.local_addr().unwrap().to_string();
    let (tx, rx) = mpsc::channel();
    let thread = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        servidor(&mut stream);
        let _ = rx.recv_timeout(Duration::from_secs(2));
    });
    (endereco, tx, thread)
}

fn pedido(stream: &TcpStream) -> String {
    let mut linha = String::new();
    let _ = BufReader::new(stream).read_line(&mut linha);
    linha
}

#[test]
fn devolve_a_linha_e_fecha_no_newline() {
    let (endereco, liberar, servidor) = atender(|stream| {
        let linha = pedido(stream);
        assert_eq!(linha.trim_end(), "mark capture_start");
        stream.write_all(b"ok\n").unwrap();
    });
    let resposta = responder(
        &endereco,
        "mark capture_start",
        ConfiguracaoControle::padrao(),
    )
    .expect("ack");
    assert_eq!(resposta, "ok");
    let _ = liberar.send(());
    servidor.join().unwrap();
}

#[test]
fn resposta_vazia_quando_o_servidor_fecha_sem_ack() {
    let (endereco, liberar, servidor) = atender(|stream| {
        let _ = pedido(stream);
    });
    let resposta = responder(&endereco, "status", ConfiguracaoControle::padrao())
        .expect("EOF sem ack é resposta vazia");
    assert!(resposta.is_empty());
    let _ = liberar.send(());
    servidor.join().unwrap();
}

#[test]
fn prazo_de_leitura_esgotado_sem_resposta() {
    let (endereco, liberar, servidor) = atender(|stream| {
        let _ = pedido(stream);
    });
    let config = ConfiguracaoControle {
        prazo_leitura: Duration::from_millis(50),
        prazo_total: Duration::from_secs(1),
        ..ConfiguracaoControle::padrao()
    };
    let erro = responder(&endereco, "status", config).unwrap_err();
    assert_eq!(erro, ErroControle::PrazoLeitura);
    let _ = liberar.send(());
    servidor.join().unwrap();
}

#[test]
fn prazo_total_vence_mesmo_com_leitura_maior() {
    let (endereco, liberar, servidor) = atender(|stream| {
        let _ = pedido(stream);
        let _ = stream.write_all(b"{\"event\":\"status\"");
    });
    let config = ConfiguracaoControle {
        prazo_leitura: Duration::from_secs(1),
        prazo_total: Duration::from_millis(80),
        ..ConfiguracaoControle::padrao()
    };
    let erro = responder(&endereco, "status", config).unwrap_err();
    assert_eq!(erro, ErroControle::PrazoTotal);
    let _ = liberar.send(());
    servidor.join().unwrap();
}

#[test]
fn prazo_de_conexao_zero_reprova_antes_de_conectar() {
    let config = ConfiguracaoControle {
        prazo_conexao: Duration::ZERO,
        ..ConfiguracaoControle::padrao()
    };
    assert_eq!(
        responder("127.0.0.1:9", "status", config).unwrap_err(),
        ErroControle::PrazoConexao
    );
}

#[test]
fn prazo_total_zero_reprova_antes_de_conectar() {
    let config = ConfiguracaoControle {
        prazo_total: Duration::ZERO,
        ..ConfiguracaoControle::padrao()
    };
    assert_eq!(
        responder("127.0.0.1:9", "status", config).unwrap_err(),
        ErroControle::PrazoTotal
    );
}

#[test]
fn conexao_recusada_e_erro_tipificado() {
    let porta = {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap().port()
    };
    let erro = responder(
        &format!("127.0.0.1:{porta}"),
        "status",
        ConfiguracaoControle::padrao(),
    )
    .unwrap_err();
    assert!(matches!(erro, ErroControle::Conexao(_)), "erro: {erro}");
}

#[test]
fn prazo_de_escrita_esgotado_com_socket_bloqueado() {
    let (endereco, liberar, servidor) = atender(|_stream| {});
    let config = ConfiguracaoControle {
        prazo_escrita: Duration::from_millis(50),
        prazo_total: Duration::from_secs(1),
        ..ConfiguracaoControle::padrao()
    };
    let comando = "x".repeat(16 * 1024 * 1024);
    let erro = responder(&endereco, &comando, config).unwrap_err();
    assert_eq!(erro, ErroControle::PrazoEscrita);
    let _ = liberar.send(());
    servidor.join().unwrap();
}

#[test]
fn resposta_acima_do_limite_reprova() {
    let (endereco, liberar, servidor) = atender(|stream| {
        let _ = pedido(stream);
        let _ = stream.write_all(b"123456789");
    });
    let config = ConfiguracaoControle {
        limite_resposta: 8,
        ..ConfiguracaoControle::padrao()
    };
    assert_eq!(
        responder(&endereco, "status", config).unwrap_err(),
        ErroControle::RespostaGrande { limite: 8 }
    );
    let _ = liberar.send(());
    servidor.join().unwrap();
}

#[test]
fn resposta_invalida_em_utf8_reprova() {
    let (endereco, liberar, servidor) = atender(|stream| {
        let _ = pedido(stream);
        let _ = stream.write_all(b"\xff\n");
    });
    assert_eq!(
        responder(&endereco, "status", ConfiguracaoControle::padrao()).unwrap_err(),
        ErroControle::RespostaInvalida
    );
    let _ = liberar.send(());
    servidor.join().unwrap();
}

#[test]
fn erro_de_prazo_tem_mensagem_estavel() {
    assert_eq!(
        ErroControle::PrazoConexao.to_string(),
        "prazo de conexão esgotado"
    );
    assert_eq!(
        ErroControle::PrazoEscrita.to_string(),
        "prazo de escrita esgotado"
    );
    assert_eq!(
        ErroControle::PrazoLeitura.to_string(),
        "prazo de leitura esgotado"
    );
    assert_eq!(ErroControle::PrazoTotal.to_string(), "prazo total esgotado");
    assert_eq!(
        ErroControle::RespostaGrande { limite: 8 }.to_string(),
        "resposta excede o limite de 8 bytes"
    );
}
