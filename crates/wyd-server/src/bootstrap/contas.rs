//! Arquivo de contas de desenvolvimento do login CPSock.
//!
//! O binário prepara o arquivo `login:hash-argon2id[:pin_hash-argon2id]` no start quando o login
//! está ligado: se o caminho já existe e não está vazio, ele é usado sem alteração; se não existe,
//! as contas vêm do arquivo declarado em `WYD_SERVER_ACCOUNTS_SEED` (linhas
//! `login:hash[:pin_hash]`) ou, sem ele, da conta única de
//! `WYD_SERVER_LOGIN_USER`/`WYD_SERVER_LOGIN_PASSWORD`/`WYD_SERVER_LOGIN_PIN`; só os hashes são
//! gravados. Nunca entra senha ou PIN em claro no arquivo nem em log.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use argon2::password_hash::phc::PasswordHash;

use crate::adaptador::saida::arquivo::{hash_de_pin, hash_de_senha};
use crate::dominio::canal::{FeatureFlags, FEATURE_LOGIN};
use crate::dominio::pin;

use super::configuracao::{Credenciais, Login, PIN_ENV, SENHA_ENV, USUARIO_ENV};

/// Estado do arquivo de contas depois da preparação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Estado {
    Existentes,
    Geradas,
}

/// Prepara o arquivo de contas quando o login está ligado, sem sobrescrever um arquivo existente.
///
/// # Errors
///
/// Devolve a linha `event=fatal ...` quando o arquivo existente está vazio, falta credencial de
/// desenvolvimento, o arquivo de declaração está ausente/vazio/inválido ou o hash/escrita falha; o
/// chamador registra a linha e mantém o login desligado.
pub(super) fn preparar(
    flags: &FeatureFlags,
    login: &Login,
    credenciais: &Credenciais,
) -> Result<(), String> {
    if !flags.is_enabled(FEATURE_LOGIN) {
        return Ok(());
    }
    let estado = match credenciais.seed.as_deref() {
        Some(seed) => garantir_arquivo_do_seed(Path::new(&login.contas), Path::new(seed))?,
        None => garantir_arquivo(
            Path::new(&login.contas),
            &credenciais.usuario,
            &credenciais.senha,
            &credenciais.pin,
        )?,
    };
    match estado {
        Estado::Existentes => eprintln!(
            "event=info motivo=contas_existentes arquivo={}",
            login.contas
        ),
        Estado::Geradas => {
            if credenciais.seed.is_some() {
                eprintln!(
                    "event=info motivo=contas_geradas arquivo={} origem=seed",
                    login.contas
                );
            } else {
                eprintln!(
                    "event=info motivo=contas_geradas arquivo={} usuario={}",
                    login.contas, credenciais.usuario
                );
            }
        }
    }
    Ok(())
}

fn verificar_existente(caminho: &Path) -> Result<Option<Estado>, String> {
    if !caminho.exists() {
        return Ok(None);
    }
    let metadata = fs::metadata(caminho).map_err(|erro| {
        format!(
            "event=fatal motivo=contas_ilegiveis arquivo={} erro={erro}",
            caminho.display()
        )
    })?;
    if !metadata.is_file() {
        return Err(format!(
            "event=fatal motivo=contas_invalidas arquivo={}",
            caminho.display()
        ));
    }
    if metadata.len() == 0 {
        return Err(format!(
            "event=fatal motivo=contas_vazias arquivo={}",
            caminho.display()
        ));
    }
    Ok(Some(Estado::Existentes))
}

fn garantir_arquivo(
    caminho: &Path,
    usuario: &str,
    senha: &str,
    pin: &str,
) -> Result<Estado, String> {
    if let Some(estado) = verificar_existente(caminho)? {
        return Ok(estado);
    }

    if usuario.is_empty() || senha.is_empty() {
        return Err(format!(
            "event=fatal motivo=credencial_ausente variaveis={USUARIO_ENV},{SENHA_ENV}"
        ));
    }
    if !usuario_valido(usuario) {
        return Err("event=fatal motivo=usuario_invalido".to_string());
    }
    let hash =
        hash_de_senha(senha).map_err(|erro| format!("event=fatal motivo=hash erro={erro}"))?;
    if !hash.starts_with("$argon2id$") {
        return Err("event=fatal motivo=hash_invalido".to_string());
    }
    let linha = if pin.is_empty() {
        format!("{usuario}:{hash}\n")
    } else {
        pin::normalizar(pin.as_bytes())
            .map_err(|_| format!("event=fatal motivo=pin_invalido variavel={PIN_ENV}"))?;
        let pin_hash =
            hash_de_pin(pin).map_err(|erro| format!("event=fatal motivo=hash_pin erro={erro}"))?;
        format!("{usuario}:{hash}:{pin_hash}\n")
    };

    criar_pasta(caminho)?;
    escrever_temporario(caminho, &linha)?;
    Ok(Estado::Geradas)
}

