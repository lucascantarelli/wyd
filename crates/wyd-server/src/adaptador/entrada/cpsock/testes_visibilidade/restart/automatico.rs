//! Loopback do respawn automático de 180 s (regra de produto) com relógio injetado.

use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use wyd_core::dominio::combate::CatalogoDeHabilidades;
use wyd_core::modelo::personagem::ItemResumo;
use wyd_net::adaptador::tokio::RelogioTokio;
use wyd_net::modelo::perfil::PerfilDeRede;
use wyd_protocol::payload::{PKInfo, RemoveMob, UpdateEtc, UpdateScore, WirePayload};
use wyd_protocol::wire::opcode::Opcode;

use super::super::super::listener::processar_respawn_automatico;
use super::super::super::testes::ler_resposta;
use super::super::super::visibilidade::CentralDeCena;
use super::super::combate::atacar_one;
use super::super::repo::{
    sem_quadro, servidor_de_combate_com_cena, servidor_de_combate_dois_com_rede, RegistroDeHp,
};
use super::super::suporte::{
    abrir, ler_action, ler_create_mob, ler_pk_info, ler_remove_mob, personagem_de, selecionar,
};
use crate::porta::relogio::RelogioDeParede;

struct RelogioFixo(AtomicI64);

impl RelogioFixo {
    fn novo(agora: i64) -> Arc<Self> {
        Arc::new(Self(AtomicI64::new(agora)))
    }

    fn avancar(&self, segundos: i64) {
        self.0.fetch_add(segundos, Ordering::SeqCst);
    }
}

impl RelogioDeParede for RelogioFixo {
    fn agora_segundos(&self) -> i64 {
        self.0.load(Ordering::SeqCst)
    }
}

#[test]
fn morto_renasce_sozinho_aos_180_segundos_do_relogio_injetado() {
    let atacante = personagem_de("Aprendiz", 33, 7, (2300, 2300), 31_100, 50);
    let mut alvo = personagem_de("Caçadora", 34, 8, (2302, 2300), 10, 0);
    alvo.exp = 200_000;
    alvo.level = 36;
    alvo.cp = -55;
    alvo.current_score.level = 36;
    alvo.base_score.level = 36;
    alvo.carry[0] = ItemResumo {
        index: 591,
        qty: 1,
        ..ItemResumo::VAZIO
    };
    let hp: RegistroDeHp = Arc::new(Mutex::new(Vec::new()));
    let relogio = RelogioFixo::novo(1_000);
    let relogio_dyn: Arc<dyn RelogioDeParede> = relogio.clone();
    let cena = Arc::new(CentralDeCena::nova().com_relogio(relogio_dyn));
    let (bind, comercio, sessoes) = servidor_de_combate_com_cena(
        atacante,
        alvo,
        CatalogoDeHabilidades::default(),
        hp,
        cena.clone(),
    );
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, (2302, 2300), b"Ca\xe7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 11, (2300, 2300), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);

    atacar_one(&mut a, 12, 921);
    ler_remove_mob(&mut b, 12, RemoveMob::DEATH);

    relogio.avancar(179);
    processar_respawn_automatico(&sessoes, &cena, 1_179);
    sem_quadro(&mut b, "aos 179 s ainda não renasce");
    b.set_nonblocking(false).expect("volta ao modo bloqueante");
    relogio.avancar(1);
    processar_respawn_automatico(&sessoes, &cena, 1_180);
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::UpdateScore.wire());
    let score = UpdateScore::decode_checked(&pacote).expect("UpdateScore");
    assert_eq!((score.hp, score.curr_hp), (2, 2));
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::SetHpMp.wire());
    assert_eq!(
        wyd_protocol::payload::SetHpMp::decode_checked(&pacote)
            .expect("SetHpMp")
            .hp,
        2
    );
    ler_pk_info(&mut b, 12, PKInfo::NORMAL);
    let (_, action) = ler_action(&mut b, 12);
    assert_eq!((action.target_x, action.target_y), (2096, 2096));
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::UpdateEtc.wire());
    let etc = UpdateEtc::decode_checked(&pacote).expect("UpdateEtc");
    assert_eq!(etc.exp, 199_603);

    let saves = comercio.recompensas();
    let penalidade = saves
        .iter()
        .find(|save| save.exp_expected == 200_000 && save.exp_after == 199_603)
        .expect("save da penalidade de EXP");
    assert_eq!(
        (penalidade.exp_expected, penalidade.exp_after),
        (200_000, 199_603)
    );
    assert!(penalidade.items.is_empty());
    let persistido = comercio
        .personagem_persistido(34)
        .expect("personagem persistido");
    assert_eq!(persistido.hp, 2);
    assert_eq!(persistido.exp, 199_603);
    assert_eq!(persistido.cp, -54, "vítima recupera 1 de CP no campo");
    assert_eq!(persistido.cur_kill, 0, "CurKill da vítima zera");
    assert_eq!(persistido.carry[0].index, 591);
    drop((a, b));
}

