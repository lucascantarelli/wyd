//! Catálogo de rotas do processo.
//!
//! Uma linha por rota: método, casador do caminho e a variante que o despacho consome. O
//! reconhecimento é a primeira coisa do caminho de produção, antes da autenticação, porque é dele
//! que saem a ação e a rota-modelo do log. Rota fora do catálogo preserva o `401/404/405` de antes.
//!
//! Rota de leitura carrega o recurso já validado ([`Recurso`]) — o handler não reconhece o caminho
//! uma segunda vez. As demais levam só a variante: cada handler extrai o `id` do caminho que já foi
//! validado aqui.

use super::{canal, conta, conteudo, controle, economia, mercado};
use crate::auth::Papel;
use crate::parametros::dividir;

/// Rota reconhecida antes da autenticação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Rota {
    /// `POST /accounts`.
    Conta,
    /// `POST /accounts/{id}/moderation`.
    Moderacao,
    /// `POST /accounts/{id}/wallet-adjustments`.
    Carteira,
    /// `POST /sessions/{id}/kick`.
    Kick,
    /// `POST /broadcasts`.
    Broadcast,
    /// `PUT /channels/{group_id}/{channel}`.
    Canal,
    /// `PUT /cities/{code}/tax`.
    Imposto,
    /// `PUT /items/{item_index}/prices/{npc_id}`.
    Preco,
    /// `POST /characters/{id}/escrow`.
    Custodia,
    /// `POST /escrows/{id}/deliver`.
    Entrega,
    /// `POST /escrows/{id}/return`.
    Devolucao,
    /// `POST /escrows/{id}/cancel`.
    Cancelamento,
    /// `GET /actions/{key}`.
    Consulta,
    /// `GET` de um recurso público; o recurso já vem reconhecido.
    Conteudo(conteudo::Recurso),
}

/// Uma linha do catálogo.
struct Entrada {
    metodo: &'static str,
    casar: fn(&str) -> bool,
    rota: Rota,
}

/// Catálogo das rotas de ação e de consulta, na ordem em que são tentadas.
///
/// As rotas de leitura não entram aqui: elas devolvem o recurso tipado e são resolvidas antes, em
/// [`Rota::reconhecer`].
const CATALOGO: &[Entrada] = &[
    Entrada {
        metodo: "POST",
        casar: conta::eh_conta,
        rota: Rota::Conta,
    },
    Entrada {
        metodo: "POST",
        casar: eh_moderacao,
        rota: Rota::Moderacao,
    },
    Entrada {
        metodo: "POST",
        casar: eh_carteira,
        rota: Rota::Carteira,
    },
    Entrada {
        metodo: "POST",
        casar: eh_kick,
        rota: Rota::Kick,
    },
    Entrada {
        metodo: "POST",
        casar: controle::eh_broadcast,
        rota: Rota::Broadcast,
    },
    Entrada {
        metodo: "PUT",
        casar: eh_canal,
        rota: Rota::Canal,
    },
    Entrada {
        metodo: "PUT",
        casar: eh_imposto,
        rota: Rota::Imposto,
    },
    Entrada {
        metodo: "PUT",
        casar: eh_preco,
        rota: Rota::Preco,
    },
    Entrada {
        metodo: "POST",
        casar: eh_custodia,
        rota: Rota::Custodia,
    },
    Entrada {
        metodo: "POST",
        casar: eh_entrega,
        rota: Rota::Entrega,
    },
    Entrada {
        metodo: "POST",
        casar: eh_devolucao,
        rota: Rota::Devolucao,
    },
    Entrada {
        metodo: "POST",
        casar: eh_cancelamento,
        rota: Rota::Cancelamento,
    },
    Entrada {
        metodo: "GET",
        casar: eh_consulta,
        rota: Rota::Consulta,
    },
];

