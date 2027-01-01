#![allow(dead_code)]

//! Apoio comum dos e2e e dos testes de sistema: monta frames CPSock, lê respostas do processo real
//! e oferece os helpers de DSN, pool e runtime PostgreSQL usados pelos dois alvos.
//!
//! Os testes de instância única, dos dois canais e do processo real usam os mesmos bytes do
//! cliente, a mesma seleção de personagem e a mesma preparação de banco; cada arquivo de caso
//! cuida só do processo e das asserções que lhe pertencem.

use std::env;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::Child;
use std::sync::Mutex;
use std::time::Duration;

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use wyd_protocol::codec::ofuscacao::{decode_in_place, encode_in_place};
use wyd_protocol::payload::autenticacao::{AccountLogin, AccountSecure};
use wyd_protocol::payload::{
    Action, CNFCharacterLogin, CharacterLogin, CreateMob, MessageWhisper, PKInfo, WirePayload,
};
use wyd_protocol::wire::frame::INITCODE;
use wyd_protocol::wire::header::{Header, HEADER_SIZE};
use wyd_protocol::wire::opcode::Opcode;
use wyd_protocol::PROTOCOL_VERSION;

pub(crate) const CONTA: &str = "teste01";
pub(crate) const SENHA: &str = "teste1234";
pub(crate) const CORPO_CNF: usize = 1996;

/// Serializa os e2e que podem usar a mesma conta em um servidor externo.
pub(crate) static LOGIN_COMPARTILHADO: Mutex<()> = Mutex::new(());

/// Serializa o arranque dos e2e que vinculam portas: o lock cobre o bind e o `event=start`, e o
/// teste de reinício o mantém também no intervalo kill→respawn para reutilizar as mesmas portas.
pub(crate) static ARRANQUE: Mutex<()> = Mutex::new(());

/// Guarda RAII de processo filho: mata e espera no `Drop`, inclusive quando o teste falha.
pub(crate) struct ProcessoFilho(Option<Child>);

impl ProcessoFilho {
    pub(crate) fn novo(filho: Child) -> Self {
        Self(Some(filho))
    }

    pub(crate) fn crianca(&mut self) -> &mut Child {
        self.0.as_mut().expect("processo já encerrado")
    }

    pub(crate) fn encerrar(&mut self) {
        if let Some(mut filho) = self.0.take() {
            let _ = filho.kill();
            let _ = filho.wait();
        }
    }
}

impl Drop for ProcessoFilho {
    fn drop(&mut self) {
        self.encerrar();
    }
}

/// Extrai `chave=valor` de uma linha de log do processo.
pub(crate) fn campo_da_linha(linha: &str, chave: &str) -> String {
    linha
        .split_whitespace()
        .find_map(|token| token.strip_prefix(chave))
        .map(str::to_owned)
        .unwrap_or_else(|| panic!("linha sem `{chave}`: {linha}"))
}

