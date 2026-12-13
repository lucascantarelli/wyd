//! Catálogo de rotas do processo.
//!
//! Uma linha por rota: método e o reconhecedor que devolve a variante **tipada**. O reconhecimento é
//! a primeira coisa do caminho de produção, antes da autenticação, porque é dele que saem a ação e a
//! rota-modelo do log. Rota fora do catálogo preserva o `401/404/405` de antes.
//!
//! Cada variante carrega o identificador de domínio que o caminho já validou: conta, personagem,
//! sessão, custódia, par de canal, código de cidade, item e NPC do preço, chave da ação e o recurso
//! público ([`Recurso`]). O handler recebe o identificador pronto e não reconhece o caminho de novo.

use super::{canal, carteira, conta, controle, economia, mercado, moderacao, pessoa};
use crate::adaptadores::entrada::http::requisicao::dividir;
use crate::dominio::canal::configuracao::CoordenadaCanal;
use crate::dominio::conta::identificador::{IdConta, IdPersonagem};
use crate::dominio::conteudo::recurso::Recurso;
use crate::dominio::controle::expulsao::IdSessao;
use crate::dominio::economia::imposto::CodigoCidade;
use crate::dominio::economia::preco::{IdNpc, IndiceItem};
use crate::dominio::idempotencia::chave::ChaveAcao;
use crate::dominio::mercado::custodia::IdCustodia;
use crate::dominio::papel::Papel;
use crate::dominio::portal::rota::RecursoPortal;

/// Rota reconhecida antes da autenticação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Rota {
    /// `POST /accounts`.
    Conta,
    /// `POST /accounts/{id}/moderation`.
    Moderacao(IdConta),
    /// `POST /accounts/{id}/wallet-adjustments`.
    Carteira(IdConta),
    /// `POST /sessions/{id}/kick`.
    Kick(IdSessao),
    /// `POST /broadcasts`.
    Broadcast,
    /// `PUT /channels/{group_id}/{channel}`.
    Canal(CoordenadaCanal),
    /// `PUT /cities/{code}/tax`.
    Imposto(CodigoCidade),
    /// `PUT /items/{item_index}/prices/{npc_id}`.
    Preco {
        /// Índice do item.
        item: IndiceItem,
        /// NPC que pratica o preço.
        npc: IdNpc,
    },
    /// `POST /characters/{id}/escrow`.
    Custodia(IdPersonagem),
    /// `POST /escrows/{id}/deliver`.
    Entrega(IdCustodia),
    /// `POST /escrows/{id}/return`.
    Devolucao(IdCustodia),
    /// `POST /escrows/{id}/cancel`.
    Cancelamento(IdCustodia),
    /// `GET /actions/{key}`.
    Consulta(ChaveAcao),
    /// `GET` de um recurso público; o recurso já vem reconhecido.
    Conteudo(Recurso),
    /// `POST /portal-sessions`.
    SessaoCriar,
    /// `GET /portal-sessions/{token_hash}`.
    SessaoLer(String),
    /// `DELETE /portal-sessions/{token_hash}`.
    SessaoRevogar(String),
    /// `GET /portal-persons/{id}/sessions`.
    SessoesListar(i64),
    /// `DELETE /portal-persons/{id}/sessions`.
    SessoesRevogarTodas(i64),
    /// `DELETE /portal-persons/{id}/sessions/{session_id}`.
    SessaoRevogarDaPessoa {
        /// Conta dona das sessões.
        conta: i64,
        /// Sessão alvo da revogação.
        sessao: i64,
    },
    /// Gateway do portal (`G2`/`G4`/`G5`); o recurso já vem reconhecido.
    Portal(RecursoPortal),
}

/// Uma linha do catálogo: método e o reconhecedor da variante.
struct Entrada {
    metodo: &'static str,
    reconhecer: fn(&str) -> Option<Rota>,
}

