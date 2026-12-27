use std::sync::Arc;

use super::super::*;

use crate::adaptador::saida::postgres::SessaoPostgres;
use crate::dominio::canal::Canal;

pub(crate) fn presenca() -> (PresencaDoCanal, MotorDoCanal, CheckpointPostgres) {
    let sessao =
        Arc::new(SessaoPostgres::abrir("postgres://127.0.0.1:1/wyd").expect("pool preguiçoso"));
    let checkpoint = CheckpointPostgres::nova(sessao);
    let motor =
        MotorDoCanal::com_persistencia(&Canal::novo(1, 1).expect("canal"), checkpoint.clone());
    let presenca = PresencaDoCanal::nova(motor.clone(), checkpoint.clone());
    (presenca, motor, checkpoint)
}
