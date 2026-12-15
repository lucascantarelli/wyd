//! Domínio puro do launcher — regras sem arquivo, rede, processo ou ambiente.
//!
//! Hash e integridade, canonização RFC 8785, verificação de manifesto e assinatura, e regras da
//! lista de canais moram aqui. Quem lê arquivo ou baixa pela rede é o adaptador (`L3`/`L4`); os
//! módulos de topo reexportam estes itens até a migração dos chamadores.

pub mod assinatura;
pub mod canonizacao;
pub mod integridade;
pub mod lista_servidores;
pub mod verificacao;
