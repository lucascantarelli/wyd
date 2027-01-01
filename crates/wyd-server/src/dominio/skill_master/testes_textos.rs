use super::*;

#[test]
fn recusas_legadas_tem_texto_exato_do_language_txt() {
    let casos = [
        (
            RecusaSkill::ClasseDiferente,
            Some("Não pode aprender habilidades de outra classe."),
        ),
        (
            RecusaSkill::JaAprendida,
            Some("Você já aprendeu essa habilidade."),
        ),
        (
            RecusaSkill::PontoDeSkillInsuficiente,
            Some("Não possui pontos suficientes."),
        ),
        (
            RecusaSkill::SlotEspecialExigeAnteriores,
            Some("É necessário aprendar todas as skills antes da 8ª Skill."),
        ),
        (
            RecusaSkill::SlotEspecialJaUsado,
            Some("8ª Skill pode ser somente da 1ª Classe."),
        ),
        (
            RecusaSkill::OuroInsuficiente,
            Some("Você precisa de 50000000 Gold."),
        ),
        (
            RecusaSkill::NivelInsuficiente,
            Some("Não possui nível para aprender essa habilidade."),
        ),
        (
            RecusaSkill::InteligenciaInsuficiente,
            Some("Não possui aprendizado para obter essa habilidade."),
        ),
        (
            RecusaSkill::DestrezaInsuficiente,
            Some("Não possui aprendizado para obter essa habilidade."),
        ),
        (
            RecusaSkill::ConstituicaoInsuficiente,
            Some("Não possui aprendizado para obter essa habilidade."),
        ),
    ];
    for (recusa, esperado) in casos {
        assert_eq!(recusa.mensagem_cliente().as_deref(), esperado);
        let texto = recusa.mensagem_cliente().expect("texto legado");
        let bytes = super::super::encodacao::codificar_cp1252(&texto).expect("CP1252");
        assert!(bytes.len() < 128, "texto excede MessagePanel: {texto}");
    }
    for recusa in [
        RecusaSkill::DetalheForaDaFaixa,
        RecusaSkill::DadoAusente,
        RecusaSkill::DadoInvalido,
        RecusaSkill::SoulSomenteMortal,
    ] {
        assert_eq!(recusa.mensagem_cliente(), None, "{recusa:?}");
    }
}
