//! Rotas públicas de leitura (`G1`): `/stats`, `/news`, `/guides`, `/ranking`, `/launcher`,
//! `/items/{item_index}`, `/maps`, `/search` e `/characters/{id}/armory`.
//!
//! O módulo reconhece o caminho **sem** a consulta (é o que dá ao log a ação e a rota-modelo, antes da
//! autenticação), lê os parâmetros do contrato e devolve `200 {"data": …}`. Nenhuma rota grava,
//! audita ou exige `Idempotency-Key`; o envelope de erro e o prazo são os do gateway.

use serde::Serialize;

use super::{erro_contrato, erro_json, Resposta};
use crate::acoes::conteudo::{
    categoria, limite, padrao_like, termo, Busca, ErroConteudo, BUSCA_MIN,
};
use crate::banco::Banco;
use crate::parametros::dividir;

/// Recurso público reconhecido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Recurso {
    /// `GET /stats`.
    Estatisticas,
    /// `GET /news`.
    Noticias,
    /// `GET /news/{slug}`.
    Noticia(String),
    /// `GET /ranking`.
    Ranking,
    /// `GET /launcher`.
    Lancamento,
    /// `GET /guides`.
    Guias,
    /// `GET /guides/{slug}`.
    Guia(String),
    /// `GET /items/{item_index}`.
    Item(i32),
    /// `GET /maps`.
    Mapas,
    /// `GET /search`.
    Busca,
    /// `GET /characters/{id}/armory`.
    FichaPersonagem(String),
}

impl Recurso {
    /// Reconhece o caminho **sem** a consulta.
    pub(super) fn reconhecer(caminho: &str) -> Option<Self> {
        let resto = caminho.strip_prefix('/')?;
        let (primeiro, resto) = match resto.split_once('/') {
            Some((primeiro, resto)) => (primeiro, Some(resto)),
            None => (resto, None),
        };
        match (primeiro, resto) {
            ("stats", None) => Some(Self::Estatisticas),
            ("news", None) => Some(Self::Noticias),
            ("news", Some(slug)) => slug_valido(slug).then(|| Self::Noticia(slug.to_string())),
            ("ranking", None) => Some(Self::Ranking),
            ("launcher", None) => Some(Self::Lancamento),
            ("guides", None) => Some(Self::Guias),
            ("guides", Some(slug)) => slug_valido(slug).then(|| Self::Guia(slug.to_string())),
            ("items", Some(indice)) => indice
                .parse::<i32>()
                .ok()
                .filter(|indice| (0..=32767).contains(indice))
                .map(Self::Item),
            ("maps", None) => Some(Self::Mapas),
            ("search", None) => Some(Self::Busca),
            ("characters", Some(resto)) => resto
                .strip_suffix("/armory")
                .filter(|id| id_valido(id))
                .map(|id| Self::FichaPersonagem(id.to_string())),
            _ => None,
        }
    }

    /// Ação registrada no log estruturado.
    pub(super) fn acao(&self) -> &'static str {
        match self {
            Self::Estatisticas => "admin.stats.read",
            Self::Noticias | Self::Noticia(_) => "admin.news.read",
            Self::Ranking => "admin.ranking.read",
            Self::Lancamento => "admin.launcher.read",
            Self::Guias | Self::Guia(_) => "admin.guide.read",
            Self::Item(_) => "admin.item.read",
            Self::Mapas => "admin.map.read",
            Self::Busca => "admin.search.read",
            Self::FichaPersonagem(_) => "admin.armory.read",
        }
    }

    /// Rota-modelo do log: sem valor de caminho, para o evento não carregar dado de jogador.
    pub(super) fn modelo(&self) -> &'static str {
        match self {
            Self::Estatisticas => "/stats",
            Self::Noticias => "/news",
            Self::Noticia(_) => "/news/{slug}",
            Self::Ranking => "/ranking",
            Self::Lancamento => "/launcher",
            Self::Guias => "/guides",
            Self::Guia(_) => "/guides/{slug}",
            Self::Item(_) => "/items/{item_index}",
            Self::Mapas => "/maps",
            Self::Busca => "/search",
            Self::FichaPersonagem(_) => "/characters/{id}/armory",
        }
    }
}

