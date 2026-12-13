use super::super::{canal, carteira, conta, controle, economia, mercado, moderacao, pessoa};
use super::Rota;
use crate::dominio::idempotencia::chave::ChaveAcao;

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
}

pub(super) fn procurar(metodo: &str, caminho: &str) -> Option<Rota> {
    CATALOGO
        .iter()
        .filter(|entrada| entrada.metodo == metodo)
        .find_map(|entrada| (entrada.reconhecer)(caminho))
}
