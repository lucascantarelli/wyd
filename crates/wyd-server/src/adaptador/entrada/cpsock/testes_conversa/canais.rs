use std::net::TcpStream;

use super::suporte::{
    abrir, conferir_painel, contem, enviar, ler_create_mob, receber_ate_marcador, rodar_canal,
    selecionar, servidor_com_conversa,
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
fn local_grito_global_party_e_guilda_respeitam_alcance() {
    let mut streams = quatro_sessoes();
    let casos: [(&[u8], &[u8], &[usize]); 5] = [
        (b"Oi local", b"Oi local", &[0, 1]),
        (b"/s Grito", b"Grito", &[0, 1, 2]),
        (b"/g Global", b"Global", &[0, 1, 2, 3]),
        (b"/p Party", b"Party", &[0, 1]),
        (b"/gu Guilda", b"Guilda", &[0, 1]),
    ];
    for (indice, (comando, texto, esperado)) in casos.iter().enumerate() {
        let marcador = format!("__fim_{indice}");
        let vistos = rodar_canal(&mut streams, 0, comando, marcador.as_bytes());
        for (sessao, visto) in vistos.iter().enumerate() {
            assert_eq!(
                contem(visto, texto),
                esperado.contains(&sessao),
                "canal {comando:?} na sessão {sessao}"
            );
        }
    }
}

#[test]
fn sussurro_entrega_so_ao_par_e_nao_ao_remetente() {
    let mut streams = quatro_sessoes();
    let vistos = rodar_canal(&mut streams, 0, b"/w Guerreiro segredo", b"__fim_sussurro");
    assert!(contem(&vistos[1], b"segredo"));
    for (sessao, visto) in vistos.iter().enumerate().filter(|(s, _)| *s != 1) {
        assert!(!contem(visto, b"segredo"), "sessão {sessao}");
    }
}

#[test]
fn gm_so_para_staff_e_jogador_comum_recebe_recusa() {
    let mut streams = quatro_sessoes();
    let vistos = rodar_canal(&mut streams, 2, b"/gm equipe", b"__fim_gm");
    assert!(contem(&vistos[2], b"equipe"));
    for sessao in [0, 1, 3] {
        assert!(!contem(&vistos[sessao], b"equipe"), "sessão {sessao}");
    }

    enviar(&mut streams[0], b"/gm tentativa");
    conferir_painel(&mut streams[0], "equipe");
    let marcador = b"__fim_gm_comum";
    enviar(&mut streams[0], b"/g __fim_gm_comum");
    for (sessao, stream) in streams.iter_mut().enumerate() {
        let vistos = receber_ate_marcador(stream, marcador);
        assert!(!contem(&vistos, b"tentativa"), "sessão {sessao}");
    }
}

#[test]
fn mute_silencia_autor_so_no_local_e_unmute_libera() {
    let mut streams = quatro_sessoes();
    enviar(&mut streams[0], b"/mute Guerreiro");
    conferir_painel(&mut streams[0], "silenciado");

    let vistos = rodar_canal(&mut streams, 1, b"local-mudo", b"__fim_mute");
    assert!(!contem(&vistos[0], b"local-mudo"));
    assert!(contem(&vistos[1], b"local-mudo"));
    assert!(!contem(&vistos[2], b"local-mudo"));

    let vistos = rodar_canal(&mut streams, 1, b"/g global-visivel", b"__fim_mute_g");
    for (sessao, visto) in vistos.iter().enumerate() {
        assert!(contem(visto, b"global-visivel"), "sessão {sessao}");
    }

    enviar(&mut streams[0], b"/unmute Guerreiro");
    conferir_painel(&mut streams[0], "liberado");
    let vistos = rodar_canal(&mut streams, 1, b"local-livre", b"__fim_unmute");
    assert!(contem(&vistos[0], b"local-livre"));
    assert!(contem(&vistos[1], b"local-livre"));
}

#[test]
fn filtro_substitui_para_quem_filtra_e_preserva_original_desligado() {
    let mut streams = quatro_sessoes();
    enviar(&mut streams[1], b"/filtro off");
    conferir_painel(&mut streams[1], "desligado");

    let vistos = rodar_canal(&mut streams, 1, b"/g idiota", b"__fim_filtro_off");
    assert!(contem(&vistos[0], b"******"));
    assert!(contem(&vistos[1], b"idiota"));
    assert!(contem(&vistos[2], b"******"));
    assert!(contem(&vistos[3], b"******"));

    enviar(&mut streams[1], b"/filtro on");
    conferir_painel(&mut streams[1], "ligado");
    let vistos = rodar_canal(&mut streams, 1, b"/g merda", b"__fim_filtro_on");
    for (sessao, visto) in vistos.iter().enumerate() {
        assert!(contem(visto, b"*****"), "sessão {sessao}");
    }
}

#[test]
fn linha_social_cp1252_preserva_bytes_entre_sessoes() {
    let mut streams = quatro_sessoes();
    let texto = b"Ol\xe1, Ca\xe7adora";
    let vistos = rodar_canal(&mut streams, 0, texto, b"__fim_cp1252");
    assert!(contem(&vistos[0], texto));
    assert!(contem(&vistos[1], texto));
    assert!(!contem(&vistos[2], texto));
}
