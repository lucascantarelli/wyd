use std::fs;
use std::path::Path;

use serde_json::Value;
use wyd_sim::cenario::{executar, hash_hex, Cenario};
use wyd_sim::modelo::atributos::Bps;
use wyd_sim::version::{CONTENT_VERSION, FORMULA_VERSION};

fn ler() -> Value {
    let caminho = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cenario/cenario.json");
    let texto = fs::read_to_string(&caminho)
        .unwrap_or_else(|erro| panic!("fixture ausente {}: {erro}", caminho.display()));
    serde_json::from_str(&texto)
        .unwrap_or_else(|erro| panic!("{} não é JSON válido: {erro}", caminho.display()))
}

fn numero(valor: &Value, chave: &str) -> u32 {
    let bruto = valor
        .get(chave)
        .and_then(Value::as_u64)
        .unwrap_or_else(|| panic!("cenario.json: campo {chave} ausente ou não inteiro"));
    bruto
        .try_into()
        .unwrap_or_else(|_| panic!("cenario.json: {chave} fora de u32"))
}

fn texto<'a>(valor: &'a Value, chave: &str) -> &'a str {
    valor
        .get(chave)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("cenario.json: campo {chave} ausente ou não texto"))
}

fn cenario_da_fixture(fixture: &Value) -> Cenario {
    let entrada = fixture.get("entrada").expect("cenario.json: entrada");
    Cenario {
        seed: u64::from(numero(entrada, "seed")),
        rounds: numero(entrada, "rounds"),
        ataque: numero(entrada, "ataque"),
        defesa: numero(entrada, "defesa"),
        vida: numero(entrada, "vida"),
        chance_acerto: Bps::new(numero(entrada, "chance_bps")),
    }
}

#[test]
fn fixture_reproduz_relatorio_hash_e_agregacao() {
    let fixture = ler();
    assert_eq!(numero(&fixture, "formula_version"), FORMULA_VERSION);
    assert_eq!(numero(&fixture, "content_version"), CONTENT_VERSION);

    let cenario = cenario_da_fixture(&fixture);
    let esperado = fixture.get("esperado").expect("cenario.json: esperado");
    let repetido_a = executar(&cenario);
    let repetido_b = executar(&cenario);

    assert_eq!(
        repetido_a, repetido_b,
        "mesma fixture deve repetir relatório"
    );
    assert_eq!(hash_hex(repetido_a.hash), texto(esperado, "hash"));
    assert_eq!(repetido_a.texto, texto(esperado, "texto"));
    assert_eq!(repetido_a.rounds.len() as u32, cenario.rounds);

    let mut vida = cenario.vida;
    for (indice, round) in repetido_a.rounds.iter().enumerate() {
        assert_eq!(
            round.vida,
            vida.saturating_sub(round.dano),
            "round {} deve agregar o dano na ordem",
            indice + 1
        );
        vida = round.vida;
    }
    assert_eq!(vida, numero(esperado, "vida_final"));
    assert!(repetido_a.texto.ends_with(&format!("vida_final={vida}\n")));
}
