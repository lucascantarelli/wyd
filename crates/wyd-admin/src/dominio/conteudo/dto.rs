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

/// Ficha de item do catálogo.
#[derive(Debug, Clone, Serialize)]
pub struct FichaItem {
    /// Índice do item no cliente.
    pub item_index: i32,
    /// Nome.
    pub name: String,
    /// Categoria, quando provada.
    pub kind_slug: Option<String>,
    /// Grau do item.
    pub grade: i32,
    /// Símbolos de efeito do catálogo.
    pub effect_names: Vec<String>,
    /// Nome de cada símbolo, na ordem de `effect_names`.
    pub effect_labels: Vec<String>,
    /// Nível exigido.
    pub req_level: i32,
    /// Força exigida.
    pub req_str: i32,
    /// Inteligência exigida.
    pub req_int: i32,
    /// Destreza exigida.
    pub req_dex: i32,
    /// Constituição exigida.
    pub req_con: i32,
    /// De onde os atributos vêm (`effect_names`, no catálogo atual).
    pub stat_source: String,
}

/// Mapa do catálogo, com as rotas de teleporte que saem dele.
#[derive(Debug, Clone, Serialize)]
pub struct Mapa {
    /// Identificador do mapa.
    pub map_id: i32,
    /// Nome do mapa.
    pub name: String,
    /// Região do mapa, quando houver.
    pub region_id: Option<String>,
    /// Rotas de saída.
    pub teleports: Vec<Teleporte>,
}

/// Rota de teleporte de um mapa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct Teleporte {
    /// Identificador da rota, como texto (bigint no banco).
    pub id: String,
    /// Mapa de destino.
    pub to_map_id: i32,
    /// Coluna de destino.
    pub to_x: i32,
    /// Linha de destino.
    pub to_y: i32,
}

/// Resultado da busca pública.
#[derive(Debug, Clone, Serialize)]
pub struct Busca {
    /// Itens que casam com o termo.
    pub items: Vec<BuscaItem>,
    /// Guias que casam com o termo.
    pub guides: Vec<BuscaGuia>,
    /// Mapas que casam com o termo.
    pub maps: Vec<BuscaMapa>,
}

/// Item encontrado na busca.
#[derive(Debug, Clone, Serialize)]
pub struct BuscaItem {
    /// Índice do item.
    pub item_index: i32,
    /// Nome.
    pub name: String,
}

/// Guia encontrado na busca.
#[derive(Debug, Clone, Serialize)]
pub struct BuscaGuia {
    /// Endereço estável do guia.
    pub slug: String,
    /// Título.
    pub title: String,
}

/// Mapa encontrado na busca.
#[derive(Debug, Clone, Serialize)]
pub struct BuscaMapa {
    /// Identificador do mapa.
    pub map_id: i32,
    /// Nome.
    pub name: String,
}

/// Ficha pública do personagem: cabeçalho, equipamento e skills.
#[derive(Debug, Clone, Serialize)]
pub struct FichaPersonagem {
    /// Cabeçalho do personagem.
    pub character: PersonagemPublico,
    /// Equipamento por slot.
    pub equipment: Vec<Equipamento>,
    /// Skills aprendidas.
    pub skills: Vec<SkillPublica>,
}

/// Cabeçalho público do personagem: sem conta, e-mail, IP, sessão ou ouro.
#[derive(Debug, Clone, Serialize)]
pub struct PersonagemPublico {
    /// Identificador do personagem, como texto.
    pub character_id: String,
    /// Nome.
    pub name: String,
    /// Classe.
    pub class: i32,
    /// Nível.
    pub level: i32,
    /// Faixa (`tier`).
    pub tier: String,
    /// Versão do conteúdo aplicada ao personagem.
    pub content_version: i32,
    /// Guilda, quando houver.
    pub guild_id: Option<String>,
    /// Nome da guilda, quando houver.
    pub guild_name: Option<String>,
    /// Papel do personagem na guilda, quando houver.
    pub guild_role: Option<String>,
}