impl Rota {
    /// Reconhece o caminho (com ou sem consulta) para o método.
    pub(super) fn reconhecer(metodo: &str, caminho: &str) -> Option<Self> {
        let (sem_consulta, _) = dividir(caminho);
        if metodo == "GET" {
            if let Some(recurso) = conteudo::Recurso::reconhecer(sem_consulta) {
                return Some(Self::Conteudo(recurso));
            }
        }
        CATALOGO
            .iter()
            .find(|entrada| entrada.metodo == metodo && (entrada.casar)(sem_consulta))
            .map(|entrada| entrada.rota.clone())
    }

    /// Ação registrada no log estruturado.
    pub(super) fn acao(&self) -> &'static str {
        match self {
            Self::Conta => "admin.account.create",
            Self::Moderacao => "admin.account.moderate",
            Self::Carteira => "admin.wallet.adjust",
            Self::Kick => "admin.session.kick",
            Self::Broadcast => "admin.broadcast",
            Self::Canal => "admin.channel.update",
            Self::Imposto => "admin.city.tax",
            Self::Preco => "admin.item.price",
            Self::Custodia => "admin.escrow.hold",
            Self::Entrega => "admin.escrow.deliver",
            Self::Devolucao => "admin.escrow.return",
            Self::Cancelamento => "admin.escrow.cancel",
            Self::Consulta => "admin.action.read",
            Self::Conteudo(recurso) => recurso.acao(),
        }
    }

    /// Rota-modelo do log: sem valor de caminho, para o evento não carregar dado de jogador.
    pub(super) fn modelo(&self) -> &'static str {
        match self {
            Self::Conta => "/accounts",
            Self::Moderacao => "/accounts/{id}/moderation",
            Self::Carteira => "/accounts/{id}/wallet-adjustments",
            Self::Kick => "/sessions/{id}/kick",
            Self::Broadcast => "/broadcasts",
            Self::Canal => "/channels/{group_id}/{channel}",
            Self::Imposto => "/cities/{code}/tax",
            Self::Preco => "/items/{item_index}/prices/{npc_id}",
            Self::Custodia => "/characters/{id}/escrow",
            Self::Entrega => "/escrows/{id}/deliver",
            Self::Devolucao => "/escrows/{id}/return",
            Self::Cancelamento => "/escrows/{id}/cancel",
            Self::Consulta => "/actions/{key}",
            Self::Conteudo(recurso) => recurso.modelo(),
        }
    }

    /// Papel mínimo da rota: moderação, kick e broadcast são de `Moderator`.
    pub(super) fn papel(&self) -> Papel {
        match self {
            Self::Moderacao | Self::Kick | Self::Broadcast => Papel::Moderator,
            _ => Papel::Admin,
        }
    }
}

fn eh_moderacao(caminho: &str) -> bool {
    caminho_moderacao(caminho).is_some()
}

fn eh_carteira(caminho: &str) -> bool {
    caminho_carteira(caminho).is_some()
}

fn eh_kick(caminho: &str) -> bool {
    controle::caminho_kick(caminho).is_some()
}

fn eh_canal(caminho: &str) -> bool {
    canal::caminho_canal(caminho).is_some()
}

fn eh_imposto(caminho: &str) -> bool {
    economia::caminho_imposto(caminho).is_some()
}

fn eh_preco(caminho: &str) -> bool {
    economia::caminho_preco(caminho).is_some()
}

fn eh_custodia(caminho: &str) -> bool {
    mercado::caminho_custodia(caminho).is_some()
}

fn eh_entrega(caminho: &str) -> bool {
    let operacao = mercado::caminho_escrow(caminho).map(|(_, operacao)| operacao);
    matches!(operacao, Some(mercado::RotaEscrow::Entregar))
}

fn eh_devolucao(caminho: &str) -> bool {
    let operacao = mercado::caminho_escrow(caminho).map(|(_, operacao)| operacao);
    matches!(operacao, Some(mercado::RotaEscrow::Devolver))
}

fn eh_cancelamento(caminho: &str) -> bool {
    let operacao = mercado::caminho_escrow(caminho).map(|(_, operacao)| operacao);
    matches!(operacao, Some(mercado::RotaEscrow::Cancelar))
}

fn eh_consulta(caminho: &str) -> bool {
    caminho.starts_with("/actions/")
}

