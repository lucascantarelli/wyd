//! Handler CPSock do fluxo Mortal→Arch nos NPCs Oráculo e Rei (`_MSG_Quest`).
//!
//! `confirm=0` responde fala/oferta do NPC; `confirm!=0` conclui a quest
//! pendente no Oráculo ou cria o Arch no Rei. As respostas são `MessageChat`
//! com `HEADER.ID = mob_id`; na criação, `SendItem` limpa Pedra e Sephirot do
//! equipamento do Mortal. `H` até a captura 7662: a captura A1 só cobre
//! handshake/login, sem frames de quest/Arch.

use wyd_core::dominio::arch::{CriacaoDeArch, ErroDeArch, EstadoDeArch, QuestArch, VAGA_ARCH};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::porta::core_repository::StoreError;

use crate::aplicacao::sessao_persistida::{ErroSessaoPersistida, SessaoAberta, SessoesDoCanal};
use crate::dominio::arch_npc::{self, AcaoDeArchNpc};
use crate::dominio::npc::NpcPronto;

use super::super::super::conexao::Escritor;
use super::super::super::leitura::Pedido;
use super::super::super::servidor::log;
use super::super::super::visibilidade::CentralDeCena;
use super::super::super::Erro;
use super::super::super::{resposta, resposta_criacao, resposta_loja};
use super::super::client_id;
use super::apoio::{aplicar_na_cena, erro_persistencia, responder_mudancas};
use super::arch_consumo::mudancas_do_consumo;

fn registrar_recusa(sessao: u64, motivo: &str) {
    log(
        "warn",
        "login",
        &format!("result=arch_recusada sessao={sessao} motivo={motivo}"),
    );
}

fn estado_ou_falha(
    sessao: u64,
    resultado: Result<EstadoDeArch, ErroSessaoPersistida>,
) -> Result<Option<EstadoDeArch>, Erro> {
    match resultado {
        Ok(estado) => Ok(Some(estado)),
        Err(ErroSessaoPersistida::Persistencia(StoreError::CommitUncertain)) => Err(
            Erro::Persistencia("arch incerto: CommitUncertain".to_owned()),
        ),
        Err(ErroSessaoPersistida::Persistencia(erro)) => {
            registrar_recusa(sessao, &format!("persistencia erro={erro:?}"));
            Ok(None)
        }
        Err(erro) => {
            registrar_recusa(sessao, &format!("estado erro={erro}"));
            Ok(None)
        }
    }
}

fn responder_recusa_arch(
    escritor: &Escritor,
    pedido: &Pedido,
    npc: &NpcPronto,
    erro: ErroDeArch,
) -> Result<(), Erro> {
    let texto = match arch_npc::fala_de_recusa(erro) {
        Ok(texto) => texto,
        Err(erro_dialogo) => {
            log(
                "warn",
                "login",
                &format!("result=arch_recusada motivo=dialogo_invalido erro={erro_dialogo}"),
            );
            return Ok(());
        }
    };
    resposta_loja::responder_fala_npc(escritor, pedido.key_word, npc.mob_id, texto)
}

/// Contexto comum dos handlers do Oráculo e do Rei.
#[derive(Clone, Copy)]
pub(super) struct Contexto<'a> {
    pub(super) escritor: &'a Escritor,
    pub(super) sessoes: &'a SessoesDoCanal,
    pub(super) aberta: &'a SessaoAberta,
    pub(super) cena: &'a CentralDeCena,
    pub(super) pedido: &'a Pedido,
    pub(super) npc: &'a NpcPronto,
    pub(super) personagem: &'a PersonagemResumo,
}

fn concluir_quest(contexto: Contexto<'_>, quest: QuestArch) -> Result<(), Erro> {
    let Contexto {
        escritor,
        sessoes,
        aberta,
        cena,
        pedido,
        npc,
        personagem,
    } = contexto;
    let sessao = aberta.session_id;
    let resultado = sessoes.concluir_quest_arch(sessao, quest);
    match resultado {
        Ok(consumo) => {
            let texto = match arch_npc::fala_conclusao_quest(quest) {
                Ok(texto) => texto,
                Err(erro) => {
                    registrar_recusa(sessao.get(), &format!("dialogo_invalido erro={erro}"));
                    return Ok(());
                }
            };
            let mudancas = mudancas_do_consumo(consumo);
            aplicar_na_cena(cena, sessao, &mudancas);
            resposta_loja::responder_fala_npc(escritor, pedido.key_word, npc.mob_id, texto)?;
            responder_mudancas(
                escritor,
                pedido.key_word,
                client_id(sessao),
                personagem.class,
                &mudancas,
            )?;
            log(
                "info",
                "login",
                &format!(
                    "result=arch_quest_concluida sessao={} quest={}",
                    sessao.get(),
                    quest.codigo()
                ),
            );
            Ok(())
        }
        Err(ErroSessaoPersistida::Arch(erro)) => {
            registrar_recusa(sessao.get(), &format!("regra erro={erro:?}"));
            responder_recusa_arch(escritor, pedido, npc, erro)
        }
        Err(erro) => erro_persistencia(sessao.get(), erro),
    }
}

