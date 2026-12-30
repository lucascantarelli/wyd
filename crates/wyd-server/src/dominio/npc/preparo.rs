//! Preparo dos NPCs de um mapa: manifesto, hashes, templates e IDs de cena.

use std::collections::HashMap;

use wyd_core::modelo::posicao::Ponto;

use super::super::encodacao::codificar_cp1252;
use super::loja::{self, LinhaDeLoja};
use super::manifesto::Manifesto;
use super::template::TemplateNpc;
use super::{ConteudoNpc, ErroNpc, NpcPronto, CHAOS_RATE_NEUTRO, LADO_DO_MAPA, MAX_MOB, MAX_USER};

/// Valida os templates do banco contra o manifesto embutido e prepara os NPCs do mapa.
///
/// Todos os templates de `conteudo.templates` são conferidos por SHA-256; as definições
/// habilitadas do mapa são ordenadas por `id` e recebem `mob_id` de `MAX_USER` até `MAX_MOB - 1`.
/// O nome precisa ser CP1252 e o `merchant` precisa caber em `u8`.
///
/// # Errors
///
/// Devolve [`ErroNpc`] para manifesto inválido, hash divergente, template ausente ou inválido,
/// posição fora de `0..=4095`, `merchant` fora de `0..=255`, nome fora do CP1252 e falta de ID de
/// cena.
pub fn preparar_do_mapa(conteudo: &ConteudoNpc, mapa: i16) -> Result<Vec<NpcPronto>, ErroNpc> {
    loja::validar_dialogos()?;
    super::super::quest::validar_dialogos()?;
    super::super::arch_npc::validar()?;
    let manifesto = Manifesto::embutido()?;
    let mut templates = HashMap::with_capacity(conteudo.templates.len());
    for template in &conteudo.templates {
        let blob = manifesto.verificar(&template.template_name, &template.sha256)?;
        let decodificado = TemplateNpc::decodificar(&template.template_name, blob)?;
        templates.insert(template.template_name.as_str(), decodificado);
    }
    let mut definicoes: Vec<_> = conteudo
        .definicoes
        .iter()
        .filter(|definicao| definicao.enabled && definicao.mapa == mapa)
        .collect();
    definicoes.sort_by_key(|definicao| definicao.id);
    let mut lojas_por_npc: HashMap<i32, Vec<&LinhaDeLoja>> = HashMap::new();
    for linha in &conteudo.linhas_de_loja {
        lojas_por_npc.entry(linha.npc_id).or_default().push(linha);
    }
    let mut npcs = Vec::with_capacity(definicoes.len());
    for (proximo, definicao) in (MAX_USER..).zip(definicoes) {
        let Some(template) = templates.get(definicao.template_name.as_str()) else {
            return Err(ErroNpc::TemplateAusente(definicao.template_name.clone()));
        };
        if proximo >= MAX_MOB {
            return Err(ErroNpc::SemEspacoDeCena);
        }
        let x = i32::from(definicao.pos_x);
        let y = i32::from(definicao.pos_y);
        if !(0..LADO_DO_MAPA).contains(&x) || !(0..LADO_DO_MAPA).contains(&y) {
            return Err(ErroNpc::PosicaoForaDoMapa {
                npc_id: definicao.id,
                x: definicao.pos_x,
                y: definicao.pos_y,
            });
        }
        let merchant =
            u8::try_from(definicao.merchant).map_err(|_| ErroNpc::MerchantForaDaFaixa {
                npc_id: definicao.id,
                merchant: definicao.merchant,
            })?;
        let display = definicao.display_name.trim();
        let nome = if display.is_empty() {
            definicao.template_name.clone()
        } else {
            display.to_string()
        };
        if codificar_cp1252(&nome).is_err() {
            return Err(ErroNpc::NomeInvalido {
                npc_id: definicao.id,
                nome,
            });
        }
        let linhas = lojas_por_npc
            .get(&definicao.id)
            .map_or(&[][..], Vec::as_slice);
        let itens_da_loja = loja::preparar_loja(definicao.id, linhas)?;
        let mob_id = proximo;
        let mut score = template.score;
        score.chaos_rate = CHAOS_RATE_NEUTRO;
        npcs.push(NpcPronto {
            mob_id,
            npc_id: definicao.id,
            nome,
            posicao: Ponto::novo(x, y),
            merchant,
            score,
            equip: template.equip,
            grade: template.grade,
            template_name: definicao.template_name.clone(),
            route_type: definicao.route_type,
            generator_index: definicao.generator_index,
            loja: itens_da_loja,
            exp_reward: template.exp,
            coin_reward: i64::from(template.coin),
            carry: template.carry,
        });
    }
    Ok(npcs)
}
