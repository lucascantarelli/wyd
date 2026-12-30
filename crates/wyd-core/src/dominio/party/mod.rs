//! Regra pura de party/grupo (`G-04`): até oito membros, líder transferível,
//! convite do líder, aceite do convidado e saída livre. O grupo é estado de
//! sessão, sem persistência própria.

use std::collections::{BTreeMap, BTreeSet};

mod grupo;
pub use grupo::GrupoDeParty;
mod visibilidade;
pub use visibilidade::EstadoDoMembro;

use crate::modelo::id::SessionId;

/// Limite de membros de um grupo (`G-04` RF-PTY-001).
pub const MAX_MEMBROS_PARTY: usize = 8;
/// Validade de um convite pendente em milissegundos.
pub const PRAZO_CONVITE_MS: u64 = 30_000;

/// Recusa tipada de uma operação de party.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroDeParty {
    /// O personagem já está em um grupo.
    JaEmParty,
    /// O personagem não está em nenhum grupo.
    NaoEmParty,
    /// Apenas o líder do grupo pode convidar, expulsar ou transferir a liderança.
    SomenteLider,
    /// O personagem convidado já está no grupo ou em outro grupo.
    ConvidadoIndisponivel,
    /// Convite para si mesmo ou operação sobre o próprio líder sem sentido.
    AlvoInvalido,
    /// O grupo já tem oito membros.
    GrupoCheio,
    /// Não existe convite pendente válido do remetente para o convidado.
    ConviteInvalido,
    /// O alvo não é membro do grupo.
    NaoMembro,
}

/// Convite pendente de um remetente para um convidado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConviteDeParty {
    /// Sessão que convidou (líder ou jogador sozinho).
    pub de: SessionId,
    /// Sessão convidada.
    pub para: SessionId,
    /// Instante de criação em milissegundos.
    pub criado_em_ms: u64,
}

/// Registro de grupos e convites do processo; puro, sem IO nem relógio real.
#[derive(Debug, Clone, Default)]
pub struct GruposDeParty {
    proximo_id: u64,
    grupos: BTreeMap<u64, GrupoDeParty>,
    membro_para_grupo: BTreeMap<SessionId, u64>,
    convites: Vec<ConviteDeParty>,
}

impl GruposDeParty {
    /// Cria um registro vazio.
    #[must_use]
    pub fn novo() -> Self {
        Self::default()
    }

    fn limpar_convites(&mut self, agora_ms: u64) {
        self.convites
            .retain(|convite| agora_ms.saturating_sub(convite.criado_em_ms) < PRAZO_CONVITE_MS);
    }

    /// Envia um convite do líder (ou de um jogador sem grupo) para outro jogador.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroDeParty`] quando o alvo é inválido, já está em grupo, não
    /// pode ser convidado ou o remetente não é líder.
    pub fn convidar(
        &mut self,
        de: SessionId,
        para: SessionId,
        agora_ms: u64,
    ) -> Result<(), ErroDeParty> {
        if de == para {
            return Err(ErroDeParty::AlvoInvalido);
        }
        self.limpar_convites(agora_ms);
        if self.membro_para_grupo.contains_key(&para) {
            return Err(ErroDeParty::ConvidadoIndisponivel);
        }
        if let Some(grupo_id) = self.membro_para_grupo.get(&de) {
            let grupo = self.grupos.get(grupo_id).ok_or(ErroDeParty::NaoEmParty)?;
            if grupo.lider != de {
                return Err(ErroDeParty::SomenteLider);
            }
            if grupo.tamanho() >= MAX_MEMBROS_PARTY {
                return Err(ErroDeParty::GrupoCheio);
            }
        }
        self.convites
            .retain(|convite| !(convite.de == de && convite.para == para));
        self.convites.push(ConviteDeParty {
            de,
            para,
            criado_em_ms: agora_ms,
        });
        Ok(())
    }

    /// Aceita o convite pendente de `de` para `convidado`, criando o grupo se
    /// o remetente ainda não tiver um.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroDeParty`] sem efeito quando o convite expirou, não existe,
    /// o convidado já está em grupo ou o grupo está cheio.
    pub fn aceitar(
        &mut self,
        de: SessionId,
        convidado: SessionId,
        agora_ms: u64,
    ) -> Result<u64, ErroDeParty> {
        self.limpar_convites(agora_ms);
        if self.membro_para_grupo.contains_key(&convidado) {
            return Err(ErroDeParty::JaEmParty);
        }
        let posicao = self
            .convites
            .iter()
            .position(|convite| convite.de == de && convite.para == convidado)
            .ok_or(ErroDeParty::ConviteInvalido)?;
        let grupo_existente = self.membro_para_grupo.get(&de).copied();
        if let Some(grupo_id) = grupo_existente {
            let grupo = self.grupos.get(&grupo_id).ok_or(ErroDeParty::NaoEmParty)?;
            if grupo.lider != de {
                return Err(ErroDeParty::SomenteLider);
            }
            if grupo.tamanho() >= MAX_MEMBROS_PARTY {
                return Err(ErroDeParty::GrupoCheio);
            }
        }
        self.convites.remove(posicao);
        let grupo_id = match grupo_existente {
            Some(id) => id,
            None => {
                self.proximo_id = self.proximo_id.saturating_add(1);
                let id = self.proximo_id;
                self.grupos.insert(
                    id,
                    GrupoDeParty {
                        id,
                        lider: de,
                        membros: BTreeSet::from([de]),
                    },
                );
                self.membro_para_grupo.insert(de, id);
                id
            }
        };
        let grupo = self
            .grupos
            .get_mut(&grupo_id)
            .ok_or(ErroDeParty::NaoEmParty)?;
        grupo.membros.insert(convidado);
        self.membro_para_grupo.insert(convidado, grupo_id);
        Ok(grupo_id)
    }

