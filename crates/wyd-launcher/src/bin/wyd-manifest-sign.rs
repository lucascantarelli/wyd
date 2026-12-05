//! Assinador do manifesto de release (`ADR-LCH-0001` §3, lacuna `LLCH-05`).
//!
//! Por que um binário no crate que verifica, e não um crate novo: a assinatura só vale se os dois
//! lados canonizarem igual. Este binário usa [`wyd_launcher::canonicalize`], o mesmo código que o
//! `TrustStore` do launcher usa para verificar — não existe segunda implementação de RFC 8785 para
//! divergir, que foi o motivo de o `crates/wyd-ops-signer` sair do repositório em 2026-12-04.
//!
//! A chave privada nunca mora no repositório nem no binário: vem da variável de ambiente
//! `WYD_LAUNCHER_SIGNING_KEY` (secret da operação), no formato `hex` de 32 bytes ou `key_id=hex`.
//! A pública, que o executável embute em compile-time, vem de `WYD_MANIFEST_PUBLIC_KEY` no mesmo
//! formato — e aceita lista separada por `,`/`;`, o que permite rotação com sobreposição
//! (`planejamento-1.0.0/wyd-launcher/docs/specs/manifesto-e-patch.md` §3.2).
//!
//! Modos:
//!
//! - `sign --manifest <json> --out <dir>` — grava `<dir>/manifest.json` na forma canônica (os bytes
//!   que a assinatura cobre, com o `key_id` da chave usada) e `<dir>/manifest.json.sig` com 128
//!   dígitos hexadecimais minúsculos, exatamente como o verificador exige;
//! - `pubkey` — imprime `key_id=hex` da chave pública do par, para preencher a variable;
//! - `verify --dir <dir>` — confere o par publicado com a chave embutida no executável, antes de a
//!   release anexar o manifesto.

use std::path::PathBuf;
use std::process::ExitCode;

use ed25519_dalek::{Signer, SigningKey};
use wyd_launcher::{canonicalize, ler_chaves, Manifest, TrustStore};

/// Secret com a chave privada. Só a operação de release a define.
const VARIAVEL_CHAVE: &str = "WYD_LAUNCHER_SIGNING_KEY";
/// Variable com a chave pública que o executável embute. É material público; nunca vai em secret.
const VARIAVEL_PUBLICA: &str = "WYD_MANIFEST_PUBLIC_KEY";

const USO: &str = "\
uso:
  wyd-manifest-sign sign --manifest <manifest.json> --out <dir>
  wyd-manifest-sign pubkey
  wyd-manifest-sign verify --dir <dir>

sign e pubkey leem WYD_LAUNCHER_SIGNING_KEY (hex de 32 bytes ou key_id=hex).
verify le WYD_MANIFEST_PUBLIC_KEY (key_id=hex, ou lista separada por virgula/ponto e virgula).";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(erro) => {
            eprintln!("wyd-manifest-sign: {erro}");
            ExitCode::from(1)
        }
    }
}

fn executar(args: &[String]) -> Result<(), String> {
    let Some((comando, resto)) = args.split_first() else {
        return Err(USO.to_string());
    };
    match comando.as_str() {
        "sign" => assinar(resto),
        "pubkey" => publicar_chave(),
        "verify" => conferir(resto),
        "help" | "--help" | "-h" => {
            println!("{USO}");
            Ok(())
        }
        outro => Err(format!("comando desconhecido `{outro}`\n{USO}")),
    }
}

/// Valor da opção `nome` (`--manifest`, `--out`, `--dir`); ausência é erro, não padrão.
fn opcao(args: &[String], nome: &str) -> Result<String, String> {
    let mut iterador = args.iter();
    while let Some(arg) = iterador.next() {
        if arg == nome {
            return iterador
                .next()
                .cloned()
                .ok_or_else(|| format!("`{nome}` sem valor\n{USO}"));
        }
    }
    Err(format!("falta `{nome}`\n{USO}"))
}

/// Lê o par da chave privada do ambiente. O valor nunca é impresso.
fn ler_chave_privada() -> Result<(String, SigningKey), String> {
    let bruto = std::env::var(VARIAVEL_CHAVE).map_err(|_| {
        format!(
            "`{VARIAVEL_CHAVE}` não definida: a chave privada vem do secret da operação, \
             nunca do repositório nem do binário"
        )
    })?;
    let bruto = bruto.trim();
    if bruto.is_empty() {
        return Err(format!("`{VARIAVEL_CHAVE}` está vazia"));
    }
    let (key_id, hex) = match bruto.rsplit_once('=') {
        Some((id, hex)) => (id.trim().to_string(), hex.trim().to_string()),
        None => ("default".to_string(), bruto.to_string()),
    };
    if key_id.is_empty() {
        return Err(format!("`{VARIAVEL_CHAVE}` tem `key_id` vazio"));
    }
    let semente: [u8; 32] = decodificar_hex(&hex, 32)
        .map_err(|tamanho| {
            format!("`{VARIAVEL_CHAVE}`: chave privada com {tamanho} caracteres; esperado 64 hex")
        })?
        .try_into()
        .map_err(|_| "chave privada precisa de 32 bytes".to_string())?;
    Ok((key_id, SigningKey::from_bytes(&semente)))
}

