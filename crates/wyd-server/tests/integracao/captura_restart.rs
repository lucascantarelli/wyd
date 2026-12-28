//! Validação da captura real do cliente 7662 para a resposta do `Restart` (respawn).
//!
//! O teste só roda quando `WYD_CAPTURE_RESTART` aponta para um `capture.wydcap` fora do
//! repositório, gravado com o servidor atual depois de uma morte e de um `Restart`. Sem a
//! variável, retorna sem rodar: nenhum byte de captura sintética substitui o bruto real.
//! A validação confere o fluxo S2C desofuscado, com checksum estrito, exigindo a sequência
//! `UpdateScore` (HP/CurrHp=2) → `SetHpMp` (HP=2, MP atual e pisos de `ReqHp`/`ReqMp`) →
//! `PKInfo` próprio → `Action Effect=1/Speed=2` → `UpdateEtc`, com o mesmo `HEADER.ID` e
//! `KeyWord` do `C2S Restart`; os layouts saem dos payloads tipados.

use std::path::PathBuf;

use wyd_protocol::codec::{decode_in_place, verify_checksum, ChecksumPolicy};
use wyd_protocol::payload::{Action, PKInfo, SetHpMp, UpdateEtc, UpdateScore, WirePayload};
use wyd_protocol::{split_frame, Header, Opcode};
use wyd_server::adaptador::captura::ecap::wydcap::ler_fluxo;

/// Nome da variável com o caminho do `capture.wydcap` real.
const ENV_CAPTURA: &str = "WYD_CAPTURE_RESTART";

struct Quadro {
    cabecalho: Header,
    opcode: Opcode,
    claro: Vec<u8>,
}

fn decodificar(fluxo: &[u8], pular_initcode: bool) -> Result<Vec<Quadro>, String> {
    let mut quadros = Vec::new();
    let mut resto = fluxo;
    if pular_initcode {
        let primeiro = resto
            .get(..2)
            .map(|bytes| u16::from_le_bytes([bytes[0], bytes[1]]) as usize);
        if resto.len() >= 4 && primeiro.is_some_and(|tamanho| !(12..=8192).contains(&tamanho)) {
            resto = &resto[4..];
        }
    }
    while !resto.is_empty() {
        let (_, tamanho) =
            split_frame(resto).map_err(|erro| format!("frame inválido no fluxo: {erro}"))?;
        let mut claro = resto[..tamanho].to_vec();
        let calculado =
            decode_in_place(&mut claro).map_err(|erro| format!("desofuscação: {erro}"))?;
        let (cabecalho, _) =
            split_frame(&claro).map_err(|erro| format!("cabeçalho claro: {erro}"))?;
        verify_checksum(calculado, cabecalho.checksum, ChecksumPolicy::Strict)
            .map_err(|erro| format!("checksum estrito: {erro}"))?;
        let opcode = Opcode::from_wire(cabecalho.message_type)
            .ok_or_else(|| format!("opcode desconhecido: 0x{:04x}", cabecalho.message_type))?;
        quadros.push(Quadro {
            cabecalho,
            opcode,
            claro,
        });
        resto = &resto[tamanho..];
    }
    Ok(quadros)
}

fn conferir_cabecalho(quadro: &Quadro, id: u16, key_word: u8, nome: &str) {
    assert_eq!(quadro.cabecalho.id, id, "HEADER.ID do {nome}");
    assert_eq!(quadro.cabecalho.key_word, key_word, "KeyWord do {nome}");
}

