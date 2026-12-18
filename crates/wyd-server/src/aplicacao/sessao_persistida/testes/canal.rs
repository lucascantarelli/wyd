//! Testes do dublê de canal compartilhado pelos cenários de troca.

use super::extra::{canal, estado, normal, verde, RepoCanal};
use super::*;
use crate::dominio::canal_regras::{OrigemDoPapel, RecusaDeEntrada};

#[test]
fn abrir_le_papel_do_banco_e_aceita_override_de_ambiente() {
    let repo = RepoCanal::novo([(2, verde())]);
    let aberta = SessoesDoCanal::nova(Arc::clone(&repo) as Arc<dyn RepositorioSessao>, canal(2))
        .abrir_para_login(" Teste01 ", 7662)
        .expect("abre canal verde");
    assert_eq!(aberta.login, "teste01");
    assert_eq!(aberta.papel, PapelDoCanal::Verde);
    assert_eq!(aberta.origem_papel, OrigemDoPapel::Banco);
    assert_eq!(aberta.slot_permitido, None);

    let sobrescrito =
        SessoesDoCanal::nova(Arc::clone(&repo) as Arc<dyn RepositorioSessao>, canal(2))
            .com_papel_sobrescrito(Some(PapelDoCanal::Normal))
            .abrir_para_login("teste01", 7662)
            .expect("abre com override");
    assert_eq!(sobrescrito.papel, PapelDoCanal::Normal);
    assert_eq!(sobrescrito.origem_papel, OrigemDoPapel::Ambiente);
    assert_eq!(repo.aberturas(), vec![(1, 2), (1, 2)]);
}

#[test]
fn abrir_recusa_canal_inexistente_desabilitado_em_manutencao_e_lotado() {
    let casos = [
        (None, RecusaDeEntrada::Inexistente),
        (
            Some(estado(PapelDoCanal::Normal, false, false, 10, 0)),
            RecusaDeEntrada::Desabilitado,
        ),
        (
            Some(estado(PapelDoCanal::Normal, true, true, 10, 0)),
            RecusaDeEntrada::Manutencao,
        ),
        (
            Some(estado(PapelDoCanal::Normal, true, false, 2, 2)),
            RecusaDeEntrada::Lotado,
        ),
        (
            Some(estado(PapelDoCanal::Normal, true, false, 0, 0)),
            RecusaDeEntrada::Lotado,
        ),
    ];
    for (estado_canal, esperado) in casos {
        let repo = match estado_canal {
            Some(config) => RepoCanal::novo([(2, config)]),
            None => RepoCanal::novo([]),
        };
        let erro = SessoesDoCanal::nova(Arc::clone(&repo) as Arc<dyn RepositorioSessao>, canal(2))
            .abrir_para_login("teste01", 7662)
            .expect_err("canal recusado");
        assert_eq!(erro, ErroSessaoPersistida::CanalRecusado(esperado));
        assert!(repo.aberturas().is_empty(), "{esperado:?}");
    }
}

#[test]
fn errors_de_canal_da_porta_viram_recusa_tipada() {
    let repo = RepoCanal::novo([(2, normal())]).com_erro_de_abertura(
        StoreError::InvariantViolation(InvariantViolation::ChannelMaintenance),
    );
    let erro = SessoesDoCanal::nova(repo as Arc<dyn RepositorioSessao>, canal(2))
        .abrir_para_login("teste01", 7662)
        .expect_err("manutenção da porta");
    assert_eq!(
        erro,
        ErroSessaoPersistida::CanalRecusado(RecusaDeEntrada::Manutencao)
    );
}

#[test]
fn abrir_conta_ausente_nao_consulta_canal_nem_abre() {
    let repo = RepoCanal::novo([(2, normal())]);
    let erro = SessoesDoCanal::nova(Arc::clone(&repo) as Arc<dyn RepositorioSessao>, canal(2))
        .abrir_para_login("outro", 7662)
        .expect_err("conta ausente");
    assert_eq!(erro, ErroSessaoPersistida::ContaAusente);
    assert!(repo.aberturas().is_empty());
}