/// Monta `_MSG_AccountLogin` com versão e opcode explícitos (ofuscado, `KeyWord` 0).
pub(crate) fn montar_login(conta: &str, senha: &str, versao: i32, opcode: u16) -> Vec<u8> {
    let mut nome = [0u8; 16];
    let n = conta.len().min(16);
    nome[..n].copy_from_slice(&conta.as_bytes()[..n]);
    let mut senha_bytes = [0u8; 12];
    let s = senha.len().min(12);
    senha_bytes[..s].copy_from_slice(&senha.as_bytes()[..s]);
    let login = AccountLogin {
        account_password: senha_bytes,
        account_name: nome,
        zero: [0u8; 52],
        client_version: versao,
        db_need_save: 1,
        adapter_name: [0; 4],
    };
    let mut frame = vec![0u8; AccountLogin::WIRE_LEN];
    login.encode_into(&mut frame).expect("corpo");
    Header {
        size: AccountLogin::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: opcode,
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho");
    encode_in_place(&mut frame, 0).expect("ofuscação");
    frame
}

/// Frame de `_MSG_AccountLogin` como o cliente manda.
pub(crate) fn frame_login(conta: &str, senha: &str) -> Vec<u8> {
    montar_login(
        conta,
        senha,
        i32::from(PROTOCOL_VERSION),
        AccountLogin::OPCODE.wire(),
    )
}

/// Resultado de uma tentativa de login no fio.
pub(crate) struct Resposta {
    /// Conexão ainda aberta depois do pacote (sem FIN do servidor).
    pub(crate) conexao_aberta: bool,
    /// `Type` da resposta, já desofuscado.
    pub(crate) opcode: u16,
    /// Pacote claro completo (`HEADER` + corpo).
    pub(crate) pacote: Vec<u8>,
}

/// Manda INITCODE + login, lê a resposta e sonda se o servidor fechou a conexão.
pub(crate) fn trocar(endereco: &str, conta: &str, senha: &str) -> Resposta {
    trocar_e_manter(endereco, conta, senha).0
}

/// Como [`trocar`], mas devolve o soquete aberto para medir o que vem depois do `CNF`.
pub(crate) fn trocar_e_manter(endereco: &str, conta: &str, senha: &str) -> (Resposta, TcpStream) {
    trocar_frame_e_manter(endereco, frame_login(conta, senha))
}

/// Manda um frame de login já montado (senha ou token) e devolve a resposta e o soquete.
pub(crate) fn trocar_frame_e_manter(endereco: &str, frame: Vec<u8>) -> (Resposta, TcpStream) {
    let mut stream = TcpStream::connect(endereco).expect("conecta no login");
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("timeout");
    stream.write_all(&INITCODE.to_le_bytes()).expect("initcode");
    stream.write_all(&frame).expect("login");
    let mut head = [0u8; HEADER_SIZE];
    stream.read_exact(&mut head).expect("cabeçalho da resposta");
    let size = usize::from(u16::from_le_bytes([head[0], head[1]]));
    assert!(
        size >= HEADER_SIZE,
        "quadro menor que o cabeçalho: size={size} head={head:02x?}"
    );
    let mut pacote = vec![0u8; size];
    pacote[..HEADER_SIZE].copy_from_slice(&head);
    if size > HEADER_SIZE {
        stream
            .read_exact(&mut pacote[HEADER_SIZE..])
            .expect("corpo da resposta");
    }
    decode_in_place(&mut pacote).expect("desofusca");
    // Sem FIN: `read` devolve timeout, não 0. A recusa mantém o soquete aberto para a janela de
    // erro do cliente; um `Ok(0)` aqui significaria FIN e a mensagem não seria desenhada.
    stream
        .set_read_timeout(Some(Duration::from_millis(500)))
        .expect("timeout de sonda");
    // `peek` não consome: no login com token o servidor auto-seleciona o slot e
    // já manda `CNFCharacterLogin`/`CreateMob` logo depois do `CNFAccountLogin`.
    let mut sonda = [0u8; 1];
    let conexao_aberta = match stream.peek(&mut sonda) {
        Ok(0) => false,
        Ok(_) => true,
        Err(_) => true,
    };
    (
        Resposta {
            conexao_aberta,
            opcode: u16::from_le_bytes([pacote[4], pacote[5]]),
            pacote,
        },
        stream,
    )
}

/// DSN de teste fornecida pelo ambiente (`WYD_SERVER_TEST_URL` ou `WYD_DB_TEST_DSN`).
pub(crate) fn url_setup() -> Option<String> {
    env::var("WYD_SERVER_TEST_URL")
        .or_else(|_| env::var("WYD_DB_TEST_DSN"))
        .ok()
}

/// DSN que abre a conexão como superusuário e troca para `wyd_game` no startup.
pub(crate) fn url_wyd_game(base: &str) -> String {
    let separador = if base.contains('?') { '&' } else { '?' };
    format!("{base}{separador}options=-c%20role%3Dwyd_game")
}

/// Runtime de teste único para os helpers síncronos dos e2e e dos testes de sistema.
pub(crate) fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime de teste")
}

/// Abre o pool de preparo de fixtures como superusuário.
pub(crate) fn abrir_pool(runtime: &tokio::runtime::Runtime, base: &str) -> PgPool {
    runtime.block_on(async {
        PgPoolOptions::new()
            .max_connections(2)
            .connect(base)
            .await
            .expect("conectar como superusuario")
    })
}

/// Conta de login criada no banco para um teste e2e (o login lê `ContasPostgres`).
pub(crate) struct ContaDeTeste {
    pub(crate) login: String,
    pub(crate) person_id: i64,
    pub(crate) account_id: i64,
}

