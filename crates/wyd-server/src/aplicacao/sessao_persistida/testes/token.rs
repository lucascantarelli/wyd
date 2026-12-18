//! Testes de emissão e consumo do token de troca de canal.

use super::extra::{canal, normal, RelogioFixo, RepoCanal, TokenConsumido};
use super::*;
use crate::dominio::canal_regras::RecusaDeEntrada;
use crate::dominio::troca_canal::{digest, ErroTroca, VALIDADE_SEGUNDOS};
use wyd_core::porta::core_repository::{InvariantViolation, StoreError};

const CHAVE: &str = "chave-compartilhada-de-teste";
const AGORA: i64 = 1_700_000_000;

fn servico_canal(
    repo: Arc<RepoCanal>,
    numero: i16,
    chave: Option<&str>,
    relogio: Arc<RelogioFixo>,
) -> SessoesDoCanal {
    SessoesDoCanal::nova(repo as Arc<dyn RepositorioSessao>, canal(numero))
        .com_chave_de_troca(chave.map(str::to_owned))
        .com_relogio(relogio)
}

#[test]
fn troca_emite_token_e_destino_abre_sessao_preservando_slot() {
    let repo = RepoCanal::novo([(1, normal()), (2, super::extra::verde())]);
    let relogio = RelogioFixo::novo(AGORA);
    let origem = servico_canal(Arc::clone(&repo), 1, Some(CHAVE), Arc::clone(&relogio));
    let aberta = origem
        .abrir_para_login("teste01", 7662)
        .expect("abre origem");
    let troca = origem.solicitar_troca(&aberta, 2, 2).expect("emite troca");
    assert_eq!(troca.destino, 2);
    assert_eq!(troca.conta, "teste01");
    assert!(troca.token.starts_with("*2 2 2 "));
    assert!(!format!("{troca:?}").contains(&troca.token));

    let destino = servico_canal(Arc::clone(&repo), 2, Some(CHAVE), Arc::clone(&relogio));
    let aberta_destino = destino
        .abrir_para_login_com_token("TESTE01", 7662, &troca.token)
        .expect("token aceito");
    assert_eq!(aberta_destino.slot_permitido, Some(2));
    assert_eq!(aberta_destino.papel, PapelDoCanal::Verde);
    assert_eq!(aberta_destino.login, "teste01");
    assert_eq!(repo.aberturas(), vec![(1, 1), (1, 2)]);
    assert_eq!(
        repo.tokens(),
        vec![TokenConsumido {
            digest: digest(&troca.token),
            grupo: 1,
            canal: 2,
            expira_em: AGORA + VALIDADE_SEGUNDOS,
        }]
    );

    let repetida = destino
        .abrir_para_login_com_token("teste01", 7662, &troca.token)
        .expect_err("token de uso único");
    assert_eq!(repetida, ErroSessaoPersistida::TrocaJaUsada);
    assert_eq!(repo.aberturas().len(), 2);
    assert_eq!(repo.tokens().len(), 1);
}

#[test]
fn token_recusado_por_chave_desativada_assinatura_canal_alvo_e_expiracao() {
    let repo = RepoCanal::novo([(1, normal()), (2, super::extra::verde())]);
    let relogio = RelogioFixo::novo(AGORA);
    let origem = servico_canal(Arc::clone(&repo), 1, Some(CHAVE), Arc::clone(&relogio));
    let aberta = origem
        .abrir_para_login("teste01", 7662)
        .expect("abre origem");
    let troca = origem.solicitar_troca(&aberta, 0, 2).expect("emite troca");

    let sem_chave = servico_canal(Arc::clone(&repo), 2, None, Arc::clone(&relogio));
    assert_eq!(
        sem_chave
            .abrir_para_login_com_token("teste01", 7662, &troca.token)
            .expect_err("sem chave"),
        ErroSessaoPersistida::TrocaDesativada
    );
    let destino = servico_canal(Arc::clone(&repo), 2, Some(CHAVE), Arc::clone(&relogio));
    assert_eq!(
        destino
            .abrir_para_login_com_token("teste02", 7662, &troca.token)
            .expect_err("outra conta"),
        ErroSessaoPersistida::TrocaRecusada(ErroTroca::AssinaturaInvalida)
    );
    let mut quebrado = troca.token.clone();
    quebrado.push('9');
    assert_eq!(
        destino
            .abrir_para_login_com_token("teste01", 7662, &quebrado)
            .expect_err("token adulterado"),
        ErroSessaoPersistida::TrocaRecusada(ErroTroca::FormatoInvalido)
    );
    let outro_canal = servico_canal(Arc::clone(&repo), 3, Some(CHAVE), Arc::clone(&relogio));
    assert_eq!(
        outro_canal
            .abrir_para_login_com_token("teste01", 7662, &troca.token)
            .expect_err("canal divergente"),
        ErroSessaoPersistida::TrocaRecusada(ErroTroca::CanalDivergente)
    );
    let aberta_destino = destino
        .abrir_para_login_com_token("teste01", 7662, &troca.token)
        .expect("recusas anteriores não consomem o token");
    assert_eq!(aberta_destino.slot_permitido, Some(0));
    assert_eq!(repo.aberturas().len(), 2);
    let outro_token = origem
        .solicitar_troca(&aberta, 1, 2)
        .expect("emite outro token para a expiração");
    relogio.avancar(VALIDADE_SEGUNDOS);
    assert_eq!(
        destino
            .abrir_para_login_com_token("teste01", 7662, &outro_token.token)
            .expect_err("expirado"),
        ErroSessaoPersistida::TrocaRecusada(ErroTroca::Expirado)
    );
    assert_eq!(repo.aberturas().len(), 2);
}

