//! Fixtures de determinismo (`LSIM-03`): o alvo carrega `tests/fixtures/sim/*.json` do disco
//! e compara a saída das fórmulas com os vetores. Fixture ausente, vetor errado ou fórmula
//! quebrada reprovam aqui — e este alvo roda no job em `cargo test --workspace` e no
//! `coverage` do `wyd-sim`.

use std::fs;

use serde_json::Value;
use wyd_sim::accuracy::{hit_chance_bps, hits, FORMULA_VERSION as ACCURACY_VERSION};
use wyd_sim::arithmetic::Bps;
use wyd_sim::damage::{damage_chain, DamageInput, FORMULA_VERSION as DAMAGE_VERSION};
use wyd_sim::drop::{drops, SlotDivisor, FORMULA_VERSION as DROP_VERSION};
use wyd_sim::economy::{repasse, Dinheiro, FORMULA_VERSION as ECONOMY_VERSION};
use wyd_sim::movement::{deslocamento, FORMULA_VERSION as MOVEMENT_VERSION};
use wyd_sim::version::CONTENT_VERSION;

use crate::comum::{booleano, dir, ler, numero, numero_u64, vetores};

/// As cinco fórmulas decididas que têm fixture nesta árvore (`S3` fechou com `economy` e
/// `movement`; `LSIM-08`/`LSIM-09`).
const FIXTURES: [(&str, u32); 5] = [
    ("accuracy.json", ACCURACY_VERSION),
    ("damage.json", DAMAGE_VERSION),
    ("drop.json", DROP_VERSION),
    ("economy.json", ECONOMY_VERSION),
    ("movement.json", MOVEMENT_VERSION),
];