fn criar_arch(
    contexto: Contexto<'_>,
    personagens: &mut Vec<PersonagemResumo>,
    criacao: CriacaoDeArch,
) -> Result<(), Erro> {
    let Contexto {
        escritor,
        sessoes,
        aberta,
        cena,
        pedido,
        npc,
        personagem,
    } = contexto;
    let sessao = aberta.session_id;
    match sessoes.criar_arch(sessao) {
        Ok(gravada) => {
            let arch_id = gravada.arch_id;
            let mudancas = mudancas_do_consumo(gravada.consumo);
            aplicar_na_cena(cena, sessao, &mudancas);
            let texto = match arch_npc::fala_sucesso_arch() {
                Ok(texto) => texto,
                Err(erro) => {
                    registrar_recusa(sessao.get(), &format!("dialogo_invalido erro={erro}"));
                    return Ok(());
                }
            };
            resposta_loja::responder_fala_npc(escritor, pedido.key_word, npc.mob_id, texto)?;
            responder_mudancas(
                escritor,
                pedido.key_word,
                client_id(sessao),
                personagem.class,
                &mudancas,
            )?;
            match sessoes.listar_personagens(aberta.account_id) {
                Ok(lista) => {
                    *personagens = lista;
                    match resposta::selchar_de_personagens(personagens) {
                        Ok(sel) => resposta_criacao::responder_cnf_criacao(
                            escritor,
                            pedido.key_word,
                            &sel,
                        )?,
                        Err(erro) => log(
                            "warn",
                            "login",
                            &format!(
                                "result=arch_lista_falha sessao={} erro={erro}",
                                sessao.get()
                            ),
                        ),
                    }
                }
                Err(erro) => log(
                    "warn",
                    "login",
                    &format!(
                        "result=arch_lista_falha sessao={} erro={erro}",
                        sessao.get()
                    ),
                ),
            }
            log(
                "info",
                "login",
                &format!(
                    "result=arch_criado sessao={} slot={} arch_id={} classe={:?}",
                    sessao.get(),
                    VAGA_ARCH,
                    arch_id.get(),
                    criacao.classe
                ),
            );
            Ok(())
        }
        Err(ErroSessaoPersistida::Arch(erro)) => {
            registrar_recusa(sessao.get(), &format!("regra erro={erro:?}"));
            responder_recusa_arch(escritor, pedido, npc, erro)
        }
        Err(erro) => erro_persistencia(sessao.get(), erro),
    }
}

/// Atende `_MSG_Quest` de um NPC Arch já validado em vista.
pub(super) fn tratar(
    contexto: Contexto<'_>,
    personagens: &mut Vec<PersonagemResumo>,
    target: u16,
    confirm: i32,
) -> Result<(), Erro> {
    let Contexto {
        escritor,
        sessoes,
        aberta,
        pedido,
        npc,
        ..
    } = contexto;
    let sessao = aberta.session_id;
    let Some(funcao) = arch_npc::funcao_do_npc(npc) else {
        return Ok(());
    };
    let estado = match estado_ou_falha(sessao.get(), sessoes.estado_de_arch(sessao))? {
        Some(estado) => estado,
        None => return Ok(()),
    };
    let acao = match arch_npc::decidir_arch_npc(funcao, &estado, confirm) {
        Ok(acao) => acao,
        Err(erro) => {
            registrar_recusa(sessao.get(), &format!("dialogo_invalido erro={erro}"));
            return Ok(());
        }
    };
    match acao {
        AcaoDeArchNpc::Fala(texto) => {
            resposta_loja::responder_fala_npc(escritor, pedido.key_word, npc.mob_id, texto)?;
            log(
                "info",
                "login",
                &format!(
                    "result=arch_fala sessao={} target={target} funcao={funcao:?} confirm={confirm}",
                    sessao.get()
                ),
            );
            Ok(())
        }
        AcaoDeArchNpc::Concluir(quest) => concluir_quest(contexto, quest),
        AcaoDeArchNpc::Criar(criacao) => criar_arch(contexto, personagens, criacao),
    }
}
