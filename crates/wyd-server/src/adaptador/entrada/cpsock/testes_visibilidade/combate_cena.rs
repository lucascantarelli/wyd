//! Testes diretos de `CentralDeCena::atacar` com relógio e ordem controlados:
//! cooldown, alvo repetido e alvo morto no mesmo pacote.

use std::sync::Arc;

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_protocol::payload::TargetDamage;

use super::super::visibilidade::{CentralDeCena, DadosDeAtaque, ResultadoDeAtaqueNaCena};
use super::comercio_suporte::mob_combatente;
use super::repo::escritor_falho;
use super::suporte::personagem_de;

fn dados() -> DadosDeAtaque {
    DadosDeAtaque {
        usar_skill: false,
        habilidade: None,
        progresso: 0,
        semente: 1,
        permite_proc: false,
        party: Vec::new(),
    }
}

fn atacante() -> PersonagemResumo {
    let mut atacante = personagem_de("Aprendiz", 33, 7, (2116, 2100), 31_100, 50);
    atacante.level = 1;
    atacante.exp = 0;
    atacante.coin = 1_000;
    atacante.current_score.level = 1;
    atacante.base_score.level = 1;
    atacante.current_score.ac = 0;
    atacante.current_score.dexterity = 0;
    atacante.critical = 0;
    atacante.learned_skill_mask = 0;
    atacante
}

fn cena_com_alvo(alvo: PersonagemResumo) -> CentralDeCena {
    let central = CentralDeCena::nova();
    central.registrar(SessionId::novo(11), escritor_falho(), atacante());
    central.registrar(SessionId::novo(12), escritor_falho(), alvo);
    central
}

fn alvo(hp: i32) -> PersonagemResumo {
    personagem_de("Caçadora", 34, 8, (2118, 2100), hp, 0)
}

#[test]
fn cooldown_so_expira_em_800ms_e_recusa_nao_desloca_a_janela() {
    let central = cena_com_alvo(alvo(1_000));
    let atacante = SessionId::novo(11);
    let dados = dados();
    assert!(matches!(
        central.atacar(atacante, 1_000, &[12], &dados),
        ResultadoDeAtaqueNaCena::Resolvido(_)
    ));
    assert!(matches!(
        central.atacar(atacante, 1_500, &[12], &dados),
        ResultadoDeAtaqueNaCena::Recusado("cooldown")
    ));
    assert!(matches!(
        central.atacar(atacante, 1_799, &[12], &dados),
        ResultadoDeAtaqueNaCena::Recusado("cooldown")
    ));
    assert!(matches!(
        central.atacar(atacante, 1_800, &[12], &dados),
        ResultadoDeAtaqueNaCena::Resolvido(_)
    ));
}

#[test]
fn alvo_repetido_no_mesmo_pacote_persiste_apenas_o_hp_final() {
    let central = cena_com_alvo(alvo(1_000));
    let ResultadoDeAtaqueNaCena::Resolvido(relato) =
        central.atacar(SessionId::novo(11), 1_000, &[12, 12], &dados())
    else {
        panic!("ataque no alcance deveria resolver");
    };
    assert!(relato.danos.iter().all(|dano| dano.damage > 0));
    let dano_total: i32 = relato.danos.iter().map(|dano| dano.damage).sum();
    assert_eq!(relato.atingidos.len(), 1, "um único alvo persistido");
    assert_eq!(relato.atingidos[0].hp, 1_000 - dano_total);
    assert!(relato.mortos.is_empty());
}

#[test]
fn alvo_morto_repetido_no_pacote_recebe_zero_e_uma_unica_morte() {
    let central = cena_com_alvo(alvo(10));
    let atacante = SessionId::novo(11);
    let dados = dados();
    let ResultadoDeAtaqueNaCena::Resolvido(relato) =
        central.atacar(atacante, 1_000, &[12, 12], &dados)
    else {
        panic!("ataque letal deveria resolver");
    };
    assert_eq!(relato.danos[0].damage, 10);
    assert_eq!(
        relato.danos[1],
        TargetDamage {
            target_id: 12,
            damage: 0
        }
    );
    assert_eq!(relato.mortos, vec![12]);
    assert_eq!(relato.atingidos.len(), 1);
    assert_eq!(relato.atingidos[0].hp, 0);
    assert!(central.personagem_da_sessao(SessionId::novo(12)).is_none());
    assert!(matches!(
        central.atacar(atacante, 2_000, &[12], &dados),
        ResultadoDeAtaqueNaCena::Recusado("fora_da_vista")
    ));
}