/// O diretório tem exatamente as fixtures das fórmulas decididas — nenhuma a menos.
#[test]
fn toda_formula_decidida_tem_fixture_e_nenhuma_sobra() {
    let mut no_disco: Vec<String> = fs::read_dir(dir())
        .expect("diretório tests/fixtures/sim")
        .map(|entrada| {
            entrada
                .expect("entrada do diretório")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|nome| nome.ends_with(".json"))
        .collect();
    no_disco.sort();
    let mut esperadas: Vec<String> = FIXTURES
        .iter()
        .map(|(nome, _)| (*nome).to_string())
        .collect();
    esperadas.sort();
    assert_eq!(
        no_disco, esperadas,
        "o conjunto de fixtures precisa ser exatamente o das fórmulas decididas"
    );
}

/// Cabeçalho de cada fixture: versão da fórmula, número de `content_version` e origem.
#[test]
fn cabecalho_declara_versoes_e_origem() {
    for (nome, versao) in FIXTURES {
        let fixture = ler(nome);
        assert_eq!(
            numero(&fixture, "formula_version", nome),
            versao,
            "{nome}: formula_version não bate com a constante do módulo"
        );
        assert_eq!(
            numero(&fixture, "content_version", nome),
            CONTENT_VERSION,
            "{nome}: content_version não é o número de content.content_version"
        );
        for campo in ["formula", "origem", "casos_de_erro"] {
            let valor = fixture
                .get(campo)
                .and_then(Value::as_str)
                .unwrap_or_else(|| panic!("{nome}: campo {campo} ausente"));
            assert!(!valor.trim().is_empty(), "{nome}: {campo} vazio");
        }
        let origem = fixture["origem"].as_str().expect("origem");
        assert!(
            origem.contains("deprecated/")
                || origem.contains("LSIM-08")
                || origem.contains("LSIM-09"),
            "{nome}: a origem precisa citar a fonte decidida"
        );
    }
}

/// O número de vetores de cada fixture é o documentado (39 no total). Apagar um vetor reprova aqui,
/// então a contagem citada no planejamento não pode encolher sem que o teste perceba.
#[test]
fn cada_fixture_tem_o_numero_de_vetores_documentado() {
    for (nome, esperado) in [
        ("accuracy.json", 7usize),
        ("damage.json", 8),
        ("drop.json", 9),
        ("economy.json", 7),
        ("movement.json", 8),
    ] {
        let fixture = ler(nome);
        assert_eq!(
            vetores(nome, &fixture).len(),
            esperado,
            "{nome}: vetores documentados"
        );
    }
}

#[test]
fn vetores_de_dano_batem_com_a_cadeia() {
    let fixture = ler("damage.json");
    let lista = vetores("damage.json", &fixture);
    assert!(!lista.is_empty(), "damage.json sem vetores");
    for vetor in lista {
        let id = vetor["id"].as_str().expect("id");
        let entrada = &vetor["entrada"];
        let esperado = numero(&vetor, "saida", id);
        let calculado = damage_chain(&DamageInput {
            base: numero(entrada, "base", id),
            attribute: numero(entrada, "attribute", id),
            gear_attack: numero(entrada, "gear_attack", id),
            skill_bps: Bps::new(numero(entrada, "skill_bps", id)),
            buff_bps: Bps::new(numero(entrada, "buff_bps", id)),
            crit_multiplier_bps: Bps::new(numero(entrada, "crit_multiplier_bps", id)),
            pierce: numero(entrada, "pierce", id),
            defense: numero(entrada, "defense", id),
            resist_bps: Bps::new(numero(entrada, "resist_bps", id)),
            absorb: numero(entrada, "absorb", id),
        });
        assert_eq!(calculado, esperado, "dano: vetor {id}");
    }
}

#[test]
fn vetores_de_acerto_batem_com_a_formula() {
    let fixture = ler("accuracy.json");
    let lista = vetores("accuracy.json", &fixture);
    assert!(!lista.is_empty(), "accuracy.json sem vetores");
    for vetor in lista {
        let id = vetor["id"].as_str().expect("id");
        let entrada = &vetor["entrada"];
        let operacao = vetor["operacao"].as_str().unwrap_or_else(|| {
            panic!("accuracy.json {id}: operacao ausente");
        });
        match operacao {
            "chance" => {
                let calculado = hit_chance_bps(
                    Bps::new(numero(entrada, "accuracy_bps", id)),
                    Bps::new(numero(entrada, "evasion_bps", id)),
                );
                assert_eq!(
                    calculado.raw(),
                    numero(&vetor, "saida", id),
                    "acerto: vetor {id}"
                );
            }
            "acerto" => {
                let acertou = hits(
                    numero(entrada, "roll", id),
                    Bps::new(numero(entrada, "chance_bps", id)),
                );
                assert_eq!(acertou, booleano(&vetor, "saida", id), "acerto: vetor {id}");
            }
            outra => panic!("accuracy.json {id}: operação desconhecida {outra}"),
        }
    }
}

#[test]
fn vetores_de_drop_batem_com_a_regra_do_divisor() {
    let fixture = ler("drop.json");
    let lista = vetores("drop.json", &fixture);
    assert!(!lista.is_empty(), "drop.json sem vetores");
    for vetor in lista {
        let id = vetor["id"].as_str().expect("id");
        let entrada = &vetor["entrada"];
        let caiu = drops(
            SlotDivisor::new(numero(entrada, "divisor", id)),
            numero(entrada, "roll", id),
        );
        assert_eq!(caiu, booleano(&vetor, "saida", id), "drop: vetor {id}");
    }
}

#[test]
fn vetores_de_economia_batem_com_o_repasse() {
    let fixture = ler("economy.json");
    let lista = vetores("economy.json", &fixture);
    assert!(!lista.is_empty(), "economy.json sem vetores");
    for vetor in lista {
        let id = vetor["id"].as_str().expect("id");
        let entrada = &vetor["entrada"];
        let calculado = repasse(
            Dinheiro::new(numero_u64(entrada, "imposto_bruto", id)),
            Bps::new(numero(entrada, "share_bps", id)),
        );
        assert_eq!(
            calculado.unidades(),
            numero_u64(&vetor, "saida", id),
            "economia: vetor {id}"
        );
    }
}

#[test]
fn vetores_de_movimento_batem_com_o_deslocamento() {
    let fixture = ler("movement.json");
    let lista = vetores("movement.json", &fixture);
    assert!(!lista.is_empty(), "movement.json sem vetores");
    for vetor in lista {
        let id = vetor["id"].as_str().expect("id");
        let entrada = &vetor["entrada"];
        let calculado = deslocamento(
            numero(entrada, "velocidade", id),
            numero(entrada, "ticks", id),
            Bps::new(numero(entrada, "terreno_bps", id)),
        );
        assert_eq!(
            calculado,
            numero_u64(&vetor, "saida", id),
            "movimento: vetor {id}"
        );
    }
}