/// Catálogo das rotas de ação e de consulta, na ordem em que são tentadas.
///
/// As rotas de leitura não entram aqui: elas devolvem o recurso tipado e são resolvidas antes, em
/// [`Rota::reconhecer`].
const CATALOGO: &[Entrada] = &[
    Entrada {
        metodo: "POST",
        reconhecer: Rota::conta,
    },
    Entrada {
        metodo: "POST",
        reconhecer: Rota::moderacao,
    },
    Entrada {
        metodo: "POST",
        reconhecer: Rota::carteira,
    },
    Entrada {
        metodo: "POST",
        reconhecer: Rota::kick,
    },
    Entrada {
        metodo: "POST",
        reconhecer: Rota::broadcast,
    },
    Entrada {
        metodo: "PUT",
        reconhecer: Rota::canal,
    },
    Entrada {
        metodo: "PUT",
        reconhecer: Rota::imposto,
    },
    Entrada {
        metodo: "PUT",
        reconhecer: Rota::preco,
    },
    Entrada {
        metodo: "POST",
        reconhecer: Rota::custodia,
    },
    Entrada {
        metodo: "POST",
        reconhecer: Rota::entrega,
    },
    Entrada {
        metodo: "POST",
        reconhecer: Rota::devolucao,
    },
    Entrada {
        metodo: "POST",
        reconhecer: Rota::cancelamento,
    },
    Entrada {
        metodo: "GET",
        reconhecer: Rota::consulta,
    },
    Entrada {
        metodo: "POST",
        reconhecer: Rota::sessao_criar,
    },
    Entrada {
        metodo: "GET",
        reconhecer: Rota::sessao_ler,
    },
    Entrada {
        metodo: "DELETE",
        reconhecer: Rota::sessao_revogar,
    },
    Entrada {
        metodo: "GET",
        reconhecer: Rota::sessoes_listar,
    },
    Entrada {
        metodo: "DELETE",
        reconhecer: Rota::sessoes_revogar_todas,
    },
    Entrada {
        metodo: "DELETE",
        reconhecer: Rota::sessao_revogar_da_pessoa,
    },
];

impl Rota {
    fn conta(caminho: &str) -> Option<Self> {
        conta::eh_conta(caminho).then_some(Self::Conta)
    }

    fn moderacao(caminho: &str) -> Option<Self> {
        moderacao::caminho_moderacao(caminho).map(Self::Moderacao)
    }

    fn carteira(caminho: &str) -> Option<Self> {
        carteira::caminho_carteira(caminho).map(Self::Carteira)
    }

    fn kick(caminho: &str) -> Option<Self> {
        controle::caminho_kick(caminho).map(Self::Kick)
    }

    fn broadcast(caminho: &str) -> Option<Self> {
        controle::eh_broadcast(caminho).then_some(Self::Broadcast)
    }

    fn canal(caminho: &str) -> Option<Self> {
        canal::caminho_canal(caminho).map(Self::Canal)
    }

    fn imposto(caminho: &str) -> Option<Self> {
        economia::caminho_imposto(caminho).map(Self::Imposto)
    }

    fn preco(caminho: &str) -> Option<Self> {
        economia::caminho_preco(caminho).map(|(item, npc)| Self::Preco { item, npc })
    }

    fn custodia(caminho: &str) -> Option<Self> {
        mercado::caminho_custodia(caminho).map(Self::Custodia)
    }

    fn entrega(caminho: &str) -> Option<Self> {
        match mercado::caminho_escrow(caminho)? {
            (id, mercado::RotaEscrow::Entregar) => Some(Self::Entrega(id)),
            _ => None,
        }
    }

    fn devolucao(caminho: &str) -> Option<Self> {
        match mercado::caminho_escrow(caminho)? {
            (id, mercado::RotaEscrow::Devolver) => Some(Self::Devolucao(id)),
            _ => None,
        }
    }

    fn cancelamento(caminho: &str) -> Option<Self> {
        match mercado::caminho_escrow(caminho)? {
            (id, mercado::RotaEscrow::Cancelar) => Some(Self::Cancelamento(id)),
            _ => None,
        }
    }

    fn consulta(caminho: &str) -> Option<Self> {
        let chave = caminho.strip_prefix("/actions/")?;
        ChaveAcao::do_caminho(chave).map(Self::Consulta)
    }

    fn sessao_criar(caminho: &str) -> Option<Self> {
        pessoa::eh_colecao(caminho).then_some(Self::SessaoCriar)
    }

    fn sessao_ler(caminho: &str) -> Option<Self> {
        pessoa::caminho_hash(caminho).map(Self::SessaoLer)
    }

    fn sessao_revogar(caminho: &str) -> Option<Self> {
        pessoa::caminho_hash(caminho).map(Self::SessaoRevogar)
    }

    fn sessoes_listar(caminho: &str) -> Option<Self> {
        pessoa::caminho_lista(caminho).map(Self::SessoesListar)
    }

    fn sessoes_revogar_todas(caminho: &str) -> Option<Self> {
        pessoa::caminho_lista(caminho).map(Self::SessoesRevogarTodas)
    }

