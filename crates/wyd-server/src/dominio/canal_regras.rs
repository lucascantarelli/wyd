//! Regras puras de papel e admissão de canal (`game.server_channel`).
//!
//! O papel `normal` permite PvP conforme o mapa e não libera loja pessoal; o
//! papel `verde` restringe PvP e libera loja pessoal. A política é calculada
//! aqui, registrada ao entrar e aplicada no fio pelo gate do CPSock
//! (`adaptador::entrada::cpsock::acoes`) aos opcodes de PvP e loja pessoal.

use std::fmt;

/// Papel jogável do canal, vindo de `game.server_channel.role`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PapelDoCanal {
    /// Canal normal: PvP conforme o mapa, sem loja pessoal.
    Normal,
    /// Canal verde: PvP restrito e loja pessoal liberada.
    Verde,
}

impl PapelDoCanal {
    /// Converte o texto do banco ou do ambiente; `None` para valor desconhecido.
    #[must_use]
    pub fn de_texto(texto: &str) -> Option<Self> {
        match texto.trim().to_ascii_lowercase().as_str() {
            "normal" => Some(Self::Normal),
            "verde" => Some(Self::Verde),
            _ => None,
        }
    }

    /// Rótulo estável para log e persistência.
    #[must_use]
    pub fn como_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Verde => "verde",
        }
    }
}

/// De onde veio o papel efetivo do canal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrigemDoPapel {
    /// Linha de `game.server_channel`.
    Banco,
    /// Sobrescrito por `WYD_SERVER_CHANNEL_ROLE`.
    Ambiente,
}

impl OrigemDoPapel {
    /// Rótulo estável para log (`source=`).
    #[must_use]
    pub fn como_str(self) -> &'static str {
        match self {
            Self::Banco => "banco",
            Self::Ambiente => "env",
        }
    }
}

/// Configuração administrativa do canal lida do banco.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfiguracaoDoCanal {
    /// O canal aceita novas sessões.
    pub enabled: bool,
    /// Limite de sessões vivas; `0` significa cheio.
    pub max_players: i32,
    /// O canal está em manutenção.
    pub maintenance: bool,
    /// Papel vindo do banco.
    pub papel: PapelDoCanal,
}

impl ConfiguracaoDoCanal {
    /// Aplica um papel sobrescrito (ex.: `WYD_SERVER_CHANNEL_ROLE`).
    #[must_use]
    pub fn com_papel(self, papel: PapelDoCanal) -> Self {
        Self { papel, ..self }
    }

    /// Valida a admissão de uma sessão com `sessoes_vivas` já presentes.
    ///
    /// # Errors
    ///
    /// [`RecusaDeEntrada`] quando o canal está desabilitado, em manutenção ou
    /// lotado (`max_players <= 0` também conta como lotado).
    pub fn admitir(&self, sessoes_vivas: u32) -> Result<RegrasDoCanal, RecusaDeEntrada> {
        if !self.enabled {
            return Err(RecusaDeEntrada::Desabilitado);
        }
        if self.maintenance {
            return Err(RecusaDeEntrada::Manutencao);
        }
        if self.max_players <= 0 || sessoes_vivas >= self.max_players.unsigned_abs() {
            return Err(RecusaDeEntrada::Lotado);
        }
        Ok(RegrasDoCanal { papel: self.papel })
    }
}

/// Estado do canal no instante da leitura (configuração + sessões vivas).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EstadoDoCanal {
    /// Configuração administrativa persistida.
    pub configuracao: ConfiguracaoDoCanal,
    /// Sessões vivas no grupo e canal.
    pub sessoes_vivas: u32,
}

impl EstadoDoCanal {
    /// Canal normal disponível e sem limite; usado por dublês sem leitura do banco.
    #[must_use]
    pub const fn padrao() -> Self {
        Self {
            configuracao: ConfiguracaoDoCanal {
                enabled: true,
                max_players: i32::MAX,
                maintenance: false,
                papel: PapelDoCanal::Normal,
            },
            sessoes_vivas: 0,
        }
    }

    /// Aplica a admissão do canal ao número de sessões vivas lido.
    ///
    /// # Errors
    ///
    /// [`RecusaDeEntrada`] quando o canal recusa a entrada.
    pub fn admitir(&self) -> Result<RegrasDoCanal, RecusaDeEntrada> {
        self.configuracao.admitir(self.sessoes_vivas)
    }
}

/// Motivo pelo qual o canal recusa a entrada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecusaDeEntrada {
    /// Não existe linha para o grupo/canal.
    Inexistente,
    /// `enabled = false`.
    Desabilitado,
    /// `maintenance = true`.
    Manutencao,
    /// Sessões vivas atingiram `max_players`.
    Lotado,
}

