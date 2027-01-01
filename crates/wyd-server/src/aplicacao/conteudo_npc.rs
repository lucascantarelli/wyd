//! Caso de uso de carga do conteúdo de NPCs de um mapa.
//!
//! Lê a fonte e delega ao domínio o manifesto, os hashes, os templates, os nomes e a alocação
//! dos IDs de cena.

use wyd_core::dominio::combate::CatalogoDeHabilidades;

use crate::dominio::comercio_npc::{CatalogoDeLoja, LinhaDeCatalogo};
use crate::dominio::npc::{preparar_do_mapa, ErroNpc, NpcPronto};
use crate::porta::npc::FonteDeNpcs;

/// Carrega as definições habilitadas do mapa e devolve os NPCs prontos.
///
/// # Errors
///
/// Devolve [`ErroNpc`] quando a fonte falha ou o preparo do domínio recusa o conteúdo.
pub fn carregar_mapa(mapa: i16, fonte: &dyn FonteDeNpcs) -> Result<Vec<NpcPronto>, ErroNpc> {
    let conteudo = fonte.npcs_do_mapa(mapa)?;
    preparar_do_mapa(&conteudo, mapa)
}

/// Carrega NPCs e catálogo de loja do mapa; o catálogo é fail-closed.
///
/// # Errors
///
/// Devolve [`ErroNpc`] quando a fonte falha, o preparo de NPCs recusa o
/// conteúdo ou o catálogo tem linha inválida.
pub fn carregar_mapa_com_loja(
    mapa: i16,
    fonte: &dyn FonteDeNpcs,
) -> Result<(Vec<NpcPronto>, CatalogoDeLoja), ErroNpc> {
    let npcs = carregar_mapa(mapa, fonte)?;
    let linhas = fonte.catalogo_de_loja()?;
    let catalogo = CatalogoDeLoja::de_linhas(&linhas)?;
    Ok((npcs, catalogo))
}

/// Converte linhas cruas da fonte para o catálogo validado.
///
/// # Errors
///
/// Devolve [`ErroNpc::CatalogoInvalido`] para linha fora das faixas.
pub fn preparar_catalogo(linhas: &[LinhaDeCatalogo]) -> Result<CatalogoDeLoja, ErroNpc> {
    CatalogoDeLoja::de_linhas(linhas)
}

/// Carrega o catálogo de habilidades de golpe; índice fora de `0..=247` ou
/// duplicado é recusado no boot.
///
/// # Errors
///
/// Devolve [`ErroNpc`] quando a fonte falha ou o catálogo é inválido.
pub fn carregar_habilidades(fonte: &dyn FonteDeNpcs) -> Result<CatalogoDeHabilidades, ErroNpc> {
    let linhas = fonte.catalogo_de_habilidades()?;
    CatalogoDeHabilidades::de_habilidades(&linhas)
        .map_err(|erro| ErroNpc::HabilidadesInvalidas(format!("{erro:?}")))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::dominio::npc::{ConteudoNpc, DefinicaoNpc, LinhaDeLoja, TemplateNpcSha};

    const SHA_ACESSORIOS: &str = "547e63ee928daf84126df48abb6d86cfe986ff6db6a03d1b481594e3feb749f7";

    struct FonteFalsa(Result<ConteudoNpc, ErroNpc>);

    impl FonteDeNpcs for FonteFalsa {
        fn npcs_do_mapa(&self, _mapa: i16) -> Result<ConteudoNpc, ErroNpc> {
            self.0.clone()
        }
    }

    struct FonteComCatalogo(Result<ConteudoNpc, ErroNpc>, Vec<LinhaDeCatalogo>);

    impl FonteDeNpcs for FonteComCatalogo {
        fn npcs_do_mapa(&self, _mapa: i16) -> Result<ConteudoNpc, ErroNpc> {
            self.0.clone()
        }

        fn catalogo_de_loja(&self) -> Result<Vec<LinhaDeCatalogo>, ErroNpc> {
            Ok(self.1.clone())
        }
    }

    fn conteudo_com_nome(nome: &str) -> ConteudoNpc {
        ConteudoNpc {
            definicoes: vec![DefinicaoNpc {
                id: 3696,
                template_name: String::from("Acessorios"),
                display_name: nome.to_string(),
                enabled: true,
                mapa: 0,
                pos_x: 2095,
                pos_y: 2095,
                route_type: 0,
                merchant: 1,
                generator_index: None,
            }],
            templates: vec![TemplateNpcSha {
                template_name: String::from("Acessorios"),
                sha256: SHA_ACESSORIOS.to_string(),
            }],
            linhas_de_loja: vec![LinhaDeLoja {
                npc_id: 3696,
                slot: 0,
                item_index: 591,
                efeitos: [[0, 0], [0, 0], [0, 0]],
                quantity: 1,
            }],
        }
    }

    #[test]
    fn carga_devolve_npc_pronto_e_propaga_erro_de_fonte() {
        let npcs = carregar_mapa(0, &FonteFalsa(Ok(conteudo_com_nome("Acessorios"))))
            .expect("carrega mapa");
        assert_eq!(npcs.len(), 1);
        assert_eq!(npcs[0].npc_id, 3696);
        assert_eq!(npcs[0].mob_id, 1000);
        assert_eq!(npcs[0].nome, "Acessorios");
        assert_eq!(npcs[0].merchant, 1);
        assert_eq!(npcs[0].loja.len(), 1);
        assert_eq!(npcs[0].loja[0].item_index, 591);
        assert_eq!(npcs[0].loja[0].slot, 0);
        let erro = carregar_mapa(
            0,
            &FonteFalsa(Err(ErroNpc::Fonte(String::from("banco fora")))),
        )
        .expect_err("propaga erro da fonte");
        assert_eq!(erro, ErroNpc::Fonte(String::from("banco fora")));
    }

    #[test]
    fn carga_com_loja_prepara_catalogo_e_falha_em_linha_invalida() {
        let linhas = vec![LinhaDeCatalogo {
            item_index: 591,
            base_price: 125_000,
            compra_override: None,
            venda_override: None,
            volatil: false,
            grade: 0,
        }];
        let (npcs, catalogo) = carregar_mapa_com_loja(
            0,
            &FonteComCatalogo(Ok(conteudo_com_nome("Acessorios")), linhas.clone()),
        )
        .expect("carrega com loja");
        assert_eq!(npcs.len(), 1);
        assert_eq!(catalogo.total(), 1);
        assert_eq!(catalogo.preco_compra(591), Some(125_000));
        let vazio = carregar_mapa_com_loja(0, &FonteFalsa(Ok(conteudo_com_nome("Acessorios"))))
            .expect("catálogo vazio por padrão")
            .1;
        assert_eq!(vazio.total(), 0);
        let invalida = vec![LinhaDeCatalogo {
            item_index: 0,
            ..linhas[0].clone()
        }];
        let erro = carregar_mapa_com_loja(
            0,
            &FonteComCatalogo(Ok(conteudo_com_nome("Acessorios")), invalida),
        )
        .expect_err("catálogo inválido é fail-closed");
        assert!(matches!(
            erro,
            ErroNpc::CatalogoInvalido { item_index: 0, .. }
        ));
    }
}
