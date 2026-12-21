//! Adaptador de processo local para a porta [`crate::porta::processo::Processo`].
//!
//! Usa `std::process::Command` sem shell; os argumentos entram um a um e o diretório de trabalho
//! é a pasta do jogo, que é o contrato observado pelo cliente.
//!
//! O cliente 7662 pede as seis texturas de render target com `D3DPOOL_MANAGED` (`1`), combinação
//! recusada pelo Direct3D 9 moderno com `D3DERR_INVALIDCALL`; o `WYD.log` registra
//! `Error in Init Render Target Texture` e o cliente não desenha. O ajuste troca apenas esse
//! imediato para `D3DPOOL_DEFAULT` (`0`) no arquivo **enquanto o cliente roda**, por um processo
//! auxiliar do próprio launcher; ao fim da execução o arquivo original é restaurado, para manter
//! a identidade de build 7662 (`SHA-256` original) exigida pela captura.
//!
//! A troca em disco é protegida por três peças na pasta do jogo:
//!
//! - `WYD_BACKUP`: cópia de recuperação do `WYD.exe` original (`SHA-256` conferido contra a
//!   build 7662), gravada antes do ajuste e mantida enquanto o arquivo estiver ajustado; se o
//!   launcher/auxiliar morrer, a próxima abertura do launcher restaura o original (ou mantém o
//!   backup se um cliente antigo ainda estiver em uso) e a próxima execução também restaura ao
//!   fechar o cliente;
//! - `WYDLauncher.guarda.lock`: trava exclusiva curta que serializa escrever o backup, aplicar o
//!   ajuste e restaurar o original entre auxiliares;
//! - `WYDLauncher.execucao.lock`: trava compartilhada presa por cada auxiliar enquanto o cliente
//!   dele roda; só quem consegue a trava exclusiva depois de soltar a sua — ou seja, o último
//!   cliente a sair — restaura o original. Vários clientes simultâneos compartilham o mesmo
//!   arquivo ajustado sem um restaurar por cima do outro.
//!
//! A escrita do `WYD.exe`, do backup e da restauração usa arquivo temporário + troca atômica, para
//! que uma queda no meio da gravação não deixe o executável truncado.
//!
//! O cliente não herda `stdin`/`stdout`/`stderr` do launcher (`Stdio::null`): um launcher cuja saída
//! é capturada em pipe não pode ficar preso aberto pelo cliente, que continua rodando depois que a
//! janela fecha. Um thread de fundo espera o filho e o recolhe, evitando zumbi no Unix; o `Child`
//! fica em um `Arc<Mutex<Option<Child>>>` para que uma falha ao criar o thread encerre e recolha o
//! filho antes de devolver o erro.

mod apoio;

#[cfg(test)]
mod testes;

use std::fs;
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

use self::apoio::{
    abrir_lock, bytes_ajustados, bytes_originais, caminhos_de_apoio, finalizar_e_restaurar,
    garantir_backup, gravar_atomico, precisa_ajuste_render_target, variante_wyd, VarianteWyd,
};
use crate::porta::processo::Processo;

/// Inicia um processo local com diretório de trabalho próprio.
#[derive(Debug, Default, Clone)]
pub struct ProcessoLocal {
    executavel: Option<PathBuf>,
}

impl ProcessoLocal {
    /// Cria o adaptador com o caminho do executável do launcher usado no modo auxiliar.
    #[must_use]
    pub fn com_executavel(executavel: impl Into<PathBuf>) -> Self {
        Self {
            executavel: Some(executavel.into()),
        }
    }
}

fn retirar_filho(filho: &Mutex<Option<Child>>) -> Option<Child> {
    match filho.lock() {
        Ok(mut guarda) => guarda.take(),
        Err(envenenado) => envenenado.into_inner().take(),
    }
}

/// Restaura, na abertura do launcher, um `WYD.exe` deixado ajustado por queda do auxiliar.
///
/// Não altera arquivo fora da build 7662 nem espera auxiliar ativo: se a trava compartilhada de
/// execução estiver ocupada, devolve `Ok(())` sem tocar no executável nem no backup. Se o arquivo
/// estiver ajustado e a troca atômica falhar (por exemplo, cliente antigo ainda segurando o
/// executável no Windows), devolve o erro e preserva o backup para a próxima abertura ou para a
/// restauração normal ao sair do cliente.
pub fn restaurar_ajuste_pendente(programa: &Path) -> io::Result<()> {
    apoio::restaurar_ajuste_pendente(programa)
}

