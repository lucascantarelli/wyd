use super::*;
use crate::aplicacao::sessao_persistida::ErroSessaoPersistida;
use crate::porta::repositorio_sessao::RepositorioSessao;
use wyd_core::modelo::atributos::Entidade;
use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::sessao::ReleaseReason;
use wyd_core::porta::persistencia::ErroPersistencia;

#[test]
fn bootstrap_usa_checkpoint_real_sobre_o_mesmo_sessao_postgres() {
    let canal = Canal::novo(1, 1).expect("canal");
    let montada = montar_persistencia(
        &canal,
        Some("postgres://127.0.0.1:1/wyd"),
        PonteDeTeleporte::Desligada,
    )
    .expect("monta persistência");
    let adaptador = montada.adaptador.expect("adaptador de produção");
    let checkpoint = montada.checkpoint.expect("checkpoint de produção");
    assert!(checkpoint.compartilha_sessao(&adaptador));
    let sessoes = montada.sessoes.expect("sessões de produção");
    assert!(sessoes.tem_relatorio());
    assert!(sessoes.tem_mundo());
    let repo_concreto = Arc::clone(&adaptador);
    let repo: Arc<dyn RepositorioSessao> = repo_concreto;
    assert!(sessoes.usa_repositorio(&repo));
    let sem_dsn = montar_persistencia(&canal, None, PonteDeTeleporte::Desligada)
        .expect("sem DSN monta memória");
    assert!(sem_dsn.sessoes.is_none());
    assert!(sem_dsn.adaptador.is_none());
    let id = montada.motor.spawn(Entidade::default());
    let erro = sessoes
        .liberar_sessao(SessionId::novo(1), ReleaseReason::Disconnect)
        .expect_err("checkpoint real recusa entidade sem vínculo");
    match erro {
        ErroSessaoPersistida::Checkpoint(falhas) => {
            assert_eq!(falhas.len(), 1);
            assert_eq!(falhas[0].entidade, id);
            assert!(matches!(
                &falhas[0].motivo,
                ErroPersistencia::Invalida(m) if m.contains("sem personagem vinculado")
            ));
        }
        outro => panic!("esperado Checkpoint real, veio {outro:?}"),
    }
}

#[test]
fn bootstrap_com_dsn_falha_fechado_quando_conteudo_de_npc_nao_responde() {
    let canal = Canal::novo(1, 1).expect("canal");
    let erro = match montar_completa(
        &canal,
        Some("postgres://127.0.0.1:1/wyd"),
        PonteDeTeleporte::Desligada,
    ) {
        Ok(_) => panic!("conteúdo de NPCs deve derrubar o boot"),
        Err(erro) => erro,
    };
    assert!(erro.contains("conteúdo de NPCs"), "erro: {erro}");
    let sem_dsn = montar_completa(&canal, None, PonteDeTeleporte::Desligada).expect("sem DSN");
    assert!(sem_dsn.npcs.is_empty());
}