#[test]
fn solicitar_troca_valida_destino_regras_e_chave_sem_abrir_sessao() {
    let repo = RepoCanal::novo([
        (1, normal()),
        (
            2,
            super::extra::estado(PapelDoCanal::Verde, true, false, 1, 1),
        ),
        (3, normal()),
    ]);
    let relogio = RelogioFixo::novo(AGORA);
    let origem = servico_canal(Arc::clone(&repo), 1, Some(CHAVE), Arc::clone(&relogio));
    let aberta = origem
        .abrir_para_login("teste01", 7662)
        .expect("abre origem");
    assert_eq!(
        origem
            .solicitar_troca(&aberta, 0, 1)
            .expect_err("mesmo canal"),
        ErroSessaoPersistida::TrocaAlvoInvalido
    );
    assert_eq!(
        origem
            .solicitar_troca(&aberta, 0, 0)
            .expect_err("canal zero"),
        ErroSessaoPersistida::TrocaAlvoInvalido
    );
    assert_eq!(
        origem
            .solicitar_troca(&aberta, 0, 9)
            .expect_err("canal sem linha"),
        ErroSessaoPersistida::CanalRecusado(RecusaDeEntrada::Inexistente)
    );
    assert_eq!(
        origem.solicitar_troca(&aberta, 0, 2).expect_err("lotado"),
        ErroSessaoPersistida::CanalRecusado(RecusaDeEntrada::Lotado)
    );
    assert!(origem.solicitar_troca(&aberta, 0, 3).is_ok());
    let sem_chave = servico_canal(repo, 1, None, relogio);
    assert_eq!(
        sem_chave
            .solicitar_troca(&aberta, 0, 3)
            .expect_err("sem chave"),
        ErroSessaoPersistida::TrocaDesativada
    );
}

#[test]
fn falha_de_abertura_nao_consome_token_e_permite_nova_tentativa() {
    let repo = RepoCanal::novo([(1, normal()), (2, super::extra::verde())]);
    let relogio = RelogioFixo::novo(AGORA);
    let origem = servico_canal(Arc::clone(&repo), 1, Some(CHAVE), Arc::clone(&relogio));
    let aberta = origem
        .abrir_para_login("teste01", 7662)
        .expect("abre origem");
    let troca = origem.solicitar_troca(&aberta, 2, 2).expect("emite troca");
    let destino = servico_canal(
        Arc::clone(&repo).com_erro_de_abertura(StoreError::InvariantViolation(
            InvariantViolation::ChannelFull,
        )),
        2,
        Some(CHAVE),
        Arc::clone(&relogio),
    );
    let erro = destino
        .abrir_para_login_com_token("teste01", 7662, &troca.token)
        .expect_err("abertura recusada");
    assert_eq!(
        erro,
        ErroSessaoPersistida::CanalRecusado(RecusaDeEntrada::Lotado)
    );
    assert_eq!(repo.aberturas(), vec![(1, 1)], "nenhuma sessão no destino");
    assert!(
        repo.tokens().is_empty(),
        "falha de abertura desfaz o consumo na mesma transação"
    );

    repo.limpar_erro_de_abertura();
    let aberta_destino = destino
        .abrir_para_login_com_token("teste01", 7662, &troca.token)
        .expect("token pode ser usado de novo");
    assert_eq!(aberta_destino.slot_permitido, Some(2));
    assert_eq!(repo.aberturas(), vec![(1, 1), (1, 2)]);
    assert_eq!(repo.tokens().len(), 1);
}

#[test]
fn commit_incerto_propaga_erro_sem_reenviar_e_replay_continua_recusado() {
    let repo = RepoCanal::novo([(1, normal()), (2, super::extra::verde())]);
    let relogio = RelogioFixo::novo(AGORA);
    let origem = servico_canal(Arc::clone(&repo), 1, Some(CHAVE), Arc::clone(&relogio));
    let aberta = origem
        .abrir_para_login("teste01", 7662)
        .expect("abre origem");
    let troca = origem.solicitar_troca(&aberta, 1, 2).expect("emite troca");
    let destino = servico_canal(
        Arc::clone(&repo).com_erro_de_abertura(StoreError::CommitUncertain),
        2,
        Some(CHAVE),
        Arc::clone(&relogio),
    );
    let erro = destino
        .abrir_para_login_com_token("teste01", 7662, &troca.token)
        .expect_err("abertura incerta");
    assert_eq!(
        erro,
        ErroSessaoPersistida::Persistencia(StoreError::CommitUncertain)
    );
    assert_eq!(
        repo.tokens().len(),
        1,
        "consumo permanece após commit incerto"
    );
    assert_eq!(
        repo.aberturas().len(),
        2,
        "incerteza não reenvia a abertura"
    );
    assert_eq!(
        destino
            .abrir_para_login_com_token("teste01", 7662, &troca.token)
            .expect_err("replay"),
        ErroSessaoPersistida::TrocaJaUsada
    );
    assert_eq!(repo.aberturas().len(), 2, "replay recusado não abre sessão");
}
