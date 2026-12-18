//! Limites por sessão, IP e shard (`RF-NET-005`, `LNET-01`, `N2`/`N3`).
//!
//! A política é a decidida em `Q-NET-1 = A`: balde por conexão, teto por IP, teto
//! total por shard, recusa tipada, contador e fechamento. A regra é pura e síncrona; o
//! chamador passa o tempo. Os valores padrão vêm do perfil medido em `LNET-01`.

use std::collections::HashMap;
use std::net::IpAddr;

use crate::error::{Erro, MotivoDeRecusa};

fn u32_limite(valor: usize) -> u32 {
    u32::try_from(valor).unwrap_or(u32::MAX)
}

/// Balde de fichas sem relógio interno; o chamador passa `agora_ms`.
#[derive(Debug, Clone)]
pub struct LimiteTaxa {
    taxa_por_segundo: u32,
    capacidade: u32,
    fichas_mil: u64,
    ultimo_ms: u64,
}

impl LimiteTaxa {
    /// Cria com taxa e capacidade positivas.
    pub fn novo(taxa_por_segundo: u32, capacidade: u32) -> Result<Self, Erro> {
        if taxa_por_segundo == 0 {
            return Err(Erro::Configuracao {
                campo: "taxa_por_segundo",
            });
        }
        if capacidade == 0 {
            return Err(Erro::Configuracao { campo: "rajada" });
        }
        Ok(Self {
            taxa_por_segundo,
            capacidade,
            fichas_mil: u64::from(capacidade) * 1_000,
            ultimo_ms: 0,
        })
    }

    /// Consome uma ficha ou recusa com `RateLimited`.
    pub fn consumir(&mut self, agora_ms: u64) -> Result<(), Erro> {
        if self.permitir(agora_ms) {
            Ok(())
        } else {
            Err(Erro::Recusa {
                motivo: MotivoDeRecusa::RateLimited,
                maximo: self.taxa_por_segundo,
            })
        }
    }

    /// Consome uma ficha se houver; `false` é recusa, não espera.
    pub fn permitir(&mut self, agora_ms: u64) -> bool {
        let decorrido = agora_ms.saturating_sub(self.ultimo_ms);
        let recarga = decorrido.saturating_mul(u64::from(self.taxa_por_segundo));
        self.fichas_mil = self
            .fichas_mil
            .saturating_add(recarga)
            .min(u64::from(self.capacidade) * 1_000);
        self.ultimo_ms = agora_ms;
        if self.fichas_mil >= 1_000 {
            self.fichas_mil -= 1_000;
            true
        } else {
            false
        }
    }

    /// Fichas inteiras disponíveis.
    #[must_use]
    pub fn fichas(&self) -> u32 {
        u32::try_from(self.fichas_mil / 1_000).unwrap_or(u32::MAX)
    }
}

/// Teto de conexões simultâneas por IP (fachada compatível de [`RegistroDeConexoes`]).
///
/// Mantém a API histórica `rate_limit::ConexoesPorIp` sem duplicar a regra: delega ao
/// registro combinado com total ilimitado. O único ponto de verdade da contagem e da
/// recusa `TooManyPerIp` continua em [`RegistroDeConexoes`].
#[derive(Debug)]
pub struct ConexoesPorIp {
    registro: RegistroDeConexoes,
}

impl ConexoesPorIp {
    /// Cria o registro com teto positivo.
    pub fn novo(maximo: usize) -> Result<Self, Erro> {
        Ok(Self {
            registro: RegistroDeConexoes::novo(maximo, usize::MAX)?,
        })
    }

    /// Abre uma conexão para o IP ou recusa com `TooManyPerIp`.
    pub fn abrir(&mut self, ip: IpAddr) -> Result<(), Erro> {
        self.registro.abrir(ip)
    }

    /// Fecha uma conexão do IP.
    pub fn fechar(&mut self, ip: IpAddr) {
        self.registro.fechar(ip);
    }

    /// Conexões abertas do IP.
    #[must_use]
    pub fn abertas(&self, ip: IpAddr) -> usize {
        self.registro.abertas(ip)
    }
}

/// Registro combinado de conexões por IP e por shard (`Q-NET-1 = A`).
#[derive(Debug)]
pub struct RegistroDeConexoes {
    maximo_por_ip: usize,
    maximo_total: usize,
    por_ip: HashMap<IpAddr, usize>,
    total: usize,
}

