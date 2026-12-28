//! Testes puros das regras de renascimento (`G-03`).

use super::*;
use wyd_sim::dominio::progressao::ExpCurve;

mod item_morte;

fn curva() -> ExpCurve {
    let texto = include_str!("../../../assets/exp/g_pnextlevel.tsv");
    let valores: Vec<u64> = texto
        .lines()
        .filter_map(|linha| linha.trim().parse().ok())
        .collect();
    ExpCurve::new(valores).expect("curva g_pnextlevel válida")
}

#[test]
fn hp_de_renascimento_usa_dois_e_respeita_o_teto() {
    assert_eq!(hp_de_renascimento(31_100), 2);
    assert_eq!(hp_de_renascimento(2), 2);
    assert_eq!(hp_de_renascimento(1), 1);
    assert_eq!(hp_de_renascimento(0), 1);
}

#[test]
fn cp_persistido_vira_pk_point_entre_um_e_cento_e_cinquenta() {
    assert_eq!(
        pk_point_de_cp(-75),
        PK_NEUTRAL,
        "0 no legado = nunca persistido"
    );
    assert_eq!(pk_point_de_cp(-74), 1);
    assert_eq!(pk_point_de_cp(-55), 20);
    assert_eq!(pk_point_de_cp(0), PK_NEUTRAL);
    assert_eq!(pk_point_de_cp(25), 100);
    assert_eq!(pk_point_de_cp(75), 150);
}

#[test]
fn mortal_abaixo_do_freeexp_nao_perde_exp_nem_no_pve_nem_no_pvp() {
    let c = curva();
    for nivel in [1, 34, 35] {
        assert_eq!(perda_de_exp_pve(&c, nivel, 75), 0, "PvE nível {nivel}");
        assert_eq!(perda_de_exp_pvp(&c, nivel, 75), 0, "PvP nível {nivel}");
    }
    assert_eq!(
        perda_de_exp_pve(&c, 36, 75),
        3_970,
        "nível 35 do legado (36 no banco) limpo"
    );
}

#[test]
fn pve_usa_alpha_divisor_por_nivel_caps_e_multiplicador_de_chaos() {
    let c = curva();
    assert_eq!(perda_de_exp_pve(&c, 36, 75), 3_970);
    assert_eq!(perda_de_exp_pve(&c, 36, 20), 2_382);
    assert_eq!(perda_de_exp_pve(&c, 36, 10), 3_970, "PKPoint 10 fica no ×5");
    assert_eq!(perda_de_exp_pve(&c, 36, 25), 2_382, "PKPoint 25 fica no ×3");
    assert_eq!(
        perda_de_exp_pve(&c, 36, 26),
        3_970,
        "PKPoint 26 volta ao ×5"
    );
    assert_eq!(perda_de_exp_pve(&c, 100, 75), 30_000);
    assert_eq!(
        perda_de_exp_pve(&c, 400, 75),
        30_000,
        "teto de 30.000 no nível máximo"
    );
    assert_eq!(
        perda_de_exp_pve(&c, 46, 20),
        3_870,
        "divisor 25 no nível legado 45"
    );
}

#[test]
fn pvp_campo_transfere_cp_recupera_vitima_e_atualiza_streaks() {
    let assassino = PersonagemResumo {
        cp: 0,
        cur_kill: 0,
        tot_kill: 0,
        ..PersonagemResumo::default()
    };
    let vitima = PersonagemResumo {
        cp: -55,
        cur_kill: 3,
        tot_kill: 7,
        ..PersonagemResumo::default()
    };
    let (killer, victim) =
        calcular_chaos_pvp(&assassino, &vitima, TipoDeMorte::PvpCampo).expect("PvP campo");
    assert_eq!(killer.cp_antes, 0);
    assert_eq!(killer.cp_depois, -2, "3*20/-25 = -2 em PKPoint");
    assert_eq!((killer.cur_kill_depois, killer.tot_kill_depois), (1, 1));
    assert_eq!(victim.cp_depois, -54, "vítima recupera 1 de PKPoint");
    assert_eq!(victim.cur_kill_depois, 0, "CurKill da vítima zera");
    assert_eq!(victim.tot_kill_depois, 7, "TotKill da vítima não muda");
    assert!(victim.mudou() && killer.mudou());
}

#[test]
fn pvp_arena_usa_divisor_vinte_sem_recuperar_vitima() {
    let mut assassino = PersonagemResumo {
        cp: 0,
        cur_kill: 0,
        tot_kill: 0,
        ..PersonagemResumo::default()
    };
    let vitima = PersonagemResumo {
        cp: -55,
        cur_kill: 5,
        tot_kill: 9,
        ..PersonagemResumo::default()
    };
    let (killer, victim) =
        calcular_chaos_pvp(&assassino, &vitima, TipoDeMorte::PvpArena).expect("PvP arena");
    assert_eq!(killer.cp_depois, -3, "3*20/-20 = -3 em PKPoint");
    assert_eq!((killer.cur_kill_depois, killer.tot_kill_depois), (1, 1));
    assert_eq!(victim.cp_depois, -55, "arena não recupera CP da vítima");
    assert_eq!(
        victim.cur_kill_depois, 0,
        "CurKill da vítima zera mesmo na arena"
    );

    assassino.cur_kill = CUR_KILL_MAX;
    assassino.tot_kill = TOT_KILL_MAX;
    let (killer, _) =
        calcular_chaos_pvp(&assassino, &vitima, TipoDeMorte::PvpCampo).expect("PvP campo");
    assert_eq!(killer.cur_kill_depois, CUR_KILL_MAX);
    assert_eq!(killer.tot_kill_depois, TOT_KILL_MAX);
}

