//! Provas de limite do listener CPSock em loopback (`S-BOT-0`).
//!
//! O perfil medido continua recusando a 11ª conexão; o perfil de teste 29/29
//! aceita 29 conexões simultâneas, recusa a 30ª e devolve a vaga ao fechar uma.

use wyd_net::error::MotivoDeRecusa;
use wyd_net::modelo::perfil::PerfilDeRede;

use super::testes_rede::{conectar, espera_conexoes_abertas, espera_fim, subir};

#[test]
fn perfil_medido_recusa_a_decima_primeira_conexao() {
    let (endereco, metricas) = subir(PerfilDeRede::medido());
    let abertas: Vec<_> = (0..10).map(|_| conectar(&endereco)).collect();
    espera_conexoes_abertas(&metricas, 10);
    let recusada = conectar(&endereco);
    espera_fim(recusada);
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TooManyTotal), 1);
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TooManyPerIp), 0);
    assert_eq!(abertas.len(), 10);
}

#[test]
fn perfil_de_teste_aceita_29_conexoes_e_recusa_a_30() {
    let (endereco, metricas) = subir(PerfilDeRede::com_limites(29, 29));
    let mut abertas: Vec<_> = (0..29).map(|_| conectar(&endereco)).collect();
    espera_conexoes_abertas(&metricas, 29);
    let recusada = conectar(&endereco);
    espera_fim(recusada);
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TooManyTotal), 1);
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TooManyPerIp), 0);
    abertas.pop();
    espera_conexoes_abertas(&metricas, 28);
    let nova = conectar(&endereco);
    espera_conexoes_abertas(&metricas, 29);
    assert_eq!(metricas.recusas_por_motivo(MotivoDeRecusa::TooManyTotal), 1);
    drop(nova);
}
