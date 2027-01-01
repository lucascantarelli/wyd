//! Fluxo completo de troca de canal entre dois servidores CPSock em memória.

mod fio;
mod repo;

use std::io::{Read, Write};
use std::sync::Arc;

use wyd_core::modelo::id::{AccountId, CharacterId};
use wyd_core::modelo::sessao::ReleaseReason;
use wyd_protocol::payload::{
    CNFAccountLogin, CNFCharacterLogin, DBCNFServerChange, MessagePanel, WirePayload,
};
use wyd_protocol::wire::header::HEADER_SIZE;
use wyd_protocol::wire::opcode::Opcode;

use self::fio::{
    agora, conectar_com_frame, frame_login_token, frame_whisper, ler_entrada_em_cena,
    selecionar_personagem, servidor,
};
use self::repo::{RepoCompartilhado, CHAVE, CONTA};
use super::testes::{abrir_login, frame_character_login, ler_resposta};

#[test]
fn srv_emite_token_fecha_origem_e_reloga_no_canal_2_com_mesmo_personagem() {
    let repo = RepoCompartilhado::novo();
    let bind1 = servidor(1, Arc::clone(&repo));
    let bind2 = servidor(2, Arc::clone(&repo));
    let (mut s1, _) = abrir_login(&bind1);
    selecionar_personagem(&mut s1, 3);

    s1.write_all(&frame_whisper("srv", "2")).expect("srv");
    let (opcode, pacote) = ler_resposta(&mut s1);
    assert_eq!(opcode, Opcode::DBCNFServerChange.wire());
    assert_eq!(pacote.len(), DBCNFServerChange::WIRE_LEN);
    let change = DBCNFServerChange::decode_checked(&pacote).expect("ServerChange");
    assert_eq!(change.account_name_bytes(), CONTA.as_bytes());
    let token = String::from_utf8(change.enc_bytes().to_vec()).expect("token utf8");
    assert!(token.starts_with("*2 2 3 "));
    let mut sonda = [0u8; 1];
    assert_eq!(s1.read(&mut sonda).expect("fim da origem"), 0);

    let sessoes = repo.sessoes();
    assert_eq!(sessoes.len(), 1);
    assert_eq!(sessoes[0].motivo, Some(ReleaseReason::Disconnect));
    assert_eq!(sessoes[0].personagem, Some(CharacterId::novo(33)));

    let (mut s2, pacote_cnf) = conectar_com_frame(&bind2, &frame_login_token(&token));
    assert_eq!(
        u16::from_le_bytes([pacote_cnf[4], pacote_cnf[5]]),
        Opcode::CNFAccountLogin.wire()
    );
    let cnf = CNFAccountLogin::decode_checked(&pacote_cnf).expect("CNFAccountLogin");
    assert_eq!(&cnf.sel.name[3][..8], b"Ca\xe7adora");
    assert_eq!(cnf.sel.name[0][..8], *b"Aprendiz");

    ler_entrada_em_cena(&mut s2, 3);

    s2.write_all(&frame_character_login(0, 1))
        .expect("CharacterLogin repetido com outro slot");
    let (opcode, pacote) = ler_resposta(&mut s2);
    assert_eq!(opcode, Opcode::CNFCharacterLogin.wire());
    let cnf = CNFCharacterLogin::decode_checked(&pacote).expect("CNF do repetido");
    assert_eq!(cnf.slot, 3, "slot em cena preservado");
    assert_eq!(&cnf.mob.mob_name[..8], b"Ca\xe7adora");
    let sessoes = repo.sessoes();
    assert_eq!(sessoes.len(), 2);
    assert_eq!(sessoes[1].canal, 2);
    assert_eq!(sessoes[1].conta, AccountId::novo(7));
    assert_eq!(sessoes[1].personagem, Some(CharacterId::novo(33)));
    assert_eq!(sessoes[1].motivo, None);
    drop(s2);

    let (stream, pacote_replay) = conectar_com_frame(&bind2, &frame_login_token(&token));
    assert_eq!(
        u16::from_le_bytes([pacote_replay[4], pacote_replay[5]]),
        Opcode::AlreadyPlaying.wire()
    );
    assert_eq!(pacote_replay.len(), HEADER_SIZE);
    drop(stream);
    assert_eq!(repo.sessoes().len(), 2);
}

#[test]
fn srv_recusa_canal_desabilitado_ou_lotado_e_mantem_sessao_viva() {
    let repo = RepoCompartilhado::novo();
    let bind1 = servidor(1, Arc::clone(&repo));
    let (mut s1, _) = abrir_login(&bind1);
    selecionar_personagem(&mut s1, 3);
    for (argumento, esperado) in [("3", "desabilitado"), ("4", "lotado"), ("1", "ja esta")] {
        s1.write_all(&frame_whisper("/srv", argumento))
            .expect("srv");
        let (opcode, pacote) = ler_resposta(&mut s1);
        assert_eq!(opcode, Opcode::MessagePanel.wire());
        let painel = MessagePanel::decode_checked(&pacote).expect("painel");
        let texto = String::from_utf8_lossy(wyd_protocol::nul_trimmed(&painel.text));
        assert!(texto.contains(esperado), "{argumento}: {texto}");
    }
    let sessoes = repo.sessoes();
    assert_eq!(sessoes.len(), 1);
    assert_eq!(sessoes[0].motivo, None);
    drop(s1);
}

#[test]
fn token_invalido_nao_abre_sessao_no_destino() {
    let repo = RepoCompartilhado::novo();
    let bind2 = servidor(2, Arc::clone(&repo));
    let token = crate::dominio::troca_canal::montar(CHAVE, CONTA, 1, 3, 3, agora())
        .expect("token para outro canal");
    let (stream, pacote) = conectar_com_frame(&bind2, &frame_login_token(&token));
    assert_eq!(
        u16::from_le_bytes([pacote[4], pacote[5]]),
        Opcode::AlreadyPlaying.wire()
    );
    assert_eq!(pacote.len(), HEADER_SIZE);
    drop(stream);
    assert!(repo.sessoes().is_empty());
}

#[test]
fn token_com_slot_vazio_recusa_auto_selecao() {
    let repo = RepoCompartilhado::novo();
    let bind2 = servidor(2, Arc::clone(&repo));
    let token = crate::dominio::troca_canal::montar(CHAVE, CONTA, 1, 2, 2, agora())
        .expect("token para slot vazio");
    let (mut s2, pacote_cnf) = conectar_com_frame(&bind2, &frame_login_token(&token));
    assert_eq!(
        u16::from_le_bytes([pacote_cnf[4], pacote_cnf[5]]),
        Opcode::CNFAccountLogin.wire()
    );
    let (opcode, pacote) = ler_resposta(&mut s2);
    assert_eq!(opcode, Opcode::CharacterLoginFail.wire());
    assert_eq!(pacote.len(), HEADER_SIZE);
    let sessoes = repo.sessoes();
    assert_eq!(sessoes.len(), 1);
    assert_eq!(sessoes[0].canal, 2);
    assert_eq!(sessoes[0].personagem, None);
    drop(s2);
}
