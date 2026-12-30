//! Handler CPSock de `Attack`/`AttackOne`/`AttackTwo` (`G-03`/frente 2).
//!
//! Decodifica o payload existente (tolerando o frame maior do cliente 7662 no
//! `AttackOne`), pede a resolução à cena e responde com o mesmo `Attack<N>` do
//! pedido, preenchido com HP/MP/EXP/posição do atacante e o dano por alvo.
//! `dam[0].Damage == -1` seleciona skill do catálogo (`skill_index`); os demais
//! valores são corpo a corpo. Recusas de cooldown, alcance, vista, skill ou MP
//! não respondem; o HP alterado do alvo é persistido, e a morte emite
//! `RemoveMob::DEATH` ao atacante e aos jogadores com o alvo na vista, removendo
//! o alvo da cena. O protocolo não muda.

use wyd_core::porta::core_repository::StoreError;
use wyd_protocol::payload::{Attack, RemoveMob, TargetDamage, WirePayload};
use wyd_protocol::wire::opcode::Opcode;

use crate::aplicacao::sessao_persistida::{ErroSessaoPersistida, SessaoAberta, SessoesDoCanal};

use super::super::conexao::Escritor;
use super::super::leitura::Pedido;
use super::super::resposta;
use super::super::servidor::log;
use super::super::teleporte::agora_ms;
use super::super::visibilidade::{CentralDeCena, DadosDeAtaque, ResultadoDeAtaqueNaCena};
use super::super::Erro;
use super::ataque_apoio::{
    persistir_chaos_e_acks, persistir_recompensas_de_equipe, responder_recompensa,
    resposta_recusada, u16_coordenada, RecompensaVisivel,
};
use super::client_id;

fn tratar_decodificado<const N: usize>(
    escritor: &Escritor,
    aberta: &SessaoAberta,
    sessoes: &SessoesDoCanal,
    pedido: &Pedido,
    cena: Option<&CentralDeCena>,
    ataque: Attack<N>,
) -> Result<(), Erro> {
    let sessao = aberta.session_id;
    let sessao_id = client_id(sessao);
    let Some(cena) = cena else {
        resposta_recusada(sessao, "sem_cena");
        return Ok(());
    };
    let alvos: Vec<i32> = ataque.dam.iter().map(|alvo| alvo.target_id).collect();
    let usar_skill = ataque.dam.first().is_some_and(|alvo| alvo.damage == -1);
    let habilidade = if usar_skill {
        sessoes.habilidade(ataque.skill_index)
    } else {
        None
    };
    let agora = u64::from(agora_ms());
    let semente = u32::try_from(agora & 0xFFFF_FFFF).unwrap_or(0)
        ^ pedido.client_tick
        ^ u32::try_from(sessao.get() & 0xFFFF_FFFF).unwrap_or(0);
    let dados = DadosDeAtaque {
        usar_skill,
        habilidade,
        progresso: ataque.progress,
        semente,
        permite_proc: N > 1,
        party: sessoes.membros_da_party(sessao),
    };
    let relato = match cena.atacar(sessao, agora, &alvos, &dados) {
        ResultadoDeAtaqueNaCena::Recusado(motivo) => {
            resposta_recusada(sessao, motivo);
            return Ok(());
        }
        ResultadoDeAtaqueNaCena::Resolvido(relato) => *relato,
    };
    let mut ataque_incerto = None;
    for alvo in &relato.atingidos {
        let persistencia =
            cena.persistir_hp_do_alvo(sessoes, alvo.sessao, alvo.conta, alvo.personagem);
        if let Some(Err(erro)) = &persistencia {
            log(
                "warn",
                "login",
                &format!(
                    "result=ataque_hp_recusado sessao={} alvo_sessao={} personagem={} hp={} erro={erro}",
                    sessao.get(),
                    alvo.sessao.get(),
                    alvo.personagem.get(),
                    alvo.hp
                ),
            );
        }
        if let Some(Err(erro)) = persistencia {
            if matches!(
                &erro,
                ErroSessaoPersistida::Persistencia(StoreError::CommitUncertain)
            ) && ataque_incerto.is_none()
            {
                ataque_incerto = Some(erro);
            }
        }
    }
    if let Some(erro) = persistir_chaos_e_acks(sessoes, cena, sessao, &relato) {
        if ataque_incerto.is_none() {
            ataque_incerto = Some(erro);
        }
    }
    if let Some(erro) =
        super::ataque_nyerds::persistir(sessoes, cena, sessao, &relato.nyerds_salvos)
    {
        if ataque_incerto.is_none() {
            ataque_incerto = Some(erro);
        }
    }
    if let Some(erro) = ataque_incerto {
        return Err(Erro::Persistencia(format!("ataque incerto: {erro}")));
    }
    if relato.mp_alterado {
        if let Some(resumo) = cena.personagem_da_sessao(sessao) {
            if let Err(erro) =
                sessoes.persistir_mp(sessao, aberta.account_id, resumo.character_id, relato.mp)
            {
                log(
                    "warn",
                    "login",
                    &format!(
                        "result=ataque_mp_recusado sessao={} personagem={} mp={} erro={erro}",
                        sessao.get(),
                        resumo.character_id.get(),
                        relato.mp
                    ),
                );
                if matches!(
                    erro,
                    ErroSessaoPersistida::Persistencia(StoreError::CommitUncertain)
                ) {
                    return Err(Erro::Persistencia(format!("ataque incerto: {erro}")));
                }
            }
        }
    }
    let mut resumo_atualizado = None;
    let mut itens_nivel = Vec::new();
    if let Some(save) = relato.recompensa.as_ref() {
        if let Some(resumo) = cena.personagem_da_sessao(sessao) {
            match sessoes.persistir_recompensa(sessao, aberta.account_id, resumo.character_id, save)
            {
                Ok(()) => {
                    itens_nivel = super::ataque_apoio::sincronizar_premios_de_nivel(
                        sessoes,
                        cena,
                        sessao,
                        aberta.account_id,
                        &resumo,
                        save,
                    );
                    resumo_atualizado = Some(resumo);
                }
                Err(erro) => {
                    log(
                        "warn",
                        "login",
                        &format!(
                            "result=ataque_recompensa_recusada sessao={} personagem={} erro={erro}",
                            sessao.get(),
                            resumo.character_id.get()
                        ),
                    );
                    if matches!(
                        erro,
                        ErroSessaoPersistida::Persistencia(StoreError::CommitUncertain)
                    ) {
                        return Err(Erro::Persistencia(format!("ataque incerto: {erro}")));
                    }
                }
            }
        }
    }
    if let Some(erro) = persistir_recompensas_de_equipe(sessoes, cena, sessao, &relato) {
        return Err(Erro::Persistencia(format!("ataque incerto: {erro}")));
    }
    let mut resposta = ataque;
    resposta.current_hp = relato.hp;
    resposta.current_mp = relato.mp;
    resposta.current_exp = relato.exp;
    resposta.pos_x = u16_coordenada(relato.posicao.x);
    resposta.pos_y = u16_coordenada(relato.posicao.y);
    resposta.attacker_id = sessao_id;
    resposta.progress = relato.progresso;
    resposta.double_critical = relato.critico_duplo;
    resposta.req_mp = relato.req_mp;
    resposta.dam = [TargetDamage::default(); N];
    for (slot, dano) in resposta.dam.iter_mut().zip(relato.danos) {
        *slot = dano;
    }
    resposta::responder_payload_com_tick(
        escritor,
        pedido.key_word,
        resposta::ID_CENA,
        pedido.client_tick,
        &resposta,
    )?;
    for &morto in &relato.mortos {
        let remove = RemoveMob {
            remove_type: RemoveMob::DEATH,
        };
        resposta::responder_payload_com_tick(escritor, pedido.key_word, morto, 0, &remove)?;
    }
    if let (Some(resumo), Some(save)) = (resumo_atualizado.as_ref(), relato.recompensa.as_ref()) {
        responder_recompensa(RecompensaVisivel {
            escritor,
            key_word: pedido.key_word,
            sessao,
            sessao_id,
            resumo,
            save,
            itens_nivel: &itens_nivel,
            cena,
        })?;
    }
    log(
        "info",
        "login",
        &format!(
            "result=ataque sessao={} opcode={:#06x} alvos={} acertos={} mortes={} fora_alcance={} fora_vista={}",
            sessao.get(),
            pedido.opcode.map_or(0, Opcode::wire),
            alvos.len(),
            relato.acertos,
            relato.mortos.len(),
            relato.fora_de_alcance,
            relato.fora_da_vista
        ),
    );
    if let Some(save) = relato.recompensa.as_ref() {
        log(
            "info",
            "login",
            &format!(
                "result=abate_recompensa sessao={} exp={}->{} nivel={}->{} moeda={}->{} drops={}",
                sessao.get(),
                save.exp_expected,
                save.exp_after,
                save.level_expected,
                save.level_after,
                save.coin_expected,
                save.coin_after,
                save.items.len()
            ),
        );
    }
    Ok(())
}