/// Cria pessoa, conta ativa com senha/PIN em hash e carteira zerada no banco de teste.
pub(crate) fn preparar_conta_no_banco(
    runtime: &tokio::runtime::Runtime,
    pool: &PgPool,
    login: &str,
    senha_hash: &str,
    pin_hash: Option<&str>,
) -> ContaDeTeste {
    runtime.block_on(async {
        let email = format!("{login}-{}@e2e.test", std::process::id());
        let person_id: i64 = sqlx::query_scalar(
            "INSERT INTO portal.person (email, password_hash) VALUES ($1, $2) RETURNING id",
        )
        .bind(&email)
        .bind(senha_hash)
        .fetch_one(pool)
        .await
        .expect("pessoa da conta e2e");
        let account_id: i64 = sqlx::query_scalar(
            "INSERT INTO game.account (person_id, slot, login, password_hash, pin_hash)
             VALUES ($1, 1, $2, $3, $4) RETURNING id",
        )
        .bind(person_id)
        .bind(login)
        .bind(senha_hash)
        .bind(pin_hash)
        .fetch_one(pool)
        .await
        .expect("conta e2e");
        sqlx::query("INSERT INTO game.account_wallet (account_id, coin) VALUES ($1, 0)")
            .bind(account_id)
            .execute(pool)
            .await
            .expect("carteira da conta e2e");
        ContaDeTeste {
            login: login.to_owned(),
            person_id,
            account_id,
        }
    })
}

/// Remove sessões, personagens, carteira, conta e pessoa criados por [`preparar_conta_no_banco`].
pub(crate) fn limpar_conta_no_banco(
    runtime: &tokio::runtime::Runtime,
    pool: &PgPool,
    conta: &ContaDeTeste,
) {
    runtime.block_on(async {
        sqlx::query("DELETE FROM game.session WHERE account_id = $1")
            .bind(conta.account_id)
            .execute(pool)
            .await
            .expect("limpar sessão e2e");
        sqlx::query("DELETE FROM game.character WHERE account_id = $1")
            .bind(conta.account_id)
            .execute(pool)
            .await
            .expect("limpar personagem e2e");
        sqlx::query("DELETE FROM game.account_wallet WHERE account_id = $1")
            .bind(conta.account_id)
            .execute(pool)
            .await
            .expect("limpar carteira e2e");
        sqlx::query("DELETE FROM game.account WHERE id = $1")
            .bind(conta.account_id)
            .execute(pool)
            .await
            .expect("limpar conta e2e");
        sqlx::query("DELETE FROM portal.person WHERE id = $1")
            .bind(conta.person_id)
            .execute(pool)
            .await
            .expect("limpar pessoa e2e");
    });
}

