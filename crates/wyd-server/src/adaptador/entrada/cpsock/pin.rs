//! Etapa `_MSG_AccountSecure` (`0x0FDE`) entre o `CNFAccountLogin` e a seleção.
//!
//! Conta com PIN cadastrado só entra na seleção depois do PIN aceito; PIN errado
//! ou seleção antes do PIN recebem `_MSG_AccountSecureFail` (`0x0FDF`) com o
//! motivo no trailer e a conexão fecha sem cena. Conta sem PIN continua direto
//! para a seleção (o frame lido é devolvido ao loop de seleção); se o cliente
//! mandar `0x0FDE` mesmo assim, o primeiro PIN é cadastrado. Na troca real do
//! cliente 7662, o primeiro `0x0FDE` (`change_numeric=0`) confere o PIN atual e
//! o segundo (`change_numeric=1`) grava o PIN novo; por isso a conexão continua
//! no loop de PIN depois do aceite e devolve o próximo frame à seleção. Se o
//! cliente fechar antes de verificar um PIN exigido, o EOF sobe como `Erro::Io` e
//! não vira `Desfecho::Aceita`; em conta sem PIN ou depois de verificado, o EOF
//! encerra como aceite, igual ao fim normal da seleção.

use wyd_protocol::motivo::CodigoRecusa;
use wyd_protocol::payload::autenticacao::AccountSecure;
use wyd_protocol::payload::WirePayload;
use wyd_protocol::wire::opcode::Opcode;

use crate::aplicacao::validar_pin::{self, DesfechoPin, PedidoPin};
use crate::dominio::login::Recusa;
use crate::dominio::pin::ErroPin;
use crate::porta::contas::FonteContas;

use super::conexao::Conexao;
use super::servidor::log;
use super::Erro;

/// Como a etapa de PIN terminou.
pub(super) enum Avanco {
    /// PIN aceito (ou não exigido): seguir para a seleção.
    Selecao,
    /// PIN recusado: `AccountSecureFail` já enviado; fechar sem seleção.
    Recusado(Recusa),
}

fn recusa_de(erro: ErroPin) -> (CodigoRecusa, Recusa) {
    match erro {
        ErroPin::Bloqueado => (CodigoRecusa::PinBloqueado, Recusa::PinBloqueado),
        _ => (CodigoRecusa::PinIncorreto, Recusa::PinIncorreto),
    }
}

/// Envia o frame de recusa do PIN já montado e ofuscado com a chave do pedido.
fn enviar_falha(
    conexao: &Conexao,
    pedido: &super::leitura::Pedido,
    motivo: CodigoRecusa,
) -> Result<(), Erro> {
    let escritor = conexao.escritor();
    super::resposta::responder_falha_pin(&escritor, pedido.key_word, motivo)
}

/// Aguarda o `_MSG_AccountSecure` quando exigido; retorna o avanço do fluxo.
pub(super) fn aguardar(
    conexao: &mut Conexao,
    contas: &dyn FonteContas,
    conta: &str,
    exigir: bool,
) -> Result<Avanco, Erro> {
    conexao.autenticar()?;
    let mut verificado = false;
    loop {
        conexao.consumir_taxa()?;
        let pedido = match conexao.ler_frame() {
            Ok(pedido) => pedido,
            Err(Erro::Frame(motivo)) => {
                log(
                    "info",
                    "login",
                    &format!("result=tolerado camada=pin motivo=frame detalhe={motivo}"),
                );
                continue;
            }
            Err(Erro::Io(_)) if verificado || !exigir => return Ok(Avanco::Selecao),
            Err(erro) => return Err(erro),
        };
        if pedido.opcode != Some(Opcode::AccountSecure) {
            if verificado || !exigir {
                conexao.devolver_frame(pedido);
                return Ok(Avanco::Selecao);
            }
            if matches!(
                pedido.opcode,
                Some(Opcode::CharacterLogin | Opcode::CreateCharacter | Opcode::DeleteCharacter)
            ) {
                log(
                    "warn",
                    "pin",
                    &format!("result=refused account={conta} reason=selecao_antes_do_pin"),
                );
                enviar_falha(conexao, &pedido, CodigoRecusa::PinIncorreto)?;
                return Ok(Avanco::Recusado(Recusa::PinIncorreto));
            }
            log(
                "info",
                "login",
                &format!("result=tolerado camada=pin size={}", pedido.pacote.len()),
            );
            continue;
        }
        let pacote = match AccountSecure::decode_checked(&pedido.pacote) {
            Ok(pacote) => pacote,
            Err(erro) => {
                log(
                    "warn",
                    "pin",
                    &format!("result=refused account={conta} reason=formato erro={erro}"),
                );
                enviar_falha(conexao, &pedido, CodigoRecusa::PinIncorreto)?;
                return Ok(Avanco::Recusado(Recusa::PinIncorreto));
            }
        };
        let escritor = conexao.escritor();
        match validar_pin::executar(
            contas,
            PedidoPin {
                conta,
                digitos: &pacote.numeric_token,
                troca: pacote.change_numeric,
            },
            &mut verificado,
        ) {
            DesfechoPin::Aceito { resultado } => {
                log(
                    "info",
                    "pin",
                    &format!(
                        "result=ok account={conta} mode={} change={}",
                        resultado.como_str(),
                        pacote.change_numeric
                    ),
                );
                super::resposta::responder_account_secure(&escritor, pedido.key_word)?;
            }
            DesfechoPin::Recusado(erro) => {
                log(
                    "warn",
                    "pin",
                    &format!(
                        "result=refused account={conta} reason={} change={}",
                        erro.como_str(),
                        pacote.change_numeric
                    ),
                );
                let (motivo, recusa) = recusa_de(erro);
                enviar_falha(conexao, &pedido, motivo)?;
                return Ok(Avanco::Recusado(recusa));
            }
        }
    }
}
