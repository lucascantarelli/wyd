//! Textos e avisos da loja de NPC (`assets/npc/loja_dialogo.tsv`).
//!
//! `H` até a captura 7662: os textos de `MessagePanel` vêm de `handler/notice.go`
//! (pt-BR do OpenWYD) e os do diálogo mínimo de `_NN_He_Is_Not_Merchant`/saudação.
//! Todo texto precisa caber em CP1252 e em 128 bytes (`MessagePanel`).

use std::sync::OnceLock;

use super::super::dialogo;
use super::ErroNpc;

const DIALOGOS_TSV: &str = include_str!("../../../assets/npc/loja_dialogo.tsv");
const CHAVES: [&str; 10] = [
    "nao_mercante",
    "saudacao",
    "apenas_mercador_vende",
    "sem_dinheiro",
    "apenas_mercador_compra",
    "pocao_nao_vendavel",
    "deposito_invalido",
    "saque_invalido",
    "limite_dois_bilhoes",
    "sem_espaco",
];

/// Aviso da loja escolhido por uma regra de atendimento.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aviso {
    /// `merchant=0` no `REQShopList`.
    NaoMercante,
    /// Saudação do `REQShopList`.
    Saudacao,
    /// `Buy` em NPC que não vende (`merchant != 1`).
    ApenasMercadorVende,
    /// `Buy` sem moeda suficiente.
    SemDinheiro,
    /// `Sell` em NPC que não compra (`merchant != 1`).
    ApenasMercadorCompra,
    /// `Sell` de poção/item volátil.
    PocaoNaoVendavel,
    /// `Deposit` negativo, acima de 2 bilhões ou acima da moeda do personagem.
    DepositoInvalido,
    /// `Withdraw` negativo, acima de 2 bilhões ou acima da moeda do baú.
    SaqueInvalido,
    /// Depósito/saque faria o destino passar de 2 bilhões.
    LimiteDeDoisBilhoes,
    /// Recompensa de quest não cabe na mochila (`noSpaceToTrade`).
    SemEspaco,
}

struct Dialogos {
    nao_mercante: &'static str,
    saudacao: &'static str,
    apenas_mercador_vende: &'static str,
    sem_dinheiro: &'static str,
    apenas_mercador_compra: &'static str,
    pocao_nao_vendavel: &'static str,
    deposito_invalido: &'static str,
    saque_invalido: &'static str,
    limite_dois_bilhoes: &'static str,
    sem_espaco: &'static str,
}

fn carregar_dialogos() -> Result<Dialogos, String> {
    let [nao_mercante, saudacao, apenas_mercador_vende, sem_dinheiro, apenas_mercador_compra, pocao_nao_vendavel, deposito_invalido, saque_invalido, limite_dois_bilhoes, sem_espaco] =
        dialogo::carregar(DIALOGOS_TSV, &CHAVES)?;
    Ok(Dialogos {
        nao_mercante,
        saudacao,
        apenas_mercador_vende,
        sem_dinheiro,
        apenas_mercador_compra,
        pocao_nao_vendavel,
        deposito_invalido,
        saque_invalido,
        limite_dois_bilhoes,
        sem_espaco,
    })
}

fn dialogos() -> Result<&'static Dialogos, ErroNpc> {
    static DIALOGOS: OnceLock<Result<Dialogos, String>> = OnceLock::new();
    dialogo::obter(&DIALOGOS, carregar_dialogos)
}

/// Valida o asset de diálogo no preparo (fail-closed no boot).
pub(super) fn validar() -> Result<(), ErroNpc> {
    dialogos().map(|_| ())
}

/// Devolve o texto do aviso, carregando e validando o asset na primeira chamada.
///
/// # Errors
///
/// Devolve [`ErroNpc::DialogoInvalido`] quando o asset não carrega ou viola o limite.
pub fn texto(aviso: Aviso) -> Result<&'static str, ErroNpc> {
    let dialogos = dialogos()?;
    Ok(match aviso {
        Aviso::NaoMercante => dialogos.nao_mercante,
        Aviso::Saudacao => dialogos.saudacao,
        Aviso::ApenasMercadorVende => dialogos.apenas_mercador_vende,
        Aviso::SemDinheiro => dialogos.sem_dinheiro,
        Aviso::ApenasMercadorCompra => dialogos.apenas_mercador_compra,
        Aviso::PocaoNaoVendavel => dialogos.pocao_nao_vendavel,
        Aviso::DepositoInvalido => dialogos.deposito_invalido,
        Aviso::SaqueInvalido => dialogos.saque_invalido,
        Aviso::LimiteDeDoisBilhoes => dialogos.limite_dois_bilhoes,
        Aviso::SemEspaco => dialogos.sem_espaco,
    })
}

#[cfg(test)]
mod testes {
    use super::super::super::dialogo::TEXTO_MAX;
    use super::*;

    #[test]
    fn todos_os_avisos_carregam_em_cp1252_ate_128_bytes() {
        for aviso in [
            Aviso::NaoMercante,
            Aviso::Saudacao,
            Aviso::ApenasMercadorVende,
            Aviso::SemDinheiro,
            Aviso::ApenasMercadorCompra,
            Aviso::PocaoNaoVendavel,
            Aviso::DepositoInvalido,
            Aviso::SaqueInvalido,
            Aviso::LimiteDeDoisBilhoes,
            Aviso::SemEspaco,
        ] {
            let texto = texto(aviso).expect("texto");
            assert!(!texto.is_empty());
            let bytes = super::super::super::encodacao::codificar_cp1252(texto).expect("CP1252");
            assert!(bytes.len() <= TEXTO_MAX);
        }
        assert_eq!(
            texto(Aviso::SemDinheiro).expect("sem dinheiro"),
            "Não possui gold suficiente."
        );
        assert_eq!(
            texto(Aviso::PocaoNaoVendavel).expect("poção"),
            "Poções não podem ser vendidas."
        );
        assert_eq!(
            texto(Aviso::SemEspaco).expect("sem espaço"),
            "Não há espaço no inventário para realizar transações."
        );
    }
}
