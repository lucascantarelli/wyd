//! SQL das rotas públicas de leitura (`G1`).
//!
//! Tudo aqui é `SELECT`, sem transação e sem idempotência: leitura pública não grava, não audita e
//! não reserva chave. A consulta roda no pool do `wyd_admin`, com prazo de [`prazo`] e o envelope de
//! erro de [`crate::acoes::conteudo::ErroConteudo`].
//!
//! A organização é por assunto: [`noticia`], [`guia`], [`painel`] (contagem, ranking e launcher),
//! [`catalogo`] (ficha de item e atlas), [`busca`] e [`armaria`] (ficha pública do personagem). Todo
//! `SELECT` é literal — nenhuma consulta nasce de concatenação de entrada —, toda data sai em RFC
//! 3339 pelo banco e todo `bigint` sai como texto, que é a forma que o portal já consumia.
//!
//! O `wyd_admin` lê `portal` e `content` com o `SELECT` de `0039` e continua sem escrita em `portal`.

/// Expressão SQL que devolve um `TIMESTAMPTZ` como RFC 3339 em UTC.
///
/// O banco é o relógio de referência das leituras: `_at` e `measured_at` saem daqui, nunca do
/// processo, e o portal recebe o mesmo formato em toda rota.
macro_rules! dados_utc {
    ($coluna:expr) => {
        concat!(
            "to_char(",
            $coluna,
            " AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')"
        )
    };
}

/// Nomes dos símbolos de efeito, na ordem de `effect_names`; sem linha no catálogo, o slug fica.
macro_rules! rotulos_efeito {
    ($alias:ident) => {
        concat!(
            "(SELECT array_agg(coalesce(f.name, u.slug) ORDER BY u.ord) \
               FROM unnest(",
            stringify!($alias),
            ".effect_names) WITH ORDINALITY AS u(slug, ord) \
               LEFT JOIN content.item_effect f ON f.slug = u.slug)"
        )
    };
}

mod armaria;
mod busca;
mod catalogo;
mod guia;
mod noticia;
mod painel;
mod prazo;

pub(crate) use prazo::{de_json, no_prazo};