#[test]
fn captura_do_restart_confirma_ordem_layout_e_hp_2() {
    let Some(caminho) = std::env::var_os(ENV_CAPTURA) else {
        eprintln!("{ENV_CAPTURA} ausente: validação da captura de Restart não executada");
        return;
    };
    let fluxo = ler_fluxo(&PathBuf::from(&caminho)).expect("capture.wydcap válido");
    assert!(
        fluxo.resumo.completo,
        "captura incompleta (motivo={}): não é prova",
        fluxo.resumo.motivo
    );
    let c2s = decodificar(&fluxo.bytes_c2s, true).expect("fluxo C2S");
    let s2c = decodificar(&fluxo.bytes_s2c, false).expect("fluxo S2C");
    let restart = c2s
        .iter()
        .find(|quadro| quadro.opcode == Opcode::Restart)
        .expect("captura sem C2S Restart (0x0289)");
    let id_cliente = restart.cabecalho.id;
    let key_word = restart.cabecalho.key_word;

    let (indice_score, score) = s2c
        .windows(2)
        .enumerate()
        .find_map(|(indice, par)| {
            if par[0].opcode != Opcode::UpdateScore || par[1].opcode != Opcode::SetHpMp {
                return None;
            }
            let score = UpdateScore::decode_checked(&par[0].claro).expect("UpdateScore");
            (score.hp == 2 && score.curr_hp == 2).then_some((indice, score))
        })
        .expect("captura sem UpdateScore (HP/CurrHp=2) seguido de SetHpMp");
    let quadro_score = &s2c[indice_score];
    let quadro_hpmp = &s2c[indice_score + 1];
    conferir_cabecalho(quadro_score, id_cliente, key_word, "UpdateScore");
    conferir_cabecalho(quadro_hpmp, id_cliente, key_word, "SetHpMp");
    let hpmp = SetHpMp::decode_checked(&quadro_hpmp.claro).expect("SetHpMp");
    assert_eq!(hpmp.hp, score.hp, "HP do SetHpMp igual ao do UpdateScore");
    assert_eq!(hpmp.hp, 2, "HP=2 no SetHpMp");
    assert_eq!(
        hpmp.mp, score.mp,
        "MP do SetHpMp igual ao MP do UpdateScore"
    );
    assert_eq!(
        hpmp.mp, score.curr_mp,
        "MP do SetHpMp igual ao CurrMp do UpdateScore"
    );
    assert!(hpmp.req_hp >= hpmp.hp, "ReqHp abaixo do HP no SetHpMp");
    assert!(hpmp.req_mp >= hpmp.mp, "ReqMp abaixo do MP no SetHpMp");

    let quadro_pk = s2c
        .get(indice_score + 2)
        .filter(|quadro| quadro.opcode == Opcode::PKInfo)
        .expect("captura sem PKInfo próprio depois do SetHpMp");
    conferir_cabecalho(quadro_pk, id_cliente, key_word, "PKInfo");
    assert_eq!(
        PKInfo::decode_checked(&quadro_pk.claro)
            .expect("PKInfo")
            .parm,
        PKInfo::NORMAL
    );

    let indice_action = s2c
        .iter()
        .enumerate()
        .skip(indice_score + 3)
        .find_map(|(indice, quadro)| (quadro.opcode == Opcode::Action).then_some(indice))
        .expect("captura sem Action depois do PKInfo próprio");
    for quadro in &s2c[indice_score + 3..indice_action] {
        assert!(
            matches!(quadro.opcode, Opcode::CreateMob | Opcode::PKInfo),
            "quadro inesperado entre PKInfo próprio e Action: {:?}",
            quadro.opcode
        );
    }
    let quadro_action = &s2c[indice_action];
    conferir_cabecalho(quadro_action, id_cliente, key_word, "Action");
    let action = Action::decode_checked(&quadro_action.claro).expect("Action");
    assert_eq!((action.effect, action.speed), (1, 2), "Action do respawn");
    assert_eq!(action.route, [0u8; 24], "rota zerada no Action do respawn");

    let quadro_etc = s2c
        .get(indice_action + 1)
        .filter(|quadro| quadro.opcode == Opcode::UpdateEtc)
        .expect("captura sem UpdateEtc imediatamente depois do Action");
    conferir_cabecalho(quadro_etc, id_cliente, key_word, "UpdateEtc");
    UpdateEtc::decode_checked(&quadro_etc.claro).expect("UpdateEtc");

    eprintln!(
        "captura Restart validada: UpdateScore {} B -> SetHpMp {} B -> PKInfo -> Action Effect=1/Speed=2 -> UpdateEtc {} B; HP=2; ID={id_cliente}",
        UpdateScore::WIRE_LEN,
        SetHpMp::WIRE_LEN,
        UpdateEtc::WIRE_LEN
    );
}
