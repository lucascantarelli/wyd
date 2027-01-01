//! Central de conversa de jogo do processo CPSock (`G-05`).
//!
//! Mantém os destinos, a presença e o estado de mute/filtro por sessão. O
//! roteamento é delegado ao domínio puro (`dominio::conversa`) e a entrega é
//! fire-and-forget; nenhuma mensagem é persistida e o texto nunca entra em log.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::payload::MessageChat;

use super::conexao::Escritor;
use super::despacho::{limite_por_destino, PRAZO_DESPACHO};
use super::resposta;
use crate::dominio::conversa::{
    classificar, filtrar, nome_chave, selecionar_destinatarios, CanalDeChat, ComandoDeChat,
    MensagemDeChat, MotivoIgnorado, ParticipanteDeChat, PresencaDeChat, ResultadoDeChat,
};
use crate::porta::conversa::{ConversaNoCanal, DestinoDeChat};

mod mute;

const TERMOS_DO_FILTRO: &[&[u8]] = &[b"idiota", b"merda"];

struct SessaoDeChat {
    destino: Arc<dyn DestinoDeChat>,
    presenca: Option<PresencaDeChat>,
    mudos: Vec<Vec<u8>>,
    filtro_ativo: bool,
}

impl SessaoDeChat {
    fn participante(&self, sessao: SessionId) -> Option<ParticipanteDeChat> {
        let presenca = self.presenca.as_ref()?;
        Some(ParticipanteDeChat {
            sessao,
            nome: presenca.nome.clone(),
            posicao: presenca.posicao,
            party: presenca.party,
            guilda: presenca.guilda,
            staff: presenca.staff,
            filtro_ativo: self.filtro_ativo,
            mudos: self.mudos.clone(),
        })
    }
}

struct EstadoDaConversa {
    sessoes: HashMap<SessionId, SessaoDeChat>,
    silenciados: Vec<Vec<u8>>,
    snoops: Vec<(SessionId, Vec<u8>)>,
}

/// Destinos e estado de conversa registrados no processo do canal.
pub(crate) struct CentralDeConversa {
    estado: Mutex<EstadoDaConversa>,
    termos: Vec<Vec<u8>>,
}

impl CentralDeConversa {
    /// Cria uma central com a lista básica de termos do filtro.
    #[must_use]
    pub(crate) fn nova() -> Self {
        Self::com_termos(
            TERMOS_DO_FILTRO
                .iter()
                .map(|termo| termo.to_vec())
                .collect(),
        )
    }

    /// Cria uma central com termos explícitos (testes e conteúdo futuro).
    #[must_use]
    pub(crate) fn com_termos(termos: Vec<Vec<u8>>) -> Self {
        Self {
            estado: Mutex::new(EstadoDaConversa {
                sessoes: HashMap::new(),
                silenciados: Vec::new(),
                snoops: Vec::new(),
            }),
            termos,
        }
    }

    fn trancar(&self) -> std::sync::MutexGuard<'_, EstadoDaConversa> {
        self.estado
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn executar_comando(
        &self,
        sessao: SessionId,
        comando: ComandoDeChat<'_>,
    ) -> Result<ResultadoDeChat, String> {
        let mut estado = self.trancar();
        let item = estado
            .sessoes
            .get_mut(&sessao)
            .ok_or_else(|| String::from("sessão ausente na conversa"))?;
        let aviso = match comando {
            ComandoDeChat::Mute(nome) => {
                let chave = nome_chave(nome);
                if !item.mudos.iter().any(|mudo| mudo == &chave) {
                    item.mudos.push(chave);
                }
                "Jogador silenciado no chat local"
            }
            ComandoDeChat::Unmute(nome) => {
                let chave = nome_chave(nome);
                item.mudos.retain(|mudo| mudo != &chave);
                "Jogador liberado no chat local"
            }
            ComandoDeChat::Filtro(ativo) => {
                item.filtro_ativo = ativo;
                if ativo {
                    "Filtro de chat ligado"
                } else {
                    "Filtro de chat desligado"
                }
            }
        };
        Ok(ResultadoDeChat::Aviso(aviso))
    }

