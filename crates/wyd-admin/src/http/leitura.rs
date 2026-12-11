//! Rotas `GET /leitura/…` do gateway (`G1`).
//!
//! O caminho é reconhecido antes da autenticação (é o que dá ação e rota-modelo ao log); o
//! tratamento usa o mesmo `Bearer` de serviço e o mesmo `X-Trace-Id` das rotas de ação. Nenhuma
//! rota de leitura grava, audita ou exige `Idempotency-Key`.

use crate::banco::Banco;
use crate::http::{erro_json, Resposta};
use crate::leitura::{
    categoria, limite, termo_busca, Busca, ErroLeitura, RotaLeitura, BUSCA_MIN,
};

/// Reconhece o caminho **com** a consulta e devolve a rota de leitura.
pub(super) fn reconhecer(caminho: &str) -> Option<RotaLeitura> {
    let (sem_consulta, _) = dividir(caminho);
    RotaLeitura::reconhecer(sem_consulta)
}

/// Atende uma rota de leitura já autenticada.
pub(super) async fn tratar(caminho: &str, trace: &str, banco: &Banco) -> Resposta {
    let (sem_consulta, consulta) = dividir(caminho);
    let Some(rota) = RotaLeitura::reconhecer(sem_consulta) else {
        return erro_json(404, "ADM_NOT_FOUND", trace);
    };
    let dado = consultar(&rota, consulta, banco).await;
    match dado {
        Ok(valor) => Resposta::nova(200, serde_json::json!({ "data": valor }).to_string()),
        Err(erro) => erro_json(erro.status(), erro.codigo(), trace),
    }
}

async fn consultar(
    rota: &RotaLeitura,
    consulta: &str,
    banco: &Banco,
) -> Result<serde_json::Value, ErroLeitura> {
    match rota {
        RotaLeitura::Home => banco.leitura_home().await.map(para_json),
        RotaLeitura::Noticias => {
            let pedido = limite(consulta)?;
            banco.leitura_noticias(pedido).await.map(para_json)
        }
        RotaLeitura::Noticia(slug) => banco.leitura_noticia(slug).await.map(para_json),
        RotaLeitura::Ranking => {
            let pedido = limite(consulta)?;
            banco.leitura_ranking(pedido).await.map(para_json)
        }
        RotaLeitura::Launcher => banco.leitura_launcher().await.map(para_json),
        RotaLeitura::Guias => {
            let filtro = categoria(consulta)?;
            banco.leitura_guias(filtro.as_deref()).await.map(para_json)
        }
        RotaLeitura::Guia(slug) => banco.leitura_guia(slug).await.map(para_json),
        RotaLeitura::Item(indice) => banco.leitura_item(*indice).await.map(para_json),
        RotaLeitura::Atlas => banco.leitura_atlas().await.map(para_json),
        RotaLeitura::Busca(_) => {
            let termo = termo_busca(consulta);
            if termo.trim().chars().count() < BUSCA_MIN {
                return Ok(para_json(Busca {
                    items: Vec::new(),
                    guides: Vec::new(),
                    maps: Vec::new(),
                }));
            }
            banco.leitura_busca(&termo).await.map(para_json)
        }
        RotaLeitura::Armaria(id) => banco.leitura_armaria(id).await.map(para_json),
    }
}

fn para_json<T: serde::Serialize>(valor: T) -> serde_json::Value {
    serde_json::to_value(valor).unwrap_or(serde_json::Value::Null)
}

/// Separa caminho e consulta (`?…`) da primeira linha.
fn dividir(caminho: &str) -> (&str, &str) {
    match caminho.split_once('?') {
        Some((sem_consulta, consulta)) => (sem_consulta, consulta),
        None => (caminho, ""),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn reconhece_com_consulta() {
        assert_eq!(reconhecer("/leitura/noticias?limit=5"), Some(RotaLeitura::Noticias));
        assert_eq!(reconhecer("/leitura/busca?q=x"), Some(RotaLeitura::Busca(String::new())));
    }

    #[test]
    fn divisao_separa_caminho_e_consulta() {
        assert_eq!(dividir("/leitura/home"), ("/leitura/home", ""));
        assert_eq!(dividir("/leitura/home?a=1"), ("/leitura/home", "a=1"));
    }
}