/// Monta `_MSG_AccountLogin` com o token de troca no campo `zero`.
pub(crate) fn frame_login_token(conta: &str, token: &str) -> Vec<u8> {
    let mut nome = [0u8; 16];
    let n = conta.len().min(16);
    nome[..n].copy_from_slice(&conta.as_bytes()[..n]);
    let mut zero = [0u8; 52];
    let t = token.len().min(52);
    zero[..t].copy_from_slice(&token.as_bytes()[..t]);
    let login = AccountLogin {
        account_password: [0u8; 12],
        account_name: nome,
        zero,
        client_version: i32::from(PROTOCOL_VERSION),
        db_need_save: 1,
        adapter_name: [0; 4],
    };
    let mut frame = vec![0u8; AccountLogin::WIRE_LEN];
    login.encode_into(&mut frame).expect("corpo");
    Header {
        size: AccountLogin::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: AccountLogin::OPCODE.wire(),
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho");
    encode_in_place(&mut frame, 0).expect("ofuscação");
    frame
}

/// Monta `_MSG_MessageWhisper` de 160 B com destinatário e texto.
pub(crate) fn frame_whisper(destinatario: &str, texto: &str) -> Vec<u8> {
    let mut whisper = MessageWhisper {
        mob_name: [0u8; 16],
        text: [0u8; 128],
        color: [0u8; 4],
    };
    let nome = destinatario.as_bytes();
    let n = nome.len().min(16);
    whisper.mob_name[..n].copy_from_slice(&nome[..n]);
    let argumento = texto.as_bytes();
    let m = argumento.len().min(128);
    whisper.text[..m].copy_from_slice(&argumento[..m]);
    let mut frame = vec![0u8; MessageWhisper::WIRE_LEN];
    Header {
        size: MessageWhisper::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: MessageWhisper::OPCODE.wire(),
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho");
    whisper.encode_into(&mut frame).expect("corpo");
    encode_in_place(&mut frame, 0).expect("ofuscação");
    frame
}

/// Envia a sonda header-only de 12 B depois do login e exige que o servidor não responda nem feche.
pub(crate) fn enviar_sonda_selecao_sem_resposta(
    stream: &mut TcpStream,
    timeout: Duration,
    rotulo: &str,
) {
    stream
        .set_read_timeout(Some(timeout))
        .expect("timeout da seleção");
    stream
        .write_all(&[12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])
        .expect("frame de seleção");
    let mut sonda = [0u8; 1];
    match stream.read(&mut sonda) {
        Ok(0) => panic!("{rotulo}: o servidor fechou a sessão depois do login"),
        Ok(n) => {
            panic!("{rotulo}: o passo 0 respondeu {n} byte(s) à seleção; ele não serve seleção")
        }
        Err(erro)
            if matches!(
                erro.kind(),
                std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
            ) => {}
        Err(erro) => panic!("{rotulo}: erro inesperado depois do login: {erro}"),
    }
}

/// Monta `_MSG_CharacterLogin` de 36 B como o cliente 7662 envia (slot/force + cauda zerada).
pub(crate) fn frame_character_login(slot: i32, force: i32) -> Vec<u8> {
    let mut frame = vec![0u8; CharacterLogin::WIRE_LEN_CLIENTE];
    frame[12..16].copy_from_slice(&slot.to_le_bytes());
    frame[16..20].copy_from_slice(&force.to_le_bytes());
    Header {
        size: CharacterLogin::WIRE_LEN_CLIENTE as u16,
        key_word: 0,
        checksum: 0,
        message_type: CharacterLogin::OPCODE.wire(),
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho");
    encode_in_place(&mut frame, 0).expect("ofuscação");
    frame
}

/// Monta `_MSG_AccountSecure` com os dígitos do PIN e `change_numeric`.
pub(crate) fn frame_pin(digitos: &[u8], change: i32) -> Vec<u8> {
    let mut token = [0u8; 6];
    let n = digitos.len().min(6);
    token[..n].copy_from_slice(&digitos[..n]);
    let secure = AccountSecure {
        numeric_token: token,
        unknown: [0u8; 10],
        change_numeric: change,
    };
    let mut frame = vec![0u8; AccountSecure::WIRE_LEN];
    secure.encode_into(&mut frame).expect("corpo AccountSecure");
    Header {
        size: AccountSecure::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::AccountSecure.wire(),
        id: 1,
        client_tick: 0,
    }
    .encode(&mut frame)
    .expect("cabeçalho");
    encode_in_place(&mut frame, 0).expect("ofuscação");
    frame
}

/// Monta `_MSG_Action` com destino e `ClientTick`.
pub(crate) fn frame_action(
    pos_x: i16,
    pos_y: i16,
    target_x: i16,
    target_y: i16,
    tick: u32,
) -> Vec<u8> {
    let action = Action {
        pos_x,
        pos_y,
        effect: 0,
        speed: 4,
        route: [0u8; 24],
        target_x,
        target_y,
    };
    let mut frame = vec![0u8; Action::WIRE_LEN];
    action.encode_into(&mut frame).expect("corpo Action");
    Header {
        size: Action::WIRE_LEN as u16,
        key_word: 0,
        checksum: 0,
        message_type: Action::OPCODE.wire(),
        id: 1,
        client_tick: tick,
    }
    .encode(&mut frame)
    .expect("cabeçalho Action");
    encode_in_place(&mut frame, 0).expect("ofuscação Action");
    frame
}

/// Envia `CharacterLogin` e recebe `CNFCharacterLogin` + `CreateMob`, conferindo opcode,
/// tamanho e `HEADER.ID=30000` das duas respostas.
pub(crate) fn selecionar_personagem(
    stream: &mut TcpStream,
    slot: i32,
) -> (CNFCharacterLogin, CreateMob) {
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("timeout de seleção");
    stream
        .write_all(&frame_character_login(slot, 1))
        .expect("CharacterLogin");
    ler_entrada_em_cena(stream)
}

/// Lê `CNFCharacterLogin` + `CreateMob` + `PKInfo` da entrada em cena, sem enviar
/// `CharacterLogin` (é o que o login com token recebe pela auto-seleção do slot).
pub(crate) fn ler_entrada_em_cena(stream: &mut TcpStream) -> (CNFCharacterLogin, CreateMob) {
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("timeout de seleção");
    let cnf = ler_resposta(stream);
    assert_eq!(
        cnf.opcode,
        CNFCharacterLogin::OPCODE.wire(),
        "seleção deve emitir CNFCharacterLogin"
    );
    assert_eq!(cnf.pacote.len(), CNFCharacterLogin::WIRE_LEN);
    assert_eq!(u16::from_le_bytes([cnf.pacote[6], cnf.pacote[7]]), 30000);
    let cnf = CNFCharacterLogin::decode_checked(&cnf.pacote).expect("CNFCharacterLogin");
    let mob = ler_resposta(stream);
    assert_eq!(mob.opcode, CreateMob::OPCODE.wire());
    assert_eq!(mob.pacote.len(), CreateMob::WIRE_LEN);
    assert_eq!(u16::from_le_bytes([mob.pacote[6], mob.pacote[7]]), 30000);
    let mob = CreateMob::decode_checked(&mob.pacote).expect("CreateMob");
    let pk = ler_resposta(stream);
    assert_eq!(
        pk.opcode,
        PKInfo::OPCODE.wire(),
        "seleção deve emitir PKInfo"
    );
    assert_eq!(pk.pacote.len(), PKInfo::WIRE_LEN);
    assert_eq!(
        u16::from_le_bytes([pk.pacote[6], pk.pacote[7]]),
        mob.mob_id,
        "PKInfo do próprio personagem após CreateMob"
    );
    let pk = PKInfo::decode_checked(&pk.pacote).expect("PKInfo");
    assert_eq!(pk.parm, PKInfo::NORMAL);
    (cnf, mob)
}

/// Lê um frame completo já desofuscado (sem sonda de FIN).
pub(crate) fn ler_resposta(stream: &mut TcpStream) -> Resposta {
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("timeout de leitura");
    let mut head = [0u8; HEADER_SIZE];
    stream.read_exact(&mut head).expect("cabeçalho da resposta");
    let size = usize::from(u16::from_le_bytes([head[0], head[1]]));
    assert!(
        size >= HEADER_SIZE,
        "quadro menor que o cabeçalho: size={size} head={head:02x?}"
    );
    let mut pacote = vec![0u8; size];
    pacote[..HEADER_SIZE].copy_from_slice(&head);
    if size > HEADER_SIZE {
        stream
            .read_exact(&mut pacote[HEADER_SIZE..])
            .expect("corpo da resposta");
    }
    decode_in_place(&mut pacote).expect("desofusca");
    Resposta {
        conexao_aberta: true,
        opcode: u16::from_le_bytes([pacote[4], pacote[5]]),
        pacote,
    }
}

/// Linha de `game.session` usada pelos testes de processo: id, conta, grupo, canal, versão,
/// se foi liberada, motivo do release e personagem selecionado.
pub(crate) type LinhaSessao = (i64, i64, i16, i16, i32, bool, Option<String>, Option<i64>);

/// Lê a sessão mais recente da conta em `game.session`.
pub(crate) async fn sessao_por_conta(pool: &PgPool, account_id: i64) -> LinhaSessao {
    sqlx::query_as(
        "SELECT id, account_id, group_id, channel, client_version,
                released_at IS NOT NULL, released_reason, character_id
           FROM game.session
          WHERE account_id = $1
          ORDER BY id DESC
          LIMIT 1",
    )
    .bind(account_id)
    .fetch_one(pool)
    .await
    .expect("linha de game.session")
}

/// Manda `INITCODE` + login e lê até o servidor fechar; resposta vazia prova que não houve pacote.
pub(crate) fn enviar_login_e_ler_ate_fechar(endereco: &str, conta: &str, senha: &str) -> Vec<u8> {
    let frame = frame_login(conta, senha);
    let mut stream = TcpStream::connect(endereco).expect("conecta no login");
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("timeout");
    stream.write_all(&INITCODE.to_le_bytes()).expect("initcode");
    stream.write_all(&frame).expect("login");
    let mut resposta = Vec::new();
    stream
        .read_to_end(&mut resposta)
        .expect("lê até o servidor fechar");
    resposta
}