impl RecusaDeEntrada {
    /// Rótulo estável para log e mensagem ao cliente.
    #[must_use]
    pub fn como_str(self) -> &'static str {
        match self {
            Self::Inexistente => "canal inexistente",
            Self::Desabilitado => "canal desabilitado",
            Self::Manutencao => "canal em manutencao",
            Self::Lotado => "canal lotado",
        }
    }
}

impl fmt::Display for RecusaDeEntrada {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.como_str())
    }
}

/// Política efetiva depois da admissão.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegrasDoCanal {
    /// Papel efetivo do canal.
    pub papel: PapelDoCanal,
}

impl RegrasDoCanal {
    /// Cria a política a partir do papel.
    #[must_use]
    pub fn do_papel(papel: PapelDoCanal) -> Self {
        Self { papel }
    }

    /// PvP só é possível em canal `normal` cujo mapa também permita PvP.
    #[must_use]
    pub fn pvp_permitido(self, mapa_permite_pvp: bool) -> bool {
        self.papel == PapelDoCanal::Normal && mapa_permite_pvp
    }

    /// A loja pessoal só é liberada em canal `verde`.
    #[must_use]
    pub fn loja_pessoal_permitida(self) -> bool {
        self.papel == PapelDoCanal::Verde
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn configuracao(papel: PapelDoCanal) -> ConfiguracaoDoCanal {
        ConfiguracaoDoCanal {
            enabled: true,
            max_players: 10,
            maintenance: false,
            papel,
        }
    }

    #[test]
    fn texto_do_papel_aceita_caixa_e_espacos_e_ignora_desconhecido() {
        assert_eq!(
            PapelDoCanal::de_texto(" normal "),
            Some(PapelDoCanal::Normal)
        );
        assert_eq!(PapelDoCanal::de_texto("VERDE"), Some(PapelDoCanal::Verde));
        assert_eq!(PapelDoCanal::de_texto("pvp"), None);
        assert_eq!(PapelDoCanal::Normal.como_str(), "normal");
        assert_eq!(PapelDoCanal::Verde.como_str(), "verde");
        assert_eq!(OrigemDoPapel::Banco.como_str(), "banco");
        assert_eq!(OrigemDoPapel::Ambiente.como_str(), "env");
    }

    #[test]
    fn admissao_recusa_desabilitado_manutencao_e_lotado() {
        let base = configuracao(PapelDoCanal::Normal);
        assert_eq!(
            base.admitir(0),
            Ok(RegrasDoCanal::do_papel(PapelDoCanal::Normal))
        );
        assert_eq!(
            ConfiguracaoDoCanal {
                enabled: false,
                ..base
            }
            .admitir(0),
            Err(RecusaDeEntrada::Desabilitado)
        );
        assert_eq!(
            ConfiguracaoDoCanal {
                maintenance: true,
                ..base
            }
            .admitir(0),
            Err(RecusaDeEntrada::Manutencao)
        );
        assert_eq!(base.admitir(10), Err(RecusaDeEntrada::Lotado));
        assert_eq!(
            ConfiguracaoDoCanal {
                max_players: 0,
                ..base
            }
            .admitir(0),
            Err(RecusaDeEntrada::Lotado)
        );
        assert_eq!(
            ConfiguracaoDoCanal {
                max_players: 3,
                ..base
            }
            .admitir(2),
            Ok(RegrasDoCanal::do_papel(PapelDoCanal::Normal))
        );
        assert_eq!(
            ConfiguracaoDoCanal {
                max_players: 3,
                ..base
            }
            .admitir(3),
            Err(RecusaDeEntrada::Lotado)
        );
        assert_eq!(
            RecusaDeEntrada::Inexistente.to_string(),
            "canal inexistente"
        );
    }

    #[test]
    fn politica_verde_restringe_pvp_e_libera_loja() {
        let normal = RegrasDoCanal::do_papel(PapelDoCanal::Normal);
        assert!(normal.pvp_permitido(true));
        assert!(!normal.pvp_permitido(false));
        assert!(!normal.loja_pessoal_permitida());

        let verde = RegrasDoCanal::do_papel(PapelDoCanal::Verde);
        assert!(!verde.pvp_permitido(true));
        assert!(!verde.pvp_permitido(false));
        assert!(verde.loja_pessoal_permitida());

        let estado = EstadoDoCanal {
            configuracao: ConfiguracaoDoCanal {
                papel: PapelDoCanal::Verde,
                ..configuracao(PapelDoCanal::Normal)
            },
            sessoes_vivas: 2,
        };
        assert_eq!(estado.admitir(), Ok(verde));
        assert_eq!(
            estado.configuracao.com_papel(PapelDoCanal::Normal).papel,
            PapelDoCanal::Normal
        );
    }
}
