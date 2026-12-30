//! Janela do launcher (Tauri v2).
//!
//! A composição fica aqui: os corpos dos comandos moram em `comandos/`, a borda Tauri em
//! `adaptador/tauri.rs` e os caminhos/log em `adaptador/caminho.rs`. A janela não tem regra
//! própria: lê o estado pela API fina do núcleo (`wyd_launcher::api`), mostra a página estática
//! de `web/index.html` e registra os cinco comandos finos:
//!
//! - `estado` — pasta do jogo, executável, configuração efetiva, tabela de modos de
//!   vídeo e o resultado da conferência do manifesto;
//! - `salvar` — aplica resolução, som, música, brilho, janela e DXT no
//!   `Config.bin` do cliente (atômico, com `.bak`);
//! - `atualizar` — baixa os arquivos declarados no manifesto confiável e aplica o patch
//!   com rollback pela API fina (fonte e aplicação no núcleo), relatando progresso tipado
//!   à página;
//! - `jogar` — recusa se o manifesto local divergir; fora isso grava o formulário no
//!   `Config.bin` (o cliente lê a configuração no boot), abre o `WYD.exe` com a pasta do
//!   jogo como diretório de trabalho e fecha a janela do launcher (o cliente e o auxiliar
//!   continuam rodando), devolvendo erro legível quando o caminho não serve;
//! - `escolher_pasta` — troca a pasta do jogo e recarrega o estado.
//!
//! Ao abrir a janela, fora do `--check` e do modo auxiliar, o launcher tenta restaurar um
//! `WYD.exe` deixado ajustado por queda do auxiliar; se um cliente antigo ainda estiver usando o
//! executável, registra a falha no `WYDLauncher.log`, mantém o backup e continua abrindo.
//!
//! No binário release o launcher sobe **elevado** (`launcher.manifest`): o cliente declara
//! `requireAdministrator`, e um `CreateProcess` a partir de processo não elevado devolve
//! `ERROR_ELEVATION_REQUIRED` (740). Não há trava de instância única: o jogo permite
//! cinco contas da mesma pessoa online ao mesmo tempo, então abrir vários clientes é
//! comportamento esperado, não erro.
//!
//! Modos de linha de comando (também usados pelo CI, que não abre janela):
//! - `--dir <pasta>`: pasta do jogo (padrão: a pasta deste executável);
//! - `--exe <nome>`: executável dentro da pasta (padrão `WYD.exe`);
//! - `--check`: imprime o estado e sai com `0`/`1` (integridade divergente reprova);
//! - `--sincronizar-canais`: consulta o portal, atualiza `serverlist.bin`/`sn.bin`
//!   na pasta e sai com `0`/`1` (usado por scripts de operação e pelo launcher ao abrir);
//! - `--executar-cliente-ajustado <programa> <pasta> <n> [argumentos]`: modo auxiliar interno
//!   do botão Jogar para o cliente 7662 (aplica o ajuste de render target durante a execução,
//!   imprime o PID do cliente e restaura o `WYD.exe` original quando ele termina).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![deny(missing_docs)]

use std::io::Write;
use std::path::PathBuf;

use wyd_launcher_ui::adaptador::caminho::{registrar_log, resolver_exe, resolver_pasta};
use wyd_launcher_ui::adaptador::tauri as janela;
use wyd_launcher_ui::comandos::verificar::{
    estado_do_dir, resultado_check, sincronizar_canais_na_abertura, AvisoCanais,
};
use wyd_launcher_ui::estado::EstadoDaTela;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--executar-cliente-ajustado") {
        let programa = args.get(2).map(PathBuf::from);
        let diretorio = args.get(3).map(PathBuf::from);
        let quantidade = args.get(4).and_then(|valor| valor.parse::<usize>().ok());
        let extras: Vec<String> = args.iter().skip(5).cloned().collect();
        let resultado = match (programa, diretorio, quantidade) {
            (Some(programa), Some(diretorio), Some(quantidade)) if extras.len() == quantidade => {
                wyd_launcher::api::executar_cliente_ajustado(
                    &programa,
                    &extras,
                    &diretorio,
                    |pid| {
                        println!("{pid}");
                        let _ = std::io::stdout().flush();
                    },
                )
            }
            _ => Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "argumentos do modo auxiliar do launcher inválidos",
            )),
        };
        std::process::exit(if resultado.is_ok() { 0 } else { 1 });
    }
    let dir = resolver_pasta(&args);
    let exe = resolver_exe(&args);
    let api = wyd_launcher_ui::api_local();

    if args.iter().any(|a| a == "--sincronizar-canais") {
        match api.sincronizar_canais(&dir) {
            Ok(relatorio) => {
                println!(
                    "canais: {} canal(is) em {} grupo(s) ({}) alterado={}",
                    relatorio.canais, relatorio.grupos, relatorio.list_version, relatorio.alterado
                );
                std::process::exit(0);
            }
            Err(erro) => {
                eprintln!("canais: {erro}");
                std::process::exit(1);
            }
        }
    }

    if args.iter().any(|a| a == "--check") {
        let estado = estado_do_dir(&dir, &exe);
        let (saida, ok) = resultado_check(&estado);
        print!("{saida}");
        std::process::exit(if ok { 0 } else { 1 });
    }

    if let Err(erro) = wyd_launcher::api::restaurar_ajuste_pendente(&dir.join(&exe)) {
        registrar_log(&dir, &format!("recuperação do WYD.exe adiada: {erro}"));
    }

    // Atualiza `serverlist.bin`/`sn.bin` com os canais publicados pelo portal antes de
    // mostrar a janela; falha de sincronização fica no log e nos avisos do estado.
    let aviso_canais = sincronizar_canais_na_abertura(&api, &dir);

    // Nome próprio: `estado` é o comando registrado no `generate_handler!`.
    let app_estado = std::sync::Mutex::new(EstadoDaTela::carregando(dir, exe));
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(app_estado)
        .manage(AvisoCanais::novo(aviso_canais))
        .invoke_handler(tauri::generate_handler![
            janela::estado,
            janela::salvar,
            janela::atualizar,
            janela::jogar,
            janela::escolher_pasta
        ])
        .run(tauri::generate_context!())
        .expect("erro ao abrir a janela do launcher");
}