/// Atende um recurso já autenticado.
pub(super) async fn tratar(
    recurso: &Recurso,
    caminho: &str,
    trace: &str,
    banco: &Banco,
) -> Resposta {
    let (_, consulta) = dividir(caminho);
    match recurso {
        Recurso::Estatisticas => responder(banco.estatisticas().await, trace),
        Recurso::Noticias => match limite(consulta) {
            Ok(quantidade) => responder(banco.noticias(quantidade).await, trace),
            Err(erro) => erro_contrato(&erro, trace),
        },
        Recurso::Noticia(slug) => responder(banco.noticia(slug).await, trace),
        Recurso::Ranking => match limite(consulta) {
            Ok(quantidade) => responder(banco.ranking(quantidade).await, trace),
            Err(erro) => erro_contrato(&erro, trace),
        },
        Recurso::Lancamento => responder(banco.lancamento().await, trace),
        Recurso::Guias => match categoria(consulta) {
            Ok(filtro) => responder(banco.guias(filtro.as_deref()).await, trace),
            Err(erro) => erro_contrato(&erro, trace),
        },
        Recurso::Guia(slug) => responder(banco.guia(slug).await, trace),
        Recurso::Item(indice) => responder(banco.ficha_item(*indice).await, trace),
        Recurso::Mapas => responder(banco.mapas().await, trace),
        Recurso::Busca => {
            let termo = termo(consulta);
            if termo.trim().chars().count() < BUSCA_MIN {
                return responder(Ok(busca_vazia()), trace);
            }
            responder(banco.busca(&padrao_like(&termo)).await, trace)
        }
        Recurso::FichaPersonagem(id) => responder(banco.ficha_personagem(id).await, trace),
    }
}

/// Busca sem termo útil: lista vazia, não erro.
fn busca_vazia() -> Busca {
    Busca {
        items: Vec::new(),
        guides: Vec::new(),
        maps: Vec::new(),
    }
}

/// Envelope único das leituras: `{"data": …}`.
#[derive(Serialize)]
struct Dados<T> {
    data: T,
}

fn responder<T: Serialize>(dados: Result<T, ErroConteudo>, trace: &str) -> Resposta {
    match dados {
        Ok(dados) => match serde_json::to_string(&Dados { data: dados }) {
            Ok(corpo) => Resposta::nova(200, corpo),
            Err(_) => erro_json(500, "ADM_INTERNAL", trace),
        },
        Err(erro) => erro_contrato(&erro, trace),
    }
}

/// `slug` de notícia e de guia: minúscula, dígito e `-`, até 120 caracteres.
fn slug_valido(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 120
        && slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && !slug.starts_with('-')
        && !slug.ends_with('-')
        && !slug.contains("--")
}

/// Identificador de personagem no caminho: dígitos, até 19.
fn id_valido(id: &str) -> bool {
    !id.is_empty() && id.len() <= 19 && id.bytes().all(|byte| byte.is_ascii_digit())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn reconhece_os_recursos_do_contrato() {
        let casos = [
            ("/stats", Recurso::Estatisticas),
            ("/news", Recurso::Noticias),
            ("/news/aviso-1", Recurso::Noticia("aviso-1".into())),
            ("/ranking", Recurso::Ranking),
            ("/launcher", Recurso::Lancamento),
            ("/guides", Recurso::Guias),
            ("/guides/guia-1", Recurso::Guia("guia-1".into())),
            ("/items/9001", Recurso::Item(9001)),
            ("/maps", Recurso::Mapas),
            ("/search", Recurso::Busca),
            ("/characters/7/armory", Recurso::FichaPersonagem("7".into())),
        ];
        for (caminho, esperado) in casos {
            assert_eq!(Recurso::reconhecer(caminho), Some(esperado), "{caminho}");
        }
    }

    #[test]
    fn recusa_caminho_fora_do_contrato() {
        for caminho in [
            "/",
            "/news/",
            "/news/Aviso",
            "/news/aviso--1",
            "/items/abc",
            "/items/40000",
            "/characters/7",
            "/characters/7/armory/x",
            "/accounts",
            "/leitura/home",
        ] {
            assert_eq!(Recurso::reconhecer(caminho), None, "{caminho}");
        }
    }

    #[test]
    fn acao_e_modelo_do_log_nao_carregam_valor_de_caminho() {
        let casos = [
            ("/stats", "admin.stats.read", "/stats"),
            ("/news?limit=5", "admin.news.read", "/news"),
            ("/news/aviso-1", "admin.news.read", "/news/{slug}"),
            ("/ranking", "admin.ranking.read", "/ranking"),
            ("/launcher", "admin.launcher.read", "/launcher"),
            ("/guides", "admin.guide.read", "/guides"),
            ("/guides/guia-1", "admin.guide.read", "/guides/{slug}"),
            ("/items/9001", "admin.item.read", "/items/{item_index}"),
            ("/maps", "admin.map.read", "/maps"),
            ("/search?q=espada", "admin.search.read", "/search"),
            (
                "/characters/7/armory",
                "admin.armory.read",
                "/characters/{id}/armory",
            ),
        ];
        for (caminho, acao, modelo) in casos {
            let (sem_consulta, _) = dividir(caminho);
            let recurso = Recurso::reconhecer(sem_consulta).expect(caminho);
            assert_eq!(recurso.acao(), acao, "{caminho}");
            assert_eq!(recurso.modelo(), modelo, "{caminho}");
        }
    }

    #[test]
    fn busca_curta_nao_vai_ao_banco() {
        assert!(busca_vazia().items.is_empty());
        assert!(busca_vazia().guides.is_empty());
        assert!(busca_vazia().maps.is_empty());
    }
}
