//! Testes da visibilidade de vida e posição no party (`RF-PTY-005`).

use std::sync::{Arc, Mutex};

use wyd_core::dominio::party::EstadoDoMembro;
use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::posicao::Ponto;

use super::testes_social::RepoSocial;
use super::SessoesDoCanal;
use crate::dominio::canal::Canal;
use crate::porta::party::VisibilidadeDeParty;

#[derive(Default)]
struct VisibilidadeFalsa {
    entregas: Mutex<Vec<(SessionId, SessionId, EstadoDoMembro)>>,
}

impl VisibilidadeDeParty for VisibilidadeFalsa {
    fn entregar(&self, de: SessionId, para: SessionId, estado: &EstadoDoMembro) {
        self.entregas
            .lock()
            .expect("entregas")
            .push((de, para, *estado));
    }
}

fn estado(hp: i32, hp_max: i32, x: i32, y: i32) -> EstadoDoMembro {
    EstadoDoMembro {
        hp,
        hp_max,
        posicao: Ponto::novo(x, y),
    }
}

fn servico(porta: &Arc<VisibilidadeFalsa>) -> SessoesDoCanal {
    SessoesDoCanal::nova(
        Arc::new(RepoSocial::new()),
        Canal::novo(1, 1).expect("canal"),
    )
    .com_visibilidade_de_party(Arc::clone(porta) as Arc<dyn VisibilidadeDeParty>)
}

fn entregas(porta: &VisibilidadeFalsa) -> Vec<(SessionId, SessionId, EstadoDoMembro)> {
    porta.entregas.lock().expect("entregas").clone()
}

#[test]
fn entrada_no_party_entrega_vida_e_posicao_so_aos_membros_do_grupo() {
    let (a, b, c) = (SessionId::novo(1), SessionId::novo(2), SessionId::novo(3));
    let porta = Arc::new(VisibilidadeFalsa::default());
    let app = servico(&porta);
    let estado_a = estado(80, 100, 100, 200);
    let estado_b = estado(60, 90, 300, 400);
    let estado_c = estado(50, 70, 500, 600);
    app.party_atualizar_estado(a, estado_a);
    app.party_atualizar_estado(b, estado_b);
    app.party_atualizar_estado(c, estado_c);
    assert!(
        entregas(&porta).is_empty(),
        "fora de grupo ninguém recebe o estado"
    );

    app.party_convidar(a, b).expect("convite B");
    app.party_aceitar(a, b).expect("aceite B");
    let mut atuais = entregas(&porta);
    assert_eq!(atuais.len(), 2, "A e B recebem o estado um do outro");
    assert!(atuais.contains(&(a, b, estado_a)));
    assert!(atuais.contains(&(b, a, estado_b)));
    assert!(
        atuais.iter().all(|(de, para, _)| *de != c && *para != c),
        "sessão fora do grupo não participa"
    );

    app.party_convidar(a, c).expect("convite C");
    app.party_aceitar(a, c).expect("aceite C");
    atuais = entregas(&porta);
    assert_eq!(atuais.len(), 6, "C recebe A/B e A/B recebem C");
    assert!(atuais.contains(&(a, c, estado_a)));
    assert!(atuais.contains(&(b, c, estado_b)));
    assert!(atuais.contains(&(c, a, estado_c)));
    assert!(atuais.contains(&(c, b, estado_c)));

    let estado_a_novo = estado(75, 100, 120, 220);
    app.party_atualizar_estado(a, estado_a_novo);
    let novas = entregas(&porta);
    assert_eq!(novas.len(), 8);
    assert!(novas.contains(&(a, b, estado_a_novo)));
    assert!(novas.contains(&(a, c, estado_a_novo)));
    assert!(
        novas.iter().all(|(de, para, _)| !(*de == a && *para == a)),
        "o próprio membro não recebe a própria atualização"
    );
}

#[test]
fn saida_do_party_interrompe_entrega_de_vida_e_posicao() {
    let (a, b, c) = (SessionId::novo(1), SessionId::novo(2), SessionId::novo(3));
    let porta = Arc::new(VisibilidadeFalsa::default());
    let app = servico(&porta);
    let estado_a = estado(80, 100, 100, 200);
    let estado_b = estado(60, 90, 300, 400);
    let estado_c = estado(50, 70, 500, 600);
    app.party_atualizar_estado(a, estado_a);
    app.party_atualizar_estado(b, estado_b);
    app.party_atualizar_estado(c, estado_c);
    app.party_convidar(a, b).expect("convite B");
    app.party_aceitar(a, b).expect("aceite B");
    app.party_convidar(a, c).expect("convite C");
    app.party_aceitar(a, c).expect("aceite C");

    app.party_sair(b).expect("saída de B");
    let antes = entregas(&porta).len();
    let estado_a_novo = estado(70, 100, 140, 240);
    app.party_atualizar_estado(a, estado_a_novo);
    let depois = entregas(&porta);
    assert_eq!(depois.len(), antes + 1, "só C continua recebendo A");
    let novas = &depois[antes..];
    assert_eq!(novas, &[(a, c, estado_a_novo)]);
    assert!(
        !novas.iter().any(|(_, para, _)| *para == b),
        "quem saiu deixa de receber"
    );

    let antes = depois.len();
    app.party_atualizar_estado(b, estado(55, 90, 310, 410));
    assert_eq!(
        entregas(&porta).len(),
        antes,
        "quem saiu não entrega mais para o grupo"
    );

    app.party_expulsar(a, c).expect("expulsar C");
    let antes = entregas(&porta).len();
    app.party_atualizar_estado(a, estado(65, 100, 160, 260));
    assert_eq!(
        entregas(&porta).len(),
        antes,
        "sem outros membros não há entrega"
    );
}
