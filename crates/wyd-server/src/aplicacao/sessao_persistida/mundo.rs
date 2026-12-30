//! Integração do caso de uso de sessão com a presença no mundo do canal.

use std::sync::Arc;

use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::posicao::Ponto;

use super::{ErroSessaoPersistida, SessoesDoCanal};
use crate::dominio::cidade::{posicao_de_entrada, spawn_de_retorno};
use crate::dominio::teleporte::{destino_da_ponte_dev, PonteDeTeleporte, Teleporte};
use crate::porta::mundo::{CenaDePersonagens, PresencaNoMundo};

impl SessoesDoCanal {
    /// Injeta a presença no mundo usada para criar, mover e remover a entidade da sessão.
    #[must_use]
    pub fn com_mundo(mut self, presenca: Arc<dyn PresencaNoMundo>) -> Self {
        self.presenca = Some(presenca);
        self
    }

    /// Injeta a cena que recebe moeda e inventário sincronizados após persistência.
    #[must_use]
    pub fn com_cena(self, cena: Arc<dyn CenaDePersonagens>) -> Self {
        let _ = self.cena.set(cena);
        self
    }

    /// Registra a cena já compartilhada pelo listener do CPSock.
    pub(crate) fn definir_cena(&self, cena: Arc<dyn CenaDePersonagens>) {
        let _ = self.cena.get_or_init(|| cena);
    }

    /// Define o estado da ponte dev-only de teleporte (`ReqTeleport`).
    #[must_use]
    pub fn com_ponte_de_teleporte(mut self, ponte: PonteDeTeleporte) -> Self {
        self.ponte_teleporte = ponte;
        self
    }

    /// Aplica um passo ao personagem selecionado e avança a cena do canal.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Mundo`] quando não há presença injetada, a sessão não entrou no
    /// mundo ou o core recusou o passo.
    pub fn mover_personagem(
        &self,
        sessao: SessionId,
        destino: Ponto,
    ) -> Result<Ponto, ErroSessaoPersistida> {
        self.mover_com_passo(sessao, |presenca| presenca.mover(sessao, destino))
    }

    /// Aplica um passo com a velocidade autoritativa do personagem e avança a cena do canal.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Mundo`] quando não há presença injetada, a sessão não entrou no
    /// mundo ou o core recusou o passo.
    pub fn mover_personagem_com_velocidade(
        &self,
        sessao: SessionId,
        destino: Ponto,
        velocidade: u32,
    ) -> Result<Ponto, ErroSessaoPersistida> {
        self.mover_com_passo(sessao, |presenca| {
            presenca.mover_com_velocidade(sessao, destino, velocidade)
        })
    }

    fn mover_com_passo(
        &self,
        sessao: SessionId,
        passo: impl FnOnce(&dyn PresencaNoMundo) -> Result<Ponto, String>,
    ) -> Result<Ponto, ErroSessaoPersistida> {
        let presenca = self.presenca()?;
        let posicao = passo(presenca.as_ref()).map_err(ErroSessaoPersistida::Mundo)?;
        self.atualizar_na_conversa(sessao, posicao);
        self.atualizar_posicao_visivel(sessao, posicao);
        Ok(posicao)
    }

    /// Move o personagem imediatamente para `destino`, sem limite de passo nem avanço de tick.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Mundo`] quando não há presença injetada, a sessão não entrou no
    /// mundo ou o destino não pode ser aplicado.
    pub fn teleportar_personagem(
        &self,
        sessao: SessionId,
        destino: Ponto,
    ) -> Result<Teleporte, ErroSessaoPersistida> {
        let presenca = self.presenca()?;
        let teleporte = presenca
            .teleportar(sessao, destino)
            .map_err(ErroSessaoPersistida::Mundo)?;
        self.atualizar_na_conversa(sessao, teleporte.destino);
        self.atualizar_posicao_visivel(sessao, teleporte.destino);
        Ok(teleporte)
    }

    /// Reposiciona o personagem no spawn da última cidade de nascimento (D4=A) e devolve origem e
    /// destino.
    ///
    /// Usa a última cidade de nascimento observada por D5=T1; sem ela, a cidade de nascimento da
    /// posição atual; sem nenhuma, o spawn de Armia. Não altera HP, score nem inventário.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Mundo`] quando não há presença injetada, a sessão não entrou no
    /// mundo ou o destino não pode ser aplicado.
    pub fn reiniciar_personagem(
        &self,
        sessao: SessionId,
    ) -> Result<Teleporte, ErroSessaoPersistida> {
        let presenca = self.presenca()?;
        let origem = presenca
            .posicao(sessao)
            .map_err(ErroSessaoPersistida::Mundo)?;
        let destino = spawn_de_retorno(presenca.ultima_cidade(sessao), origem);
        self.teleportar_personagem(sessao, destino)
    }

    /// Aplica a ponte dev-only quando habilitada e a posição atual está em uma das duas rotas.
    ///
    /// Devolve `Ok(None)` quando a ponte está desligada ou a origem não tem rota.
    ///
    /// # Errors
    ///
    /// [`ErroSessaoPersistida::Mundo`] quando não há presença injetada, a sessão não entrou no
    /// mundo ou o teleporte não pode ser aplicado.
    pub fn teleportar_personagem_dev(
        &self,
        sessao: SessionId,
    ) -> Result<Option<Teleporte>, ErroSessaoPersistida> {
        if self.ponte_teleporte != PonteDeTeleporte::DevOnly {
            return Ok(None);
        }
        let presenca = self.presenca()?;
        let origem = presenca
            .posicao(sessao)
            .map_err(ErroSessaoPersistida::Mundo)?;
        let Some(destino) = destino_da_ponte_dev(origem) else {
            return Ok(None);
        };
        self.teleportar_personagem(sessao, destino).map(Some)
    }

    fn presenca(&self) -> Result<&Arc<dyn PresencaNoMundo>, ErroSessaoPersistida> {
        self.presenca
            .as_ref()
            .ok_or_else(|| ErroSessaoPersistida::Mundo(String::from("mundo ausente")))
    }

    pub(super) fn entrar_no_mundo(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
    ) -> Result<Option<PersonagemResumo>, ErroSessaoPersistida> {
        if self.presenca.is_none() && !self.tem_conversa() {
            return Ok(None);
        }
        let resumo = self
            .listar_personagens(conta)?
            .into_iter()
            .find(|item| item.character_id == personagem)
            .ok_or_else(|| {
                let motivo = format!("personagem {} ausente na listagem", personagem.get());
                if self.presenca.is_some() {
                    ErroSessaoPersistida::Mundo(motivo)
                } else {
                    ErroSessaoPersistida::Conversa(motivo)
                }
            })?;
        if let Some(presenca) = &self.presenca {
            presenca
                .entrar(sessao, conta, personagem, posicao_de_entrada(&resumo))
                .map_err(ErroSessaoPersistida::Mundo)?;
            presenca.registrar_ultima_cidade(sessao, resumo.last_city);
            let attack_run = crate::dominio::velocidade::attack_run_com_montaria(
                resumo.current_score.attack_run,
                resumo.equip[14].index > 0,
            );
            self.attack_runs
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .insert(sessao, attack_run);
        }
        Ok(Some(resumo))
    }

    pub(super) fn sair_do_mundo(&self, sessao: SessionId) {
        self.attack_runs
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&sessao);
        if let Some(presenca) = &self.presenca {
            presenca.sair(sessao);
        }
    }
}