#[test]
fn morto_sobrevive_ao_timeout_ocioso_e_renasce_sozinho_aos_180_segundos() {
    let atacante = personagem_de("Aprendiz", 33, 7, (2300, 2300), 31_100, 50);
    let mut alvo = personagem_de("Caçadora", 34, 8, (2302, 2300), 10, 0);
    alvo.exp = 200_000;
    alvo.level = 36;
    alvo.cp = -55;
    alvo.current_score.level = 36;
    alvo.base_score.level = 36;
    alvo.carry[0] = ItemResumo {
        index: 591,
        qty: 1,
        ..ItemResumo::VAZIO
    };
    let perfil = PerfilDeRede {
        timeout_handshake_ms: 1_000,
        timeout_ocioso_ms: 300,
        ..PerfilDeRede::medido()
    };
    let relogio = RelogioFixo::novo(1_000);
    let relogio_dyn: Arc<dyn RelogioDeParede> = relogio.clone();
    let cena = Arc::new(CentralDeCena::nova().com_relogio(relogio_dyn));
    let renovacao = cena.observar_renovacao_ociosidade();
    let (bind, comercio, sessoes) = servidor_de_combate_dois_com_rede(
        atacante,
        alvo,
        perfil,
        Arc::new(RelogioTokio::novo()),
        cena.clone(),
    );
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, (2302, 2300), b"Ca\xe7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 11, (2300, 2300), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);

    atacar_one(&mut a, 12, 921);
    ler_remove_mob(&mut b, 12, RemoveMob::DEATH);
    let sessao = renovacao
        .recv_timeout(Duration::from_secs(2))
        .expect("timeout do morto renovado");
    assert_eq!(sessao.get(), 12);
    super::timeout::espera_sem_fechar(&mut b, Duration::from_millis(450));

    relogio.avancar(179);
    processar_respawn_automatico(&sessoes, &cena, 1_179);
    sem_quadro(&mut b, "aos 179 s ainda não renasce");
    b.set_nonblocking(false).expect("volta ao modo bloqueante");
    relogio.avancar(1);
    processar_respawn_automatico(&sessoes, &cena, 1_180);
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::UpdateScore.wire());
    let score = UpdateScore::decode_checked(&pacote).expect("UpdateScore");
    assert_eq!((score.hp, score.curr_hp), (2, 2));
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::SetHpMp.wire());
    assert_eq!(
        wyd_protocol::payload::SetHpMp::decode_checked(&pacote)
            .expect("SetHpMp")
            .hp,
        2
    );
    ler_pk_info(&mut b, 12, PKInfo::NORMAL);
    let (_, action) = ler_action(&mut b, 12);
    assert_eq!((action.target_x, action.target_y), (2096, 2096));
    let (opcode, pacote) = ler_resposta(&mut b);
    assert_eq!(opcode, Opcode::UpdateEtc.wire());
    let etc = UpdateEtc::decode_checked(&pacote).expect("UpdateEtc");
    assert_eq!(etc.exp, 199_603);

    let persistido = comercio
        .personagem_persistido(34)
        .expect("personagem persistido");
    assert_eq!(persistido.hp, 2);
    assert_eq!(persistido.exp, 199_603);
    super::timeout::espera_fechada(&mut b, Duration::from_secs(2));
    drop((a, b));
}

#[test]
fn respawn_automatico_com_commit_incerto_fecha_a_conexao_e_libera_o_morto() {
    let atacante = personagem_de("Aprendiz", 33, 7, (2300, 2300), 31_100, 50);
    let mut alvo = personagem_de("Caçadora", 34, 8, (2302, 2300), 10, 0);
    alvo.exp = 200_000;
    alvo.level = 36;
    alvo.cp = -55;
    alvo.current_score.level = 36;
    alvo.base_score.level = 36;
    let relogio = RelogioFixo::novo(1_000);
    let relogio_dyn: Arc<dyn RelogioDeParede> = relogio.clone();
    let cena = Arc::new(CentralDeCena::nova().com_relogio(relogio_dyn));
    let (bind, comercio, sessoes) = servidor_de_combate_dois_com_rede(
        atacante,
        alvo,
        PerfilDeRede::medido(),
        Arc::new(RelogioTokio::novo()),
        cena.clone(),
    );
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    selecionar(&mut a);
    selecionar(&mut b);
    ler_create_mob(&mut a, 12, (2302, 2300), b"Ca\xe7adora");
    ler_pk_info(&mut a, 12, PKInfo::NORMAL);
    ler_create_mob(&mut b, 11, (2300, 2300), b"Aprendiz");
    ler_pk_info(&mut b, 11, PKInfo::NORMAL);

    atacar_one(&mut a, 12, 921);
    ler_remove_mob(&mut b, 12, RemoveMob::DEATH);
    comercio.falhar_hp_uma_vez(
        34,
        wyd_core::porta::core_repository::StoreError::CommitUncertain,
    );

    relogio.avancar(180);
    processar_respawn_automatico(&sessoes, &cena, 1_180);

    super::timeout::espera_fechada(&mut b, Duration::from_secs(2));
    assert!(
        !cena.esta_morto(wyd_core::modelo::id::SessionId::novo(12)),
        "o morto é liberado para o timeout normal depois da falha incerta"
    );
    assert!(
        comercio
            .personagem_persistido(34)
            .is_none_or(|item| item.hp == 0),
        "o HP 2 não foi confirmado quando o COMMIT ficou incerto"
    );
    drop((a, b));
}
