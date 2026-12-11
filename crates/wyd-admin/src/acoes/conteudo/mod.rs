//! Conteúdo público do portal servido pelo gateway (`G1`).
//!
//! O `wyd-admin` é o único caminho de leitura do portal: notícia, guia, catálogo, atlas, busca,
//! ranking e ficha pública vêm de rotas `GET` daqui, e o BFF não abre mais pool para `content` nem
//! para as views de `portal`. As rotas, o envelope e o prazo estão em
//! `planejamento-0.1.0/wyd-portal/docs/proposta-gateway-central.md` §4 — esta camada é a forma pura:
//! DTOs ([`dto`]), faixa e formato dos parâmetros ([`consulta`]) e o erro no envelope C4 ([`erro`]).
//!
//! O SQL fica em [`crate::banco::conteudo`] e o reconhecimento do caminho em
//! [`crate::http::conteudo`], como as demais rotas do crate. Nada aqui grava, audita ou exige
//! `Idempotency-Key`.

pub mod consulta;
pub mod dto;
pub mod erro;

pub use consulta::{categoria, limite, padrao_like, termo, BUSCA_LIMITE, BUSCA_MIN};
pub use dto::{
    Busca, BuscaGuia, BuscaItem, BuscaMapa, Equipamento, Estatisticas, FichaItem, FichaPersonagem,
    Guia, GuiaResumo, Lancamento, Mapa, Noticia, NoticiaResumo, PersonagemPublico, Ranking,
    SkillPublica, Teleporte,
};
pub use erro::ErroConteudo;
