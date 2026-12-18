use super::*;

fn participante(id: u64, nome: &str, x: i32, y: i32) -> ParticipanteDeChat {
    ParticipanteDeChat {
        sessao: SessionId::novo(id),
        nome: nome.as_bytes().to_vec(),
        posicao: Ponto::novo(x, y),
        party: None,
        guilda: None,
        staff: false,
        filtro_ativo: true,
        mudos: Vec::new(),
    }
}

fn sessoes(destinos: &[SessionId]) -> Vec<u64> {
    let mut ids: Vec<u64> = destinos.iter().map(|id| id.get()).collect();
    ids.sort_unstable();
    ids
}

#[test]
fn classifica_canais_comandos_e_ignorados() {
    assert_eq!(
        classificar(b"ola"),
        MensagemDeChat::Canal {
            canal: CanalDeChat::Local,
            alvo: None,
            texto: b"ola"
        }
    );
    assert_eq!(
        classificar(b"/g oi"),
        MensagemDeChat::Canal {
            canal: CanalDeChat::Global,
            alvo: None,
            texto: b"oi"
        }
    );
    assert_eq!(
        classificar(b"/p  oi  "),
        MensagemDeChat::Canal {
            canal: CanalDeChat::Party,
            alvo: None,
            texto: b"oi"
        }
    );
    assert_eq!(
        classificar(b"/GU oi"),
        MensagemDeChat::Canal {
            canal: CanalDeChat::Guilda,
            alvo: None,
            texto: b"oi"
        }
    );
    assert_eq!(
        classificar(b"/s oi"),
        MensagemDeChat::Canal {
            canal: CanalDeChat::Grito,
            alvo: None,
            texto: b"oi"
        }
    );
    assert_eq!(
        classificar(b"/gm oi"),
        MensagemDeChat::Canal {
            canal: CanalDeChat::Gm,
            alvo: None,
            texto: b"oi"
        }
    );
    assert_eq!(
        classificar(b"/w Joao segredo"),
        MensagemDeChat::Canal {
            canal: CanalDeChat::Sussurro,
            alvo: Some(b"Joao"),
            texto: b"segredo"
        }
    );
    assert_eq!(classificar(b""), MensagemDeChat::Vazia);
    assert_eq!(classificar(b"   \t"), MensagemDeChat::Vazia);
    assert_eq!(classificar(b"/cp"), MensagemDeChat::Ignorada);
    assert_eq!(classificar(b"/srv 2"), MensagemDeChat::Ignorada);
}

#[test]
fn comandos_de_estado_e_uso_invalido() {
    assert_eq!(
        classificar(b"/mute Joao"),
        MensagemDeChat::Comando(ComandoDeChat::Mute(b"Joao"))
    );
    assert_eq!(
        classificar(b"/unmute Joao"),
        MensagemDeChat::Comando(ComandoDeChat::Unmute(b"Joao"))
    );
    assert_eq!(
        classificar(b"/filtro OFF"),
        MensagemDeChat::Comando(ComandoDeChat::Filtro(false))
    );
    assert_eq!(
        classificar(b"/filtro on"),
        MensagemDeChat::Comando(ComandoDeChat::Filtro(true))
    );
    for linha in [
        &b"/g"[..],
        &b"/g   "[..],
        &b"/w"[..],
        &b"/w Joao"[..],
        &b"/mute"[..],
        &b"/filtro talvez"[..],
    ] {
        assert!(
            matches!(
                classificar(linha),
                MensagemDeChat::Recusada(RecusaDeChat::TextoVazio | RecusaDeChat::UsoInvalido)
            ),
            "linha {linha:?}"
        );
    }
}

#[test]
fn preserva_cp1252_no_texto_do_canal() {
    let linha = b"/g Ol\xe1, Ca\xe7adora";
    let MensagemDeChat::Canal { texto, .. } = classificar(linha) else {
        panic!("canal esperado");
    };
    assert_eq!(texto, b"Ol\xe1, Ca\xe7adora");
}

