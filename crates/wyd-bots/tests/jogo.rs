//! Cenários de jogo da `B5` contra o servidor CPSock real em loopback.
//!
//! Prova login e movimento com feliz, recusa e isolamento, inclusive o caminho
//! feliz da CLI; a persistência de sessão e a presença no mundo são fixtures
//! mínimas, sem `sleep`.

mod jogo {
    pub mod suporte;
}

use std::process::{Command, Output};
use std::time::Duration;

use wyd_bots::adaptador::ambiente::local::AmbienteLocal;
use wyd_bots::adaptador::cliente::cpsock::ClienteCpsock;
use wyd_bots::adaptador::relatorio::texto;
use wyd_bots::aplicacao::{executar_login, executar_movimento};
use wyd_bots::modelo::cenario::{CenarioLogin, CenarioMovimento};
use wyd_bots::porta::ambiente::Alvo;
use wyd_server::dominio::login::Desfecho;

use jogo::suporte::{personagem, servidor_login, servidor_movimento};

const PRAZO: Duration = Duration::from_secs(2);
const SENHA_SECRETA: &str = "segredo-nao-pode-vazar";

fn executar_cli_em(alvo: &str, args: &[&str], conta: Option<&str>, senha: Option<&str>) -> Output {
    let mut comando = Command::new(env!("CARGO_BIN_EXE_wyd-bots"));
    comando
        .args(args)
        .env_remove("WYD_BOTS_CONTA")
        .env_remove("WYD_BOTS_SENHA")
        .env("WYD_BOTS_ALVO", alvo);
    if let Some(conta) = conta {
        comando.env("WYD_BOTS_CONTA", conta);
    }
    if let Some(senha) = senha {
        comando.env("WYD_BOTS_SENHA", senha);
    }
    comando.output().expect("executa wyd-bots")
}

fn executar_cli(args: &[&str], conta: Option<&str>, senha: Option<&str>) -> Output {
    executar_cli_em("127.0.0.1:1", args, conta, senha)
}

fn sem_segredo(saida: &Output) -> String {
    let texto = format!(
        "{}{}",
        String::from_utf8_lossy(&saida.stdout),
        String::from_utf8_lossy(&saida.stderr)
    );
    assert!(
        !texto.contains(SENHA_SECRETA),
        "saída não pode expor senha: {texto}"
    );
    texto
}

fn alvo(endereco: std::net::SocketAddr) -> Alvo {
    Alvo::parse(&endereco.to_string()).expect("alvo")
}

fn cliente_e_relogio(endereco: std::net::SocketAddr) -> (ClienteCpsock, AmbienteLocal) {
    let alvo = alvo(endereco);
    (ClienteCpsock::novo(alvo), AmbienteLocal::novo(alvo))
}

#[test]
fn login_feliz_recusa_e_isolamento_contra_servidor_real() {
    let (endereco, servidor) = servidor_login(3);
    let (cliente, relogio) = cliente_e_relogio(endereco);

    let feliz = executar_login::executar(
        &cliente,
        "teste01",
        "teste1234",
        CenarioLogin {
            esperado_aceito: true,
        },
        PRAZO,
        &relogio,
    );
    assert!(feliz.passou(), "{}", texto::formatar_login(&feliz));
    assert_eq!(feliz.obtido_aceito, Some(true));

    let recusa = executar_login::executar(
        &cliente,
        "teste01",
        "errada1234",
        CenarioLogin {
            esperado_aceito: false,
        },
        PRAZO,
        &relogio,
    );
    assert!(recusa.passou(), "{}", texto::formatar_login(&recusa));
    assert_eq!(recusa.obtido_aceito, Some(false));

    let isolado = executar_login::executar(
        &cliente,
        "teste01",
        "teste1234",
        CenarioLogin {
            esperado_aceito: true,
        },
        PRAZO,
        &relogio,
    );
    assert!(isolado.passou(), "{}", texto::formatar_login(&isolado));
    let relatorio_feliz = texto::formatar_login(&feliz);
    assert!(!relatorio_feliz.contains("teste01"));
    assert!(!relatorio_feliz.contains("teste1234"));

    let desfechos = servidor.join().expect("servidor");
    assert!(matches!(desfechos[0], Ok(Desfecho::Aceita { .. })));
    assert!(matches!(desfechos[1], Ok(Desfecho::Recusada { .. })));
    assert!(matches!(desfechos[2], Ok(Desfecho::Aceita { .. })));
}

#[test]
fn cli_login_e_movimento_recusam_credencial_ausente_sem_expor_senha() {
    let login = executar_cli(&["login"], None, Some(SENHA_SECRETA));
    assert!(!login.status.success());
    let texto = sem_segredo(&login);
    assert!(texto.contains("motivo=credencial"), "{texto}");
    assert!(texto.contains("WYD_BOTS_CONTA ausente"), "{texto}");

    let movimento = executar_cli(&["movimento", "0", "1", "2"], None, Some(SENHA_SECRETA));
    assert!(!movimento.status.success());
    let texto = sem_segredo(&movimento);
    assert!(texto.contains("motivo=credencial"), "{texto}");
    assert!(texto.contains("WYD_BOTS_CONTA ausente"), "{texto}");
}

