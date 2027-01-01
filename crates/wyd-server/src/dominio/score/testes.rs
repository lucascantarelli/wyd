use super::*;
use wyd_core::modelo::adicionais::{empacotar, EF_AC, EF_RESISTALL, PAR_VAZIO};
use wyd_core::modelo::personagem::PersonagemResumo;

fn item(index: i16, refine: u8, flags: i32) -> ItemResumo {
    ItemResumo {
        index,
        qty: 1,
        refine,
        ancient: false,
        gem_effect: 0,
        gem_value: 0,
        flags,
    }
}

fn personagem(classe: i16) -> PersonagemResumo {
    let (str_, int_, dex, con) = match classe {
        0 => (8, 4, 7, 6),
        1 => (5, 8, 5, 5),
        2 => (6, 6, 9, 5),
        _ => (8, 9, 13, 6),
    };
    let mut p = PersonagemResumo {
        class: classe,
        level: 400,
        hp: 1,
        mp: 1,
        ..PersonagemResumo::default()
    };
    p.base_score.level = 400;
    p.base_score.ac = 4;
    p.base_score.damage = 5;
    p.base_score.strength = str_;
    p.base_score.intelligence = int_;
    p.base_score.dexterity = dex;
    p.base_score.constitution = con;
    p.base_score.max_hp = 1;
    p.base_score.max_mp = 1;
    p
}

#[test]
fn tk_nivel_400_sem_itens_dobra_o_hp_mp_base_como_a_referencia() {
    let s = recalcular(&personagem(0));
    assert_eq!((s.ac, s.damage), (4, 5));
    assert_eq!(
        s.max_hp, 2_560,
        "1280 base, dobrado por BASE_GetCurrentScore"
    );
    assert_eq!(s.max_mp, 890, "445 base, dobrado por BASE_GetCurrentScore");
    assert_eq!(
        (s.strength, s.intelligence, s.dexterity, s.constitution),
        (8, 4, 7, 6)
    );
}

#[test]
fn hp_mp_base_oficial_por_classe_no_nivel_400() {
    for (classe, hp, mp) in [(0, 1280, 445), (1, 460, 1265), (2, 470, 855), (3, 875, 460)] {
        let s = recalcular(&personagem(classe));
        assert_eq!(s.max_hp, hp * 2, "classe {classe} HP");
        assert_eq!(s.max_mp, mp * 2, "classe {classe} MP");
    }
}

#[test]
fn pedras_espirituais_somam_hpadd2_e_mpadd2_com_refino() {
    let mut p = personagem(0);
    let hpadd = empacotar([EF_HPADD2, 20], PAR_VAZIO);
    let mpadd = empacotar([EF_MPADD2, 20], PAR_VAZIO);
    p.equip[10] = item(633, 9, hpadd);
    p.equip[11] = item(633, 9, mpadd);
    let s = recalcular(&p);
    assert_eq!(s.max_hp, 3_532, "2560 * 138 / 100");
    assert_eq!(s.max_mp, 1_228, "890 * 138 / 100");
}

#[test]
fn arma_e_armadura_aplicam_refino_e_slot_direito_nao_soma_dano() {
    let mut p = personagem(0);
    p.equip[1] = item(1500, 0, empacotar([EF_DAMAGE, 30], [EF_AC, 30]));
    p.equip[6] = item(3604, 11, empacotar([EF_DAMAGE, 81], PAR_VAZIO));
    p.equip[7] = item(3604, 11, empacotar([EF_DAMAGE, 81], PAR_VAZIO));
    let s = recalcular(&p);
    assert_eq!(s.ac, 4 + 30, "AC do slot 1");
    assert_eq!(s.damage, 5 + 30 + 170, "arma dupla usa o maior dano");
}

#[test]
fn sem_score_base_valido_mantem_current_score_da_fixture() {
    let mut p = personagem(0);
    p.base_score = ScoreResumo::default();
    p.current_score.damage = 777;
    assert!(!tem_base(&p));
    assert_eq!(recalcular(&p).damage, 777);
}

#[test]
fn derivados_leem_magia_critico_resistencia_e_regeneracao() {
    let mut p = personagem(1);
    p.equip[1] = item(1500, 0, empacotar([EF_MAGIC, 10], [EF_CRITICAL2, 70]));
    p.equip[2] = item(1501, 0, empacotar([EF_RESISTALL, 10], [EF_REGENHP, 7]));
    p.equip[3] = item(1502, 0, empacotar([EF_RESIST1, 5], [EF_REGENMP, 3]));
    let d = derivados(&p);
    assert_eq!(d.magic, 2);
    assert_eq!(d.critical, 17);
    assert_eq!(d.regen_hp, 7);
    assert_eq!(d.regen_mp, 3);
    assert_eq!(d.resist, [15, 10, 10, 10]);
}

#[test]
fn efeitos_de_atributo_entram_no_score_e_no_hp() {
    let mut p = personagem(0);
    p.equip[1] = item(1500, 0, empacotar([EF_STR, 5], [EF_CON, 5]));
    p.equip[2] = item(1501, 0, empacotar([EF_SPECIALALL, 18], [EF_ACADD, 4]));
    let s = recalcular(&p);
    assert_eq!((s.strength, s.constitution), (13, 11));
    assert_eq!(s.special[0], 0);
    assert_eq!(s.special[1], 18);
    assert_eq!(s.ac, 8);
    assert_eq!(s.max_hp, 2_560 + 10, "2*1280 + 2*delta de Con");
}
