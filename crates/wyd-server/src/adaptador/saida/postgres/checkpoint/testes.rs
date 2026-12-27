use super::*;
use wyd_core::modelo::mundo::Mundo;

fn porta_sem_servidor() -> CheckpointPostgres {
    let sessao =
        Arc::new(SessaoPostgres::abrir("postgres://127.0.0.1:1/wyd").expect("pool preguiçoso"));
    CheckpointPostgres::nova(sessao)
}

fn entidade() -> (EntityId, Entidade) {
    let mut mundo = Mundo::new();
    let entidade = Entidade::default();
    let id = mundo.spawn(entidade);
    (id, entidade)
}

fn gravar(porta: &CheckpointPostgres, sessao: SessionId, total: usize) {
    porta
        .estado
        .lock()
        .expect("lock")
        .gravadas
        .insert(sessao, total);
}

#[test]
fn entidade_sem_vinculo_e_recusada_sem_consultar_banco() {
    let mut porta = porta_sem_servidor();
    let (id, entidade) = entidade();
    let erro = porta.salvar(id, entidade).expect_err("sem vínculo");
    assert!(matches!(erro, ErroPersistencia::Invalida(_)), "{erro:?}");
}

#[test]
fn entidade_vinculada_sem_banco_vira_indisponivel() {
    let mut porta = porta_sem_servidor();
    let (id, entidade) = entidade();
    let sessao = SessionId::novo(1);
    porta
        .vincular(id, sessao, AccountId::novo(1), CharacterId::novo(1))
        .expect("vincular");
    let erro = porta.salvar(id, entidade).expect_err("sem servidor");
    assert!(
        matches!(erro, ErroPersistencia::Indisponivel(_)),
        "{erro:?}"
    );
    assert_eq!(
        porta.gravadas_da_sessao(sessao),
        0,
        "falha não conta gravação"
    );
}

#[test]
fn ultima_cidade_por_sessao_e_limpa_no_release() {
    let porta = porta_sem_servidor();
    let uma = SessionId::novo(1);
    let outra = SessionId::novo(2);
    porta.registrar_ultima_cidade(uma, 0);
    porta.registrar_ultima_cidade(outra, 3);
    porta.registrar_ultima_cidade(uma, 5);
    porta.registrar_ultima_cidade(uma, 4);
    assert_eq!(
        porta.ultima_cidade(uma),
        Some(0),
        "Noatum (4) e ID inválido não substituem a última cidade"
    );
    assert_eq!(porta.ultima_cidade(outra), Some(3));

    porta.limpar_sessao(uma);
    assert_eq!(porta.ultima_cidade(uma), None);
    assert_eq!(porta.ultima_cidade(outra), Some(3));
}

#[test]
fn limpar_sessao_nao_retem_alvos_nem_gravadas() {
    let mut porta = porta_sem_servidor();
    let (id, entidade) = entidade();
    let sessao = SessionId::novo(1);
    porta
        .vincular(id, sessao, AccountId::novo(1), CharacterId::novo(1))
        .expect("vincular");
    gravar(&porta, sessao, 1);

    porta.limpar_sessao(sessao);

    {
        let estado = porta.estado.lock().expect("lock");
        assert!(
            estado.alvos.is_empty(),
            "limpar_sessao não retém alvos de personagem"
        );
        assert!(
            estado.gravadas.is_empty(),
            "limpar_sessao não retém contagem de personagem"
        );
    }
    let erro = porta.salvar(id, entidade).expect_err("alvo removido");
    assert!(matches!(erro, ErroPersistencia::Invalida(_)), "{erro:?}");
}

