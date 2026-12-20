//! Handlers CPSock de `_MSG_CreateCharacter` (`0x020F`) e `_MSG_DeleteCharacter`
//! (`0x0211`).
//!
//! A regra pura valida slot, classe e nome; a persistência fica em
//! [`SessoesDoCanal`], que grava no PostgreSQL via `SessaoPostgres`. A exclusão
//! exige a senha da conta na mesma fonte do login, sem registrar o segredo.

use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_protocol::payload::{CreateCharacter, DeleteCharacter, WirePayload};
use wyd_protocol::wire::opcode::Opcode;

use crate::aplicacao::sessao_persistida::{SessaoAberta, SessoesDoCanal};
use crate::dominio::personagem::{nome_de_campo, normalizar_nome, validar_slot, NovoPersonagem};
use crate::porta::contas::FonteContas;

use super::conexao::Escritor;
use super::leitura::Pedido;
use super::resposta;
use super::resposta_criacao;
use super::servidor::log;
use super::Erro;

fn falhar(escritor: &Escritor, key_word: u8, opcode: Opcode) -> Result<(), Erro> {
    if opcode == Opcode::CreateCharacter {
        resposta_criacao::responder_falha_criacao(escritor, key_word)
    } else {
        resposta_criacao::responder_falha_exclusao(escritor, key_word)
    }
}

fn recusar(escritor: &Escritor, key_word: u8, opcode: Opcode, motivo: &str) -> Result<(), Erro> {
    let rotulo = if opcode == Opcode::CreateCharacter {
        "criacao_recusada"
    } else {
        "exclusao_recusada"
    };
    log("warn", "login", &format!("result={rotulo} motivo={motivo}"));
    falhar(escritor, key_word, opcode)
}

fn criar(
    escritor: &Escritor,
    sessoes: Option<&SessoesDoCanal>,
    aberta: Option<&SessaoAberta>,
    pedido: &Pedido,
    personagens: &mut Vec<PersonagemResumo>,
    slot_em_cena: Option<i16>,
) -> Result<(), Erro> {
    let opcode = Opcode::CreateCharacter;
    let create = match CreateCharacter::decode_checked(&pedido.pacote) {
        Ok(create) => create,
        Err(erro) => {
            return recusar(
                escritor,
                pedido.key_word,
                opcode,
                &format!("corpo_invalido:{erro}"),
            );
        }
    };
    let novo = match NovoPersonagem::novo(create.slot, &create.mob_name, create.mob_class) {
        Ok(novo) => novo,
        Err(recusa) => {
            return recusar(escritor, pedido.key_word, opcode, recusa.como_str());
        }
    };
    if slot_em_cena.is_some() {
        return recusar(escritor, pedido.key_word, opcode, "em_cena");
    }
    let (Some(aberta), Some(sessoes)) = (aberta, sessoes) else {
        return recusar(escritor, pedido.key_word, opcode, "sessao_ausente");
    };
    match sessoes.criar_personagem(aberta.account_id, novo) {
        Ok(lista) => {
            *personagens = lista;
            let sel = resposta::selchar_de_personagens(personagens)?;
            resposta_criacao::responder_cnf_criacao(escritor, pedido.key_word, &sel)?;
            log(
                "info",
                "login",
                &format!(
                    "result=personagem_criado conta={} slot={} classe={}",
                    aberta.account_id.get(),
                    create.slot,
                    create.mob_class
                ),
            );
            Ok(())
        }
        Err(erro) => {
            recusar(escritor, pedido.key_word, opcode, "persistencia")?;
            log(
                "info",
                "login",
                &format!("result=criacao_falha erro={erro}"),
            );
            Ok(())
        }
    }
}

fn excluir(
    escritor: &Escritor,
    sessoes: Option<&SessoesDoCanal>,
    aberta: Option<&SessaoAberta>,
    contas: &dyn FonteContas,
    pedido: &Pedido,
    personagens: &mut Vec<PersonagemResumo>,
    slot_em_cena: Option<i16>,
) -> Result<(), Erro> {
    let opcode = Opcode::DeleteCharacter;
    let delete = match DeleteCharacter::decode_checked(&pedido.pacote) {
        Ok(delete) => delete,
        Err(erro) => {
            return recusar(
                escritor,
                pedido.key_word,
                opcode,
                &format!("corpo_invalido:{erro}"),
            );
        }
    };
    let slot = match validar_slot(delete.slot) {
        Ok(slot) => slot,
        Err(recusa) => {
            return recusar(escritor, pedido.key_word, opcode, recusa.como_str());
        }
    };
    let nome = match nome_de_campo(&delete.mob_name) {
        Ok(nome) => nome,
        Err(recusa) => {
            return recusar(escritor, pedido.key_word, opcode, recusa.como_str());
        }
    };
    if slot_em_cena.is_some() {
        return recusar(escritor, pedido.key_word, opcode, "em_cena");
    }
    let (Some(aberta), Some(sessoes)) = (aberta, sessoes) else {
        return recusar(escritor, pedido.key_word, opcode, "sessao_ausente");
    };
    if contas.conferir(&aberta.login, &delete.password).is_err() {
        return recusar(escritor, pedido.key_word, opcode, "senha_incorreta");
    }
    let alvo = normalizar_nome(&nome);
    match sessoes.excluir_personagem(aberta.account_id, slot, &alvo) {
        Ok(lista) => {
            *personagens = lista;
            let sel = resposta::selchar_de_personagens(personagens)?;
            resposta_criacao::responder_cnf_exclusao(escritor, pedido.key_word, &sel)?;
            log(
                "info",
                "login",
                &format!(
                    "result=personagem_excluido conta={} slot={} personagem={}",
                    aberta.account_id.get(),
                    slot,
                    nome
                ),
            );
            Ok(())
        }
        Err(erro) => {
            recusar(escritor, pedido.key_word, opcode, "persistencia")?;
            log(
                "info",
                "login",
                &format!("result=exclusao_falha erro={erro}"),
            );
            Ok(())
        }
    }
}

/// Despacha os dois opcodes de personagem dentro do loop de seleção.
pub(super) fn tratar(
    escritor: &Escritor,
    sessoes: Option<&SessoesDoCanal>,
    aberta: Option<&SessaoAberta>,
    contas: &dyn FonteContas,
    pedido: &Pedido,
    personagens: &mut Vec<PersonagemResumo>,
    slot_em_cena: Option<i16>,
) -> Result<(), Erro> {
    match pedido.opcode {
        Some(Opcode::CreateCharacter) => {
            criar(escritor, sessoes, aberta, pedido, personagens, slot_em_cena)
        }
        Some(Opcode::DeleteCharacter) => excluir(
            escritor,
            sessoes,
            aberta,
            contas,
            pedido,
            personagens,
            slot_em_cena,
        ),
        _ => Ok(()),
    }
}
