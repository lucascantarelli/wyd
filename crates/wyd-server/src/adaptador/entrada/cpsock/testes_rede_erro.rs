//! Teste de motivo tipado de recusa da rede no CPSock.

use wyd_net::error::MotivoDeRecusa;

#[test]
fn erro_de_recusa_expoe_motivo_tipado() {
    let erro = super::Erro::Rede(wyd_net::error::Erro::Recusa {
        motivo: MotivoDeRecusa::TooManyPerIp,
        maximo: 10,
    });
    assert_eq!(erro.motivo_recusa(), Some(MotivoDeRecusa::TooManyPerIp));
    assert!(erro.to_string().contains("TooManyPerIp"));
    assert_eq!(
        super::Erro::Io(std::io::Error::other("x")).motivo_recusa(),
        None
    );
}
