//! Modelo de quest (`WYDCORE-F3`, `C2`), sem conteúdo nem recompensa inventada.
//!
//! A quest é um conjunto de objetivos com contagem alvo. O modelo só aceita progresso
//! monotônico, satura no alvo e conclui quando todos os objetivos fecham; recompensa e
//! texto ficam no catálogo do `wyd-db`.

/// Um objetivo contável.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Objetivo {
    /// Identificador do objetivo.
    pub id: u32,
    /// Quantidade necessária.
    pub alvo: u32,
    /// Quantidade atual.
    pub atual: u32,
}

impl Objetivo {
    /// Objetivo zerado.
    #[must_use]
    pub fn novo(id: u32, alvo: u32) -> Self {
        Self {
            id,
            alvo: alvo.max(1),
            atual: 0,
        }
    }

    /// Registra progresso; nunca retrocede nem passa do alvo.
    pub fn progredir(&mut self, quantidade: u32) {
        self.atual = self.atual.saturating_add(quantidade).min(self.alvo);
    }

    /// Objetivo fechado?
    #[must_use]
    pub fn concluido(&self) -> bool {
        self.atual >= self.alvo
    }
}

/// Estado da quest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoQuest {
    /// Ainda não aceita.
    NaoIniciada,
    /// Aceita e incompleta.
    Ativa,
    /// Todos os objetivos fechados.
    Concluida,
}

/// Quest em memória.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quest {
    /// Identificador.
    pub id: u32,
    /// Estado.
    pub estado: EstadoQuest,
    /// Objetivos.
    pub objetivos: Vec<Objetivo>,
}

impl Quest {
    /// Cria a quest fechada para edição.
    #[must_use]
    pub fn nova(id: u32, objetivos: Vec<Objetivo>) -> Self {
        Self {
            id,
            estado: EstadoQuest::NaoIniciada,
            objetivos,
        }
    }

    /// Aceita a quest; sem objetivo não há quest ativa.
    pub fn aceitar(&mut self) -> bool {
        if self.estado != EstadoQuest::NaoIniciada || self.objetivos.is_empty() {
            return false;
        }
        self.estado = EstadoQuest::Ativa;
        true
    }

    /// Progride um objetivo e atualiza o estado.
    pub fn progredir(&mut self, objetivo_id: u32, quantidade: u32) -> bool {
        if self.estado != EstadoQuest::Ativa {
            return false;
        }
        let Some(objetivo) = self.objetivos.iter_mut().find(|o| o.id == objetivo_id) else {
            return false;
        };
        objetivo.progredir(quantidade);
        if self.objetivos.iter().all(Objetivo::concluido) {
            self.estado = EstadoQuest::Concluida;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progresso_satura_e_conclui() {
        let mut quest = Quest::nova(1, vec![Objetivo::novo(10, 3), Objetivo::novo(11, 1)]);
        assert!(!quest.progredir(10, 1));
        assert!(quest.aceitar());
        assert!(quest.progredir(10, 10));
        assert_eq!(quest.objetivos[0].atual, 3);
        assert_eq!(quest.estado, EstadoQuest::Ativa);
        assert!(quest.progredir(11, 1));
        assert_eq!(quest.estado, EstadoQuest::Concluida);
    }

    #[test]
    fn objetivo_desconhecido_nao_muda_estado() {
        let mut quest = Quest::nova(2, vec![Objetivo::novo(1, 1)]);
        quest.aceitar();
        assert!(!quest.progredir(99, 1));
        assert_eq!(quest.estado, EstadoQuest::Ativa);
    }

    #[test]
    fn quest_sem_objetivo_nao_ativa() {
        let mut quest = Quest::nova(3, Vec::new());
        assert!(!quest.aceitar());
        assert_eq!(quest.estado, EstadoQuest::NaoIniciada);
    }
}
