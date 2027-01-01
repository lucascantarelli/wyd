//! Montagem dos corpos de seleção e entrada em cena a partir do resumo do banco.
//!
//! `CNFAccountLogin` carrega o `STRUCT_SELCHAR` com os quatro personagens vivos;
//! `CNFCharacterLogin` e `CreateMob` usam o personagem escolhido, ambos com o
//! mesmo `client_id` determinístico da sessão.

use wyd_core::modelo::personagem::{PersonagemResumo, ScoreResumo};
use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::payload::{
    CNFAccountLogin, CNFCharacterLogin, CreateMob, SelChar, StructMob, StructScore, WirePayload,
};
use wyd_protocol::wire::header::HEADER_SIZE;

use super::item_wire::item_para_wire;
use super::Erro;
use crate::dominio::basemob;
use crate::dominio::cidade::posicao_de_entrada;
use crate::dominio::encodacao::{preencher_nome, preencher_nome_truncado, ErroCp1252};
use crate::dominio::personagem::{NOME_CAMPO_BYTES, NOME_MAX_BYTES};
use crate::dominio::renascimento::pk_point_de_cp;
use crate::dominio::velocidade::attack_run_com_montaria;

fn falha_cp1252(erro: ErroCp1252) -> Erro {
    Erro::Frame(format!("CP1252: {erro}"))
}

fn nome_em_campo(destino: &mut [u8], nome: &str) -> Result<(), Erro> {
    preencher_nome(&mut destino[..NOME_MAX_BYTES], nome).map_err(falha_cp1252)?;
    destino[NOME_MAX_BYTES..].fill(0);
    Ok(())
}

/// Empacota `MobName[16]` de jogador: nome (12 B), `[12]=PKPoint`,
/// `[13]=CurKill` e `[14..15]=TotKill` em little-endian (`createmob.go`).
fn nome_em_mob_name_jogador(
    destino: &mut [u8; NOME_CAMPO_BYTES],
    nome: &str,
    pk_point: u8,
    cur_kill: u8,
    tot_kill: u16,
) -> Result<(), Erro> {
    nome_em_campo(destino, nome)?;
    destino[NOME_MAX_BYTES] = pk_point;
    destino[NOME_MAX_BYTES + 1] = cur_kill;
    destino[NOME_MAX_BYTES + 2..NOME_MAX_BYTES + 4].copy_from_slice(&tot_kill.to_le_bytes());
    Ok(())
}

/// O cliente soma 1 no nível exibido; o banco guarda 1-based e o fio sai 0-based.
pub(super) fn nivel_para_wire(level: i32) -> i32 {
    level.saturating_sub(1)
}

fn i32_de_i64(valor: i64) -> i32 {
    i32::try_from(valor).unwrap_or(if valor < 0 { i32::MIN } else { i32::MAX })
}

pub(super) fn u8_de_i16(valor: i16) -> u8 {
    u8::try_from(valor).unwrap_or(if valor < 0 { 0 } else { u8::MAX })
}

pub(super) fn resist_para_wire(resist: [i16; 4]) -> [u8; 4] {
    let mut bytes = [0u8; 4];
    for (indice, valor) in resist.iter().enumerate() {
        bytes[indice] = i8::try_from(*valor).unwrap_or(0) as u8;
    }
    bytes
}

fn u16_de_i16(valor: i16) -> u16 {
    u16::try_from(valor).unwrap_or(0)
}

fn score_para_wire(score: &ScoreResumo, classe: i16) -> StructScore {
    let merchant = basemob::classe_do_codigo(classe).map_or(0, basemob::merchant_da_classe);
    StructScore {
        level: nivel_para_wire(score.level),
        ac: score.ac,
        damage: score.damage,
        merchant,
        attack_run: score.attack_run,
        direction: score.direction,
        chaos_rate: score.chaos_rate,
        max_hp: score.max_hp,
        max_mp: score.max_mp,
        hp: score.hp,
        mp: score.mp,
        strength: score.strength,
        intelligence: score.intelligence,
        dexterity: score.dexterity,
        constitution: score.constitution,
        special: score.special,
    }
}

