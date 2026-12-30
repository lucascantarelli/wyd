//! Abertura do cliente pela API fina, na ordem integridade → plano → canais → configuração → processo.

use std::path::{Path, PathBuf};

use crate::aplicacao::abrir_jogo::{self, JogoError};

use super::estado::{Integridade, SituacaoIntegridade};
use super::{Api, EntradaConfig, ErroApi};

/// Relatório tipado de uma abertura bem-sucedida pela janela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JogoAberto {
    /// PID do processo criado.
    pub pid: u32,
    /// Pasta de trabalho usada pelo cliente.
    pub dir: PathBuf,
    /// `true` quando a configuração do formulário foi gravada antes de abrir.
    pub configuracao_aplicada: bool,
}

impl Api {
    /// Caminho do botão Jogar: aplica a configuração da janela e abre o cliente.
    ///
    /// A ordem é deliberada — **integridade → plano → canais → configuração → processo** — para
    /// que uma pasta errada não deixe `Config.bin` para trás e para que o cliente, que lê a
    /// configuração e a lista no boot, já suba com o que está no formulário e nos arquivos
    /// sincronizados. Executável ausente ou nome inválido é recusado antes de qualquer
    /// escrita; divergência de integridade recusa com [`ErroApi::IntegridadeDivergente`].
    pub fn jogar(
        &self,
        dir: &Path,
        exe: &str,
        entrada: Option<&EntradaConfig>,
    ) -> Result<JogoAberto, ErroApi> {
        self.jogar_com_observador(dir, exe, entrada, |_| {})
    }

    /// Caminho do botão Jogar que observa a conferência de integridade uma única vez.
    ///
    /// A conferência é feita uma vez e `observador` recebe o resultado antes da decisão de
    /// abertura; a janela registra o log sem repetir a leitura dos arquivos.
    pub fn jogar_com_observador(
        &self,
        dir: &Path,
        exe: &str,
        entrada: Option<&EntradaConfig>,
        observador: impl FnOnce(&Integridade),
    ) -> Result<JogoAberto, ErroApi> {
        let integridade = self.integridade(dir);
        observador(&integridade);
        if integridade.situacao == SituacaoIntegridade::Divergente {
            return Err(ErroApi::IntegridadeDivergente {
                detalhe: integridade.detalhe,
            });
        }

        let plano =
            abrir_jogo::planejar(self.arquivo.as_ref(), dir, exe, &[]).map_err(ErroApi::Plano)?;
        // O cliente lê `serverlist.bin`/`sn.bin` no boot: a lista do portal é obrigatória e
        // uma falha de sincronização recusa a abertura em vez de esconder o erro.
        self.sincronizar_canais(dir)?;
        let configuracao_aplicada = match entrada {
            Some(entrada) => {
                self.salvar(dir, entrada)?;
                true
            }
            None => false,
        };
        match abrir_jogo::abrir(self.processo.as_ref(), &plano) {
            Ok(aberto) => Ok(JogoAberto {
                pid: aberto.pid,
                dir: aberto.dir,
                configuracao_aplicada,
            }),
            Err(JogoError::Io(erro)) if erro.raw_os_error() == Some(740) => {
                Err(ErroApi::ElevacaoNecessaria)
            }
            Err(erro) => Err(ErroApi::Abertura(erro)),
        }
    }
}
