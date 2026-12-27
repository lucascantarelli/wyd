use wyd_core::modelo::posicao::Ponto;

use super::manifesto::Manifesto;
use super::template::TemplateNpc;
use super::*;

const SHA_ACESSORIOS: &str = "547e63ee928daf84126df48abb6d86cfe986ff6db6a03d1b481594e3feb749f7";
const SHA_FIRST_TRAINER: &str = "8ce700d4bfb12360c1745b09b48e00a9d89b1383c01580ec2dafe44bb1f9c27f";
const SHA_FERREIRO: &str = "e6d2cc88c84abdef4453bb53c5bfe61806cf60346140f247faefe0b03d171e4a";

fn templates_do_manifesto(manifesto: &Manifesto) -> Vec<TemplateNpcSha> {
    manifesto.templates_sha()
}

fn definicao(
    id: i32,
    template: &str,
    display: &str,
    enabled: bool,
    mapa: i16,
    pos: (i16, i16),
    merchant: i16,
) -> DefinicaoNpc {
    DefinicaoNpc {
        id,
        template_name: template.to_string(),
        display_name: display.to_string(),
        enabled,
        mapa,
        pos_x: pos.0,
        pos_y: pos.1,
        route_type: 0,
        merchant,
        generator_index: None,
    }
}

#[test]
fn manifesto_embutido_tem_todos_os_templates_e_sha_conferido() {
    let manifesto = Manifesto::embutido().expect("manifesto embutido");
    assert_eq!(manifesto.total(), 1_983);
    let blob = manifesto
        .verificar("Acessorios", SHA_ACESSORIOS)
        .expect("Acessorios");
    assert_eq!(blob.len(), 816);
    assert!(matches!(
        manifesto.verificar("Acessorios", &"0".repeat(64)),
        Err(ErroNpc::HashDivergente { .. })
    ));
    assert!(matches!(
        manifesto.verificar("NaoExiste", SHA_ACESSORIOS),
        Err(ErroNpc::TemplateAusente(_))
    ));
}

#[test]
fn template_acessorios_decodifica_score_equip_e_carry() {
    let manifesto = Manifesto::embutido().expect("manifesto");
    let blob = manifesto
        .verificar("Acessorios", SHA_ACESSORIOS)
        .expect("blob");
    let template = TemplateNpc::decodificar("Acessorios", blob).expect("template");
    assert_eq!((template.clan, template.mob_merchant), (3, 1));
    assert_eq!((template.score.level, template.score.ac), (2, 3000));
    assert_eq!((template.score.damage, template.score.merchant), (500, 1));
    assert_eq!(
        (template.score.attack_run, template.score.direction),
        (7, 7)
    );
    assert_eq!(template.score.chaos_rate, 0);
    assert_eq!((template.score.max_hp, template.score.hp), (9000, 9000));
    assert_eq!((template.score.max_mp, template.score.mp), (0, 0));
    assert_eq!(
        (template.score.strength, template.score.intelligence),
        (0, 0)
    );
    assert_eq!(
        (template.score.dexterity, template.score.constitution),
        (0, 1000)
    );
    assert_eq!(
        template.equip,
        [59, 120, 121, 122, 123, 124, 0, 0, 0, 0, 0, 0, 4152, 0, 0, 0]
    );
    assert_eq!(template.carry[0].index, 591);
    assert_eq!(template.carry[5].index, 633);
}