/// Peça equipada, com o que o catálogo souber dela.
#[derive(Debug, Clone, Serialize)]
pub struct Equipamento {
    /// Slot do equipamento.
    pub slot: i32,
    /// Índice do item.
    pub item_index: i32,
    /// Quantidade.
    pub qty: i32,
    /// Refino.
    pub refine: i32,
    /// Marca de item ancião.
    pub ancient: bool,
    /// Efeito de gema gravado.
    pub gem_effect: i32,
    /// Valor de gema gravado.
    pub gem_value: i32,
    /// Bandeiras gravadas no item.
    pub flags: i32,
    /// Nome do catálogo, quando o item está nele.
    pub name: Option<String>,
    /// Categoria do catálogo.
    pub kind_slug: Option<String>,
    /// Grau do catálogo.
    pub grade: Option<i32>,
    /// Símbolos de efeito do catálogo.
    pub effect_names: Option<Vec<String>>,
    /// Nome de cada símbolo, na ordem de `effect_names`.
    pub effect_labels: Option<Vec<String>>,
    /// De onde os atributos vêm.
    pub stat_source: Option<String>,
}

/// Skill aprendida.
#[derive(Debug, Clone, Serialize)]
pub struct SkillPublica {
    /// Bloco de índice (`skill_index / 64`).
    pub category: i32,
    /// Índice da skill.
    pub skill_index: i32,
    /// Maestria.
    pub mastery: i32,
    /// Nome do catálogo, quando houver.
    pub name: Option<String>,
    /// Nome da linhagem, quando o catálogo a tem.
    pub lineage_name: Option<String>,
}

#[cfg(test)]
mod testes {
    use super::*;

    /// As chaves de cada DTO são o contrato que o portal lê: nenhuma entra ou sai sem mudar o
    /// contrato e o cliente juntos.
    fn chaves(valor: &impl Serialize) -> Vec<String> {
        let json = serde_json::to_value(valor).expect("DTO serializa");
        let mut chaves: Vec<String> = json
            .as_object()
            .expect("DTO é objeto")
            .keys()
            .cloned()
            .collect();
        chaves.sort();
        chaves
    }

    #[test]
    fn estatisticas_expoem_as_quatro_chaves() {
        let dto = Estatisticas {
            characters: 1,
            accounts: 2,
            online: 3,
            measured_at: "2026-12-11T00:00:00Z".into(),
        };
        assert_eq!(
            chaves(&dto),
            ["accounts", "characters", "measured_at", "online"]
        );
    }

    #[test]
    fn resumos_expoem_o_que_a_lista_mostra() {
        let noticia = NoticiaResumo {
            id: "1".into(),
            slug: "aviso".into(),
            title: "t".into(),
            summary: "s".into(),
            published_at: "2026-12-11T00:00:00Z".into(),
            pinned: false,
        };
        assert_eq!(
            chaves(&noticia),
            ["id", "pinned", "published_at", "slug", "summary", "title"]
        );

        let guia = GuiaResumo {
            slug: "guia".into(),
            category: "geral".into(),
            title: "t".into(),
            published_at: "2026-12-11T00:00:00Z".into(),
        };
        assert_eq!(chaves(&guia), ["category", "published_at", "slug", "title"]);
    }

    #[test]
    fn ficha_publica_nao_expoe_conta_nem_ouro() {
        let dto = FichaPersonagem {
            character: PersonagemPublico {
                character_id: "7".into(),
                name: "Heroi".into(),
                class: 1,
                level: 7,
                tier: "mortal".into(),
                content_version: 7,
                guild_id: None,
                guild_name: None,
                guild_role: None,
            },
            equipment: Vec::new(),
            skills: Vec::new(),
        };
        let chaves = chaves(&dto);
        assert_eq!(chaves, ["character", "equipment", "skills"]);
        let json = serde_json::to_value(&dto).expect("serializa");
        for proibida in ["account_id", "coin", "email", "session"] {
            assert!(
                json["character"].get(proibida).is_none(),
                "personagem público não expõe {proibida}"
            );
        }
    }

    #[test]
    fn mapa_tem_teleportes_tipados() {
        let dto = Mapa {
            map_id: 1,
            name: "Mapa".into(),
            region_id: None,
            teleports: vec![Teleporte {
                id: "3".into(),
                to_map_id: 2,
                to_x: 30,
                to_y: 40,
            }],
        };
        let json = serde_json::to_value(&dto).expect("serializa");
        assert_eq!(json["teleports"][0]["to_map_id"], 2);
        assert_eq!(json["teleports"][0]["id"], "3");
    }
}
