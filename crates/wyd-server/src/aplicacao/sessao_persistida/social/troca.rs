//! Caso de uso de troca entre jogadores (`G-06`) sobre a sessão persistida.

use wyd_core::dominio::troca::{montar_troca, Confirmacao, ErroDeTroca, OfertaDeTroca};
use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::{ItemResumo, PersonagemResumo};
use wyd_core::modelo::troca::{LadoDaTroca, TrocaEntrePersonagens};
use wyd_core::porta::core_repository::StoreError;

use super::super::{ErroSessaoPersistida, SessoesDoCanal};

/// Resultado de confirmar uma oferta de troca.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoDaTroca {
    /// Ainda falta a confirmação do outro lado.
    Aguardando,
    /// Os dois lados confirmaram e a transferência atômica foi persistida.
    Efetivada(Box<TrocaEntrePersonagens>),
}

impl SessoesDoCanal {
    fn personagem_da_sessao(
        &self,
        sessao: SessionId,
    ) -> Result<PersonagemResumo, ErroSessaoPersistida> {
        let snapshot = self
            .repositorio
            .carregar_sessao(sessao)
            .map_err(ErroSessaoPersistida::Persistencia)?
            .ok_or(ErroSessaoPersistida::Persistencia(StoreError::NotFound))?;
        if !snapshot.esta_viva() {
            return Err(ErroSessaoPersistida::Troca(ErroDeTroca::SessaoInvalida));
        }
        let personagem = snapshot.character_id.ok_or(ErroSessaoPersistida::Troca(
            ErroDeTroca::ParticipanteInvalido,
        ))?;
        let lista = self
            .repositorio
            .listar_personagens(snapshot.account_id)
            .map_err(ErroSessaoPersistida::Persistencia)?;
        lista
            .into_iter()
            .find(|resumo| resumo.character_id == personagem)
            .ok_or(ErroSessaoPersistida::Troca(
                ErroDeTroca::ParticipanteInvalido,
            ))
    }

    /// Moeda atualmente reservada pela sessão em uma troca ativa.
    #[must_use]
    pub fn moeda_reservada(&self, sessao: SessionId) -> i64 {
        let agora = self.agora_ms();
        self.trocas
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .moeda_reservada_em(sessao, agora)
    }

    /// Recusa um saldo que ficaria abaixo do ouro reservado pela troca ativa.
    pub(crate) fn validar_moeda_nao_reservada(
        &self,
        sessao: SessionId,
        moeda_resultante: i64,
    ) -> Result<(), ErroSessaoPersistida> {
        if moeda_resultante < self.moeda_reservada(sessao) {
            return Err(ErroSessaoPersistida::Troca(ErroDeTroca::MoedaReservada));
        }
        Ok(())
    }

    /// Envia um pedido de troca entre duas sessões.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroSessaoPersistida::Troca`] com a recusa da regra.
    pub fn troca_pedir(&self, de: SessionId, para: SessionId) -> Result<(), ErroSessaoPersistida> {
        let agora = self.agora_ms();
        self.trocas
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .pedir(de, para, agora)
            .map_err(ErroSessaoPersistida::from)
    }

    /// Recusa um pedido pendente; devolve `true` quando havia pedido.
    pub fn troca_recusar(&self, de: SessionId, para: SessionId) -> bool {
        let agora = self.agora_ms();
        self.trocas
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .recusar(de, para, agora)
    }

    /// Aceita um pedido e abre a sessão de troca, devolvendo seu identificador.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroSessaoPersistida::Troca`] com a recusa da regra.
    pub fn troca_aceitar(
        &self,
        de: SessionId,
        para: SessionId,
    ) -> Result<u64, ErroSessaoPersistida> {
        let agora = self.agora_ms();
        self.trocas
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .aceitar(de, para, agora)
            .map_err(ErroSessaoPersistida::from)
    }

