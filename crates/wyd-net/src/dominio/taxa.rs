//! Limites por sessão e por IP (`RF-NET-005`, `LNET-01`, `N2`).
//!
//! A política é a decidida em `Q-NET-1 = A`: balde por conexão, teto por IP, recusa
//! tipada, contador e fechamento. A regra é pura e síncrona; o chamador passa o tempo.
//! Os valores continuam parâmetros de operação; o teste congela o comportamento, não
//! um número de produção.

use std::collections::HashMap;
use std::net::IpAddr;

use crate::error::Erro;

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
        if taxa_por_segundo == 0 || capacidade == 0 {
            return Err(Erro::LimiteExcedido {
                escopo: "taxa_invalida",
                maximo: 0,
            });
        }
        Ok(Self {
            taxa_por_segundo,
            capacidade,
            fichas_mil: u64::from(capacidade) * 1_000,
            ultimo_ms: 0,
        })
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

/// Teto de conexões simultâneas por IP.
#[derive(Debug)]
pub struct ConexoesPorIp {
    maximo: usize,
    abertas: HashMap<IpAddr, usize>,
}

impl ConexoesPorIp {
    /// Cria o registro com teto positivo.
    pub fn novo(maximo: usize) -> Result<Self, Erro> {
        if maximo == 0 {
            return Err(Erro::LimiteExcedido {
                escopo: "conexoes_por_ip",
                maximo: 0,
            });
        }
        Ok(Self {
            maximo,
            abertas: HashMap::new(),
        })
    }

    /// Abre uma conexão para o IP ou recusa.
    pub fn abrir(&mut self, ip: IpAddr) -> Result<(), Erro> {
        let atual = self.abertas.get(&ip).copied().unwrap_or(0);
        if atual >= self.maximo {
            return Err(Erro::LimiteExcedido {
                escopo: "conexoes_por_ip",
                maximo: u32::try_from(self.maximo).unwrap_or(u32::MAX),
            });
        }
        self.abertas.insert(ip, atual + 1);
        Ok(())
    }

    /// Fecha uma conexão do IP.
    pub fn fechar(&mut self, ip: IpAddr) {
        if let Some(atual) = self.abertas.get_mut(&ip) {
            *atual = atual.saturating_sub(1);
            if *atual == 0 {
                self.abertas.remove(&ip);
            }
        }
    }

    /// Conexões abertas do IP.
    #[must_use]
    pub fn abertas(&self, ip: IpAddr) -> usize {
        self.abertas.get(&ip).copied().unwrap_or(0)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ip() -> IpAddr {
        "127.0.0.1".parse().unwrap()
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
        registro.abrir(ip()).unwrap();
        registro.abrir(ip()).unwrap();
        assert!(matches!(
            registro.abrir(ip()),
            Err(Erro::LimiteExcedido {
                escopo: "conexoes_por_ip",
                maximo: 2
            })
        ));
        registro.fechar(ip());
        assert_eq!(registro.abertas(ip()), 1);
        registro.abrir(ip()).unwrap();
        assert_eq!(registro.abertas(ip()), 2);
    }
}
