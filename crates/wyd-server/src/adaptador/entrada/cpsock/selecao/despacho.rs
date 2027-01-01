//! Despacho de opcodes da cena após o gate de bloqueio e antes do `CharacterLogin`.

use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_protocol::wire::opcode::Opcode;

use crate::aplicacao::sessao_persistida::{SessaoAberta, SessoesDoCanal};

use super::super::conexao::Escritor;
use super::super::leitura::Pedido;
use super::super::servidor::log;
use super::super::visibilidade::CentralDeCena;
use super::super::Erro;

/// Estado do laço de seleção usado pelos handlers despachados.
pub(super) struct Contexto<'a> {
    pub(super) escritor: &'a Escritor,
    pub(super) sessoes: Option<&'a SessoesDoCanal>,
    pub(super) aberta: Option<&'a SessaoAberta>,
    pub(super) cena: Option<&'a CentralDeCena>,
    pub(super) personagens: &'a mut Vec<PersonagemResumo>,
    pub(super) encerrar: &'a mut bool,
}

/// Executa o handler do opcode; `Ok(true)` quando o frame foi tratado (ou
/// descartado) e o loop deve ler o próximo, `Ok(false)` só para `CharacterLogin`.
pub(super) fn tratar(
    ctx: &mut Contexto<'_>,
    pedido: &Pedido,
    slot_em_cena: Option<i16>,
) -> Result<bool, Erro> {
    let Contexto {
        escritor,
        sessoes,
        aberta,
        cena,
        personagens,
        encerrar,
    } = ctx;
    let escritor = *escritor;
    let sessoes = *sessoes;
    let aberta = *aberta;
    let cena = *cena;
    let personagens = &mut **personagens;
    let encerrar = &mut **encerrar;
    let opcode = pedido.opcode;
    if opcode == Some(Opcode::MessageChat) {
        super::super::chat::tratar(escritor, sessoes, aberta, pedido, slot_em_cena)?;
        return Ok(true);
    }
    if opcode == Some(Opcode::Action) {
        super::tratar_action(escritor, sessoes, aberta, pedido, cena)?;
        return Ok(true);
    }
    if matches!(
        opcode,
        Some(Opcode::Attack | Opcode::AttackOne | Opcode::AttackTwo)
    ) {
        super::ataque::tratar(escritor, sessoes, aberta, slot_em_cena, pedido, cena)?;
        return Ok(true);
    }
    if opcode == Some(Opcode::ReqTeleport) {
        super::super::teleporte::tratar(escritor, sessoes, aberta, slot_em_cena, pedido, cena)?;
        return Ok(true);
    }
    if opcode == Some(Opcode::Restart) {
        super::super::restart::tratar(escritor, sessoes, aberta, slot_em_cena, pedido, cena)?;
        return Ok(true);
    }
    if opcode == Some(Opcode::REQShopList) {
        super::loja::tratar(escritor, sessoes, aberta, slot_em_cena, pedido, cena)?;
        return Ok(true);
    }
    if opcode == Some(Opcode::Quest) {
        super::quest::tratar(
            escritor,
            sessoes,
            aberta,
            slot_em_cena,
            pedido,
            cena,
            personagens,
        )?;
        return Ok(true);
    }
    if matches!(opcode, Some(Opcode::Buy | Opcode::Sell)) {
        super::comercio::tratar(escritor, sessoes, aberta, slot_em_cena, pedido, cena)?;
        return Ok(true);
    }
    if opcode == Some(Opcode::UseItem) {
        super::item::tratar(escritor, sessoes, aberta, slot_em_cena, pedido, cena)?;
        return Ok(true);
    }
    if opcode == Some(Opcode::ApplyBonus) {
        super::bonus::tratar(escritor, sessoes, aberta, slot_em_cena, pedido, cena)?;
        return Ok(true);
    }
    if matches!(
        opcode,
        Some(Opcode::TradingItem | Opcode::Deposit | Opcode::Withdraw)
    ) {
        super::bau::tratar(escritor, sessoes, aberta, slot_em_cena, pedido, cena)?;
        return Ok(true);
    }
    if opcode == Some(Opcode::ChangeCity) {
        super::super::cidade::tratar(aberta, pedido);
        return Ok(true);
    }
    if super::super::logout::eh_pedido_logout(pedido) {
        super::super::logout::tratar(escritor, aberta, pedido, slot_em_cena, encerrar)?;
        return Ok(true);
    }
    if opcode == Some(Opcode::MessageWhisper) {
        super::super::troca::atender_srv(
            escritor,
            sessoes,
            aberta,
            pedido,
            slot_em_cena,
            cena,
            encerrar,
        )?;
        return Ok(true);
    }
    if opcode != Some(Opcode::CharacterLogin) {
        let tamanho = pedido.pacote.len();
        let aviso = format!("result=tolerado camada=selecao size={tamanho}");
        log("info", "login", &aviso);
        return Ok(true);
    }
    Ok(false)
}