    /// Atualiza a oferta do participante na sessão de troca ativa.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroSessaoPersistida::Troca`] quando não há sessão, o
    /// personagem não confere ou a oferta é inválida.
    pub fn troca_ofertar(
        &self,
        sessao: SessionId,
        oferta: OfertaDeTroca,
    ) -> Result<(), ErroSessaoPersistida> {
        let id = self
            .trocas
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .sessao_de(sessao)
            .ok_or(ErroSessaoPersistida::Troca(ErroDeTroca::SessaoInvalida))?;
        let personagem = self.personagem_da_sessao(sessao)?;
        let agora = self.agora_ms();
        self.trocas
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .ofertar(id, sessao, oferta, &personagem, agora)
            .map_err(ErroSessaoPersistida::from)
    }

    /// Confirma a oferta atual; quando os dois lados confirmam, monta o plano e
    /// o executa atomicamente pela porta do repositório.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroSessaoPersistida::Troca`] para recusa de regra e
    /// [`ErroSessaoPersistida::Persistencia`] quando a transação atômica falha.
    pub fn troca_confirmar(
        &self,
        sessao: SessionId,
    ) -> Result<ResultadoDaTroca, ErroSessaoPersistida> {
        let agora = self.agora_ms();
        let pronta = {
            let mut trocas = self
                .trocas
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let id = trocas
                .sessao_de(sessao)
                .ok_or(ErroSessaoPersistida::Troca(ErroDeTroca::SessaoInvalida))?;
            let confirmacao = trocas
                .confirmar(id, sessao, agora)
                .map_err(ErroSessaoPersistida::from)?;
            if confirmacao != Confirmacao::Pronta {
                return Ok(ResultadoDaTroca::Aguardando);
            }
            let aberta = trocas
                .sessao(id)
                .cloned()
                .ok_or(ErroSessaoPersistida::Troca(ErroDeTroca::SessaoInvalida))?;
            trocas.encerrar(id);
            aberta
        };
        let [a, b] = pronta.participantes();
        let personagem_a = self.personagem_da_sessao(a)?;
        let personagem_b = self.personagem_da_sessao(b)?;
        let oferta_a = pronta
            .oferta(0)
            .cloned()
            .ok_or(ErroSessaoPersistida::Troca(ErroDeTroca::SessaoInvalida))?;
        let oferta_b = pronta
            .oferta(1)
            .cloned()
            .ok_or(ErroSessaoPersistida::Troca(ErroDeTroca::SessaoInvalida))?;
        let mut plano = montar_troca(&personagem_a, &personagem_b, &oferta_a, &oferta_b)
            .map_err(ErroSessaoPersistida::from)?;
        plano.a.sessao = a;
        plano.b.sessao = b;
        self.repositorio
            .aplicar_troca_entre_jogadores(plano.clone())
            .map_err(ErroSessaoPersistida::Persistencia)?;
        self.sincronizar_troca_na_cena(&personagem_a, &personagem_b, &plano);
        Ok(ResultadoDaTroca::Efetivada(Box::new(plano)))
    }

    fn sincronizar_troca_na_cena(
        &self,
        personagem_a: &PersonagemResumo,
        personagem_b: &PersonagemResumo,
        plano: &TrocaEntrePersonagens,
    ) {
        let Some(cena) = self.cena.get() else {
            return;
        };
        cena.sincronizar_personagem(plano.a.sessao, &resumo_apos_troca(personagem_a, &plano.a));
        cena.sincronizar_personagem(plano.b.sessao, &resumo_apos_troca(personagem_b, &plano.b));
    }

    /// Cancela a sessão de troca do participante; devolve o outro participante.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroSessaoPersistida::Troca`] quando não há sessão ativa.
    pub fn troca_cancelar(&self, sessao: SessionId) -> Result<SessionId, ErroSessaoPersistida> {
        let mut trocas = self
            .trocas
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let id = trocas
            .sessao_de(sessao)
            .ok_or(ErroSessaoPersistida::Troca(ErroDeTroca::SessaoInvalida))?;
        trocas
            .cancelar(id, sessao)
            .map_err(ErroSessaoPersistida::from)
    }
}

fn resumo_apos_troca(personagem: &PersonagemResumo, lado: &LadoDaTroca) -> PersonagemResumo {
    let mut resumo = personagem.clone();
    resumo.coin = lado.moeda_depois;
    for mudanca in &lado.itens {
        if let Some(slot) = resumo.carry.get_mut(usize::from(mudanca.slot)) {
            *slot = mudanca.after_item.unwrap_or(ItemResumo::VAZIO);
        }
    }
    resumo
}
