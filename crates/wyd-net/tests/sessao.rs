//! Testes da API assíncrona de sessão fora do `src/` (`N4`).
//!
//! O registro delega ao domínio puro e mantém o contrato assíncrono histórico; a regra
//! sem socket fica testada na unidade de `dominio/sessao.rs`.

use wyd_net::error::Erro;
use wyd_net::session::{Estado, Registro};

#[tokio::test]
async fn segunda_sessao_da_mesma_conta_e_recusada() {
    let registro = Registro::novo();
    let primeira = registro.abrir(7).await.unwrap();
    assert!(matches!(
        registro.abrir(7).await,
        Err(Erro::SessaoDuplicada)
    ));
    primeira.revogar();
    let segunda = registro.abrir(7).await.unwrap();
    assert_ne!(primeira.id(), segunda.id());
}

#[tokio::test]
async fn sessao_revogada_nao_acessa_canal() {
    let registro = Registro::novo();
    let sessao = registro.abrir(9).await.unwrap();
    sessao.autenticar().unwrap();
    assert!(sessao.acessar_canal().is_ok());
    registro.revogar(sessao.id()).await.unwrap();
    assert!(matches!(sessao.acessar_canal(), Err(Erro::SessaoRevogada)));
    assert_eq!(registro.vivas().await, 0);
}

#[tokio::test]
async fn fechamento_impede_novo_acesso() {
    let registro = Registro::novo();
    let sessao = registro.abrir(11).await.unwrap();
    sessao.autenticar().unwrap();
    sessao.fechar().unwrap();
    assert!(sessao.acessar_canal().is_err());
    assert_eq!(sessao.estado(), Estado::Fechando);
}

#[tokio::test]
async fn transicao_invalida_nao_autentica_duas_vezes() {
    let registro = Registro::novo();
    let sessao = registro.abrir(13).await.unwrap();
    sessao.autenticar().unwrap();
    assert!(matches!(sessao.autenticar(), Err(Erro::Transicao(_))));
}