#[test]
fn cp_neutro_e_limite_de_recuperacao_da_vitima() {
    let assassino = PersonagemResumo {
        cp: 0,
        ..PersonagemResumo::default()
    };
    let mut vitima = PersonagemResumo {
        cp: 0,
        cur_kill: 2,
        ..PersonagemResumo::default()
    };
    let (_, victim) =
        calcular_chaos_pvp(&assassino, &vitima, TipoDeMorte::PvpCampo).expect("PvP campo");
    assert_eq!(
        victim.cp_depois, 0,
        "PKPoint 75 já está no teto de recuperação"
    );
    vitima.cp = CP_MIN;
    let (_, victim) =
        calcular_chaos_pvp(&assassino, &vitima, TipoDeMorte::PvpCampo).expect("PvP campo");
    assert_eq!(victim.cp_depois, CP_MIN, "cp -75 também é PKPoint 75");
    assert_eq!(cp_de_pk_point(PK_POINT_MIN), -74);
    assert_eq!(cp_de_pk_point(PK_NEUTRAL), 0);
    assert_eq!(cp_de_pk_point(PK_POINT_MAX), 75);
    assert!(calcular_chaos_pvp(&assassino, &vitima, TipoDeMorte::Monstro).is_none());
}

#[test]
fn pvp_campo_aplica_divisao_por_seis_e_teto() {
    let c = curva();
    assert_eq!(perda_de_exp_pvp(&c, 36, 75), 661);
    assert_eq!(perda_de_exp_pvp(&c, 36, 20), 397);
    assert_eq!(perda_de_exp_pvp(&c, 400, 75), 30_000, "teto de 30.000");
}

#[test]
fn morte_em_cidade_ou_arena_nao_perde_exp_e_classifica_por_origem() {
    let c = curva();
    let arena = Ponto::novo(2118, 2100);
    let bloco_duelo = Ponto::novo(150, 4050);
    let campo = Ponto::novo(2300, 2300);
    assert!(zona_sem_perda_de_exp(arena));
    assert!(zona_sem_perda_de_exp(bloco_duelo));
    assert!(!zona_sem_perda_de_exp(campo));
    assert_eq!(TipoDeMorte::de(arena, true), TipoDeMorte::PvpArena);
    assert_eq!(TipoDeMorte::de(bloco_duelo, true), TipoDeMorte::PvpArena);
    assert_eq!(TipoDeMorte::de(campo, true), TipoDeMorte::PvpCampo);
    assert_eq!(TipoDeMorte::de(arena, false), TipoDeMorte::Monstro);
    assert_eq!(TipoDeMorte::de(campo, false), TipoDeMorte::Monstro);
    let mut personagem = PersonagemResumo {
        level: 36,
        exp: 250_000,
        cp: -55,
        ..PersonagemResumo::default()
    };
    let pvp = penalidade_de_morte(&c, &personagem, TipoDeMorte::PvpCampo);
    assert_eq!((pvp.exp_antes, pvp.exp_depois), (250_000, 249_603));
    let cidade = penalidade_de_morte(&c, &personagem, TipoDeMorte::PvpArena);
    assert_eq!((cidade.exp_antes, cidade.exp_depois), (250_000, 250_000));
    personagem.level = 35;
    assert_eq!(
        penalidade_de_morte(&c, &personagem, TipoDeMorte::Monstro).exp_depois,
        250_000
    );
}

#[test]
fn save_de_penalidade_reduz_exp_sem_item_e_sem_mexer_no_nivel() {
    let personagem = PersonagemResumo {
        exp: 4_250,
        level: 36,
        coin: 900,
        ..PersonagemResumo::default()
    };
    let penalidade = PenalidadeDeMorte {
        exp_antes: 4_250,
        exp_depois: 3_589,
    };
    let save = save_de_penalidade(&personagem, &penalidade).expect("save");
    assert_eq!((save.exp_expected, save.exp_after), (4_250, 3_589));
    assert_eq!((save.level_expected, save.level_after), (36, 36));
    assert_eq!((save.coin_expected, save.coin_after), (900, 900));
    assert!(
        save.items.is_empty(),
        "PKDrop desligado: nenhum item perdido"
    );
    assert!(save.equip.is_none(), "sem item de morte no Equip[13]");
    let neutra = PenalidadeDeMorte {
        exp_depois: 4_250,
        ..penalidade
    };
    assert_eq!(save_de_penalidade(&personagem, &neutra), None);
}

#[test]
fn respawn_automatico_e_regra_de_produto_de_cento_e_oitenta_segundos() {
    assert_eq!(RESPAWN_AUTOMATICO_SEGUNDOS, 180);
    let morte = 1_000;
    assert!(!respawn_automatico_vencido(morte, morte + 179));
    assert!(respawn_automatico_vencido(morte, morte + 180));
    assert!(!respawn_automatico_vencido(morte, morte - 1));
}
