//! Identidade do processo de canal.
//!
//! Um processo = um canal (`LSRV-01`/`LSRV-02`): o binário é o mesmo, mas cada
//! processo recebe `WYD_SERVER_GROUP_ID` e `WYD_SERVER_CHANNEL` e abre os próprios
//! binds. O Compose não compartilha socket nem estado entre `server-canal-1` e
//! `server-canal-2`.

use std::env;

/// Quantidade de canais de jogo da instalação de desenvolvimento.
pub const CANAIS_DA_INSTALACAO: usize = 2;

/// Maior canal aceito por `game.server_channel` (`0007_game_session.sql`).
pub const MAX_CHANNEL: i16 = 10;

/// Maior grupo aceito por `game.server_channel`.
pub const MAX_GROUP: i16 = 9;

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

    /// Lê a identidade do ambiente, com os defaults da instalação local.
    ///
    /// Ausente = grupo 1 / canal 1; valor não numérico ou fora da faixa é erro de
    /// boot, nunca um default silencioso.
    pub fn do_ambiente() -> Result<Self, String> {
        let group_id = ler_i16("WYD_SERVER_GROUP_ID", 1)?;
        let channel = ler_i16("WYD_SERVER_CHANNEL", 1)?;
        Self::novo(group_id, channel)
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
}

fn ler_i16(var: &str, padrao: i16) -> Result<i16, String> {
    match env::var(var) {
        Ok(valor) if !valor.trim().is_empty() => valor
            .parse()
            .map_err(|_| format!("{var} precisa ser um número")),
        _ => Ok(padrao),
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
    }

    #[test]
    fn bind_padrao_e_um_por_canal() {
        assert_eq!(Canal::novo(1, 1).unwrap().bind_padrao(), "127.0.0.1:7100");
        assert_eq!(Canal::novo(1, 2).unwrap().bind_padrao(), "127.0.0.1:7101");
    }
}