pub(super) fn score_corrente(personagem: &PersonagemResumo) -> StructScore {
    let recalculado = crate::dominio::score::tem_base(personagem)
        .then(|| crate::dominio::score::recalcular(personagem));
    let origem = recalculado.as_ref().unwrap_or(&personagem.current_score);
    let mut score = score_para_wire(origem, personagem.class);
    score.level = nivel_para_wire(personagem.level);
    score.attack_run = attack_run_com_montaria(score.attack_run, personagem.equip[14].index > 0);
    score
}

pub(super) fn selchar_de_personagens(personagens: &[PersonagemResumo]) -> Result<SelChar, Erro> {
    let mut sel = SelChar::default();
    for personagem in personagens {
        let slot = usize::try_from(personagem.slot).unwrap_or(usize::MAX);
        if slot >= 4 {
            continue;
        }
        let (retorno_x, retorno_y) = retorno(personagem);
        sel.spx[slot] = retorno_x;
        sel.spy[slot] = retorno_y;
        nome_em_campo(&mut sel.name[slot], &personagem.name)?;
        sel.score[slot] = score_corrente(personagem);
        for (index, item) in personagem.equip.iter().enumerate() {
            sel.equip[slot][index] = item_para_wire(*item, index, personagem.class);
        }
        sel.guild[slot] = 0;
        sel.coin[slot] = i32_de_i64(personagem.coin);
        sel.exp[slot] = personagem.exp;
    }
    Ok(sel)
}

/// Corpo do `_MSG_CNFAccountLogin` com a lista de personagens da conta.
///
/// # Errors
///
/// Devolve [`Erro::Frame`] quando um nome não é CP1252 ou o corpo não codifica.
pub(super) fn corpo_cnf(login: &str, personagens: &[PersonagemResumo]) -> Result<Vec<u8>, Erro> {
    let mut cnf = CNFAccountLogin {
        unknow_28: 1,
        sel: selchar_de_personagens(personagens)?,
        ..CNFAccountLogin::default()
    };
    preencher_nome_truncado(&mut cnf.account_name, login).map_err(falha_cp1252)?;
    let mut packet = vec![0u8; CNFAccountLogin::WIRE_LEN];
    cnf.encode_into(&mut packet)
        .map_err(|e| Erro::Frame(e.to_string()))?;
    Ok(packet[HEADER_SIZE..].to_vec())
}

fn par(ponto: Ponto) -> (i16, i16) {
    (
        i16::try_from(ponto.x).unwrap_or(0),
        i16::try_from(ponto.y).unwrap_or(0),
    )
}

fn posicao(personagem: &PersonagemResumo) -> (i16, i16) {
    par(posicao_de_entrada(personagem))
}

fn retorno(personagem: &PersonagemResumo) -> (i16, i16) {
    par(personagem.ponto_retorno())
}

