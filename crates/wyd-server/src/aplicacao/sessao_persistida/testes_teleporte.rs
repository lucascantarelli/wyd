use std::sync::{Arc, Mutex};

use super::testes_limpeza::{servico, RelatorioFalso, RepositorioFalso};
use super::*;
use crate::dominio::conversa::{MotivoIgnorado, PresencaDeChat, ResultadoDeChat};
use crate::dominio::teleporte::{PonteDeTeleporte, Teleporte};
use crate::porta::conversa::{ConversaNoCanal, DestinoDeChat};
use crate::porta::mundo::PresencaNoMundo;
use wyd_core::modelo::id::AccountId;
use wyd_core::modelo::posicao::Ponto;

#[derive(Default)]
struct PresencaFalsa {
    teleportes: Mutex<Vec<(SessionId, Ponto)>>,
    posicoes: Mutex<Vec<(SessionId, Ponto)>>,
    ultima_cidade: Mutex<Vec<(SessionId, i16)>>,
}

impl PresencaNoMundo for PresencaFalsa {
    fn entrar(
        &self,
        sessao: SessionId,
        _conta: AccountId,
        _personagem: CharacterId,
        posicao: Ponto,
    ) -> Result<(), String> {
        self.posicoes
            .lock()
            .expect("posições")
            .push((sessao, posicao));
        Ok(())
    }

    fn sair(&self, _sessao: SessionId) {}

    fn mover(&self, _sessao: SessionId, destino: Ponto) -> Result<Ponto, String> {
        Ok(destino)
    }

    fn mover_com_velocidade(
        &self,
        _sessao: SessionId,
        destino: Ponto,
        _velocidade: u32,
    ) -> Result<Ponto, String> {
        Ok(destino)
    }

    fn posicao(&self, sessao: SessionId) -> Result<Ponto, String> {
        self.posicoes
            .lock()
            .expect("posições")
            .iter()
            .rev()
            .find(|(item, _)| *item == sessao)
            .map(|(_, posicao)| *posicao)
            .ok_or_else(|| String::from("sessão sem entidade no mundo"))
    }

    fn ultima_cidade(&self, sessao: SessionId) -> Option<i16> {
        self.ultima_cidade
            .lock()
            .expect("última cidade")
            .iter()
            .rev()
            .find(|(item, _)| *item == sessao)
            .map(|(_, cidade)| *cidade)
    }

    fn teleportar(&self, sessao: SessionId, destino: Ponto) -> Result<Teleporte, String> {
        let origem = self.posicao(sessao)?;
        self.teleportes
            .lock()
            .expect("teleportes")
            .push((sessao, destino));
        self.posicoes
            .lock()
            .expect("posições")
            .push((sessao, destino));
        Ok(Teleporte { origem, destino })
    }
}

#[derive(Default)]
struct ConversaFalsa {
    posicoes: Mutex<Vec<(SessionId, Ponto)>>,
}

impl ConversaNoCanal for ConversaFalsa {
    fn entrar(&self, _sessao: SessionId, _destino: Arc<dyn DestinoDeChat>) {}

    fn sair(&self, _sessao: SessionId) {}

    fn registrar(&self, _sessao: SessionId, _presenca: PresencaDeChat) {}

    fn atualizar_posicao(&self, sessao: SessionId, posicao: Ponto) {
        self.posicoes
            .lock()
            .expect("posições da conversa")
            .push((sessao, posicao));
    }

    fn processar(&self, _sessao: SessionId, _linha: &[u8]) -> Result<ResultadoDeChat, String> {
        Ok(ResultadoDeChat::Ignorado(MotivoIgnorado::Comando))
    }
}