#[test]
fn template_first_trainer_e_ferreiro_mantem_bytes_crus() {
    let manifesto = Manifesto::embutido().expect("manifesto");
    let blob = manifesto
        .verificar("FirstTrainer", SHA_FIRST_TRAINER)
        .expect("blob");
    let template = TemplateNpc::decodificar("FirstTrainer", blob).expect("template");
    assert_eq!((template.clan, template.mob_merchant), (6, 36));
    assert_eq!((template.score.level, template.score.ac), (3, 500));
    assert_eq!(
        (template.score.merchant, template.score.attack_run),
        (100, 3)
    );
    assert_eq!(
        (template.score.direction, template.score.chaos_rate),
        (204, 204)
    );
    assert_eq!(
        (template.score.strength, template.score.intelligence),
        (5, 100)
    );
    assert_eq!(
        template.equip,
        [60, 130, 126, 127, 128, 129, 986, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    );
    assert!(template.carry.iter().all(|item| item.index == 0));

    let blob = manifesto.verificar("Ferreiro", SHA_FERREIRO).expect("blob");
    let ferreiro = TemplateNpc::decodificar("Ferreiro", blob).expect("template");
    let indices: Vec<i16> = ferreiro
        .carry
        .iter()
        .take(5)
        .map(|item| item.index)
        .collect();
    assert_eq!(indices, [1225, 1226, 1227, 1228, 1229]);
    assert!(matches!(
        TemplateNpc::decodificar("Curto", &[0u8; 815]),
        Err(ErroNpc::TemplateInvalido(_))
    ));
}

#[test]
fn preparo_filtra_habilitados_do_mapa_e_aloca_ids_de_criatura() {
    let manifesto = Manifesto::embutido().expect("manifesto");
    let conteudo = ConteudoNpc {
        definicoes: vec![
            definicao(
                6301,
                "FirstTrainer",
                "Primeiro Treinador",
                true,
                0,
                (2077, 2017),
                36,
            ),
            definicao(7001, "Acessorios", "", false, 0, (2090, 2090), 1),
            definicao(7002, "Acessorios", "Outro Mapa", true, 1, (2090, 2090), 1),
            definicao(3696, "Acessorios", "Acessorios", true, 0, (2095, 2095), 1),
            definicao(7003, "Acessorios", "  ", true, 0, (10, 20), 1),
        ],
        templates: templates_do_manifesto(&manifesto),
        linhas_de_loja: Vec::new(),
    };
    let prontos = preparar_do_mapa(&conteudo, MAPA_ARMIA).expect("prepara");
    assert_eq!(prontos.len(), 3);
    assert_eq!(prontos[0].npc_id, 3696);
    assert_eq!(prontos[0].mob_id, MAX_USER);
    assert_eq!(prontos[0].nome, "Acessorios");
    assert_eq!(prontos[0].posicao, Ponto::novo(2095, 2095));
    assert_eq!(prontos[0].merchant, 1);
    assert_eq!(prontos[0].score.level, 2);
    assert_eq!(prontos[0].score.chaos_rate, CHAOS_RATE_NEUTRO);
    assert_eq!(prontos[0].equip[0], 59);
    assert_eq!(prontos[1].npc_id, 6301);
    assert_eq!(prontos[1].mob_id, MAX_USER + 1);
    assert_eq!(prontos[1].nome, "Primeiro Treinador");
    assert_eq!(prontos[1].merchant, 36);
    assert_eq!(prontos[1].score.level, 3);
    assert_eq!(prontos[1].score.chaos_rate, CHAOS_RATE_NEUTRO);
    assert_eq!(prontos[2].npc_id, 7003);
    assert_eq!(prontos[2].mob_id, MAX_USER + 2);
    assert_eq!(prontos[2].nome, "Acessorios", "nome cai para o template");
    assert_eq!(prontos[2].posicao, Ponto::novo(10, 20));
    for pronto in &prontos {
        assert!(pronto.mob_id >= MAX_USER);
    }
}

#[test]
fn preparo_e_fail_closed_em_hash_template_posicao_e_merchant() {
    let manifesto = Manifesto::embutido().expect("manifesto");
    let mut templates = templates_do_manifesto(&manifesto);
    let acessorios = templates
        .iter_mut()
        .find(|template| template.template_name == "Acessorios")
        .expect("Acessorios");
    assert_eq!(acessorios.sha256, SHA_ACESSORIOS);
    acessorios.sha256 = "0".repeat(64);
    let divergente = ConteudoNpc {
        definicoes: vec![definicao(1, "Acessorios", "A", true, 0, (1, 1), 1)],
        templates,
        linhas_de_loja: Vec::new(),
    };
    assert!(matches!(
        preparar_do_mapa(&divergente, MAPA_ARMIA),
        Err(ErroNpc::HashDivergente { .. })
    ));

    let ausente = ConteudoNpc {
        definicoes: vec![definicao(1, "Inexistente", "A", true, 0, (1, 1), 1)],
        templates: templates_do_manifesto(&manifesto),
        linhas_de_loja: Vec::new(),
    };
    assert!(matches!(
        preparar_do_mapa(&ausente, MAPA_ARMIA),
        Err(ErroNpc::TemplateAusente(_))
    ));

    let fora = ConteudoNpc {
        definicoes: vec![definicao(1, "Acessorios", "A", true, 0, (4096, 0), 1)],
        templates: templates_do_manifesto(&manifesto),
        linhas_de_loja: Vec::new(),
    };
    assert_eq!(
        preparar_do_mapa(&fora, MAPA_ARMIA),
        Err(ErroNpc::PosicaoForaDoMapa {
            npc_id: 1,
            x: 4096,
            y: 0,
        })
    );

    let merchant = ConteudoNpc {
        definicoes: vec![definicao(1, "Acessorios", "A", true, 0, (1, 1), 256)],
        templates: templates_do_manifesto(&manifesto),
        linhas_de_loja: Vec::new(),
    };
    assert_eq!(
        preparar_do_mapa(&merchant, MAPA_ARMIA),
        Err(ErroNpc::MerchantForaDaFaixa {
            npc_id: 1,
            merchant: 256,
        })
    );
}

#[test]
fn preparo_recusa_nome_fora_do_cp1252() {
    let conteudo = ConteudoNpc {
        definicoes: vec![definicao(
            3696,
            "Acessorios",
            "名",
            true,
            0,
            (2095, 2095),
            1,
        )],
        templates: vec![TemplateNpcSha {
            template_name: String::from("Acessorios"),
            sha256: SHA_ACESSORIOS.to_string(),
        }],
        linhas_de_loja: Vec::new(),
    };
    assert_eq!(
        preparar_do_mapa(&conteudo, MAPA_ARMIA),
        Err(ErroNpc::NomeInvalido {
            npc_id: 3696,
            nome: String::from("名"),
        })
    );
}

#[test]
fn preparo_recusa_quando_nao_ha_id_de_cena_livre() {
    let total = usize::from(MAX_MOB - MAX_USER) + 1;
    let definicoes = (0..total)
        .map(|indice| {
            let id = i32::try_from(indice).unwrap_or(i32::MAX) + 1;
            definicao(id, "Acessorios", "A", true, 0, (1, 1), 1)
        })
        .collect();
    let conteudo = ConteudoNpc {
        definicoes,
        templates: vec![TemplateNpcSha {
            template_name: String::from("Acessorios"),
            sha256: SHA_ACESSORIOS.to_string(),
        }],
        linhas_de_loja: Vec::new(),
    };
    assert_eq!(
        preparar_do_mapa(&conteudo, MAPA_ARMIA),
        Err(ErroNpc::SemEspacoDeCena)
    );
}