/// Reconhece `/accounts/{id}/moderation` e devolve a conta.
pub(super) fn caminho_moderacao(caminho: &str) -> Option<i64> {
    let resto = caminho.strip_prefix("/accounts/")?;
    let id = resto.strip_suffix("/moderation")?;
    if id.is_empty() || id.contains('/') {
        return None;
    }
    id.parse::<i64>().ok()
}

/// Reconhece `/accounts/{id}/wallet-adjustments` e devolve a conta.
pub(super) fn caminho_carteira(caminho: &str) -> Option<i64> {
    let resto = caminho.strip_prefix("/accounts/")?;
    let id = resto.strip_suffix("/wallet-adjustments")?;
    if id.is_empty() || id.contains('/') {
        return None;
    }
    id.parse::<i64>().ok()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn reconhecer(metodo: &str, caminho: &str) -> Rota {
        Rota::reconhecer(metodo, caminho).unwrap_or_else(|| panic!("{metodo} {caminho}"))
    }

    #[test]
    fn cada_rota_de_acao_tem_acao_modelo_e_papel() {
        let casos: [(&str, &str, &str, &str, Papel); 13] = [
            (
                "POST",
                "/accounts",
                "admin.account.create",
                "/accounts",
                Papel::Admin,
            ),
            (
                "POST",
                "/accounts/7/moderation",
                "admin.account.moderate",
                "/accounts/{id}/moderation",
                Papel::Moderator,
            ),
            (
                "POST",
                "/accounts/7/wallet-adjustments",
                "admin.wallet.adjust",
                "/accounts/{id}/wallet-adjustments",
                Papel::Admin,
            ),
            (
                "POST",
                "/sessions/9/kick",
                "admin.session.kick",
                "/sessions/{id}/kick",
                Papel::Moderator,
            ),
            (
                "POST",
                "/broadcasts",
                "admin.broadcast",
                "/broadcasts",
                Papel::Moderator,
            ),
            (
                "PUT",
                "/channels/1/2",
                "admin.channel.update",
                "/channels/{group_id}/{channel}",
                Papel::Admin,
            ),
            (
                "PUT",
                "/cities/1/tax",
                "admin.city.tax",
                "/cities/{code}/tax",
                Papel::Admin,
            ),
            (
                "PUT",
                "/items/100/prices/7",
                "admin.item.price",
                "/items/{item_index}/prices/{npc_id}",
                Papel::Admin,
            ),
            (
                "POST",
                "/characters/5/escrow",
                "admin.escrow.hold",
                "/characters/{id}/escrow",
                Papel::Admin,
            ),
            (
                "POST",
                "/escrows/3/deliver",
                "admin.escrow.deliver",
                "/escrows/{id}/deliver",
                Papel::Admin,
            ),
            (
                "POST",
                "/escrows/3/return",
                "admin.escrow.return",
                "/escrows/{id}/return",
                Papel::Admin,
            ),
            (
                "POST",
                "/escrows/3/cancel",
                "admin.escrow.cancel",
                "/escrows/{id}/cancel",
                Papel::Admin,
            ),
            (
                "GET",
                "/actions/chave-1",
                "admin.action.read",
                "/actions/{key}",
                Papel::Admin,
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
            Rota::Conteudo(conteudo::Recurso::Noticia("aviso-1".into()))
        );
        assert_eq!(
            reconhecer("GET", "/characters/7/armory"),
            Rota::Conteudo(conteudo::Recurso::FichaPersonagem("7".into()))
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
            ("GET", "/leitura/home"),
            ("POST", "/leitura/home"),
        ] {
            assert!(
                Rota::reconhecer(metodo, caminho).is_none(),
                "{metodo} {caminho}"
            );
        }
    }

    #[test]
    fn consulta_da_leitura_nao_atrapalha_o_reconhecimento() {
        assert_eq!(
            reconhecer("GET", "/search?q=espada").acao(),
            "admin.search.read"
        );
        assert_eq!(reconhecer("GET", "/ranking?limit=50").modelo(), "/ranking");
    }
}
