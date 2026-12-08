//! Fixtures de determinismo (`LSIM-03`): o alvo carrega `tests/fixtures/sim/*.json` do disco
//! e compara a saída das fórmulas com os vetores. Fixture ausente, vetor errado ou fórmula
//! quebrada reprovam aqui — e este alvo roda no job em `cargo test --workspace` e no
//! `coverage` do `wyd-sim`.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;
use wyd_sim::accuracy::{hit_chance_bps, hits, FORMULA_VERSION as ACCURACY_VERSION};
use wyd_sim::arithmetic::Bps;
use wyd_sim::damage::{damage_chain, DamageInput, FORMULA_VERSION as DAMAGE_VERSION};
use wyd_sim::drop::{drops, SlotDivisor, FORMULA_VERSION as DROP_VERSION};
use wyd_sim::version::CONTENT_VERSION;

/// As três fórmulas decididas que têm fixture nesta árvore. `economy` e `movement` não estão
/// aqui: a forma numérica delas não foi decidida nem provada no legado (`LSIM-08`/`LSIM-09`).
const FIXTURES: [(&str, u32); 3] = [
    ("accuracy.json", ACCURACY_VERSION),
    ("damage.json", DAMAGE_VERSION),
    ("drop.json", DROP_VERSION),
];

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sim")
}

fn ler(nome: &str) -> Value {
    let caminho = dir().join(nome);
    let texto = fs::read_to_string(&caminho)
        .unwrap_or_else(|erro| panic!("fixture ausente {}: {erro}", caminho.display()));
    serde_json::from_str(&texto)
        .unwrap_or_else(|erro| panic!("{} não é JSON válido: {erro}", caminho.display()))
}

fn numero(valor: &Value, chave: &str, fixture: &str) -> u32 {
    valor
        .get(chave)
        .and_then(Value::as_u64)
        .unwrap_or_else(|| panic!("{fixture}: campo {chave} ausente ou não inteiro"))
        .try_into()
        .unwrap_or_else(|_| panic!("{fixture}: {chave} fora de u32"))
}

fn booleano(entrada: &Value, chave: &str, fixture: &str) -> bool {
    entrada
        .get(chave)
        .and_then(Value::as_bool)
        .unwrap_or_else(|| panic!("{fixture}: entrada.{chave} ausente ou não booleano"))
}

fn vetores(fixture: &str, valor: &Value) -> Vec<Value> {
    valor
        .get("vetores")
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("{fixture}: sem array `vetores`"))
        .iter()
        .map(|vetor| {
            let id = vetor
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_else(|| panic!("{fixture}: vetor sem `id`"));
            assert!(
                !id.is_empty(),
                "{fixture}: `id` de vetor não pode ser vazio"
            );
            vetor.clone()
        })
        .collect()
}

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
        assert!(
            fixture["origem"]
                .as_str()
                .expect("origem")
                .contains("deprecated/"),
            "{nome}: a origem precisa citar a fonte provada"
        );
    }
}

/// O número de vetores de cada fixture é o documentado (24 no total). Apagar um vetor reprova aqui,
/// então a contagem citada no planejamento não pode encolher sem que o teste perceba.
#[test]
fn cada_fixture_tem_o_numero_de_vetores_documentado() {
    for (nome, esperado) in [
        ("accuracy.json", 7usize),
        ("damage.json", 8),
        ("drop.json", 9),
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
