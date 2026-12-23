use std::net::TcpStream;

use super::suporte::{
    abrir, conferir_painel, contem, enviar, ler_create_mob, receber_ate_marcador, selecionar,
    servidor_com_conversa,
};

fn quatro_sessoes() -> [TcpStream; 4] {
    let (bind, _repo) = servidor_com_conversa();
    let mut streams = [
        abrir(&bind, "teste01"),
        abrir(&bind, "teste02"),
        abrir(&bind, "teste03"),
        abrir(&bind, "teste04"),
    ];
    for stream in &mut streams {
        selecionar(stream);
    }
    ler_create_mob(&mut streams[0], 12, b"Guerreiro");
    ler_create_mob(&mut streams[1], 11, b"Ca\xe7adora");
    streams
}

#[test]
fn comandos_invalidos_respondem_painel_sem_entrega_e_mantem_sessao() {
    let mut streams = quatro_sessoes();
    let casos: [(usize, &[u8], &str, &[u8]); 6] = [
        (0, b"/g", "vazia", b""),
        (0, b"/w", "Uso", b""),
        (0, b"/w Ninguem oi", "Jogador", b"oi"),
        (0, b"/filtro talvez", "Uso", b"talvez"),
        (3, b"/p oi", "party", b"oi"),
        (3, b"/gu oi", "guilda", b"oi"),
    ];
    for (caso, (remetente, linha, trecho, corpo)) in casos.iter().enumerate() {
        enviar(&mut streams[*remetente], linha);
        conferir_painel(&mut streams[*remetente], trecho);
        let marcador = format!("__fim_erro_{caso}");
        let mut comando = b"/g ".to_vec();
        comando.extend_from_slice(marcador.as_bytes());
        enviar(&mut streams[*remetente], &comando);
        for (sessao, stream) in streams.iter_mut().enumerate() {
            let vistos = receber_ate_marcador(stream, marcador.as_bytes());
            if !corpo.is_empty() {
                assert!(
                    !contem(&vistos, corpo),
                    "sessão {sessao} recebeu {corpo:?} do caso {linha:?}"
                );
            }
        }
    }
    enviar(&mut streams[0], b"vivo");
    enviar(&mut streams[0], b"/g __fim_vivo");
    let vistos = receber_ate_marcador(&mut streams[0], b"__fim_vivo");
    assert_eq!(vistos, vec![b"vivo".to_vec()]);
}
