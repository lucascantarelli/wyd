//! Registro de pedidos e sessões de troca ().

use std::collections::BTreeMap;

use crate::modelo::id::SessionId;
use crate::modelo::personagem::PersonagemResumo;

use super::{
    validar_oferta, Confirmacao, ErroDeTroca, OfertaDeTroca, PedidoDeTroca, SessaoDeTroca,
    JANELA_DE_TROCA_MS, PRAZO_PEDIDO_MS,
};

/// Registro de pedidos e sessões de troca do processo; puro, sem IO.
#[derive(Debug, Clone, Default)]
pub struct Trocas {
    proximo_id: u64,
    pedidos: Vec<PedidoDeTroca>,
    sessoes: BTreeMap<u64, SessaoDeTroca>,
    por_participante: BTreeMap<SessionId, u64>,
}

impl Trocas {
    /// Cria um registro vazio.
    #[must_use]
    pub fn novo() -> Self {
        Self::default()
    }

    fn limpar_expirados(&mut self, agora_ms: u64) {
        self.pedidos
            .retain(|pedido| agora_ms.saturating_sub(pedido.criado_em_ms) < PRAZO_PEDIDO_MS);
        let expiradas: Vec<u64> = self
            .sessoes
            .iter()
            .filter(|(_, sessao)| agora_ms >= sessao.expira_em_ms)
            .map(|(id, _)| *id)
            .collect();
        for id in expiradas {
            self.remover_sessao(id);
        }
    }

    fn remover_sessao(&mut self, id: u64) -> Option<SessaoDeTroca> {
        let sessao = self.sessoes.remove(&id)?;
        for participante in sessao.participantes {
            if self.por_participante.get(&participante) == Some(&id) {
                self.por_participante.remove(&participante);
            }
        }
        Some(sessao)
    }

    /// Envia um pedido de troca para outro personagem.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroDeTroca`] para si mesmo ou quando qualquer um dos dois já
    /// está em pedido/sessão ativa.
    pub fn pedir(
        &mut self,
        de: SessionId,
        para: SessionId,
        agora_ms: u64,
    ) -> Result<(), ErroDeTroca> {
        if de == para {
            return Err(ErroDeTroca::JaEmTroca);
        }
        self.limpar_expirados(agora_ms);
        if self.por_participante.contains_key(&de) || self.por_participante.contains_key(&para) {
            return Err(ErroDeTroca::JaEmTroca);
        }
        let ocupado_em_pedido = self.pedidos.iter().any(|pedido| {
            pedido.de == de || pedido.para == de || pedido.de == para || pedido.para == para
        });
        if ocupado_em_pedido {
            return Err(ErroDeTroca::JaEmTroca);
        }
        self.pedidos.push(PedidoDeTroca {
            de,
            para,
            criado_em_ms: agora_ms,
        });
        Ok(())
    }

    /// Recusa um pedido pendente, removendo-o sem abrir sessão.
    pub fn recusar(&mut self, de: SessionId, para: SessionId, agora_ms: u64) -> bool {
        self.limpar_expirados(agora_ms);
        let antes = self.pedidos.len();
        self.pedidos
            .retain(|pedido| !(pedido.de == de && pedido.para == para));
        self.pedidos.len() != antes
    }

    /// Aceita o pedido de `de` para `para` e abre a sessão de troca.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroDeTroca`] quando o pedido não existe, expirou ou algum
    /// personagem já está em outra sessão.
    pub fn aceitar(
        &mut self,
        de: SessionId,
        para: SessionId,
        agora_ms: u64,
    ) -> Result<u64, ErroDeTroca> {
        self.limpar_expirados(agora_ms);
        if self.por_participante.contains_key(&de) || self.por_participante.contains_key(&para) {
            return Err(ErroDeTroca::JaEmTroca);
        }
        let posicao = self
            .pedidos
            .iter()
            .position(|pedido| pedido.de == de && pedido.para == para)
            .ok_or(ErroDeTroca::PedidoInvalido)?;
        self.pedidos.remove(posicao);
        self.pedidos.retain(|pedido| {
            pedido.de != de && pedido.para != de && pedido.de != para && pedido.para != para
        });
        self.proximo_id = self.proximo_id.saturating_add(1);
        let id = self.proximo_id;
        let sessao = SessaoDeTroca {
            id,
            participantes: [de, para],
            ofertas: [OfertaDeTroca::vazia(), OfertaDeTroca::vazia()],
            versao: 0,
            confirmacoes: [None, None],
            expira_em_ms: agora_ms.saturating_add(JANELA_DE_TROCA_MS),
        };
        self.sessoes.insert(id, sessao);
        self.por_participante.insert(de, id);
        self.por_participante.insert(para, id);
        Ok(id)
    }

    /// Identificador da sessão ativa da sessão de jogo, se houver.
    #[must_use]
    pub fn sessao_de(&self, participante: SessionId) -> Option<u64> {
        self.por_participante.get(&participante).copied()
    }