impl RegistroDeConexoes {
    /// Cria o registro com tetos positivos.
    pub fn novo(maximo_por_ip: usize, maximo_total: usize) -> Result<Self, Erro> {
        if maximo_por_ip == 0 {
            return Err(Erro::Configuracao {
                campo: "max_conexoes_por_ip",
            });
        }
        if maximo_total == 0 {
            return Err(Erro::Configuracao {
                campo: "max_conexoes_por_shard",
            });
        }
        Ok(Self {
            maximo_por_ip,
            maximo_total,
            por_ip: HashMap::new(),
            total: 0,
        })
    }

    /// Admite uma conexão; o teto total tem prioridade quando ambos estão cheios.
    pub fn abrir(&mut self, ip: IpAddr) -> Result<(), Erro> {
        if self.total >= self.maximo_total {
            return Err(Erro::Recusa {
                motivo: MotivoDeRecusa::TooManyTotal,
                maximo: u32_limite(self.maximo_total),
            });
        }
        let atual = self.por_ip.get(&ip).copied().unwrap_or(0);
        if atual >= self.maximo_por_ip {
            return Err(Erro::Recusa {
                motivo: MotivoDeRecusa::TooManyPerIp,
                maximo: u32_limite(self.maximo_por_ip),
            });
        }
        self.por_ip.insert(ip, atual + 1);
        self.total += 1;
        Ok(())
    }

    /// Fecha uma conexão do IP e libera a vaga.
    pub fn fechar(&mut self, ip: IpAddr) {
        if let Some(atual) = self.por_ip.get_mut(&ip) {
            *atual = atual.saturating_sub(1);
            if *atual == 0 {
                self.por_ip.remove(&ip);
            }
            self.total = self.total.saturating_sub(1);
        }
    }

    /// Conexões abertas do IP.
    #[must_use]
    pub fn abertas(&self, ip: IpAddr) -> usize {
        self.por_ip.get(&ip).copied().unwrap_or(0)
    }

    /// Conexões abertas no shard.
    #[must_use]
    pub fn total(&self) -> usize {
        self.total
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ip(texto: &str) -> IpAddr {
        texto.parse().unwrap()
    }

    #[test]
    fn balde_comeca_cheio_e_recarrega_com_tempo() {
        let mut limite = LimiteTaxa::novo(2, 2).unwrap();
        assert!(limite.permitir(0));
        assert!(limite.permitir(0));
        assert!(!limite.permitir(0));
        assert_eq!(limite.fichas(), 0);
        assert!(limite.permitir(500));
        assert!(limite.permitir(1_000));
    }

    #[test]
    fn taxa_invalida_e_recusada() {
        assert!(LimiteTaxa::novo(0, 1).is_err());
        assert!(LimiteTaxa::novo(1, 0).is_err());
        assert!(ConexoesPorIp::novo(0).is_err());
    }

    #[test]
    fn teto_por_ip_fecha_e_libera() {
        let mut registro = ConexoesPorIp::novo(2).unwrap();
        registro.abrir(ip("127.0.0.1")).unwrap();
        registro.abrir(ip("127.0.0.1")).unwrap();
        assert!(matches!(
            registro.abrir(ip("127.0.0.1")),
            Err(Erro::Recusa {
                motivo: MotivoDeRecusa::TooManyPerIp,
                maximo: 2
            })
        ));
        registro.fechar(ip("127.0.0.1"));
        assert_eq!(registro.abertas(ip("127.0.0.1")), 1);
        registro.abrir(ip("127.0.0.1")).unwrap();
        assert_eq!(registro.abertas(ip("127.0.0.1")), 2);
    }

    #[test]
    fn registro_separa_capacidade_do_shard_do_teto_por_ip() {
        let mut registro = RegistroDeConexoes::novo(2, 3).unwrap();
        registro.abrir(ip("127.0.0.1")).unwrap();
        registro.abrir(ip("127.0.0.1")).unwrap();
        assert!(matches!(
            registro.abrir(ip("127.0.0.1")),
            Err(Erro::Recusa {
                motivo: MotivoDeRecusa::TooManyPerIp,
                maximo: 2
            })
        ));
        registro.abrir(ip("127.0.0.2")).unwrap();
        assert!(matches!(
            registro.abrir(ip("127.0.0.3")),
            Err(Erro::Recusa {
                motivo: MotivoDeRecusa::TooManyTotal,
                maximo: 3
            })
        ));
        registro.fechar(ip("127.0.0.2"));
        assert_eq!(registro.total(), 2);
        registro.abrir(ip("127.0.0.3")).unwrap();
    }

    #[test]
    fn consumo_recusa_com_motivo_rate_limited() {
        let mut limite = LimiteTaxa::novo(1, 1).unwrap();
        assert!(limite.consumir(0).is_ok());
        assert!(matches!(
            limite.consumir(0),
            Err(Erro::Recusa {
                motivo: MotivoDeRecusa::RateLimited,
                maximo: 1
            })
        ));
    }
}
