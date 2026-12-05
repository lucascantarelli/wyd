//! Build da janela (Tauri v2).
//!
//! O único desvio do padrão é o manifesto do Windows: o `WYD.exe` exige elevação
//! (`requireAdministrator`) e `CreateProcess` a partir de um processo não elevado falha
//! com `ERROR_ELEVATION_REQUIRED` (740), então o botão Jogar nunca abriria o cliente.
//! O conteúdo e a razão estão em `launcher.manifest`.
//!
//! O manifesto entra só no `--release`: é o binário que o jogador recebe. Em `dev`/debug o
//! launcher continua subindo sem UAC (e o `--check` roda em qualquer terminal), o que
//! mantém o ciclo de desenvolvimento e os testes intactos.

fn main() {
    println!("cargo:rerun-if-changed=launcher.manifest");
    let release = std::env::var("PROFILE").is_ok_and(|perfil| perfil == "release");
    let mut attributes = tauri_build::Attributes::new();
    if release {
        let windows =
            tauri_build::WindowsAttributes::new().app_manifest(include_str!("launcher.manifest"));
        attributes = attributes.windows_attributes(windows);
    }
    tauri_build::try_build(attributes).expect("falha no build da janela do launcher");
}
