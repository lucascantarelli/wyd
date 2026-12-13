//! Rotas do gateway do portal (`G2`/`G4`/`G5`).
//!
//! O caminho é reconhecido antes da autenticação, como no resto do contrato: o recurso já vem tipado
//! e o handler só lê o corpo. Nenhum valor de caminho entra na ação nem na rota-modelo do log.

/// Recurso do gateway do portal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecursoPortal {
    /// `POST /portal-persons`.
    PessoaCriar,
    /// `GET /portal-persons/by-email`.
    PessoaPorEmail,
    /// `POST /portal-persons/{id}/login-failed`.
    LoginFalhou(i64),
    /// `POST /portal-persons/{id}/login-accepted`.
    LoginAceito(i64),
    /// `GET /portal-persons/{id}/account`.
    ContaDaPessoa(i64),
    /// `GET /portal-persons/{id}/accounts`.
    Contas(i64),
    /// `GET /portal-persons/{id}/consents`.
    Consentimentos(i64),
    /// `POST /portal-persons/{id}/consents`.
    Consentir(i64),
    /// `GET /portal-persons/{id}/authenticator`.
    Autenticador(i64),
    /// `PUT /portal-persons/{id}/authenticator/step`.
    PassoAutenticador(i64),
    /// `POST /portal-login-attempts`.
    Tentativa,
    /// `POST /portal-email-verifications`.
    VerificarEmail,
    /// `POST /portal-password-resets`.
    PedirReset,
    /// `POST /portal-password-resets/consume`.
    ConsumirReset,
    /// `GET /portal-news`.
    Noticias,
    /// `PATCH /portal-news/{id}`.
    Noticia(i64),
    /// `GET /portal-guides`.
    Guias,
    /// `PATCH /portal-guides/{id}`.
    Guia(i64),
    /// `GET /portal-releases`.
    Lancamentos,
    /// `POST /portal-releases`.
    PublicarLancamento,
    /// `GET /portal-channels`.
    Canais,
    /// `GET /portal-channels/{group_id}/{channel}`.
    Canal {
        /// Grupo da instalação.
        grupo: i16,
        /// Canal jogável.
        canal: i16,
    },
    /// `GET /portal-audit`.
    Auditoria,
    /// `GET /portal-config-revisions`.
    Revisoes,
    /// `GET /portal-accounts`.
    ContasJogo,
    /// `GET /portal-accounts/{id}`.
    ContaJogo(i64),
    /// `GET /portal-characters`.
    Personagens,
    /// `GET /portal-economy`.
    Economia,
    /// `GET /portal-dashboard`.
    Painel,
    /// `GET|POST /portal-market/listings`.
    Anuncios,
    /// `POST /portal-market/listings`, criação.
    Anunciar,
    /// `GET /portal-market/listings/{id}`.
    Anuncio(i64),
    /// `POST /portal-market/listings/{id}/bids`.
    Lance(i64),
    /// `POST /portal-market/listings/{id}/close`.
    Fechar(i64),
    /// `POST /portal-market/listings/{id}/purchase`.
    Comprar(i64),
    /// `POST /portal-market/close-expired`.
    FecharVencidos,
    /// `GET /portal-market/accounts/{id}/listings`.
    MeusAnuncios(i64),
    /// `GET /portal-market/accounts/{id}/wallet`.
    Carteira(i64),
    /// `GET /portal-market/accounts/{id}/ledger`.
    Extrato(i64),
    /// `GET /portal-market/accounts/{id}/reputation`.
    Reputacao(i64),
    /// `GET /portal-market/accounts/{id}/notifications`.
    Notificacoes(i64),
    /// `POST /portal-market/accounts/{id}/notifications/read`.
    Lidas(i64),
    /// `GET /portal-market/accounts/{id}/disputes`.
    DisputasDaConta(i64),
    /// `GET /portal-market/disputes`.
    Disputas,
    /// `POST /portal-market/transactions/{id}/disputes`.
    AbrirDisputa(i64),
    /// `POST /portal-market/disputes/{id}/decision`.
    DecidirDisputa(i64),
    /// `POST /portal-market/transactions/{id}/reviews`.
    Avaliar(i64),
    /// `PATCH /portal-market/reviews/{id}`.
    OcultarAvaliacao(i64),
}