/// Monta o `CNFCharacterLogin` do personagem selecionado.
///
/// # Errors
///
/// Devolve [`Erro::Frame`] quando o nome não é CP1252.
pub(super) fn cnf_personagem(
    personagem: &PersonagemResumo,
    slot: i16,
    client_id: u16,
) -> Result<CNFCharacterLogin, Erro> {
    let mut cnf = CNFCharacterLogin::default();
    let (pos_x, pos_y) = posicao(personagem);
    cnf.pos_x = pos_x;
    cnf.pos_y = pos_y;
    cnf.slot = u16::try_from(slot).unwrap_or(0);
    cnf.client_id = client_id;
    cnf.weather = 0;
    // O cliente monta a barra com `CNFCharacterLogin.short_skill[4..16]` e
    // `mob.skill_bar[0..4]`; copiar os atalhos para os quatro primeiros slots
    // duplicaria os ícones na barra.
    cnf.short_skill = [0xFF; 16];
    let mut mob = StructMob::default();
    nome_em_mob_name_jogador(
        &mut mob.mob_name,
        &personagem.name,
        pk_point_de_cp(personagem.cp),
        personagem.cur_kill,
        personagem.tot_kill,
    )?;
    mob.class = u8_de_i16(personagem.class);
    mob.coin = i32_de_i64(personagem.coin);
    mob.exp = personagem.exp;
    let (retorno_x, retorno_y) = retorno(personagem);
    mob.spx = retorno_x;
    mob.spy = retorno_y;
    mob.base_score = score_para_wire(&personagem.base_score, personagem.class);
    mob.current_score = score_corrente(personagem);
    for (index, item) in personagem.equip.iter().enumerate() {
        mob.equip[index] = item_para_wire(*item, index, personagem.class);
    }
    for (index, item) in personagem.carry.iter().enumerate() {
        mob.carry[index] = item_para_wire(*item, 16 + index, personagem.class);
    }
    mob.learned_skill = i32_de_i64(personagem.learned_skill_mask);
    mob.magic = u32::try_from(personagem.magic).unwrap_or(0);
    mob.score_bonus = u16::try_from(personagem.score_bonus).unwrap_or(0);
    mob.special_bonus = u16::try_from(personagem.special_bonus).unwrap_or(0);
    mob.skill_bonus = u16::try_from(personagem.skill_bonus).unwrap_or(0);
    mob.critical = u8_de_i16(personagem.critical);
    mob.save_mana = u8_de_i16(personagem.save_mana);
    mob.skill_bar = personagem.short_skill;
    mob.guild_level = 0;
    mob.regen_hp = u16::try_from(personagem.regen_hp).unwrap_or(0);
    mob.regen_mp = u16::try_from(personagem.regen_mp).unwrap_or(0);
    mob.resist = resist_para_wire(personagem.resist);
    cnf.mob = mob;
    Ok(cnf)
}

/// Monta o `CreateMob` do próprio personagem na entrada em cena.
///
/// # Errors
///
/// Devolve [`Erro::Frame`] quando o nome não é CP1252.
pub(super) fn create_mob(personagem: &PersonagemResumo, client_id: u16) -> Result<CreateMob, Erro> {
    let (pos_x, pos_y) = posicao(personagem);
    let mut mob_name = [0u8; NOME_CAMPO_BYTES];
    nome_em_mob_name_jogador(
        &mut mob_name,
        &personagem.name,
        pk_point_de_cp(personagem.cp),
        personagem.cur_kill,
        personagem.tot_kill,
    )?;
    let mut equip = [0u16; 16];
    for (index, item) in personagem.equip.iter().enumerate() {
        equip[index] = if item.index > 0 {
            u16::try_from(item.index).unwrap_or(0)
        } else {
            0
        };
    }
    let score = score_corrente(personagem);
    Ok(CreateMob {
        pos_x: u16_de_i16(pos_x),
        pos_y: u16_de_i16(pos_y),
        mob_id: client_id,
        mob_name,
        equip,
        affect: [0; 32],
        guild: 0,
        guild_member_type: 0,
        unknow: [0; 3],
        level: score.level,
        ac: score.ac,
        damage: score.damage,
        merchant: score.merchant,
        attack_run: score.attack_run,
        direction: score.direction,
        chaos_rate: score.chaos_rate,
        max_hp: score.max_hp,
        max_mp: score.max_mp,
        hp: score.hp,
        mp: score.mp,
        strength: score.strength,
        intelligence: score.intelligence,
        dexterity: score.dexterity,
        constitution: score.constitution,
        create_type: CreateMob::CREATE_JUST_ENTERED,
        anct_code: [0; 16],
        tab: [0; 26],
        hold: 0,
    })
}