    /// Sessão de troca pelo identificador.
    #[must_use]
    pub fn sessao(&self, id: u64) -> Option<&SessaoDeTroca> {
        self.sessoes.get(&id)
    }

    fn oferta_reservada(
        &self,
        participante: SessionId,
    ) -> Option<(&SessaoDeTroca, &OfertaDeTroca)> {
        let id = self.por_participante.get(&participante)?;
        let sessao = self.sessoes.get(id)?;
        let indice = sessao.indice_de(participante)?;
        Some((sessao, sessao.oferta(indice)?))
    }

    /// Moeda ofertada pelo participante na sessão ativa, reservada até o fim
    /// da sessão; `0` quando não há oferta ativa.
    #[must_use]
    pub fn moeda_reservada(&self, participante: SessionId) -> i64 {
        self.oferta_reservada(participante)
            .map_or(0, |(_, oferta)| oferta.moeda)
    }

    /// Moeda reservada em `agora_ms`; sessão expirada não reserva mais.
    #[must_use]
    pub fn moeda_reservada_em(&self, participante: SessionId, agora_ms: u64) -> i64 {
        self.oferta_reservada(participante)
            .filter(|(sessao, _)| agora_ms < sessao.expira_em_ms())
            .map_or(0, |(_, oferta)| oferta.moeda)
    }

    fn indice_ativo(&self, id: u64, participante: SessionId) -> Result<usize, ErroDeTroca> {
        let sessao = self.sessoes.get(&id).ok_or(ErroDeTroca::SessaoInvalida)?;
        sessao
            .indice_de(participante)
            .ok_or(ErroDeTroca::ParticipanteInvalido)
    }

    /// Define a oferta do participante. Alterar a oferta zera as confirmações
    /// dos dois lados e reinicia a janela.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroDeTroca`] quando a sessão expirou, o participante não é
    /// dela ou a oferta não é válida contra o personagem.
    pub fn ofertar(
        &mut self,
        id: u64,
        participante: SessionId,
        oferta: OfertaDeTroca,
        personagem: &PersonagemResumo,
        agora_ms: u64,
    ) -> Result<(), ErroDeTroca> {
        self.limpar_expirados(agora_ms);
        let indice = self.indice_ativo(id, participante)?;
        validar_oferta(personagem, &oferta)?;
        let sessao = self
            .sessoes
            .get_mut(&id)
            .ok_or(ErroDeTroca::SessaoInvalida)?;
        if sessao.ofertas[indice] != oferta {
            sessao.ofertas[indice] = oferta;
            sessao.versao = sessao.versao.saturating_add(1);
            sessao.confirmacoes = [None, None];
            sessao.expira_em_ms = agora_ms.saturating_add(JANELA_DE_TROCA_MS);
        }
        Ok(())
    }

    /// Confirma a oferta atual do participante. Quando os dois lados confirmam
    /// a mesma versão, devolve [`Confirmacao::Pronta`].
    ///
    /// # Errors
    ///
    /// Devolve [`ErroDeTroca`] quando a sessão expirou ou o participante não é dela.
    pub fn confirmar(
        &mut self,
        id: u64,
        participante: SessionId,
        agora_ms: u64,
    ) -> Result<Confirmacao, ErroDeTroca> {
        self.limpar_expirados(agora_ms);
        let indice = self.indice_ativo(id, participante)?;
        let sessao = self
            .sessoes
            .get_mut(&id)
            .ok_or(ErroDeTroca::SessaoInvalida)?;
        sessao.confirmacoes[indice] = Some(sessao.versao);
        sessao.expira_em_ms = agora_ms.saturating_add(JANELA_DE_TROCA_MS);
        if sessao.confirmada() {
            Ok(Confirmacao::Pronta)
        } else {
            Ok(Confirmacao::Aguardando)
        }
    }

    /// Cancela e encerra a sessão por qualquer um dos lados; devolve o outro
    /// participante para notificação.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroDeTroca`] quando a sessão não existe ou não pertence ao participante.
    pub fn cancelar(&mut self, id: u64, participante: SessionId) -> Result<SessionId, ErroDeTroca> {
        let outro = self
            .sessoes
            .get(&id)
            .and_then(|sessao| sessao.outro(participante))
            .ok_or(ErroDeTroca::ParticipanteInvalido)?;
        self.remover_sessao(id);
        Ok(outro)
    }

    /// Remove a sessão depois de efetivada, sem notificar cancelamento.
    pub fn encerrar(&mut self, id: u64) {
        self.remover_sessao(id);
    }

    /// Remove sessões e pedidos de uma sessão de jogo que desconectou; devolve
    /// o outro participante de uma sessão cancelada, se havia.
    pub fn desconectar(&mut self, participante: SessionId) -> Option<SessionId> {
        self.pedidos
            .retain(|pedido| pedido.de != participante && pedido.para != participante);
        let id = self.sessao_de(participante)?;
        let outro = self
            .sessoes
            .get(&id)
            .and_then(|sessao| sessao.outro(participante));
        self.remover_sessao(id);
        outro
    }
}