fn id(texto: &str) -> Option<i64> {
    texto.parse::<i64>().ok().filter(|valor| *valor > 0)
}

impl RecursoPortal {
    /// Reconhece o caminho sem consulta para o método.
    #[must_use]
    pub fn reconhecer(metodo: &str, caminho: &str) -> Option<Self> {
        let partes: Vec<&str> = caminho.trim_start_matches('/').split('/').collect();
        Some(match (metodo, partes.as_slice()) {
            ("POST", ["portal-persons"]) => Self::PessoaCriar,
            ("GET", ["portal-persons", "by-email"]) => Self::PessoaPorEmail,
            ("POST", ["portal-persons", conta, "login-failed"]) => Self::LoginFalhou(id(conta)?),
            ("POST", ["portal-persons", conta, "login-accepted"]) => Self::LoginAceito(id(conta)?),
            ("GET", ["portal-persons", conta, "account"]) => Self::ContaDaPessoa(id(conta)?),
            ("GET", ["portal-persons", conta, "accounts"]) => Self::Contas(id(conta)?),
            ("GET", ["portal-persons", conta, "consents"]) => Self::Consentimentos(id(conta)?),
            ("POST", ["portal-persons", conta, "consents"]) => Self::Consentir(id(conta)?),
            ("GET", ["portal-persons", conta, "authenticator"]) => Self::Autenticador(id(conta)?),
            ("PUT", ["portal-persons", conta, "authenticator", "step"]) => {
                Self::PassoAutenticador(id(conta)?)
            }
            ("POST", ["portal-login-attempts"]) => Self::Tentativa,
            ("POST", ["portal-email-verifications"]) => Self::VerificarEmail,
            ("POST", ["portal-password-resets"]) => Self::PedirReset,
            ("POST", ["portal-password-resets", "consume"]) => Self::ConsumirReset,
            ("GET", ["portal-news"]) => Self::Noticias,
            ("PATCH", ["portal-news", noticia]) => Self::Noticia(id(noticia)?),
            ("GET", ["portal-guides"]) => Self::Guias,
            ("PATCH", ["portal-guides", guia]) => Self::Guia(id(guia)?),
            ("GET", ["portal-releases"]) => Self::Lancamentos,
            ("POST", ["portal-releases"]) => Self::PublicarLancamento,
            ("GET", ["portal-channels"]) => Self::Canais,
            ("GET", ["portal-channels", grupo, canal]) => Self::Canal {
                grupo: grupo.parse().ok()?,
                canal: canal.parse().ok()?,
            },
            ("GET", ["portal-audit"]) => Self::Auditoria,
            ("GET", ["portal-config-revisions"]) => Self::Revisoes,
            ("GET", ["portal-accounts"]) => Self::ContasJogo,
            ("GET", ["portal-accounts", conta]) => Self::ContaJogo(id(conta)?),
            ("GET", ["portal-characters"]) => Self::Personagens,
            ("GET", ["portal-economy"]) => Self::Economia,
            ("GET", ["portal-dashboard"]) => Self::Painel,
            ("GET", ["portal-market", "listings"]) => Self::Anuncios,
            ("POST", ["portal-market", "listings"]) => Self::Anunciar,
            ("GET", ["portal-market", "listings", anuncio]) => Self::Anuncio(id(anuncio)?),
            ("POST", ["portal-market", "listings", anuncio, "bids"]) => Self::Lance(id(anuncio)?),
            ("POST", ["portal-market", "listings", anuncio, "close"]) => Self::Fechar(id(anuncio)?),
            ("POST", ["portal-market", "listings", anuncio, "purchase"]) => {
                Self::Comprar(id(anuncio)?)
            }
            ("POST", ["portal-market", "close-expired"]) => Self::FecharVencidos,
            ("GET", ["portal-market", "accounts", conta, "listings"]) => {
                Self::MeusAnuncios(id(conta)?)
            }
            ("GET", ["portal-market", "accounts", conta, "wallet"]) => Self::Carteira(id(conta)?),
            ("GET", ["portal-market", "accounts", conta, "ledger"]) => Self::Extrato(id(conta)?),
            ("GET", ["portal-market", "accounts", conta, "reputation"]) => {
                Self::Reputacao(id(conta)?)
            }
            ("GET", ["portal-market", "accounts", conta, "notifications"]) => {
                Self::Notificacoes(id(conta)?)
            }
            ("POST", ["portal-market", "accounts", conta, "notifications", "read"]) => {
                Self::Lidas(id(conta)?)
            }
            ("GET", ["portal-market", "accounts", conta, "disputes"]) => {
                Self::DisputasDaConta(id(conta)?)
            }
            ("GET", ["portal-market", "disputes"]) => Self::Disputas,
            ("POST", ["portal-market", "transactions", transacao, "disputes"]) => {
                Self::AbrirDisputa(id(transacao)?)
            }
            ("POST", ["portal-market", "disputes", disputa, "decision"]) => {
                Self::DecidirDisputa(id(disputa)?)
            }
            ("POST", ["portal-market", "transactions", transacao, "reviews"]) => {
                Self::Avaliar(id(transacao)?)
            }
            ("PATCH", ["portal-market", "reviews", avaliacao]) => {
                Self::OcultarAvaliacao(id(avaliacao)?)
            }
            _ => return None,
        })
    }