#[test]
fn local_e_grito_respeitam_o_raio_e_global_alcanca_todos() {
    let autor = participante(1, "A", 0, 0);
    let perto = participante(2, "B", 10, 0);
    let grito = participante(3, "C", 30, 0);
    let longe = participante(4, "D", 100, 0);
    let todos = [&autor, &perto, &grito, &longe];
    let participantes: Vec<ParticipanteDeChat> = todos.into_iter().cloned().collect();

    let local =
        selecionar_destinatarios(CanalDeChat::Local, &autor, None, &participantes).expect("local");
    assert_eq!(sessoes(&local), vec![1, 2]);
    let ampliado =
        selecionar_destinatarios(CanalDeChat::Grito, &autor, None, &participantes).expect("grito");
    assert_eq!(sessoes(&ampliado), vec![1, 2, 3]);
    let global = selecionar_destinatarios(CanalDeChat::Global, &autor, None, &participantes)
        .expect("global");
    assert_eq!(sessoes(&global), vec![1, 2, 3, 4]);
}

#[test]
fn party_guilda_sussurro_e_gm_usam_vinculo_e_papel() {
    let mut autor = participante(1, "A", 0, 0);
    autor.party = Some(7);
    autor.guilda = Some(9);
    let mut par = participante(2, "B", 100, 0);
    par.party = Some(7);
    par.guilda = Some(9);
    let mut outro = participante(3, "C", 100, 0);
    outro.party = Some(8);
    outro.guilda = Some(10);
    outro.staff = true;
    let participantes = vec![autor.clone(), par, outro];

    let party =
        selecionar_destinatarios(CanalDeChat::Party, &autor, None, &participantes).expect("party");
    assert_eq!(sessoes(&party), vec![1, 2]);
    let guilda = selecionar_destinatarios(CanalDeChat::Guilda, &autor, None, &participantes)
        .expect("guilda");
    assert_eq!(sessoes(&guilda), vec![1, 2]);
    let sussurro =
        selecionar_destinatarios(CanalDeChat::Sussurro, &autor, Some(b"b"), &participantes)
            .expect("sussurro");
    assert_eq!(sessoes(&sussurro), vec![2]);
    assert_eq!(
        selecionar_destinatarios(CanalDeChat::Sussurro, &autor, Some(b"X"), &participantes),
        Err(RecusaDeChat::DestinoAusente)
    );
    assert_eq!(
        selecionar_destinatarios(CanalDeChat::Gm, &autor, None, &participantes),
        Err(RecusaDeChat::SemPermissao)
    );
    let staff = selecionar_destinatarios(CanalDeChat::Gm, &participantes[2], None, &participantes)
        .expect("gm");
    assert_eq!(sessoes(&staff), vec![3]);

    let sem_vinculo = participante(4, "D", 0, 0);
    assert_eq!(
        selecionar_destinatarios(CanalDeChat::Party, &sem_vinculo, None, &participantes),
        Err(RecusaDeChat::SemParty)
    );
    assert_eq!(
        selecionar_destinatarios(CanalDeChat::Guilda, &sem_vinculo, None, &participantes),
        Err(RecusaDeChat::SemGuilda)
    );
}

#[test]
fn mute_silencia_autor_so_no_local_para_quem_bloqueou() {
    let mut autor = participante(1, "Caçadora", 0, 0);
    autor.nome = b"Ca\xe7adora".to_vec();
    let mut bloqueou = participante(2, "B", 10, 0);
    bloqueou.mudos.push(nome_chave(b"CA\xc7ADORA"));
    let livre = participante(3, "C", 10, 0);
    let participantes = vec![autor.clone(), bloqueou, livre];

    let local =
        selecionar_destinatarios(CanalDeChat::Local, &autor, None, &participantes).expect("local");
    assert_eq!(sessoes(&local), vec![1, 3]);
    let global = selecionar_destinatarios(CanalDeChat::Global, &autor, None, &participantes)
        .expect("global");
    assert_eq!(sessoes(&global), vec![1, 2, 3]);
}

#[test]
fn filtro_substitui_termos_sem_alterar_original() {
    let termos = vec![b"idiota".to_vec(), b"merda".to_vec()];
    let original = b"Seu IDIOTA, que merda!";
    let filtrado = filtrar(original, &termos);
    assert_eq!(filtrado, b"Seu ******, que *****!".to_vec());
    assert_eq!(original, b"Seu IDIOTA, que merda!");
    assert_eq!(filtrar(b"Ca\xe7adora", &termos), b"Ca\xe7adora".to_vec());
}
