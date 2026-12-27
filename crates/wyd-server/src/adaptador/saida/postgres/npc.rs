//! Fonte de NPCs de `content` via PostgreSQL (`wyd-db`).

use std::sync::Arc;

use wyd_db::adaptador::postgres::core_repository::{
    ConteudoNpcBanco, DefinicaoNpcBanco, ItemLojaBanco, TemplateNpcBanco,
};

use crate::adaptador::saida::postgres::sessao::SessaoPostgres;
use crate::dominio::comercio_npc::LinhaDeCatalogo;
use crate::dominio::npc::{ConteudoNpc, DefinicaoNpc, ErroNpc, LinhaDeLoja, TemplateNpcSha};
use crate::porta::npc::FonteDeNpcs;

/// Adaptador PostgreSQL de [`FonteDeNpcs`].
pub struct NpcsPostgres {
    banco: Arc<SessaoPostgres>,
}

impl NpcsPostgres {
    /// Monta a fonte sobre a sessão PostgreSQL do processo.
    #[must_use]
    pub fn nova(banco: Arc<SessaoPostgres>) -> Self {
        Self { banco }
    }
}

impl FonteDeNpcs for NpcsPostgres {
    fn npcs_do_mapa(&self, mapa: i16) -> Result<ConteudoNpc, ErroNpc> {
        let lido = self
            .banco
            .em_contexto(|| self.banco.core().npcs_do_mapa(mapa))
            .map_err(|erro| ErroNpc::Fonte(format!("{erro:?}")))?;
        Ok(conteudo_de(lido))
    }

    fn catalogo_de_loja(&self) -> Result<Vec<LinhaDeCatalogo>, ErroNpc> {
        let lidos = self
            .banco
            .em_contexto(|| self.banco.core().catalogo_de_loja())
            .map_err(|erro| ErroNpc::Fonte(format!("{erro:?}")))?;
        Ok(lidos
            .into_iter()
            .map(|linha| LinhaDeCatalogo {
                item_index: linha.item_index,
                base_price: linha.base_price,
                compra_override: linha.compra_override,
                venda_override: linha.venda_override,
                volatil: linha.volatil,
            })
            .collect())
    }
}

fn definicao_de(banco: DefinicaoNpcBanco) -> DefinicaoNpc {
    DefinicaoNpc {
        id: banco.id,
        template_name: banco.template_name,
        display_name: banco.display_name,
        enabled: banco.enabled,
        mapa: banco.map_id,
        pos_x: banco.pos_x,
        pos_y: banco.pos_y,
        route_type: banco.route_type,
        merchant: banco.merchant,
        generator_index: banco.generator_index,
    }
}

fn template_de(banco: TemplateNpcBanco) -> TemplateNpcSha {
    TemplateNpcSha {
        template_name: banco.template_name,
        sha256: banco.sha256,
    }
}

fn linha_de_loja(banco: ItemLojaBanco) -> LinhaDeLoja {
    LinhaDeLoja {
        npc_id: banco.npc_id,
        slot: banco.slot,
        item_index: banco.item_index,
        efeitos: banco.efeitos,
        quantity: banco.quantity,
    }
}

fn conteudo_de(lido: ConteudoNpcBanco) -> ConteudoNpc {
    ConteudoNpc {
        definicoes: lido.definicoes.into_iter().map(definicao_de).collect(),
        templates: lido.templates.into_iter().map(template_de).collect(),
        linhas_de_loja: lido.lojas.into_iter().map(linha_de_loja).collect(),
    }
}
