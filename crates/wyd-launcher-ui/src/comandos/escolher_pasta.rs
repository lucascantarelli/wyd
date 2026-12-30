//! Corpo do comando de escolha de pasta: troca a pasta e recarrega o estado da tela.

use std::path::PathBuf;

use crate::adaptador::caminho::registrar_log;
use crate::comandos::verificar::{estado_em_com_aviso, AvisoCanais};
use crate::estado::{EstadoDaTela, EstadoDto};

/// Aplica a pasta escolhida (ou recarrega a atual quando o diálogo é cancelado).
///
/// A troca só é aceita quando a tela está pronta; durante uma carga a transição é recusada
/// pelo [`EstadoDaTela`] e o estado anterior permanece intacto.
pub fn escolher_pasta_em(
    tela: &mut EstadoDaTela,
    escolhido: Option<PathBuf>,
) -> Result<EstadoDto, String> {
    escolher_pasta_em_com_aviso(tela, escolhido, None)
}

/// Aplica a pasta escolhida; ao trocar de pasta, limpa o aviso de canais da pasta anterior.
pub fn escolher_pasta_em_com_aviso(
    tela: &mut EstadoDaTela,
    escolhido: Option<PathBuf>,
    aviso: Option<&AvisoCanais>,
) -> Result<EstadoDto, String> {
    match escolhido {
        Some(pasta) => {
            tela.trocar_pasta(pasta.clone())
                .map_err(|e| e.to_string())?;
            if let Some(aviso) = aviso {
                aviso.limpar();
            }
            registrar_log(
                &pasta,
                &format!("pasta do jogo alterada para {}", pasta.display()),
            );
            estado_em_com_aviso(tela, None)
        }
        None => {
            let texto = aviso.and_then(AvisoCanais::texto);
            estado_em_com_aviso(tela, texto.as_deref())
        }
    }
}