/// `sign`: assina a forma canônica e grava o par que o launcher lê.
fn assinar(args: &[String]) -> Result<(), String> {
    let caminho = opcao(args, "--manifest")?;
    let saida = PathBuf::from(opcao(args, "--out")?);
    let (key_id, chave) = ler_chave_privada()?;

    let texto = std::fs::read_to_string(&caminho).map_err(|erro| format!("{caminho}: {erro}"))?;
    let mut valor: serde_json::Value =
        serde_json::from_str(&texto).map_err(|erro| format!("{caminho}: JSON inválido: {erro}"))?;
    let objeto = valor
        .as_object_mut()
        .ok_or_else(|| format!("{caminho}: o manifesto precisa ser um objeto JSON"))?;
    // O `key_id` entra no documento, não no nome do arquivo: é ele que o verificador usa para
    // escolher a chave, e é por isso que a rotação não precisa de migration.
    objeto.insert(
        "key_id".to_string(),
        serde_json::Value::String(key_id.clone()),
    );

    let canonico = canonicalize(&valor).map_err(|erro| format!("canonização: {erro}"))?;
    // A forma é conferida antes de assinar: manifesto que o launcher recusaria não vira release.
    Manifest::from_json(&canonico).map_err(|erro| format!("manifesto inválido: {erro}"))?;

    let assinatura = hexadecimal(&chave.sign(canonico.as_bytes()).to_bytes());
    std::fs::create_dir_all(&saida).map_err(|erro| format!("{}: {erro}", saida.display()))?;
    let manifesto = saida.join("manifest.json");
    let sig = saida.join("manifest.json.sig");
    std::fs::write(&manifesto, &canonico)
        .map_err(|erro| format!("{}: {erro}", manifesto.display()))?;
    std::fs::write(&sig, &assinatura).map_err(|erro| format!("{}: {erro}", sig.display()))?;

    println!("key_id={key_id}");
    println!(
        "public_key={}",
        hexadecimal(chave.verifying_key().as_bytes())
    );
    println!("manifest={}", manifesto.display());
    println!("signature={}", sig.display());
    Ok(())
}

/// `pubkey`: imprime `key_id=hex` para preencher `WYD_MANIFEST_PUBLIC_KEY`.
fn publicar_chave() -> Result<(), String> {
    let (key_id, chave) = ler_chave_privada()?;
    println!("{key_id}={}", hexadecimal(chave.verifying_key().as_bytes()));
    Ok(())
}

/// `verify`: confere o par publicado com a chave que o executável embute.
fn conferir(args: &[String]) -> Result<(), String> {
    let dir = PathBuf::from(opcao(args, "--dir")?);
    let bruto = std::env::var(VARIAVEL_PUBLICA).map_err(|_| {
        format!(
            "`{VARIAVEL_PUBLICA}` não definida: é ela que o executável embute \
             (variable, não secret)"
        )
    })?;
    let chaves = ler_chaves(&bruto);
    if chaves.is_empty() {
        return Err(format!("`{VARIAVEL_PUBLICA}` sem nenhuma chave"));
    }

    let manifesto = dir.join("manifest.json");
    let texto = std::fs::read_to_string(&manifesto)
        .map_err(|erro| format!("{}: {erro}", manifesto.display()))?;
    let sig = dir.join("manifest.json.sig");
    let assinatura =
        std::fs::read_to_string(&sig).map_err(|erro| format!("{}: {erro}", sig.display()))?;
    let documento =
        Manifest::from_json(&texto).map_err(|erro| format!("manifesto inválido: {erro}"))?;
    let key_id = documento.key_id.unwrap_or_else(|| "default".to_string());

    let confianca = TrustStore::new(chaves);
    confianca
        .verify(&key_id, &texto, &assinatura)
        .map_err(|erro| format!("assinatura reprovada: {erro}"))?;
    println!(
        "assinatura confere: key_id={key_id}, {} chave(s) confiada(s), {} byte(s) de manifesto",
        confianca.keys().len(),
        texto.len()
    );
    Ok(())
}

/// Hexadecimal minúsculo, a forma fixada para a chave e para a assinatura.
fn hexadecimal(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut saida = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(saida, "{byte:02x}");
    }
    saida
}

/// `Ok(bytes)` só para hexadecimal do tamanho exato; devolve o tamanho lido no erro.
fn decodificar_hex(texto: &str, bytes_esperados: usize) -> Result<Vec<u8>, usize> {
    if texto.len() != bytes_esperados * 2 {
        return Err(texto.len());
    }
    let mut saida = Vec::with_capacity(bytes_esperados);
    for par in texto.as_bytes().chunks(2) {
        let (alto, baixo) = (valor_hex(par[0]), valor_hex(par[1]));
        match (alto, baixo) {
            (Some(alto), Some(baixo)) => saida.push(alto << 4 | baixo),
            _ => return Err(texto.len()),
        }
    }
    Ok(saida)
}

fn valor_hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    }
}
