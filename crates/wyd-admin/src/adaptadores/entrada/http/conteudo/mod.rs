//! Rotas públicas de leitura (`G1`): `/stats`, `/news`, `/guides`, `/ranking`, `/launcher`,
//! `/items/{item_index}`, `/maps`, `/search` e `/characters/{id}/armory`.
//!
//! O módulo reconhece o caminho **sem** a consulta (é o que dá ao log a ação e a rota-modelo, antes da
//! autenticação), lê os parâmetros do contrato e devolve `200 {"data": …}`. Nenhuma rota grava,
//! audita ou exige `Idempotency-Key`; o envelope de erro e o prazo são os do gateway.

use serde::Serialize;

use self::dto::detalhe::Busca;
use super::resposta::{erro_contrato, erro_json, Resposta};
use crate::dominio::conteudo::busca::{padrao_like, termo};
use crate::dominio::conteudo::consulta::{categoria, limite, BUSCA_MIN};
use crate::dominio::conteudo::erro::ErroConteudo;
use crate::dominio::conteudo::recurso::Recurso;

pub(crate) mod dto;
use crate::adaptadores::entrada::http::requisicao::dividir;
use crate::aplicacao::porta::leitura::Leitura;

/// Atende um recurso já autenticado.
pub(super) async fn tratar(
    recurso: &Recurso,
    caminho: &str,
    trace: &str,
    leitura: &dyn Leitura,
) -> Resposta {
    let (_, consulta) = dividir(caminho);
    match recurso {
        Recurso::Estatisticas => responder(leitura.estatisticas().await, trace),
        Recurso::Noticias => match limite(consulta) {
            Ok(quantidade) => responder(leitura.noticias(quantidade).await, trace),
            Err(erro) => erro_contrato(&erro, trace),
        },
        Recurso::Noticia(slug) => responder(leitura.noticia(slug).await, trace),
        Recurso::Ranking => match limite(consulta) {
            Ok(quantidade) => responder(leitura.ranking(quantidade).await, trace),
            Err(erro) => erro_contrato(&erro, trace),
        },
        Recurso::Lancamento => responder(leitura.lancamento().await, trace),
        Recurso::Guias => match categoria(consulta) {
            Ok(filtro) => responder(leitura.guias(filtro.as_deref()).await, trace),
            Err(erro) => erro_contrato(&erro, trace),
        },
        Recurso::Guia(slug) => responder(leitura.guia(slug).await, trace),
        Recurso::Item(indice) => responder(leitura.ficha_item(*indice).await, trace),
        Recurso::Mapas => responder(leitura.mapas().await, trace),
        Recurso::Busca => {
            let termo = termo(consulta);
            if termo.trim().chars().count() < BUSCA_MIN {
                return responder(Ok(busca_vazia()), trace);
            }
            responder(leitura.busca(&padrao_like(&termo)).await, trace)
        }
        Recurso::FichaPersonagem(id) => responder(leitura.ficha_personagem(id).await, trace),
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