    /// Recusa e remove um convite pendente; devolve `true` se havia convite.
    pub fn recusar(&mut self, de: SessionId, convidado: SessionId, agora_ms: u64) -> bool {
        self.limpar_convites(agora_ms);
        let antes = self.convites.len();
        self.convites
            .retain(|convite| !(convite.de == de && convite.para == convidado));
        self.convites.len() != antes
    }

    /// Remove a sessão do grupo. Se era líder, um membro assume; se o grupo
    /// ficou vazio, é dissolvido. Convites do líder que saiu são cancelados.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroDeParty::NaoEmParty`] quando a sessão não está em grupo.
    pub fn sair(&mut self, sessao: SessionId) -> Result<u64, ErroDeParty> {
        let grupo_id = self
            .membro_para_grupo
            .remove(&sessao)
            .ok_or(ErroDeParty::NaoEmParty)?;
        self.convites.retain(|convite| convite.de != sessao);
        let Some(grupo) = self.grupos.get_mut(&grupo_id) else {
            return Ok(grupo_id);
        };
        grupo.membros.remove(&sessao);
        if grupo.membros.is_empty() {
            self.grupos.remove(&grupo_id);
            return Ok(grupo_id);
        }
        if grupo.lider == sessao {
            if let Some(&novo) = grupo.membros.iter().next() {
                grupo.lider = novo;
            }
        }
        Ok(grupo_id)
    }

    /// Transfere a liderança para um membro do mesmo grupo.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroDeParty`] quando o remetente não é líder ou o alvo não é membro.
    pub fn transferir_lider(
        &mut self,
        lider: SessionId,
        novo_lider: SessionId,
    ) -> Result<(), ErroDeParty> {
        if lider == novo_lider {
            return Err(ErroDeParty::AlvoInvalido);
        }
        let grupo_id = self
            .membro_para_grupo
            .get(&lider)
            .copied()
            .ok_or(ErroDeParty::NaoEmParty)?;
        let grupo = self
            .grupos
            .get_mut(&grupo_id)
            .ok_or(ErroDeParty::NaoEmParty)?;
        if grupo.lider != lider {
            return Err(ErroDeParty::SomenteLider);
        }
        if !grupo.membros.contains(&novo_lider) {
            return Err(ErroDeParty::NaoMembro);
        }
        grupo.lider = novo_lider;
        Ok(())
    }

    /// Expulsa um membro do grupo; somente o líder pode.
    ///
    /// # Errors
    ///
    /// Devolve [`ErroDeParty`] quando o remetente não é líder, o alvo é o
    /// próprio líder ou não é membro.
    pub fn expulsar(&mut self, lider: SessionId, alvo: SessionId) -> Result<(), ErroDeParty> {
        if lider == alvo {
            return Err(ErroDeParty::AlvoInvalido);
        }
        let grupo_id = self
            .membro_para_grupo
            .get(&lider)
            .copied()
            .ok_or(ErroDeParty::NaoEmParty)?;
        let grupo = self.grupos.get(&grupo_id).ok_or(ErroDeParty::NaoEmParty)?;
        if grupo.lider != lider {
            return Err(ErroDeParty::SomenteLider);
        }
        if !grupo.contem(alvo) {
            return Err(ErroDeParty::NaoMembro);
        }
        self.sair(alvo).map(|_| ())
    }

    /// Identificador do grupo atual da sessão.
    #[must_use]
    pub fn grupo_de(&self, sessao: SessionId) -> Option<u64> {
        self.membro_para_grupo.get(&sessao).copied()
    }

    /// Grupo pelo identificador.
    #[must_use]
    pub fn grupo(&self, grupo_id: u64) -> Option<&GrupoDeParty> {
        self.grupos.get(&grupo_id)
    }

    /// Membros do grupo atual da sessão.
    #[must_use]
    pub fn membros_de(&self, sessao: SessionId) -> Vec<SessionId> {
        self.grupo_de(sessao)
            .and_then(|id| self.grupos.get(&id))
            .map(GrupoDeParty::membros)
            .unwrap_or_default()
    }

    /// Remove grupos, convites e vínculos de uma sessão que desconectou.
    pub fn desconectar(&mut self, sessao: SessionId) {
        let _ = self.sair(sessao);
        self.convites
            .retain(|convite| convite.de != sessao && convite.para != sessao);
    }
}
