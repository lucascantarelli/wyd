//! Tradução do personagem novo validado para o DTO do `wyd-db`.
//!
//! Todos os campos vêm da ficha de nível 1 e do `BaseMob` real da classe; o
//! adaptador de banco só persiste o que está aqui.

use wyd_db::adaptador::postgres::core_repository::{PersonagemItemNovo, PersonagemNovo};

use crate::dominio::personagem::NovoPersonagem;

pub(super) fn banco_de(novo: &NovoPersonagem) -> PersonagemNovo {
    let ficha = novo.ficha();
    let mob = novo.base_mob();
    let itens = novo
        .itens_iniciais()
        .into_iter()
        .map(|item| PersonagemItemNovo {
            slot: item.slot,
            item_index: i32::from(item.item_index),
            qty: item.qty,
        })
        .collect();
    PersonagemNovo {
        slot: novo.slot,
        nome: novo.nome.clone(),
        classe: novo.codigo_classe(),
        hp_max: novo.hp_max(),
        mp_max: novo.mp_max(),
        forca: i16::try_from(ficha.forca).unwrap_or(0),
        inteligencia: i16::try_from(ficha.inteligencia).unwrap_or(0),
        destreza: i16::try_from(ficha.destreza).unwrap_or(0),
        constituicao: i16::try_from(ficha.constituicao).unwrap_or(0),
        coin: mob.coin,
        magic: mob.magic,
        learned_skill_mask: mob.learned_skill,
        score_bonus: mob.score_bonus,
        special_bonus: mob.special_bonus,
        skill_bonus: mob.skill_bonus,
        critical: mob.critical,
        save_mana: mob.save_mana,
        recall_x: mob.spx,
        recall_y: mob.spy,
        pos_x: mob.spx,
        pos_y: mob.spy,
        regen_hp: mob.regen_hp,
        regen_mp: mob.regen_mp,
        resist: mob.resist,
        ac: mob.current_score.ac,
        damage: mob.current_score.damage,
        attack_run: i16::from(mob.current_score.attack_run),
        direction: i16::from(mob.current_score.direction),
        chaos_rate: i16::from(mob.current_score.chaos_rate),
        special: mob.current_score.special.map(i32::from),
        short_skill: mob.skill_bar.map(i16::from),
        itens,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::dominio::encodacao::codificar_cp1252;

    fn campo(texto: &str) -> [u8; 16] {
        let mut campo = [0u8; 16];
        let bytes = codificar_cp1252(texto).expect("CP1252");
        campo[..bytes.len()].copy_from_slice(&bytes);
        campo
    }

    #[test]
    fn banco_de_leva_basemob_inventario_e_posicao() {
        let novo = NovoPersonagem::novo(2, &campo("AutoTeste"), 3).expect("válido");
        let banco = banco_de(&novo);
        assert_eq!((banco.hp_max, banco.mp_max), (77, 61));
        assert_eq!(banco.classe, 3);
        assert_eq!(banco.coin, 5_000_000);
        assert_eq!((banco.recall_x, banco.recall_y), (2096, 2096));
        assert_eq!((banco.pos_x, banco.pos_y), (2096, 2096));
        assert_eq!((banco.ac, banco.damage), (4, 5));
        assert_eq!(banco.critical, 255);
        assert_eq!(banco.save_mana, 255);
        assert_eq!(banco.resist, [-11; 4]);
        assert_eq!(banco.short_skill, [255; 4]);
        assert_eq!(banco.itens.len(), 12);
        assert_eq!(banco.itens[0].slot, 0);
        assert_eq!(banco.itens[0].item_index, 31);
        assert_eq!(banco.itens[7].qty, 120);
        assert_eq!(banco.itens[11].slot, 79);
        assert_eq!(banco.itens[11].item_index, 547);
    }
}
