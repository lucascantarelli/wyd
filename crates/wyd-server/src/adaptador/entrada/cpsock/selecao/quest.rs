//! Handler de `_MSG_Quest` (`0x028B`) no CPSock (`G-08`, frente 5 do §45).
//!
//! Valida personagem em cena, alvo em `MAX_USER..MAX_MOB`, vista, `merchant`
//! 36/40/41/100+grade e delega ao domínio da quest do Campo de Treinamento.
//! Persiste etapa e itens antes de responder; `confirm` do pacote é ignorado.
//! Respostas: `MessageChat` com `HEADER.ID = mob_id`, `MessagePanel` com
//! `HEADER.ID = 0`, `SendItem` para os slots de mochila/equipamento alterados.
//! `H` até a captura 7662: `SendScore`, `SendAffect` e `UpdateCarry` não têm
//! payload no protocolo/adaptador atual e ficam sem envio.

use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::sorteio::Sorteio;
use wyd_protocol::payload::{Quest, WirePayload};

use crate::aplicacao::sessao_persistida::{SessaoAberta, SessoesDoCanal};
use crate::dominio::npc::{texto_de_aviso, Aviso, MAX_MOB, MAX_USER};
use crate::dominio::quest::{self, AcaoDeQuest};
use crate::porta::quest::AlteracaoDeQuest;

use super::super::conexao::Escritor;
use super::super::leitura::Pedido;
use super::super::resposta;
use super::super::resposta_loja;
use super::super::servidor::log;
use super::super::visibilidade::CentralDeCena;
use super::super::Erro;
use super::client_id;

mod apoio;
mod arch;
mod arch_consumo;
use apoio::{
    aplicar_na_cena, erro_persistencia, mudancas_para_persistencia, na_vista_do_npc, recusar,
    responder_mudancas, semente,
};

pub(crate) fn tratar(
    escritor: &Escritor,
    sessoes: Option<&SessoesDoCanal>,
    aberta: Option<&SessaoAberta>,
    slot_em_cena: Option<i16>,
    pedido: &Pedido,
    cena: Option<&CentralDeCena>,
    personagens: &mut Vec<PersonagemResumo>,
) -> Result<(), Erro> {
    let (Some(aberta), Some(sessoes), Some(cena)) = (aberta, sessoes, cena) else {
        log(
            "warn",
            "login",
            "result=quest_recusada motivo=sessao_ausente",
        );
        return Ok(());
    };
    let sessao = aberta.session_id;
    if slot_em_cena.is_none() {
        recusar(sessao.get(), "sem_personagem");
        return Ok(());
    }
    let corpo = match Quest::decode_checked(&pedido.pacote) {
        Ok(corpo) => corpo,
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=quest_recusada sessao={} motivo=corpo_invalido erro={erro}",
                    sessao.get()
                ),
            );
            return Ok(());
        }
    };
    let Some(target) = u16::try_from(corpo.npc_index)
        .ok()
        .filter(|alvo| (MAX_USER..MAX_MOB).contains(alvo))
    else {
        recusar(sessao.get(), "alvo_invalido");
        return Ok(());
    };
    let Some(npc) = cena.npc_por_mob_id(target) else {
        log(
            "info",
            "login",
            &format!(
                "result=quest_sem_resposta sessao={} target={target} motivo=npc_ausente",
                sessao.get()
            ),
        );
        return Ok(());
    };
    if crate::dominio::arch_npc::funcao_do_npc(&npc).is_some() {
        if !na_vista_do_npc(cena, sessao, &npc) {
            return Ok(());
        }
        let Some(personagem) = cena.personagem_da_sessao(sessao) else {
            recusar(sessao.get(), "personagem_ausente");
            return Ok(());
        };
        let contexto = arch::Contexto {
            escritor,
            sessoes,
            aberta,
            cena,
            pedido,
            npc: &npc,
            personagem: &personagem,
        };
        return arch::tratar(contexto, personagens, target, corpo.confirm);
    }
    let Some(estagio) = quest::estagio_do_npc(&npc) else {
        log(
            "info",
            "login",
            &format!(
                "result=quest_sem_resposta sessao={} target={target} merchant={} motivo=npc_sem_quest",
                sessao.get(),
                npc.merchant
            ),
        );
        return Ok(());
    };
    if !na_vista_do_npc(cena, sessao, &npc) {
        return Ok(());
    }
    let Some(personagem) = cena.personagem_da_sessao(sessao) else {
        recusar(sessao.get(), "personagem_ausente");
        return Ok(());
    };
    let estado = match sessoes.estado_da_quest(personagem.character_id) {
        Ok(estado) => estado,
        Err(erro) => return erro_persistencia(sessao.get(), erro),
    };
    let mut sorteio = Sorteio::novo(semente(sessao.get()));
    let acao = match quest::decidir_quest(estagio, &personagem, estado, &mut sorteio) {
        Ok(acao) => acao,
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=quest_recusada sessao={} target={target} motivo=dialogo_invalido erro={erro}",
                    sessao.get()
                ),
            );
            return Ok(());
        }
    };
    match acao {
        AcaoDeQuest::Fala(texto) => {
            resposta_loja::responder_fala_npc(escritor, pedido.key_word, npc.mob_id, texto)?;
            log(
                "info",
                "login",
                &format!(
                    "result=quest_fala sessao={} target={target} estagio={} progresso={}",
                    sessao.get(),
                    estagio.numero(),
                    estado.progresso.etapas()
                ),
            );
            Ok(())
        }
        AcaoDeQuest::Concluir {
            estagio: etapa,
            progresso_novo,
            fala,
            recompensa,
            sem_espaco,
            mudancas,
        } => {
            let aviso_espaco = if sem_espaco {
                match texto_de_aviso(Aviso::SemEspaco) {
                    Ok(texto) => Some(texto),
                    Err(erro) => {
                        log(
                            "warn",
                            "login",
                            &format!("result=quest_recusada motivo=dialogo_invalido erro={erro}"),
                        );
                        return Ok(());
                    }
                }
            } else {
                None
            };
            let alteracao = AlteracaoDeQuest {
                etapa_esperada: estado.progresso.etapas(),
                etapa_resultante: progresso_novo.etapas(),
                itens: mudancas_para_persistencia(&mudancas),
            };
            if let Err(erro) = sessoes.persistir_quest(
                sessao,
                aberta.account_id,
                personagem.character_id,
                alteracao,
            ) {
                return erro_persistencia(sessao.get(), erro);
            }
            aplicar_na_cena(cena, sessao, &mudancas);
            resposta_loja::responder_fala_npc(escritor, pedido.key_word, npc.mob_id, fala)?;
            resposta::responder_mensagem_painel(escritor, pedido.key_word, recompensa)?;
            if let Some(texto) = aviso_espaco {
                resposta::responder_mensagem_painel(escritor, pedido.key_word, texto)?;
            }
            let cliente = client_id(sessao);
            responder_mudancas(
                escritor,
                pedido.key_word,
                cliente,
                personagem.class,
                &mudancas,
            )?;
            log(
                "info",
                "login",
                &format!(
                    "result=quest_concluida sessao={} target={target} estagio={} progresso={} mudancas={} sem_espaco={}",
                    sessao.get(),
                    etapa.numero(),
                    progresso_novo.etapas(),
                    mudancas.len(),
                    sem_espaco
                ),
            );
            Ok(())
        }
    }
}
