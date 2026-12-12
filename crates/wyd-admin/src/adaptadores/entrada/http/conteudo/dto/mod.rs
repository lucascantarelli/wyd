//! DTOs das rotas públicas de leitura (`G1`).
//!
//! O JSON é o contrato que o BFF do portal consome: nomes de campo em `snake_case` inglês, como as
//! rotas de ação, e datas em RFC 3339 (UTC) — texto, e não o tipo de data do banco. `bigint` sai como
//! texto para o JavaScript não perder precisão; o cliente converte quando precisa de número.
//!
//! Nenhum DTO carrega conta, e-mail, IP, sessão, hash ou ouro: a ficha pública do personagem exclui
//! o que não é público.

use serde::Serialize;

/// Contagem da home, medida pelo banco no instante da consulta.
#[derive(Debug, Clone, Serialize)]
pub struct Estatisticas {
    /// Personagens não apagados.
    pub characters: i32,
    /// Contas ativas.
    pub accounts: i32,
    /// Sessões de jogo vivas.
    pub online: i32,
    /// Instante da leitura, em RFC 3339 (UTC).
    pub measured_at: String,
}

/// Notícia na lista pública.
#[derive(Debug, Clone, Serialize)]
pub struct NoticiaResumo {
    /// Identificador, como texto (bigint no banco).
    pub id: String,
    /// Endereço estável da notícia.
    pub slug: String,
    /// Título.
    pub title: String,
    /// Resumo curto.
    pub summary: String,
    /// Publicação, em RFC 3339 (UTC).
    pub published_at: String,
    /// Fixada no topo da lista.
    pub pinned: bool,
}

/// Notícia completa.
#[derive(Debug, Clone, Serialize)]
pub struct Noticia {
    /// Endereço estável da notícia.
    pub slug: String,
    /// Título.
    pub title: String,
    /// Resumo curto.
    pub summary: String,
    /// Corpo em Markdown.
    pub body_md: String,
    /// Publicação, em RFC 3339 (UTC).
    pub published_at: String,
}

/// Linha do ranking público.
#[derive(Debug, Clone, Serialize)]
pub struct Ranking {
    /// Identificador do personagem, como texto.
    pub id: String,
    /// Nome do personagem.
    pub name: String,
    /// Classe do personagem.
    pub class: i32,
    /// Nível.
    pub level: i32,
    /// Experiência acumulada, como texto (bigint no banco).
    pub exp: String,
    /// Nome da guilda, quando houver.
    pub guild_name: Option<String>,
}

/// Release publicada do launcher.
#[derive(Debug, Clone, Serialize)]
pub struct Lancamento {
    /// Versão publicada.
    pub version: String,
    /// Canal (`stable` ou `beta`).
    pub channel: String,
    /// URL do manifesto assinado.
    pub manifest_url: String,
    /// Hash do manifesto.
    pub manifest_sha256: String,
    /// Notas em Markdown.
    pub notes_md: String,
    /// Publicação, em RFC 3339 (UTC).
    pub released_at: String,
}

/// Guia na lista pública.
#[derive(Debug, Clone, Serialize)]
pub struct GuiaResumo {
    /// Endereço estável do guia.
    pub slug: String,
    /// Categoria editorial.
    pub category: String,
    /// Título.
    pub title: String,
    /// Publicação, em RFC 3339 (UTC).
    pub published_at: String,
}

/// Guia completo.
#[derive(Debug, Clone, Serialize)]
pub struct Guia {
    /// Endereço estável do guia.
    pub slug: String,
    /// Categoria editorial.
    pub category: String,
    /// Título.
    pub title: String,
    /// Corpo em Markdown.
    pub body_md: String,
    /// Publicação, em RFC 3339 (UTC).
    pub published_at: String,
}

pub mod detalhe;
