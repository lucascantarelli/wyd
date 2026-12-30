//! Login por token de troca de canal e comando `/srv` em jogo.

use wyd_protocol::payload::autenticacao::AccountLogin;
use wyd_protocol::payload::{DBCNFServerChange, MessageWhisper};
use wyd_protocol::PROTOCOL_VERSION;

use crate::aplicacao::sessao_persistida::{ErroSessaoPersistida, SessaoAberta, SessoesDoCanal};
use crate::dominio::encodacao::preencher_nome_truncado;
use crate::dominio::login::validar_versao;
use crate::dominio::sessao::Sessao;
use crate::dominio::troca_canal::{self, ComandoSrv, EntradaDeToken};

use super::conexao::Escritor;
use super::leitura::Pedido;
use super::resposta;
use super::selecao::client_id;
use super::servidor::log;
use super::visibilidade::CentralDeCena;
use super::Erro;

/// Aceita um login que traz token no campo `zero`; `None` significa recusa.
///
/// # Errors
///
/// Devolve [`Erro`] para versão fora do gate, troca sem persistência ou falha
/// de frame.
pub(super) fn aceitar_token(
    login: &AccountLogin,
    conta: &str,
    sessoes: Option<&SessoesDoCanal>,
    entrada: EntradaDeToken<'_>,
) -> Result<Option<(Sessao, SessaoAberta)>, Erro> {
    let token = match entrada {
        EntradaDeToken::SemToken => return Ok(None),
        EntradaDeToken::FormatoInvalido => {
            log(
                "warn",
                "login",
                "result=troca_recusada motivo=formato_invalido",
            );
            return Ok(None);
        }
        EntradaDeToken::Token(token) => token,
    };
    validar_versao(login.client_version, PROTOCOL_VERSION).map_err(|erro| Erro::Versao {
        recebida: erro.recebida,
        esperada: erro.esperada,
    })?;
    let Some(sessoes) = sessoes else {
        return Err(Erro::Persistencia(String::from("troca sem persistencia")));
    };
    match sessoes.abrir_para_login_com_token(conta, login.client_version, token) {
        Ok(aberta) => {
            let sessao = Sessao::nova(&aberta.login, login.client_version)
                .map_err(|erro| Erro::Frame(format!("sessão: {erro}")))?;
            log(
                "info",
                "login",
                &format!("result=token_aceito account={}", aberta.login),
            );
            Ok(Some((sessao, aberta)))
        }
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!("result=troca_recusada motivo={erro}"),
            );
            Ok(None)
        }
    }
}

/// Trata `_MSG_MessageWhisper` como `/srv <canal>`; em sucesso marca `encerrar`
/// para a conexão de origem ser liberada e fechada.
///
/// # Errors
///
/// Devolve [`Erro`] de escrita no socket ou montagem da resposta.
pub(super) fn atender_srv(
    escritor: &Escritor,
    sessoes: Option<&SessoesDoCanal>,
    aberta: Option<&SessaoAberta>,
    pedido: &Pedido,
    slot_em_cena: Option<i16>,
    cena: Option<&CentralDeCena>,
    encerrar: &mut bool,
) -> Result<(), Erro> {
    let whisper = match MessageWhisper::decode_client(&pedido.pacote) {
        Ok(whisper) => whisper,
        Err(erro) => {
            log(
                "warn",
                "login",
                &format!("result=troca_ignorada motivo=corpo_invalido erro={erro}"),
            );
            return Ok(());
        }
    };
    if crate::dominio::gm::eh_sussurro_gm(whisper.mob_name_bytes(), whisper.text_bytes()) {
        return super::gm::tratar(
            escritor,
            sessoes,
            aberta,
            slot_em_cena,
            pedido.key_word,
            &whisper,
            cena,
        );
    }
    let canal_atual = sessoes.map_or(0, |sessoes| sessoes.canal().channel());
    let comando =
        troca_canal::interpretar_srv(whisper.mob_name_bytes(), whisper.text_bytes(), canal_atual);
    match comando {
        ComandoSrv::Ignorar => Ok(()),
        ComandoSrv::AlvoInvalido => painel(
            escritor,
            pedido.key_word,
            "troca de canal: use /srv <numero do canal>",
        ),
        ComandoSrv::MesmoCanal => painel(
            escritor,
            pedido.key_word,
            "troca de canal: voce ja esta neste canal",
        ),
        ComandoSrv::Destino(destino) => {
            let Some(slot) = slot_em_cena else {
                return painel(
                    escritor,
                    pedido.key_word,
                    "troca de canal: selecione um personagem primeiro",
                );
            };
            let (Some(sessoes), Some(aberta)) = (sessoes, aberta) else {
                return painel(escritor, pedido.key_word, "troca de canal: sessao ausente");
            };
            match sessoes.solicitar_troca(aberta, slot, destino) {
                Ok(troca) => {
                    let mut payload = DBCNFServerChange {
                        account_name: [0u8; 16],
                        enc: [0u8; 52],
                    };
                    preencher_nome_truncado(&mut payload.account_name, &troca.conta)
                        .map_err(|erro| Erro::Frame(erro.to_string()))?;
                    let token = troca.token.as_bytes();
                    if token.len() >= payload.enc.len() {
                        return Err(Erro::Frame(String::from("token de troca longo")));
                    }
                    payload.enc[..token.len()].copy_from_slice(token);
                    resposta::responder_server_change(
                        escritor,
                        pedido.key_word,
                        client_id(aberta.session_id),
                        &payload,
                    )?;
                    log(
                        "info",
                        "login",
                        &format!(
                            "result=troca_emitida sessao={} conta={} de={} para={} slot={slot}",
                            aberta.session_id.get(),
                            troca.conta,
                            canal_atual,
                            troca.destino
                        ),
                    );
                    *encerrar = true;
                    Ok(())
                }
                Err(erro) => {
                    log(
                        "warn",
                        "login",
                        &format!(
                            "result=troca_recusada sessao={} de={} para={destino} motivo={erro}",
                            aberta.session_id.get(),
                            canal_atual
                        ),
                    );
                    let texto = match erro {
                        ErroSessaoPersistida::CanalRecusado(recusa) => {
                            format!("troca de canal: {recusa}")
                        }
                        ErroSessaoPersistida::TrocaDesativada => {
                            String::from("troca de canal desativada")
                        }
                        ErroSessaoPersistida::TrocaAlvoInvalido => {
                            String::from("troca de canal: destino invalido")
                        }
                        _ => String::from("troca de canal: indisponivel"),
                    };
                    painel(escritor, pedido.key_word, &texto)
                }
            }
        }
    }
}

fn painel(escritor: &Escritor, key_word: u8, texto: &str) -> Result<(), Erro> {
    resposta::responder_mensagem_painel(escritor, key_word, texto)
}
