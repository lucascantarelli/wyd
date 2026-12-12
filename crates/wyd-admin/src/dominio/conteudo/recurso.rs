//! Recurso público reconhecido pela rota de leitura (`G1`) e a rota-modelo.
//!
//! Regra pura: reconhece o caminho **sem** a consulta e devolve o nome da rota
//! para o log, antes da autenticação.

#[derive(Debug, Clone, PartialEq, Eq)]
/// Recurso público reconhecido pela rota de leitura.
pub enum Recurso {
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
    pub fn reconhecer(caminho: &str) -> Option<Self> {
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
    pub fn acao(&self) -> &'static str {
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
    pub fn modelo(&self) -> &'static str {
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

/// `slug` de notícia e de guia: minúscula, dígito e `-`, até 120 caracteres.
pub fn slug_valido(slug: &str) -> bool {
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
pub fn id_valido(id: &str) -> bool {
    !id.is_empty() && id.len() <= 19 && id.bytes().all(|byte| byte.is_ascii_digit())
}