#[test]
fn teleportar_personagem_dev_move_atualiza_conversa_e_usa_a_rota() {
    let sessao = SessionId::novo(7);
    let repo = Arc::new(RepositorioFalso::sem_sessao());
    let presenca = Arc::new(PresencaFalsa::default());
    let conversa = Arc::new(ConversaFalsa::default());
    presenca
        .entrar(
            sessao,
            AccountId::novo(1),
            CharacterId::novo(2),
            Ponto::novo(2116, 2100),
        )
        .expect("entrar no mundo");
    let servico = servico(repo, Arc::new(RelatorioFalso::default()))
        .com_mundo(presenca.clone())
        .com_conversa(conversa.clone())
        .com_ponte_de_teleporte(PonteDeTeleporte::DevOnly);

    let teleporte = servico
        .teleportar_personagem_dev(sessao)
        .expect("teleporte da ponte")
        .expect("rota dev-only");

    assert_eq!(
        teleporte,
        Teleporte {
            origem: Ponto::novo(2116, 2100),
            destino: Ponto::novo(1044, 1724),
        }
    );
    assert_eq!(
        presenca.teleportes.lock().expect("teleportes").as_slice(),
        &[(sessao, Ponto::novo(1044, 1724))]
    );
    assert_eq!(
        conversa.posicoes.lock().expect("conversa").as_slice(),
        &[(sessao, Ponto::novo(1044, 1724))],
        "posição da conversa acompanha o teleporte"
    );
}

#[test]
fn reiniciar_personagem_usa_ultima_cidade_e_atualiza_conversa() {
    let sessao = SessionId::novo(7);
    let repo = Arc::new(RepositorioFalso::sem_sessao());
    let presenca = Arc::new(PresencaFalsa::default());
    let conversa = Arc::new(ConversaFalsa::default());
    presenca
        .entrar(
            sessao,
            AccountId::novo(1),
            CharacterId::novo(2),
            Ponto::novo(2100, 2040),
        )
        .expect("entrar no mundo");
    presenca
        .ultima_cidade
        .lock()
        .expect("última cidade")
        .push((sessao, 3));
    let servico = servico(repo, Arc::new(RelatorioFalso::default()))
        .com_mundo(presenca.clone())
        .com_conversa(conversa.clone());

    let teleporte = servico
        .reiniciar_personagem(sessao)
        .expect("restart com mundo");

    assert_eq!(
        teleporte,
        Teleporte {
            origem: Ponto::novo(2100, 2040),
            destino: Ponto::novo(3652, 3122),
        }
    );
    assert_eq!(
        presenca.teleportes.lock().expect("teleportes").as_slice(),
        &[(sessao, Ponto::novo(3652, 3122))]
    );
    assert_eq!(
        conversa.posicoes.lock().expect("conversa").as_slice(),
        &[(sessao, Ponto::novo(3652, 3122))],
        "posição da conversa acompanha o restart"
    );
}

#[test]
fn reiniciar_personagem_em_noatum_sem_ultima_cidade_usa_armia() {
    let sessao = SessionId::novo(7);
    let presenca = Arc::new(PresencaFalsa::default());
    presenca
        .entrar(
            sessao,
            AccountId::novo(1),
            CharacterId::novo(2),
            Ponto::novo(1050, 1706),
        )
        .expect("entrar no mundo");
    let servico = servico(
        Arc::new(RepositorioFalso::sem_sessao()),
        Arc::new(RelatorioFalso::default()),
    )
    .com_mundo(presenca.clone());
    let teleporte = servico
        .reiniciar_personagem(sessao)
        .expect("restart sem cidade de nascimento");
    assert_eq!(teleporte.destino, Ponto::novo(2096, 2096));
}

#[test]
fn teleporte_dev_desligado_nao_move_nem_atualiza_conversa() {
    let sessao = SessionId::novo(7);
    let repo = Arc::new(RepositorioFalso::sem_sessao());
    let presenca = Arc::new(PresencaFalsa::default());
    let conversa = Arc::new(ConversaFalsa::default());
    presenca
        .entrar(
            sessao,
            AccountId::novo(1),
            CharacterId::novo(2),
            Ponto::novo(2116, 2100),
        )
        .expect("entrar no mundo");
    let servico = servico(repo, Arc::new(RelatorioFalso::default()))
        .com_mundo(presenca.clone())
        .com_conversa(conversa.clone());

    assert_eq!(
        servico
            .teleportar_personagem_dev(sessao)
            .expect("ponte desligada"),
        None
    );
    assert!(presenca.teleportes.lock().expect("teleportes").is_empty());
    assert!(conversa.posicoes.lock().expect("conversa").is_empty());
}