#[test]
fn mob_repetido_no_pacote_morre_uma_vez_e_e_recusado_depois() {
    let central = CentralDeCena::com_npcs(Arc::new(vec![mob_combatente()]));
    central.registrar(SessionId::novo(11), escritor_falho(), atacante());
    let atacante = SessionId::novo(11);
    let dados = dados();
    let ResultadoDeAtaqueNaCena::Resolvido(relato) =
        central.atacar(atacante, 1_000, &[1000, 1000], &dados)
    else {
        panic!("abate de mob deveria resolver");
    };
    assert_eq!(relato.danos[0].damage, 10);
    assert_eq!(
        relato.danos[1],
        TargetDamage {
            target_id: 1000,
            damage: 0
        }
    );
    assert_eq!(relato.mortos, vec![1000]);
    let save = relato.recompensa.expect("recompensa do abate");
    assert_eq!(save.exp_after, 4_250);
    assert_eq!(save.level_after, 6);
    assert!(matches!(
        central.atacar(atacante, 2_000, &[1000], &dados),
        ResultadoDeAtaqueNaCena::Recusado("fora_da_vista")
    ));
}

#[test]
fn abate_em_equipe_rateia_exp_sem_duplicar_total() {
    let central = CentralDeCena::com_npcs(Arc::new(vec![mob_combatente()]));
    central.registrar(SessionId::novo(11), escritor_falho(), atacante());
    let mut membro = personagem_de("Aprendiz", 33, 7, (2115, 2100), 31_100, 50);
    membro.level = 1;
    membro.exp = 0;
    membro.coin = 1_000;
    membro.current_score.level = 1;
    membro.base_score.level = 1;
    central.registrar(SessionId::novo(12), escritor_falho(), membro);
    let mut dados = dados();
    dados.party = vec![SessionId::novo(11), SessionId::novo(12)];
    let ResultadoDeAtaqueNaCena::Resolvido(relato) =
        central.atacar(SessionId::novo(11), 1_000, &[1000], &dados)
    else {
        panic!("abate de mob deveria resolver");
    };
    let do_matador = relato.recompensa.expect("recompensa do matador");
    assert_eq!(relato.recompensas_de_equipe.len(), 1);
    let do_membro = &relato.recompensas_de_equipe[0];
    assert_eq!(do_membro.sessao, SessionId::novo(12));
    assert!(do_matador.exp_after > 0);
    assert!(do_membro.save.exp_after > 0);
    assert_eq!(do_matador.exp_after + do_membro.save.exp_after, 4_250);
}

#[test]
fn membro_morto_nao_recebe_exp_em_equipe() {
    let central = CentralDeCena::com_npcs(Arc::new(vec![mob_combatente()]));
    central.registrar(SessionId::novo(11), escritor_falho(), atacante());
    let mut membro = personagem_de("Aprendiz", 33, 7, (2115, 2100), 31_100, 50);
    membro.level = 1;
    membro.exp = 0;
    membro.hp = 0;
    membro.current_score.level = 1;
    membro.current_score.hp = 0;
    membro.base_score.level = 1;
    central.registrar(SessionId::novo(12), escritor_falho(), membro);
    let mut dados = dados();
    dados.party = vec![SessionId::novo(11), SessionId::novo(12)];
    let ResultadoDeAtaqueNaCena::Resolvido(relato) =
        central.atacar(SessionId::novo(11), 1_000, &[1000], &dados)
    else {
        panic!("abate de mob deveria resolver");
    };
    assert!(relato.recompensas_de_equipe.is_empty());
    let do_matador = relato.recompensa.expect("recompensa do matador");
    assert_eq!(do_matador.exp_after, 4_250);
    let atual = central
        .personagem_da_sessao(SessionId::novo(12))
        .expect("membro em cena");
    assert_eq!(atual.exp, 0);
}

#[test]
fn membro_fora_de_alcance_nao_recebe_exp_em_equipe() {
    let central = CentralDeCena::com_npcs(Arc::new(vec![mob_combatente()]));
    central.registrar(SessionId::novo(11), escritor_falho(), atacante());
    let mut membro = personagem_de("Aprendiz", 33, 7, (2200, 2100), 31_100, 50);
    membro.level = 1;
    membro.exp = 0;
    membro.current_score.level = 1;
    membro.base_score.level = 1;
    central.registrar(SessionId::novo(12), escritor_falho(), membro);
    let mut dados = dados();
    dados.party = vec![SessionId::novo(11), SessionId::novo(12)];
    let ResultadoDeAtaqueNaCena::Resolvido(relato) =
        central.atacar(SessionId::novo(11), 1_000, &[1000], &dados)
    else {
        panic!("abate de mob deveria resolver");
    };
    assert!(relato.recompensas_de_equipe.is_empty());
    let atual = central
        .personagem_da_sessao(SessionId::novo(12))
        .expect("membro em cena");
    assert_eq!(atual.exp, 0);
}