#[test]
fn cli_movimento_recusa_argumentos_invalidos_sem_expor_senha() {
    for args in [
        vec!["movimento", "0", "x", "1"],
        vec!["movimento", "0", "1"],
        vec!["movimento", "40000", "1", "2"],
    ] {
        let saida = executar_cli(&args, Some("teste01"), Some(SENHA_SECRETA));
        assert!(!saida.status.success());
        let texto = sem_segredo(&saida);
        assert!(texto.contains("motivo=uso"), "{texto}");
        assert!(texto.contains("movimento <slot> <x> <y>"), "{texto}");
    }
}

#[test]
fn movimento_feliz_recusa_e_isolamento_contra_servidor_real() {
    let (endereco, servidor, presenca) = servidor_movimento(3, vec![personagem(0, "Heroi", 33)]);
    let (cliente, relogio) = cliente_e_relogio(endereco);

    let feliz = executar_movimento::executar(
        &cliente,
        "teste01",
        "teste1234",
        CenarioMovimento {
            slot: 0,
            tick: 77,
            destino_x: 7,
            destino_y: 8,
            esperado_concluido: true,
        },
        PRAZO,
        &relogio,
    );
    assert!(feliz.passou(), "{}", texto::formatar_movimento(&feliz));
    assert_eq!(feliz.tick, Some(77));
    assert_eq!((feliz.pos_x, feliz.pos_y), (Some(7), Some(8)));
    let relatorio_feliz = texto::formatar_movimento(&feliz);
    assert!(!relatorio_feliz.contains("teste01"));
    assert!(!relatorio_feliz.contains("teste1234"));

    let recusa = executar_movimento::executar(
        &cliente,
        "teste01",
        "teste1234",
        CenarioMovimento {
            slot: 2,
            tick: 78,
            destino_x: 1,
            destino_y: 2,
            esperado_concluido: false,
        },
        PRAZO,
        &relogio,
    );
    assert!(recusa.passou(), "{}", texto::formatar_movimento(&recusa));
    assert_eq!(recusa.obtido_concluido, Some(false));

    let isolado = executar_movimento::executar(
        &cliente,
        "teste01",
        "teste1234",
        CenarioMovimento {
            slot: 0,
            tick: 79,
            destino_x: 3,
            destino_y: 4,
            esperado_concluido: true,
        },
        PRAZO,
        &relogio,
    );
    assert!(isolado.passou(), "{}", texto::formatar_movimento(&isolado));
    assert_eq!(isolado.tick, Some(79));

    let desfechos = servidor.join().expect("servidor");
    assert!(desfechos
        .iter()
        .all(|item| matches!(item, Ok(Desfecho::Aceita { .. }))));
    assert_eq!(presenca.entradas.lock().expect("entradas").len(), 2);
    let movimentos = presenca.movimentos.lock().expect("movimentos");
    assert_eq!(movimentos.len(), 2);
    assert_eq!((movimentos[0].1.x, movimentos[0].1.y), (7, 8));
    assert_eq!((movimentos[1].1.x, movimentos[1].1.y), (3, 4));
    assert_eq!(
        *presenca.velocidades.lock().expect("velocidades"),
        vec![1, 1],
        "o servidor deriva a velocidade do attack_run (0 -> 1) e registra a velocidade efetiva no mundo"
    );
    assert_eq!(presenca.saidas.lock().expect("saídas").len(), 3);
}

#[test]
fn cli_login_e_movimento_passam_contra_servidor_real() {
    let (endereco, servidor) = servidor_login(1);
    let saida = executar_cli_em(
        &endereco.to_string(),
        &["login"],
        Some("teste01"),
        Some("teste1234"),
    );
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let texto = sem_segredo(&saida);
    assert!(
        texto.contains("login;esperado=aceito;obtido=aceito"),
        "{texto}"
    );
    assert!(!texto.contains("teste01"), "{texto}");
    assert!(!texto.contains("teste1234"), "{texto}");
    servidor.join().expect("servidor");

    let (endereco, servidor, presenca) = servidor_movimento(1, vec![personagem(0, "Heroi", 33)]);
    let saida = executar_cli_em(
        &endereco.to_string(),
        &["movimento", "0", "7", "8"],
        Some("teste01"),
        Some("teste1234"),
    );
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let texto = sem_segredo(&saida);
    assert!(
        texto.contains("movimento;esperado=concluido;obtido=concluido;tick=1;pos_x=7;pos_y=8"),
        "{texto}"
    );
    assert!(!texto.contains("teste01"), "{texto}");
    assert!(!texto.contains("teste1234"), "{texto}");
    servidor.join().expect("servidor");
    assert_eq!(presenca.entradas.lock().expect("entradas").len(), 1);
    assert_eq!(presenca.movimentos.lock().expect("movimentos").len(), 1);
    assert_eq!(*presenca.velocidades.lock().expect("velocidades"), vec![1]);
}