    fn sessao_revogar_da_pessoa(caminho: &str) -> Option<Self> {
        pessoa::caminho_sessao_da_pessoa(caminho)
            .map(|(conta, sessao)| Self::SessaoRevogarDaPessoa { conta, sessao })
    }

    /// Reconhece o caminho (com ou sem consulta) para o método.
    pub(super) fn reconhecer(metodo: &str, caminho: &str) -> Option<Self> {
        let (sem_consulta, _) = dividir(caminho);
        if let Some(recurso) = RecursoPortal::reconhecer(metodo, sem_consulta) {
            return Some(Self::Portal(recurso));
        }
        if metodo == "GET" {
            if let Some(recurso) = Recurso::reconhecer(sem_consulta) {
                return Some(Self::Conteudo(recurso));
            }
        }
        CATALOGO
            .iter()
            .filter(|entrada| entrada.metodo == metodo)
            .find_map(|entrada| (entrada.reconhecer)(sem_consulta))
    }

    /// Ação registrada no log estruturado.
    pub(super) fn acao(&self) -> &'static str {
        match self {
            Self::Conta => "admin.account.create",
            Self::Moderacao(_) => "admin.account.moderate",
            Self::Carteira(_) => "admin.wallet.adjust",
            Self::Kick(_) => "admin.session.kick",
            Self::Broadcast => "admin.broadcast",
            Self::Canal(_) => "admin.channel.update",
            Self::Imposto(_) => "admin.city.tax",
            Self::Preco { .. } => "admin.item.price",
            Self::Custodia(_) => "admin.escrow.hold",
            Self::Entrega(_) => "admin.escrow.deliver",
            Self::Devolucao(_) => "admin.escrow.return",
            Self::Cancelamento(_) => "admin.escrow.cancel",
            Self::Consulta(_) => "admin.action.read",
            Self::Conteudo(recurso) => recurso.acao(),
            Self::SessaoCriar => "admin.session.create",
            Self::SessaoLer(_) => "admin.session.read",
            Self::SessaoRevogar(_) => "admin.session.revoke",
            Self::SessoesListar(_) => "admin.session.list",
            Self::SessoesRevogarTodas(_) => "admin.session.revoke_all",
            Self::SessaoRevogarDaPessoa { .. } => "admin.session.revoke_one",
            Self::Portal(recurso) => recurso.acao(),
        }
    }

    /// Rota-modelo do log: sem valor de caminho, para o evento não carregar dado de jogador.
    pub(super) fn modelo(&self) -> &'static str {
        match self {
            Self::Conta => "/accounts",
            Self::Moderacao(_) => "/accounts/{id}/moderation",
            Self::Carteira(_) => "/accounts/{id}/wallet-adjustments",
            Self::Kick(_) => "/sessions/{id}/kick",
            Self::Broadcast => "/broadcasts",
            Self::Canal(_) => "/channels/{group_id}/{channel}",
            Self::Imposto(_) => "/cities/{code}/tax",
            Self::Preco { .. } => "/items/{item_index}/prices/{npc_id}",
            Self::Custodia(_) => "/characters/{id}/escrow",
            Self::Entrega(_) => "/escrows/{id}/deliver",
            Self::Devolucao(_) => "/escrows/{id}/return",
            Self::Cancelamento(_) => "/escrows/{id}/cancel",
            Self::Consulta(_) => "/actions/{key}",
            Self::Conteudo(recurso) => recurso.modelo(),
            Self::SessaoCriar => "/portal-sessions",
            Self::SessaoLer(_) => "/portal-sessions/{token_hash}",
            Self::SessaoRevogar(_) => "/portal-sessions/{token_hash}",
            Self::SessoesListar(_) => "/portal-persons/{id}/sessions",
            Self::SessoesRevogarTodas(_) => "/portal-persons/{id}/sessions",
            Self::SessaoRevogarDaPessoa { .. } => "/portal-persons/{id}/sessions/{session_id}",
            Self::Portal(recurso) => recurso.modelo(),
        }
    }

    /// Papel mínimo da rota: moderação, kick e broadcast são de `Moderator`.
    pub(super) fn papel(&self) -> Papel {
        match self {
            Self::Moderacao(_) | Self::Kick(_) | Self::Broadcast => Papel::Moderator,
            _ => Papel::Admin,
        }
    }
}

#[cfg(test)]
mod testes;

/// Diz se o método e o caminho pertencem ao catálogo do contrato C4.
#[must_use]
pub fn rota_conhecida(metodo: &str, caminho: &str) -> bool {
    Rota::reconhecer(metodo, caminho).is_some()
}