fn garantir_arquivo_do_seed(caminho: &Path, seed: &Path) -> Result<Estado, String> {
    if let Some(estado) = verificar_existente(caminho)? {
        return Ok(estado);
    }
    let texto = fs::read_to_string(seed).map_err(|erro| {
        format!(
            "event=fatal motivo=contas_seed_ilegivel arquivo={} erro={erro}",
            seed.display()
        )
    })?;
    let mut linhas = Vec::new();
    for (indice, linha) in texto.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let mut partes = linha.split(':');
        let login = partes.next().unwrap_or("").trim();
        let hash = partes.next().ok_or_else(|| {
            format!(
                "event=fatal motivo=contas_seed_invalido arquivo={} linha={} motivo=esperado_login_hash",
                seed.display(),
                indice + 1
            )
        })?;
        let pin_hash = partes.next().map(str::trim);
        if partes.next().is_some() {
            return Err(format!(
                "event=fatal motivo=contas_seed_invalido arquivo={} linha={} motivo=esperado_login_hash",
                seed.display(),
                indice + 1
            ));
        }
        let hash = hash.trim();
        if !usuario_valido(login) {
            return Err(format!(
                "event=fatal motivo=usuario_invalido arquivo={} linha={}",
                seed.display(),
                indice + 1
            ));
        }
        if !hash.starts_with("$argon2id$") || PasswordHash::new(hash).is_err() {
            return Err(format!(
                "event=fatal motivo=hash_invalido arquivo={} linha={}",
                seed.display(),
                indice + 1
            ));
        }
        let mut gerada = format!("{login}:{hash}");
        if let Some(pin_hash) = pin_hash {
            if !pin_hash.starts_with("$argon2id$") || PasswordHash::new(pin_hash).is_err() {
                return Err(format!(
                    "event=fatal motivo=hash_invalido arquivo={} linha={}",
                    seed.display(),
                    indice + 1
                ));
            }
            gerada.push(':');
            gerada.push_str(pin_hash);
        }
        linhas.push(format!("{gerada}\n"));
    }
    if linhas.is_empty() {
        return Err(format!(
            "event=fatal motivo=contas_seed_vazio arquivo={}",
            seed.display()
        ));
    }
    criar_pasta(caminho)?;
    escrever_temporario(caminho, &linhas.concat())?;
    Ok(Estado::Geradas)
}

fn usuario_valido(usuario: &str) -> bool {
    !usuario.is_empty()
        && usuario.len() <= 16
        && !usuario.chars().any(|c| c == ':' || c.is_control())
}

fn criar_pasta(caminho: &Path) -> Result<(), String> {
    if let Some(pai) = caminho.parent() {
        if !pai.as_os_str().is_empty() {
            fs::create_dir_all(pai).map_err(|erro| {
                format!(
                    "event=fatal motivo=contas_escrita arquivo={} erro={erro}",
                    caminho.display()
                )
            })?;
        }
    }
    Ok(())
}

fn temporario_de(caminho: &Path) -> PathBuf {
    let nome = caminho
        .file_name()
        .and_then(|nome| nome.to_str())
        .unwrap_or("contas.dev");
    caminho.with_file_name(format!(".{nome}.tmp"))
}

fn escrever_temporario(caminho: &Path, conteudo: &str) -> Result<(), String> {
    let temporario = temporario_de(caminho);
    let resultado = (|| -> std::io::Result<()> {
        let mut opcoes = OpenOptions::new();
        opcoes.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opcoes.mode(0o600);
        }
        let mut arquivo = opcoes.open(&temporario)?;
        arquivo.write_all(conteudo.as_bytes())?;
        arquivo.sync_all()?;
        Ok(())
    })();
    if let Err(erro) = resultado {
        let _ = fs::remove_file(&temporario);
        return Err(format!(
            "event=fatal motivo=contas_escrita arquivo={} erro={erro}",
            caminho.display()
        ));
    }
    fs::rename(&temporario, caminho).map_err(|erro| {
        let _ = fs::remove_file(&temporario);
        format!(
            "event=fatal motivo=contas_escrita arquivo={} erro={erro}",
            caminho.display()
        )
    })
}

#[cfg(test)]
mod testes;
