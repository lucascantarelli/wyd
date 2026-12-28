//! `_MSG_Deposit` (`0x0388`) e `_MSG_Withdraw` (`0x0387`): moeda entre personagem e baú.

use wyd_core::modelo::id::SessionId;
use wyd_protocol::payload::{Deposit, Withdraw};

use crate::aplicacao::sessao_persistida::{SessaoAberta, SessoesDoCanal};
use crate::dominio::bau::{
    acesso_remoto_ao_cargo, decidir_moeda, validar_moeda, DecisaoDeMoeda, DirecaoDaMoeda,
    ValidacaoDeMoeda,
};
use crate::dominio::npc::Aviso;
use crate::infra::metricas_operacoes::OperacaoDeJogo;
use crate::porta::bau::MoedaDoBau;

use super::super::super::conexao::Escritor;
use super::super::super::resposta::{self, ID_CENA};
use super::super::super::resposta_bau;
use super::super::super::resposta_comercio;
use super::super::super::servidor::log;
use super::super::super::visibilidade::CentralDeCena;
use super::super::super::Erro;
use super::super::comercio::responder_painel;
use super::super::{client_id, recarregar_apos_conflito, registrar_tentativa};
use super::erro_de_persistencia;

fn sem_resposta(sessao: SessionId, parm: i32) -> Result<(), Erro> {
    log(
        "info",
        "login",
        &format!(
            "result=bau_moeda_sem_resposta sessao={} motivo=quantia_zero valor={parm}",
            sessao.get()
        ),
    );
    Ok(())
}

fn responder_aviso(
    escritor: &Escritor,
    key_word: u8,
    sessao: SessionId,
    parm: i32,
    moeda_personagem: i64,
    moeda_bau: Option<i64>,
    aviso: Aviso,
) -> Result<(), Erro> {
    let bau = moeda_bau.map_or_else(|| "nao_lido".to_string(), |valor| valor.to_string());
    log(
        "info",
        "login",
        &format!(
            "result=bau_moeda_painel sessao={} parm={parm} moeda_personagem={moeda_personagem} moeda_bau={bau}",
            sessao.get()
        ),
    );
    responder_painel(escritor, key_word, aviso)
}

struct PedidoDeMoeda {
    direcao: DirecaoDaMoeda,
    parm: i32,
    eco: Eco,
}

