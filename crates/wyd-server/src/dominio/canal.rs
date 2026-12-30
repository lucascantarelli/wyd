//! Identidade do processo de canal e feature flags, sem leitura de ambiente.
//!
//! Um processo = um canal (`LSRV-01`/`LSRV-02`): o binário é o mesmo, mas cada processo recebe
//! `WYD_SERVER_GROUP_ID` e `WYD_SERVER_CHANNEL` no bootstrap e abre os próprios binds. O Compose
//! não compartilha socket nem estado entre `server-canal-1` e `server-canal-2`.

use std::collections::HashSet;

/// Quantidade de canais de jogo da instalação de desenvolvimento.
pub const CANAIS_DA_INSTALACAO: usize = 2;

/// Maior canal aceito por `game.server_channel` (`0007_game_session.sql`).
pub const MAX_CHANNEL: i16 = 10;

/// Maior grupo aceito por `game.server_channel`.
pub const MAX_GROUP: i16 = 9;

/// Flag da funcionalidade de login CPSock.
pub const FEATURE_LOGIN: &str = "login";
/// Flag da funcionalidade de jogo (listener TCP de jogo).
pub const FEATURE_GAME: &str = "game";
/// Flag da funcionalidade de métricas (`/metrics`).
pub const FEATURE_METRICS: &str = "metrics";
/// Flag da funcionalidade de controle HTTP interno.
pub const FEATURE_CONTROL: &str = "control";
/// Flag do dreno de `ops.delivery_queue`.
pub const FEATURE_DELIVERY: &str = "delivery";
/// Flag dev-only da ponte de teleporte de duas rotas (`ReqTeleport`/`Action Effect=1`).
pub const FEATURE_TELEPORTE_DEV: &str = "teleporte-dev";
/// Flag de teste dos comandos de GM por sussurro (`WYD_SERVER_GM_COMMANDS=1`).
pub const FEATURE_GM_COMMANDS: &str = super::gm::FEATURE_GM_COMMANDS;

/// Flags ligadas por padrão.
const DEFAULT_ENABLED: &[&str] = &[
    FEATURE_LOGIN,
    FEATURE_GAME,
    FEATURE_METRICS,
    FEATURE_CONTROL,
    FEATURE_DELIVERY,
];

/// Par grupo/canal que identifica o processo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Canal {
    group_id: i16,
    channel: i16,
}

impl Canal {
    /// Monta a identidade validando os limites do schema.
    ///
    /// `group_id` vai de 0 a 9; `channel` vai de 1 a 10. O canal 0 é a linha de
    /// status do grupo, não um processo de jogo.
    pub fn novo(group_id: i16, channel: i16) -> Result<Self, String> {
        if !(0..=MAX_GROUP).contains(&group_id) {
            return Err(format!("WYD_SERVER_GROUP_ID fora de 0..={MAX_GROUP}"));
        }
        if !(1..=MAX_CHANNEL).contains(&channel) {
            return Err(format!("WYD_SERVER_CHANNEL fora de 1..={MAX_CHANNEL}"));
        }
        Ok(Self { group_id, channel })
    }

    /// Grupo (`game.server_channel.group_id`).
    pub fn group_id(&self) -> i16 {
        self.group_id
    }

    /// Canal de jogo (`game.server_channel.channel`).
    pub fn channel(&self) -> i16 {
        self.channel
    }

    /// Bind local padrão das sondas: `127.0.0.1:7100` no canal 1, `:7101` no
    /// canal 2. O Compose sobrescreve com `0.0.0.0` dentro do container.
    pub fn bind_padrao(&self) -> String {
        let porta = 7100 + i32::from(self.channel) - 1;
        format!("127.0.0.1:{porta}")
    }

    /// Bind local padrão do controle TLS: `127.0.0.1:7111` no canal 1, `:7112` no
    /// canal 2. O Compose sobrescreve com `0.0.0.0` dentro do container.
    pub fn bind_controle_padrao(&self) -> String {
        let porta = 7110 + i32::from(self.channel);
        format!("127.0.0.1:{porta}")
    }
}

/// Conjunto de feature flags efetivas do processo.
///
/// Um token com prefixo `!` ou `-` desliga a flag nomeada; um token sem prefixo
/// liga a flag; tokens desconhecidos são guardados e só valem quando consultados.
/// A leitura de `WYD_SERVER_FEATURES` fica no bootstrap, que chama [`FeatureFlags::de_texto`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureFlags {
    disabled: HashSet<String>,
    enabled: HashSet<String>,
}

