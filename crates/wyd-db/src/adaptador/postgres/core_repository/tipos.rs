//! Tipos públicos do adaptador PostgreSQL do contrato C4.

/// Configuração administrativa do canal e sessões vivas no grupo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanalBanco {
    /// `game.server_channel.enabled`.
    pub enabled: bool,
    /// `game.server_channel.max_players`.
    pub max_players: i32,
    /// `game.server_channel.maintenance`.
    pub maintenance: bool,
    /// `game.server_channel.role` (`normal` ou `verde`).
    pub role: String,
    /// Sessões vivas do grupo/canal no momento da leitura.
    pub sessoes_vivas: i64,
}

/// Atributos de roteamento de chat lidos de `game.account`/`game.guild_member`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtributosDeChatBanco {
    /// Conta com papel `moderator` ou `admin`.
    pub staff: bool,
    /// `game.guild_member.guild_id`, se houver.
    pub guilda: Option<i64>,
}