fn atender(
    escritor: &Escritor,
    key_word: u8,
    sessao: SessionId,
    aberta: &SessaoAberta,
    cena: &CentralDeCena,
    sessoes: &SessoesDoCanal,
    pedido: PedidoDeMoeda,
) -> Result<(), Erro> {
    let PedidoDeMoeda { direcao, parm, eco } = pedido;
    let Some(personagem) = cena.personagem_da_sessao(sessao) else {
        return Ok(());
    };
    if !acesso_remoto_ao_cargo(personagem.class, personagem.learned_skill_mask)
        && !cena.guarda_do_cargo_na_vista(sessao)
    {
        log(
            "info",
            "login",
            &format!(
                "result=bau_moeda_close_cargo sessao={} motivo=fora_do_guarda",
                sessao.get()
            ),
        );
        return resposta_bau::responder_close_cargo(escritor, key_word);
    }
    match validar_moeda(direcao, parm, personagem.coin) {
        ValidacaoDeMoeda::Silenciosa => return sem_resposta(sessao, parm),
        ValidacaoDeMoeda::Painel(aviso) => {
            return responder_aviso(
                escritor,
                key_word,
                sessao,
                parm,
                personagem.coin,
                None,
                aviso,
            );
        }
        ValidacaoDeMoeda::ConsultarBau => {}
    }
    let moeda_bau = match sessoes.carregar_moeda_do_bau(aberta.account_id) {
        Ok(coin) => coin,
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!(
                    "result=bau_moeda_recusada sessao={} motivo=persistencia erro={erro}",
                    sessao.get()
                ),
            );
            return Ok(());
        }
    };
    match decidir_moeda(direcao, parm, personagem.coin, moeda_bau) {
        DecisaoDeMoeda::Silenciosa => sem_resposta(sessao, parm),
        DecisaoDeMoeda::Painel(aviso) => responder_aviso(
            escritor,
            key_word,
            sessao,
            parm,
            personagem.coin,
            Some(moeda_bau),
            aviso,
        ),
        DecisaoDeMoeda::Transferir {
            valor,
            moeda_personagem_depois,
            moeda_bau_depois,
        } => {
            let moeda = MoedaDoBau {
                moeda_personagem_esperada: personagem.coin,
                moeda_personagem_resultante: moeda_personagem_depois,
                moeda_bau_esperada: moeda_bau,
                moeda_bau_resultante: moeda_bau_depois,
            };
            registrar_tentativa(
                cena,
                sessao,
                personagem.character_id,
                OperacaoDeJogo::BauMoeda,
            );
            if let Err(erro) = sessoes.persistir_moeda_do_bau(
                sessao,
                aberta.account_id,
                personagem.character_id,
                moeda,
            ) {
                recarregar_apos_conflito(
                    cena,
                    sessao,
                    aberta.account_id,
                    sessoes,
                    personagem.character_id,
                    &erro,
                    OperacaoDeJogo::BauMoeda,
                );
                return erro_de_persistencia(sessao.get(), "moeda", erro);
            }
            let mut atualizado = personagem.clone();
            atualizado.coin = moeda_personagem_depois;
            cena.com_personagem_mut(sessao, |atual| atual.coin = moeda_personagem_depois);
            let cliente = client_id(aberta.session_id);
            eco.responder(escritor, key_word, parm)?;
            resposta_bau::responder_update_cargo_coin(
                escritor,
                key_word,
                cliente,
                moeda_bau_depois,
            )?;
            resposta_comercio::responder_update_etc(escritor, key_word, cliente, &atualizado)?;
            log(
                "info",
                "login",
                &format!(
                    "result=bau_moeda sessao={} direcao={direcao:?} valor={valor} moeda_personagem_antes={} moeda_personagem_depois={moeda_personagem_depois} moeda_bau_antes={moeda_bau} moeda_bau_depois={moeda_bau_depois}",
                    sessao.get(),
                    personagem.coin
                ),
            );
            Ok(())
        }
    }
}

enum Eco {
    Deposito,
    Saque,
}

impl Eco {
    fn responder(self, escritor: &Escritor, key_word: u8, parm: i32) -> Result<(), Erro> {
        match self {
            Self::Deposito => resposta::responder_payload_com_tick(
                escritor,
                key_word,
                ID_CENA,
                0,
                &Deposit { coin: parm },
            ),
            Self::Saque => resposta::responder_payload_com_tick(
                escritor,
                key_word,
                ID_CENA,
                0,
                &Withdraw { coin: parm },
            ),
        }
    }
}

pub(super) fn tratar_deposito(
    escritor: &Escritor,
    key_word: u8,
    sessao: SessionId,
    aberta: &SessaoAberta,
    cena: &CentralDeCena,
    sessoes: &SessoesDoCanal,
    deposito: &Deposit,
) -> Result<(), Erro> {
    atender(
        escritor,
        key_word,
        sessao,
        aberta,
        cena,
        sessoes,
        PedidoDeMoeda {
            direcao: DirecaoDaMoeda::Depositar,
            parm: deposito.coin,
            eco: Eco::Deposito,
        },
    )
}

pub(super) fn tratar_saque(
    escritor: &Escritor,
    key_word: u8,
    sessao: SessionId,
    aberta: &SessaoAberta,
    cena: &CentralDeCena,
    sessoes: &SessoesDoCanal,
    saque: &Withdraw,
) -> Result<(), Erro> {
    atender(
        escritor,
        key_word,
        sessao,
        aberta,
        cena,
        sessoes,
        PedidoDeMoeda {
            direcao: DirecaoDaMoeda::Sacar,
            parm: saque.coin,
            eco: Eco::Saque,
        },
    )
}