    /// Ação registrada no log estruturado.
    #[must_use]
    pub fn acao(&self) -> &'static str {
        match self {
            Self::PessoaCriar => "portal.person.create",
            Self::PessoaPorEmail => "portal.person.read",
            Self::LoginFalhou(_) => "portal.login.failed",
            Self::LoginAceito(_) => "portal.login.accepted",
            Self::ContaDaPessoa(_) => "portal.account.read",
            Self::Contas(_) => "portal.account.list",
            Self::Consentimentos(_) => "portal.consent.list",
            Self::Consentir(_) => "portal.consent.accept",
            Self::Autenticador(_) => "portal.authenticator.read",
            Self::PassoAutenticador(_) => "portal.authenticator.step",
            Self::Tentativa => "portal.login.attempt",
            Self::VerificarEmail => "portal.email.verify",
            Self::PedirReset => "portal.password.request",
            Self::ConsumirReset => "portal.password.reset",
            Self::Noticias | Self::Noticia(_) => "portal.news.write",
            Self::Guias | Self::Guia(_) => "portal.guide.write",
            Self::Lancamentos | Self::PublicarLancamento => "portal.launcher.write",
            Self::Canais | Self::Canal { .. } => "portal.channel.read",
            Self::Auditoria => "portal.audit.read",
            Self::Revisoes => "portal.config.read",
            Self::ContasJogo | Self::ContaJogo(_) => "portal.game_account.read",
            Self::Personagens => "portal.character.read",
            Self::Economia => "portal.economy.read",
            Self::Painel => "portal.dashboard.read",
            Self::Anuncios | Self::Anuncio(_) | Self::MeusAnuncios(_) => "portal.market.read",
            Self::Anunciar => "portal.market.list",
            Self::Lance(_) => "portal.market.bid",
            Self::Fechar(_) | Self::FecharVencidos => "portal.market.close",
            Self::Comprar(_) => "portal.market.buy",
            Self::Carteira(_) | Self::Extrato(_) => "portal.market.wallet",
            Self::Reputacao(_) => "portal.market.reputation",
            Self::Notificacoes(_) | Self::Lidas(_) => "portal.market.notifications",
            Self::DisputasDaConta(_) | Self::Disputas => "portal.market.disputes",
            Self::AbrirDisputa(_) => "portal.market.dispute.open",
            Self::DecidirDisputa(_) => "portal.market.dispute.decide",
            Self::Avaliar(_) | Self::OcultarAvaliacao(_) => "portal.market.review",
        }
    }

    /// Rota-modelo do log, sem valor de caminho.
    #[must_use]
    pub fn modelo(&self) -> &'static str {
        match self {
            Self::PessoaCriar => "/portal-persons",
            Self::PessoaPorEmail => "/portal-persons/by-email",
            Self::LoginFalhou(_) => "/portal-persons/{id}/login-failed",
            Self::LoginAceito(_) => "/portal-persons/{id}/login-accepted",
            Self::ContaDaPessoa(_) => "/portal-persons/{id}/account",
            Self::Contas(_) => "/portal-persons/{id}/accounts",
            Self::Consentimentos(_) | Self::Consentir(_) => "/portal-persons/{id}/consents",
            Self::Autenticador(_) => "/portal-persons/{id}/authenticator",
            Self::PassoAutenticador(_) => "/portal-persons/{id}/authenticator/step",
            Self::Tentativa => "/portal-login-attempts",
            Self::VerificarEmail => "/portal-email-verifications",
            Self::PedirReset => "/portal-password-resets",
            Self::ConsumirReset => "/portal-password-resets/consume",
            Self::Noticias => "/portal-news",
            Self::Noticia(_) => "/portal-news/{id}",
            Self::Guias => "/portal-guides",
            Self::Guia(_) => "/portal-guides/{id}",
            Self::Lancamentos | Self::PublicarLancamento => "/portal-releases",
            Self::Canais => "/portal-channels",
            Self::Canal { .. } => "/portal-channels/{group_id}/{channel}",
            Self::Auditoria => "/portal-audit",
            Self::Revisoes => "/portal-config-revisions",
            Self::ContasJogo => "/portal-accounts",
            Self::ContaJogo(_) => "/portal-accounts/{id}",
            Self::Personagens => "/portal-characters",
            Self::Economia => "/portal-economy",
            Self::Painel => "/portal-dashboard",
            Self::Anuncios => "/portal-market/listings",
            Self::Anunciar => "/portal-market/listings",
            Self::Anuncio(_) => "/portal-market/listings/{id}",
            Self::Lance(_) => "/portal-market/listings/{id}/bids",
            Self::Fechar(_) => "/portal-market/listings/{id}/close",
            Self::Comprar(_) => "/portal-market/listings/{id}/purchase",
            Self::FecharVencidos => "/portal-market/close-expired",
            Self::MeusAnuncios(_) => "/portal-market/accounts/{id}/listings",
            Self::Carteira(_) => "/portal-market/accounts/{id}/wallet",
            Self::Extrato(_) => "/portal-market/accounts/{id}/ledger",
            Self::Reputacao(_) => "/portal-market/accounts/{id}/reputation",
            Self::Notificacoes(_) => "/portal-market/accounts/{id}/notifications",
            Self::Lidas(_) => "/portal-market/accounts/{id}/notifications/read",
            Self::DisputasDaConta(_) => "/portal-market/accounts/{id}/disputes",
            Self::Disputas => "/portal-market/disputes",
            Self::AbrirDisputa(_) => "/portal-market/transactions/{id}/disputes",
            Self::DecidirDisputa(_) => "/portal-market/disputes/{id}/decision",
            Self::Avaliar(_) => "/portal-market/transactions/{id}/reviews",
            Self::OcultarAvaliacao(_) => "/portal-market/reviews/{id}",
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn reconhece_os_caminhos_do_portal() {
        let casos = [
            ("POST", "/portal-persons", RecursoPortal::PessoaCriar),
            (
                "GET",
                "/portal-persons/by-email",
                RecursoPortal::PessoaPorEmail,
            ),
            (
                "GET",
                "/portal-persons/7/accounts",
                RecursoPortal::Contas(7),
            ),
            (
                "POST",
                "/portal-market/listings/9/purchase",
                RecursoPortal::Comprar(9),
            ),
            (
                "PATCH",
                "/portal-market/reviews/3",
                RecursoPortal::OcultarAvaliacao(3),
            ),
            (
                "GET",
                "/portal-market/accounts/4/disputes",
                RecursoPortal::DisputasDaConta(4),
            ),
        ];
        for (metodo, caminho, esperado) in casos {
            assert_eq!(
                RecursoPortal::reconhecer(metodo, caminho),
                Some(esperado),
                "{metodo} {caminho}"
            );
        }
    }

    #[test]
    fn recusa_metodo_ou_id_fora_do_contrato() {
        assert_eq!(RecursoPortal::reconhecer("GET", "/portal-persons"), None);
        assert_eq!(
            RecursoPortal::reconhecer("GET", "/portal-persons/0/accounts"),
            None
        );
        assert_eq!(
            RecursoPortal::reconhecer("POST", "/portal-market/listings/abc/bids"),
            None
        );
        assert_eq!(RecursoPortal::reconhecer("GET", "/portal-market"), None);
    }

    #[test]
    fn modelo_nao_carrega_valor_de_caminho() {
        let rota = RecursoPortal::reconhecer("GET", "/portal-market/listings/77").expect("rota");
        assert_eq!(rota.modelo(), "/portal-market/listings/{id}");
        assert_eq!(rota.acao(), "portal.market.read");
    }
}
