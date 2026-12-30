//! Sincronização e leitura dos canais do portal pela API fina.
//!
//! O estado da janela mostra os canais que estão de fato nos arquivos do cliente
//! (`serverlist.bin` + nomes do `sn.bin`), não o que o portal disse na última consulta:
//! assim a tela reflete exatamente o que o `WYD.exe` vai ler.

use std::path::Path;

use crate::adaptador::http::CanalHttp;
use crate::aplicacao::sincronizar_canais::{self, CanaisError, RelatorioCanais};
use crate::porta::canais::FonteCanais;
use crate::serverlist::{canais_do_grid, decode, parse_sn};

use super::{Api, ErroApi};

/// Canal conectável lido da pasta do cliente, com o nome do grupo vindo do `sn.bin`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanalEstado {
    /// Grupo (1..9).
    pub grupo: usize,
    /// Canal (1..10).
    pub canal: usize,
    /// Host puro gravado na grade.
    pub endereco: String,
    /// Nome do grupo em `sn.bin` (`WYD` quando ausente).
    pub servidor: String,
}

impl Api {
    /// Sincroniza os arquivos do cliente com a lista pública de canais do portal.
    ///
    /// Falha de rede ou lista recusada volta como [`ErroApi::Canais`] sem apagar os arquivos
    /// atuais; Jogar e Atualizar propagam o erro em vez de esconder a divergência. Com a
    /// sincronização desligada (`WYD_LAUNCHER_SEM_CANAIS=1`), devolve relatório vazio sem
    /// consultar o portal nem tocar nos arquivos adaptados pelo ECAP.
    pub fn sincronizar_canais(&self, dir: &Path) -> Result<RelatorioCanais, ErroApi> {
        if !self.sincronizar_canais_ativo {
            return Ok(RelatorioCanais {
                canais: 0,
                grupos: 0,
                list_version: String::new(),
                alterado: false,
            });
        }
        let http;
        let fonte: &dyn FonteCanais = match self.fonte_canais.as_deref() {
            Some(fonte) => fonte,
            None => {
                http = CanalHttp::novo().map_err(|erro| CanaisError::Fonte(erro.to_string()))?;
                &http
            }
        };
        sincronizar_canais::sincronizar(dir, self.arquivo.as_ref(), fonte, &self.canais_url)
            .map_err(ErroApi::Canais)
    }

    /// Lê os canais gravados na pasta do cliente.
    #[must_use]
    pub fn canais_do_dir(&self, dir: &Path) -> Vec<CanalEstado> {
        let bin = match self.arquivo.ler(&dir.join("serverlist.bin")) {
            Ok(Some(bytes)) => bytes,
            _ => return Vec::new(),
        };
        let grid = match decode(&bin) {
            Ok(grid) => grid,
            Err(_) => return Vec::new(),
        };
        let nomes = self
            .arquivo
            .ler(&dir.join("sn.bin"))
            .ok()
            .flatten()
            .and_then(|bytes| parse_sn(&bytes).ok());
        canais_do_grid(&grid)
            .into_iter()
            .map(|canal| {
                let servidor = nomes
                    .as_ref()
                    .and_then(|sn| sn.names.get(canal.grupo))
                    .filter(|nome| !nome.is_empty())
                    .cloned()
                    .unwrap_or_else(|| "WYD".to_string());
                CanalEstado {
                    grupo: canal.grupo,
                    canal: canal.canal,
                    endereco: canal.endereco,
                    servidor,
                }
            })
            .collect()
    }
}