    fn publicar(
        &self,
        sessao: SessionId,
        canal: CanalDeChat,
        alvo: Option<&[u8]>,
        texto: &[u8],
    ) -> Result<ResultadoDeChat, String> {
        let (remetente, participantes, destinos, snoop_ids) = {
            let estado = self.trancar();
            let remetente = estado
                .sessoes
                .get(&sessao)
                .and_then(|item| item.participante(sessao))
                .ok_or_else(|| String::from("sessão sem personagem na conversa"))?;
            let chave_remetente = crate::dominio::conversa::nome_chave(&remetente.nome);
            if mute::esta_silenciado(&estado, &chave_remetente) {
                return Ok(mute::silenciado());
            }
            let mut participantes = Vec::with_capacity(estado.sessoes.len());
            let mut destinos: HashMap<SessionId, (Arc<dyn DestinoDeChat>, bool)> =
                HashMap::with_capacity(estado.sessoes.len());
            for (id, item) in &estado.sessoes {
                if let Some(participante) = item.participante(*id) {
                    participantes.push(participante);
                    destinos.insert(*id, (Arc::clone(&item.destino), item.filtro_ativo));
                }
            }
            let snoop_ids = mute::snoop_ids(&estado, sessao, &chave_remetente);
            (remetente, participantes, destinos, snoop_ids)
        };
        let mut ids = match selecionar_destinatarios(canal, &remetente, alvo, &participantes) {
            Ok(ids) => ids,
            Err(recusa) => return Ok(ResultadoDeChat::Recusado(recusa)),
        };
        mute::anexar_snoop(&mut ids, &snoop_ids, &destinos);
        let mut entregues = 0usize;
        let mut falhas = 0usize;
        let inicio = Instant::now();
        let por_destino = limite_por_destino(ids.len());
        for id in &ids {
            let Some((destino, filtro_ativo)) = destinos.get(id) else {
                continue;
            };
            let corpo = if *filtro_ativo {
                filtrar(texto, &self.termos)
            } else {
                texto.to_vec()
            };
            let restante = PRAZO_DESPACHO.saturating_sub(inicio.elapsed());
            if restante.is_zero() {
                falhas += 1;
                continue;
            }
            match destino.entregar_com_limite(&corpo, por_destino.min(restante)) {
                Ok(()) => entregues += 1,
                Err(_) => falhas += 1,
            }
        }
        if !ids.is_empty() && entregues == 0 {
            return Err(format!(
                "nenhum destino recebeu a mensagem ({falhas} falha(s))"
            ));
        }
        Ok(ResultadoDeChat::Entregue {
            canal,
            destinatarios: entregues,
            bytes: texto.len(),
        })
    }
}

impl ConversaNoCanal for CentralDeConversa {
    fn entrar(&self, sessao: SessionId, destino: Arc<dyn DestinoDeChat>) {
        self.trancar().sessoes.insert(
            sessao,
            SessaoDeChat {
                destino,
                presenca: None,
                mudos: Vec::new(),
                filtro_ativo: true,
            },
        );
    }

    fn sair(&self, sessao: SessionId) {
        let mut estado = self.trancar();
        estado.sessoes.remove(&sessao);
        estado.snoops.retain(|(gm, _)| *gm != sessao);
    }

    fn registrar(&self, sessao: SessionId, presenca: PresencaDeChat) {
        if let Some(item) = self.trancar().sessoes.get_mut(&sessao) {
            item.presenca = Some(presenca);
        }
    }

    fn atualizar_posicao(&self, sessao: SessionId, posicao: Ponto) {
        if let Some(item) = self.trancar().sessoes.get_mut(&sessao) {
            if let Some(presenca) = &mut item.presenca {
                presenca.posicao = posicao;
            }
        }
    }

    fn atualizar_party(&self, sessao: SessionId, party: Option<u64>) {
        if let Some(item) = self.trancar().sessoes.get_mut(&sessao) {
            if let Some(presenca) = &mut item.presenca {
                presenca.party = party;
            }
        }
    }

    fn definir_mudo(&self, nome: &[u8], ativo: bool) -> bool {
        mute::definir_mudo(self, nome, ativo)
    }

    fn alternar_snoop(&self, sessao: SessionId, nome: &[u8]) -> Option<bool> {
        mute::alternar_snoop(self, sessao, nome)
    }

    fn processar(&self, sessao: SessionId, linha: &[u8]) -> Result<ResultadoDeChat, String> {
        match classificar(linha) {
            MensagemDeChat::Vazia => Ok(ResultadoDeChat::Ignorado(MotivoIgnorado::Vazio)),
            MensagemDeChat::Ignorada => Ok(ResultadoDeChat::Ignorado(MotivoIgnorado::Comando)),
            MensagemDeChat::Recusada(recusa) => Ok(ResultadoDeChat::Recusado(recusa)),
            MensagemDeChat::Comando(comando) => self.executar_comando(sessao, comando),
            MensagemDeChat::Canal { canal, alvo, texto } => {
                self.publicar(sessao, canal, alvo, texto)
            }
        }
    }
}

struct DestinoCpsock {
    escritor: Escritor,
}

pub(super) fn destino_cpsock(escritor: Escritor) -> Arc<dyn DestinoDeChat> {
    Arc::new(DestinoCpsock { escritor })
}

impl DestinoCpsock {
    fn enviar(&self, texto: &[u8], limite: Option<Duration>) -> Result<(), String> {
        if texto.len() > 128 {
            return Err(String::from("texto de chat longo"));
        }
        let mut chat = MessageChat { text: [0u8; 128] };
        chat.text[..texto.len()].copy_from_slice(texto);
        let key_word = self.escritor.key_word();
        match limite {
            Some(limite) => resposta::responder_mensagem_chat_com_limite(
                &self.escritor,
                key_word,
                &chat,
                limite,
            ),
            None => resposta::responder_mensagem_chat(&self.escritor, key_word, &chat),
        }
        .map_err(|erro| erro.to_string())
    }
}

impl DestinoDeChat for DestinoCpsock {
    fn entregar(&self, texto: &[u8]) -> Result<(), String> {
        self.enviar(texto, None)
    }

    fn entregar_com_limite(&self, texto: &[u8], limite: Duration) -> Result<(), String> {
        self.enviar(texto, Some(limite))
    }
}