/// Executa o cliente 7662 no modo auxiliar do launcher, com o ajuste de render target ativo
/// só durante a execução e o `WYD.exe` original restaurado quando o último cliente termina.
///
/// `ao_iniciar` recebe o PID do cliente assim que ele é criado, antes de o auxiliar aguardar o
/// término; o modo headless do launcher usa esse retorno para devolver o PID ao botão Jogar.
/// Arquivo fora da build 7662 conhecida é recusado sem alteração. Antes de ajustar, grava o
/// backup de recuperação; dois clientes simultâneos compartilham o ajuste e só o último a sair
/// restaura o original.
pub fn executar_cliente_ajustado<F>(
    programa: &Path,
    argumentos: &[String],
    diretorio: &Path,
    ao_iniciar: F,
) -> io::Result<()>
where
    F: FnOnce(u32),
{
    let apoio = caminhos_de_apoio(programa);
    let arquivo_execucao = abrir_lock(&apoio.execucao)?;
    arquivo_execucao.lock_shared()?;

    let original = {
        let arquivo_guarda = abrir_lock(&apoio.guarda)?;
        arquivo_guarda.lock()?;
        let bytes = fs::read(programa)?;
        let variante = variante_wyd(&bytes).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "WYD.exe fora da build 7662 esperada; o ajuste de render target não foi aplicado",
            )
        })?;
        let original = bytes_originais(&bytes, variante)?;
        garantir_backup(&apoio.backup, &original)?;
        if variante == VarianteWyd::Original {
            let ajustado = bytes_ajustados(&bytes)?;
            if let Err(erro) = gravar_atomico(programa, &ajustado) {
                let _ = fs::remove_file(&apoio.backup);
                return Err(erro);
            }
        }
        original
    };

    let mut filho = match Command::new(programa)
        .args(argumentos)
        .current_dir(diretorio)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(filho) => filho,
        Err(erro) => {
            let _ = finalizar_e_restaurar(programa, &apoio, &original, arquivo_execucao);
            return Err(erro);
        }
    };
    ao_iniciar(filho.id());
    let _ = filho.wait();
    finalizar_e_restaurar(programa, &apoio, &original, arquivo_execucao)?;
    Ok(())
}

fn ler_pid_do_auxiliar(mut auxiliar: Child) -> io::Result<u32> {
    let Some(stdout) = auxiliar.stdout.take() else {
        let _ = auxiliar.kill();
        return Err(io::Error::other("auxiliar do launcher sem stdout"));
    };
    let mut leitor = BufReader::new(stdout);
    let mut linha = String::new();
    if leitor.read_line(&mut linha)? == 0 {
        let _ = auxiliar.wait();
        return Err(io::Error::other(
            "auxiliar do launcher encerrou antes de iniciar o cliente",
        ));
    }
    linha.trim().parse::<u32>().map_err(|erro| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("PID inválido devolvido pelo auxiliar do launcher: {erro}"),
        )
    })
}

fn iniciar_pelo_auxiliar(
    programa: &Path,
    argumentos: &[String],
    diretorio: &Path,
    executavel: Option<&Path>,
) -> io::Result<u32> {
    let executavel = executavel.ok_or_else(|| {
        io::Error::other("executável do launcher não informado para iniciar o auxiliar")
    })?;
    let mut comando = Command::new(executavel);
    comando
        .arg("--executar-cliente-ajustado")
        .arg(programa)
        .arg(diretorio)
        .arg(argumentos.len().to_string());
    for argumento in argumentos {
        comando.arg(argumento);
    }
    comando
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let auxiliar = comando.spawn()?;
    ler_pid_do_auxiliar(auxiliar)
}

impl Processo for ProcessoLocal {
    fn iniciar(&self, programa: &Path, argumentos: &[String], diretorio: &Path) -> io::Result<u32> {
        if precisa_ajuste_render_target(programa) {
            return iniciar_pelo_auxiliar(
                programa,
                argumentos,
                diretorio,
                self.executavel.as_deref(),
            );
        }
        let filho = Command::new(programa)
            .args(argumentos)
            .current_dir(diretorio)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let pid = filho.id();
        let filho = Arc::new(Mutex::new(Some(filho)));
        let para_recolher = Arc::clone(&filho);
        match thread::Builder::new()
            .name(format!("wyd-cliente-{pid}"))
            .spawn(move || {
                if let Some(mut crianca) = retirar_filho(&para_recolher) {
                    let _ = crianca.wait();
                }
            }) {
            Ok(_) => Ok(pid),
            Err(erro) => {
                if let Some(mut crianca) = retirar_filho(&filho) {
                    let _ = crianca.kill();
                    let _ = crianca.wait();
                }
                Err(erro)
            }
        }
    }
}
