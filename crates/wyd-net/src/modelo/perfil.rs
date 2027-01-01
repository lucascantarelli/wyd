//! Perfil de rede derivado da medição `LNET-01` (2026-12-17).
//!
//! Cada constante aponta para o ponto da escada em
//! `planejamento-0.1.0/wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.6.2.
//! Nenhum valor é inventado; o perfil é configurável pelo chamador e este é o default medido.

use crate::error::Erro;

/// Piso inteiro da taxa sustentada medida em 1 conexão por 60 s: 486,4 req/s (§4.6.2).
pub const TAXA_POR_SEGUNDO_PADRAO: u32 = 486;

/// Teto inteiro da rajada medida em 1 conexão: 492,9 req/s (§4.6.2).
pub const RAJADA_PADRAO: u32 = 493;

/// Primeiro ponto de saturação medido em origem única: 10 conexões (§4.6.2).
pub const MAX_CONEXOES_POR_IP_PADRAO: usize = 10;

/// Teto total do shard; igual ao por IP porque a medição de 1 origem não os separa (§4.6.2).
pub const MAX_CONEXOES_POR_SHARD_PADRAO: usize = 10;

/// Prazo de handshake que produziu 10,085 s medidos em 2/2 amostras (§4.6.2).
pub const TIMEOUT_HANDSHAKE_MS_PADRAO: u64 = 10_000;

/// Prazo de ociosidade que produziu 120,769 s medidos (§4.6.2).
pub const TIMEOUT_OCIOSO_MS_PADRAO: u64 = 120_000;

/// Parâmetros de admissão, taxa e prazo do transporte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerfilDeRede {
    /// Fichas repostas por segundo em cada conexão.
    pub taxa_por_segundo: u32,
    /// Capacidade inicial do balde de cada conexão.
    pub rajada: u32,
    /// Teto de conexões simultâneas por IP.
    pub max_conexoes_por_ip: usize,
    /// Teto total de conexões simultâneas do shard.
    pub max_conexoes_por_shard: usize,
    /// Prazo do handshake em milissegundos.
    pub timeout_handshake_ms: u64,
    /// Prazo ocioso da sessão autenticada em milissegundos.
    pub timeout_ocioso_ms: u64,
}

impl PerfilDeRede {
    /// Perfil congelado a partir da medição de 2026-12-17 (§4.6.2).
    #[must_use]
    pub const fn medido() -> Self {
        Self {
            taxa_por_segundo: TAXA_POR_SEGUNDO_PADRAO,
            rajada: RAJADA_PADRAO,
            max_conexoes_por_ip: MAX_CONEXOES_POR_IP_PADRAO,
            max_conexoes_por_shard: MAX_CONEXOES_POR_SHARD_PADRAO,
            timeout_handshake_ms: TIMEOUT_HANDSHAKE_MS_PADRAO,
            timeout_ocioso_ms: TIMEOUT_OCIOSO_MS_PADRAO,
        }
    }

    /// Perfil medido com os dois tetos de conexão sobrescritos pelo chamador.
    ///
    /// Usar em dev/teste para elevar a população de bots; `medido()` continua
    /// sendo o padrão de produção. Zero continua reprovado por [`Self::validar`].
    #[must_use]
    pub const fn com_limites(max_conexoes_por_ip: usize, max_conexoes_por_shard: usize) -> Self {
        let mut perfil = Self::medido();
        perfil.max_conexoes_por_ip = max_conexoes_por_ip;
        perfil.max_conexoes_por_shard = max_conexoes_por_shard;
        perfil
    }

    /// Recusa parâmetros nulos que tornariam o limite inoperante.
    pub fn validar(&self) -> Result<(), Erro> {
        if self.taxa_por_segundo == 0 {
            return Err(Erro::Configuracao {
                campo: "taxa_por_segundo",
            });
        }
        if self.rajada == 0 {
            return Err(Erro::Configuracao { campo: "rajada" });
        }
        if self.max_conexoes_por_ip == 0 {
            return Err(Erro::Configuracao {
                campo: "max_conexoes_por_ip",
            });
        }
        if self.max_conexoes_por_shard == 0 {
            return Err(Erro::Configuracao {
                campo: "max_conexoes_por_shard",
            });
        }
        if self.timeout_handshake_ms == 0 {
            return Err(Erro::Configuracao {
                campo: "timeout_handshake_ms",
            });
        }
        if self.timeout_ocioso_ms == 0 {
            return Err(Erro::Configuracao {
                campo: "timeout_ocioso_ms",
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn perfil_medido_aponta_para_a_escada_de_lnet_01() {
        let perfil = PerfilDeRede::medido();
        assert_eq!(perfil.taxa_por_segundo, 486);
        assert_eq!(perfil.rajada, 493);
        assert_eq!(perfil.max_conexoes_por_ip, 10);
        assert_eq!(perfil.max_conexoes_por_shard, 10);
        assert_eq!(perfil.timeout_handshake_ms, 10_000);
        assert_eq!(perfil.timeout_ocioso_ms, 120_000);
        assert!(perfil.validar().is_ok());
    }

    #[test]
    fn perfil_com_limites_preserva_o_resto_do_medido() {
        let perfil = PerfilDeRede::com_limites(29, 29);
        assert_eq!(perfil.max_conexoes_por_ip, 29);
        assert_eq!(perfil.max_conexoes_por_shard, 29);
        assert_eq!(perfil.taxa_por_segundo, 486);
        assert_eq!(perfil.rajada, 493);
        assert_eq!(perfil.timeout_handshake_ms, 10_000);
        assert_eq!(perfil.timeout_ocioso_ms, 120_000);
        assert!(perfil.validar().is_ok());
        assert!(PerfilDeRede::com_limites(0, 29).validar().is_err());
        assert!(PerfilDeRede::com_limites(29, 0).validar().is_err());
    }

    #[test]
    fn perfil_com_campo_nulo_reprova_pelo_nome() {
        let invalido = PerfilDeRede {
            taxa_por_segundo: 0,
            ..PerfilDeRede::medido()
        };
        let erro = invalido.validar().expect_err("taxa nula deve reprovar");
        assert_eq!(erro.to_string(), "E_CONFIG: taxa_por_segundo inválido");
    }
}