#[test]
fn limpar_sessao_remove_apenas_alvos_e_gravadas_da_sessao_liberada() {
    let mut porta = porta_sem_servidor();
    let mut mundo = Mundo::new();
    let ent_liberada = Entidade::default();
    let id_liberada = mundo.spawn(ent_liberada);
    let ent_outra = Entidade::default();
    let id_outra = mundo.spawn(ent_outra);
    let liberada = SessionId::novo(1);
    let outra = SessionId::novo(2);
    porta
        .vincular(
            id_liberada,
            liberada,
            AccountId::novo(1),
            CharacterId::novo(1),
        )
        .expect("vincular liberada");
    porta
        .vincular(id_outra, outra, AccountId::novo(2), CharacterId::novo(2))
        .expect("vincular outra");
    gravar(&porta, liberada, 2);
    gravar(&porta, outra, 1);

    porta.limpar_sessao(liberada);
    porta.limpar_sessao(liberada);
    porta.limpar_sessao(SessionId::novo(99));

    assert_eq!(porta.gravadas_da_sessao(liberada), 0);
    assert_eq!(porta.gravadas_da_sessao(outra), 1);
    assert_eq!(porta.total_alvos(), 1);
    let erro_liberada = porta
        .salvar(id_liberada, ent_liberada)
        .expect_err("alvo da sessão liberada foi removido");
    assert!(
        matches!(erro_liberada, ErroPersistencia::Invalida(_)),
        "{erro_liberada:?}"
    );
    let erro_outra = porta.salvar(id_outra, ent_outra).expect_err("sem banco");
    assert!(
        matches!(erro_outra, ErroPersistencia::Indisponivel(_)),
        "{erro_outra:?}"
    );
    assert_eq!(porta.gravadas_da_sessao(liberada), 0);
    assert_eq!(porta.gravadas_da_sessao(outra), 1);
}

#[test]
fn limpar_sessao_antiga_preserva_alvo_revinculado_para_outra_sessao() {
    let porta = porta_sem_servidor();
    let (id, _) = entidade();
    let antiga = SessionId::novo(1);
    let nova = SessionId::novo(2);
    porta
        .vincular(id, antiga, AccountId::novo(1), CharacterId::novo(1))
        .expect("vincular antiga");
    porta
        .vincular(id, nova, AccountId::novo(2), CharacterId::novo(2))
        .expect("vincular nova");
    gravar(&porta, antiga, 2);
    gravar(&porta, nova, 1);

    porta.limpar_sessao(antiga);

    assert_eq!(porta.total_alvos(), 1, "alvo da nova sessão permanece");
    assert_eq!(porta.gravadas_da_sessao(antiga), 0);
    assert_eq!(porta.gravadas_da_sessao(nova), 1);
    porta.limpar_sessao(nova);
    assert_eq!(porta.total_alvos(), 0);
    assert_eq!(porta.gravadas_da_sessao(nova), 0);
}

#[test]
fn vincular_substitui_alvo_da_sessao_e_desvincular_remove_entidade() {
    let porta = porta_sem_servidor();
    let mut mundo = Mundo::new();
    let a = mundo.spawn(Entidade::default());
    let b = mundo.spawn(Entidade::default());
    let s1 = SessionId::novo(1);
    let s2 = SessionId::novo(2);
    porta
        .vincular(a, s1, AccountId::novo(1), CharacterId::novo(1))
        .expect("a");
    porta
        .vincular(b, s2, AccountId::novo(2), CharacterId::novo(2))
        .expect("b");
    assert_eq!(porta.total_alvos(), 2);
    porta
        .vincular(b, s1, AccountId::novo(2), CharacterId::novo(2))
        .expect("reentrada");
    assert_eq!(porta.total_alvos(), 1, "alvo antigo da sessão removido");
    porta.desvincular(b);
    assert_eq!(porta.total_alvos(), 0);
}

#[test]
fn gravacao_tardia_de_alvo_limpo_nao_recria_contagem() {
    let porta = porta_sem_servidor();
    let (id, _) = entidade();
    let sessao = SessionId::novo(1);
    porta
        .vincular(id, sessao, AccountId::novo(1), CharacterId::novo(1))
        .expect("vincular");
    let alvo = porta.alvo(id).expect("alvo");
    porta.limpar_sessao(sessao);

    porta.estado.lock().expect("lock").registrar(id, alvo);

    assert_eq!(porta.gravadas_da_sessao(sessao), 0);
    assert_eq!(porta.total_alvos(), 0);
    let outra = SessionId::novo(2);
    porta
        .vincular(id, outra, AccountId::novo(2), CharacterId::novo(2))
        .expect("outra");
    porta.estado.lock().expect("lock").registrar(id, alvo);
    assert_eq!(
        porta.gravadas_da_sessao(outra),
        0,
        "gravação do alvo antigo não conta para a nova sessão"
    );
    let novo_alvo = porta.alvo(id).expect("novo alvo");
    porta.estado.lock().expect("lock").registrar(id, novo_alvo);
    assert_eq!(porta.gravadas_da_sessao(outra), 1);
}