impl FeatureFlags {
    /// Interpreta uma lista separada por vírgula, como o valor de `WYD_SERVER_FEATURES`.
    #[must_use]
    pub fn de_texto(raw: &str) -> Self {
        let mut flags = Self {
            disabled: HashSet::new(),
            enabled: HashSet::new(),
        };
        for token in raw.split(',') {
            flags.aplicar(token);
        }
        flags
    }

    /// Constrói a partir de uma lista explícita (útil em testes).
    #[must_use]
    pub fn with_tokens(tokens: &[&str]) -> Self {
        let mut flags = Self {
            disabled: HashSet::new(),
            enabled: HashSet::new(),
        };
        for token in tokens {
            flags.aplicar(token);
        }
        flags
    }

    fn aplicar(&mut self, token: &str) {
        let token = token.trim();
        if token.is_empty() {
            return;
        }
        if let Some(nome) = token.strip_prefix('!').or_else(|| token.strip_prefix('-')) {
            let nome = nome.trim().to_lowercase();
            if !nome.is_empty() {
                self.disabled.insert(nome);
            }
        } else {
            self.enabled.insert(token.to_lowercase());
        }
    }

    /// Informa se a flag está ligada.
    #[must_use]
    pub fn is_enabled(&self, flag: &str) -> bool {
        let flag = flag.to_lowercase();
        if self.disabled.contains(&flag) {
            return false;
        }
        if self.enabled.contains(&flag) {
            return true;
        }
        DEFAULT_ENABLED.iter().any(|item| *item == flag)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn aceita_os_dois_canais_da_instalacao() {
        assert_eq!(Canal::novo(1, 1).unwrap().channel(), 1);
        assert_eq!(Canal::novo(1, 2).unwrap().channel(), 2);
        assert_eq!(Canal::novo(1, 2).unwrap().group_id(), 1);
    }

    #[test]
    fn recusa_canal_de_status_e_canal_fora_do_schema() {
        assert!(Canal::novo(1, 0).is_err());
        assert!(Canal::novo(1, 11).is_err());
        assert!(Canal::novo(10, 1).is_err());
        assert!(Canal::novo(-1, 1).is_err());
    }

    #[test]
    fn bind_padrao_e_um_por_canal() {
        assert_eq!(Canal::novo(1, 1).unwrap().bind_padrao(), "127.0.0.1:7100");
        assert_eq!(Canal::novo(1, 2).unwrap().bind_padrao(), "127.0.0.1:7101");
        assert_eq!(
            Canal::novo(1, 1).unwrap().bind_controle_padrao(),
            "127.0.0.1:7111"
        );
        assert_eq!(
            Canal::novo(1, 2).unwrap().bind_controle_padrao(),
            "127.0.0.1:7112"
        );
    }

    #[test]
    fn padrao_liga_as_funcionalidades_conhecidas() {
        let flags = FeatureFlags::with_tokens(&[]);
        assert!(flags.is_enabled(FEATURE_LOGIN));
        assert!(flags.is_enabled(FEATURE_GAME));
        assert!(flags.is_enabled(FEATURE_METRICS));
        assert!(flags.is_enabled(FEATURE_CONTROL));
        assert!(flags.is_enabled(FEATURE_DELIVERY));
    }

    #[test]
    fn desliga_com_prefixo() {
        let flags = FeatureFlags::with_tokens(&["-login", "!metrics"]);
        assert!(!flags.is_enabled(FEATURE_LOGIN));
        assert!(!flags.is_enabled(FEATURE_METRICS));
        assert!(flags.is_enabled(FEATURE_GAME));
    }

    #[test]
    fn liga_funcionalidade_nova_explicitamente() {
        let flags = FeatureFlags::with_tokens(&["beta"]);
        assert!(flags.is_enabled("beta"));
        assert!(!flags.is_enabled("gamma"));
    }

    #[test]
    fn ignora_tokens_vazios_e_caixa() {
        let flags = FeatureFlags::with_tokens(&["", "  ", "-LOGIN"]);
        assert!(!flags.is_enabled(FEATURE_LOGIN));
        assert!(flags.is_enabled(FEATURE_GAME));
    }

    #[test]
    fn de_texto_interpreta_a_lista_do_ambiente() {
        let flags = FeatureFlags::de_texto(" login, -metrics, !control, beta ");
        assert!(flags.is_enabled(FEATURE_LOGIN));
        assert!(!flags.is_enabled(FEATURE_METRICS));
        assert!(!flags.is_enabled(FEATURE_CONTROL));
        assert!(flags.is_enabled("beta"));
        assert!(FeatureFlags::de_texto("").is_enabled(FEATURE_GAME));
        assert!(FeatureFlags::de_texto("  ,  ").is_enabled(FEATURE_GAME));
    }
}