fn tratar_corpo<const N: usize>(
    escritor: &Escritor,
    aberta: &SessaoAberta,
    sessoes: &SessoesDoCanal,
    pedido: &Pedido,
    cena: Option<&CentralDeCena>,
) -> Result<(), Erro> {
    match Attack::<N>::decode(&pedido.pacote) {
        Ok(ataque) => tratar_decodificado(escritor, aberta, sessoes, pedido, cena, ataque),
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=ataque_recusado sessao={} motivo=corpo_invalido erro={erro}",
                    aberta.session_id.get()
                ),
            );
            Ok(())
        }
    }
}

/// Trata um frame de ataque já passado pelo gate do canal e pelo login.
pub(super) fn tratar(
    escritor: &Escritor,
    sessoes: Option<&SessoesDoCanal>,
    aberta: Option<&SessaoAberta>,
    slot_em_cena: Option<i16>,
    pedido: &Pedido,
    cena: Option<&CentralDeCena>,
) -> Result<(), Erro> {
    let (Some(aberta), Some(sessoes)) = (aberta, sessoes) else {
        log(
            "warn",
            "login",
            "result=ataque_recusado motivo=sessao_ausente",
        );
        return Ok(());
    };
    if slot_em_cena.is_none() {
        resposta_recusada(aberta.session_id, "sem_personagem");
        return Ok(());
    }
    match pedido.opcode {
        Some(Opcode::AttackOne) => tratar_corpo::<1>(escritor, aberta, sessoes, pedido, cena),
        Some(Opcode::AttackTwo) => tratar_corpo::<2>(escritor, aberta, sessoes, pedido, cena),
        Some(Opcode::Attack) => tratar_corpo::<13>(escritor, aberta, sessoes, pedido, cena),
        _ => Ok(()),
    }
}
