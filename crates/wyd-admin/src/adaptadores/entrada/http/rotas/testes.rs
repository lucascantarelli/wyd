//! Testes do catálogo de rotas.

use super::*;

fn reconhecer(metodo: &str, caminho: &str) -> Rota {
    super::Rota::reconhecer(metodo, caminho).unwrap_or_else(|| panic!("{metodo} {caminho}"))
}

#[test]
fn cada_rota_de_acao_tem_acao_modelo_e_papel() {
    let casos: [(&str, &str, &str, &str, Papel); 13] = [
        (
            "POST",
            "/accounts",
            "admin.account.create",
            "/accounts",
            super::Papel::Admin,
        ),
        (
            "POST",
            "/accounts/7/moderation",
            "admin.account.moderate",
            "/accounts/{id}/moderation",
            super::Papel::Moderator,
        ),
        (
            "POST",
            "/accounts/7/wallet-adjustments",
            "admin.wallet.adjust",
            "/accounts/{id}/wallet-adjustments",
            super::Papel::Admin,
        ),
        (
            "POST",
            "/sessions/9/kick",
            "admin.session.kick",
            "/sessions/{id}/kick",
            super::Papel::Moderator,
        ),
        (
            "POST",
            "/broadcasts",
            "admin.broadcast",
            "/broadcasts",
            super::Papel::Moderator,
        ),
        (
            "PUT",
            "/channels/1/2",
            "admin.channel.update",
            "/channels/{group_id}/{channel}",
            super::Papel::Admin,
        ),
        (
            "PUT",
            "/cities/1/tax",
            "admin.city.tax",
            "/cities/{code}/tax",
            super::Papel::Admin,
        ),
        (
            "PUT",
            "/items/100/prices/7",
            "admin.item.price",
            "/items/{item_index}/prices/{npc_id}",
            super::Papel::Admin,
        ),
        (
            "POST",
            "/characters/5/escrow",
            "admin.escrow.hold",
            "/characters/{id}/escrow",
            super::Papel::Admin,
        ),
        (
            "POST",
            "/escrows/3/deliver",
            "admin.escrow.deliver",
            "/escrows/{id}/deliver",
            super::Papel::Admin,
        ),
        (
            "POST",
            "/escrows/3/return",
            "admin.escrow.return",
            "/escrows/{id}/return",
            super::Papel::Admin,
        ),
        (
            "POST",
            "/escrows/3/cancel",
            "admin.escrow.cancel",
            "/escrows/{id}/cancel",
            super::Papel::Admin,
        ),
        (
            "GET",
            "/actions/chave-1",
            "admin.action.read",
            "/actions/{key}",
            super::Papel::Admin,
        ),
    ];
    for (metodo, caminho, acao, modelo, papel) in casos {
        let rota = reconhecer(metodo, caminho);
        assert_eq!(rota.acao(), acao, "{metodo} {caminho}");
        assert_eq!(rota.modelo(), modelo, "{metodo} {caminho}");
        assert_eq!(rota.papel(), papel, "{metodo} {caminho}");
    }
}

#[test]
fn rota_de_leitura_leva_o_recurso_ja_parseado() {
    assert_eq!(
        reconhecer("GET", "/news/aviso-1?limit=5"),
        super::Rota::Conteudo(super::Recurso::Noticia("aviso-1".into()))
    );
    assert_eq!(
        reconhecer("GET", "/characters/7/armory"),
        super::Rota::Conteudo(super::Recurso::FichaPersonagem("7".into()))
    );
}

#[test]
fn caminho_fora_do_catalogo_nao_e_rota() {
    for (metodo, caminho) in [
        ("GET", "/"),
        ("GET", "/accounts"),
        ("POST", "/news"),
        ("POST", "/acoes"),
        ("POST", "/escrows/7/outra"),
        ("PUT", "/channels/1/999999"),
        ("GET", "/leitura/home"),
        ("POST", "/leitura/home"),
    ] {
        assert!(
            super::Rota::reconhecer(metodo, caminho).is_none(),
            "{metodo} {caminho}"
        );
    }
}

#[test]
fn a_rota_leva_o_identificador_tipado_do_caminho() {
    use crate::dominio::canal::configuracao::CoordenadaCanal;
    use crate::dominio::conta::identificador::{IdConta, IdPersonagem};
    use crate::dominio::controle::expulsao::IdSessao;
    use crate::dominio::economia::imposto::CodigoCidade;
    use crate::dominio::economia::preco::{IdNpc, IndiceItem};
    use crate::dominio::idempotencia::chave::ChaveAcao;
    use crate::dominio::mercado::custodia::IdCustodia;

    assert_eq!(
        reconhecer("POST", "/accounts/7/moderation"),
        super::Rota::Moderacao(IdConta::novo(7).unwrap())
    );
    assert_eq!(
        reconhecer("POST", "/sessions/88/kick"),
        super::Rota::Kick(IdSessao::novo(88).unwrap())
    );
    assert_eq!(
        reconhecer("PUT", "/channels/1/2"),
        super::Rota::Canal(CoordenadaCanal::novo(1, 2).unwrap())
    );
    assert_eq!(
        reconhecer("PUT", "/cities/armia/tax"),
        super::Rota::Imposto(CodigoCidade::novo("armia").unwrap())
    );
    assert_eq!(
        reconhecer("PUT", "/items/100/prices/7"),
        super::Rota::Preco {
            item: IndiceItem::novo(100).unwrap(),
            npc: IdNpc::novo(7).unwrap(),
        }
    );
    assert_eq!(
        reconhecer("POST", "/characters/5/escrow"),
        super::Rota::Custodia(IdPersonagem::novo(5).unwrap())
    );
    assert_eq!(
        reconhecer("POST", "/escrows/3/cancel"),
        super::Rota::Cancelamento(IdCustodia::novo(3).unwrap())
    );
    assert_eq!(
        reconhecer("GET", "/actions/chave-de-contrato-01"),
        super::Rota::Consulta(ChaveAcao::do_caminho("chave-de-contrato-01").unwrap())
    );
}

#[test]
fn consulta_da_leitura_nao_atrapalha_o_reconhecimento() {
    assert_eq!(
        reconhecer("GET", "/search?q=espada").acao(),
        "admin.search.read"
    );
    assert_eq!(reconhecer("GET", "/ranking?limit=50").modelo(), "/ranking");
}
