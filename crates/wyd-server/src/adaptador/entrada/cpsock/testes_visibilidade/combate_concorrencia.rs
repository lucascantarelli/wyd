//! Loopback determinístico da corrida entre dois ataques simultâneos ao mesmo
//! alvo: uma gravação atrasada não pode sobrescrever o HP mais novo.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use wyd_core::dominio::combate::CatalogoDeHabilidades;

use super::super::testes::ler_resposta;
use super::super::visibilidade::CentralDeCena;
use super::combate::{atacar_one, ler_resposta_attack_one};
use super::repo::{
    bloquear_proxima_gravacao, servidor_de_combate_tres_com_portao_hp, RegistroDeHp,
};
use super::suporte::{abrir, personagem_de, selecionar};

fn drenar_apresentacoes(stream: &mut std::net::TcpStream, quantidade: usize) {
    for _ in 0..quantidade {
        assert_eq!(
            ler_resposta(stream).0,
            wyd_protocol::wire::opcode::Opcode::CreateMob.wire()
        );
        assert_eq!(
            ler_resposta(stream).0,
            wyd_protocol::wire::opcode::Opcode::PKInfo.wire()
        );
    }
}

#[test]
fn gravacao_atrasada_de_hp_nao_sobrescreve_o_valor_mais_novo() {
    let atacante_a = personagem_de("Aprendiz", 33, 7, (2116, 2100), 31_100, 50);
    let atacante_b = personagem_de("Caçadora", 34, 8, (2120, 2100), 31_100, 50);
    let alvo = personagem_de("Guerreiro", 35, 9, (2118, 2100), 100, 0);
    let hp: RegistroDeHp = Arc::new(Mutex::new(Vec::new()));
    let (portao, primeira_gravacao, liberar) = bloquear_proxima_gravacao();
    let cena = Arc::new(CentralDeCena::nova());
    let (bind, comercio, _sessoes) = servidor_de_combate_tres_com_portao_hp(
        atacante_a,
        atacante_b,
        alvo,
        CatalogoDeHabilidades::default(),
        Arc::clone(&hp),
        portao,
        cena.clone(),
    );
    let mut a = abrir(&bind, "teste01");
    let mut b = abrir(&bind, "teste02");
    let mut c = abrir(&bind, "teste03");
    selecionar(&mut a);
    selecionar(&mut b);
    drenar_apresentacoes(&mut a, 1);
    drenar_apresentacoes(&mut b, 1);
    selecionar(&mut c);
    drenar_apresentacoes(&mut a, 1);
    drenar_apresentacoes(&mut b, 1);
    drenar_apresentacoes(&mut c, 2);

    atacar_one(&mut a, 13, 1101);
    let hp_depois_de_a = primeira_gravacao
        .recv_timeout(Duration::from_secs(2))
        .expect("primeira gravação de HP bloqueada");
    let ataque_b = cena.observar_ataque_resolvido();
    atacar_one(&mut b, 13, 1102);
    assert_eq!(
        ataque_b
            .recv_timeout(Duration::from_secs(2))
            .expect("segundo ataque resolvido na cena")
            .get(),
        12
    );
    assert!(
        hp.lock().expect("hp gravado").is_empty(),
        "a segunda gravação precisa esperar a primeira, não gravar antes dela"
    );

    liberar.send(()).expect("libera a primeira gravação");
    let resposta_a = ler_resposta_attack_one(&mut a, 1101);
    let resposta_b = ler_resposta_attack_one(&mut b, 1102);
    assert!(resposta_a.dam[0].damage > 0 && resposta_b.dam[0].damage > 0);
    let gravacoes = hp.lock().expect("hp gravado").clone();
    assert_eq!(gravacoes.len(), 2, "uma gravação por ataque");
    let (_, personagem, hp_a) = gravacoes[0];
    let (_, _, hp_b) = gravacoes[1];
    assert_eq!(personagem, 35);
    assert_eq!(hp_a, hp_depois_de_a);
    assert!(
        hp_b < hp_a,
        "a segunda gravação relê o HP mais novo da cena: {hp_a} -> {hp_b}"
    );
    assert_eq!(
        comercio
            .personagem_persistido(35)
            .expect("alvo persistido")
            .hp,
        hp_b,
        "o banco termina com o HP mais novo"
    );
    drop((a, b, c));
}
