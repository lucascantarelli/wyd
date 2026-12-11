//! O assinador do release fala a mesma língua do verificador do launcher.
//!
//! `crates/wyd-launcher/src/bin/wyd-manifest-sign.rs` é o lado que assina: recebe o manifesto
//! medido, grava a forma canônica com `key_id` e o `.sig` em hexadecimal. Este alvo roda o binário
//! de verdade — processo, arquivos, variáveis de ambiente — e confere o que ele gravou com o
//! `TrustStore` que o launcher usa. Qualquer divergência de canonização entre os dois lados reprova
//! aqui, e a chave é **de teste** (semente `0x42` repetida), nunca de release.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use ed25519_dalek::SigningKey;
use wyd_launcher::{canonicalize_str, ler_chaves, Manifest, SignatureError, TrustStore};

/// Semente de teste (0x42 repetido). Nunca foi e nunca será usada em release.
const SEMENTE: [u8; 32] = [0x42; 32];
const KEY_ID: &str = "teste-assinador";

fn binario() -> &'static str {
    env!("CARGO_BIN_EXE_wyd-manifest-sign")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn privada() -> SigningKey {
    SigningKey::from_bytes(&SEMENTE)
}

fn publica() -> String {
    hex(privada().verifying_key().as_bytes())
}

/// Manifesto medido, copiado da fixture do ciclo de assinatura.
fn manifesto() -> String {
    std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/assinatura/manifest.json"),
    )
    .expect("fixture do manifesto")
}

/// Diretório temporário com a entrada do `sign` e a saída do assinador.
fn preparar(nome: &str) -> (tempfile::TempDir, PathBuf, PathBuf) {
    let dir = tempfile::tempdir().expect("tmp");
    let entrada = dir.path().join(format!("{nome}.json"));
    std::fs::write(&entrada, manifesto()).expect("manifesto de entrada");
    let saida = dir.path().join(format!("{nome}-out"));
    (dir, entrada, saida)
}

fn rodar(args: &[&str], chave: Option<&str>, chave_publica: Option<&str>) -> Output {
    let mut comando = Command::new(binario());
    comando.args(args);
    match chave {
        Some(valor) => comando.env("WYD_LAUNCHER_SIGNING_KEY", valor),
        None => comando.env_remove("WYD_LAUNCHER_SIGNING_KEY"),
    };
    match chave_publica {
        Some(valor) => comando.env("WYD_MANIFEST_PUBLIC_KEY", valor),
        None => comando.env_remove("WYD_MANIFEST_PUBLIC_KEY"),
    };
    comando.output().expect("executa wyd-manifest-sign")
}

fn assinar(entrada: &Path, saida: &Path) -> Output {
    rodar(
        &[
            "sign",
            "--manifest",
            &entrada.display().to_string(),
            "--out",
            &saida.display().to_string(),
        ],
        Some(&format!("{KEY_ID}={}", hex(&SEMENTE))),
        None,
    )
}

#[test]
fn assina_e_o_launcher_verifica() {
    let (_dir, entrada, saida) = preparar("ok");
    let resultado = assinar(&entrada, &saida);
    assert!(
        resultado.status.success(),
        "sign falhou: {}",
        String::from_utf8_lossy(&resultado.stderr)
    );

    let texto = std::fs::read_to_string(saida.join("manifest.json")).expect("manifest.json");
    let assinatura =
        std::fs::read_to_string(saida.join("manifest.json.sig")).expect("manifest.json.sig");

    // A forma canônica é idempotente: o arquivo gravado é exatamente o que a assinatura cobre.
    assert_eq!(canonicalize_str(&texto).expect("canoniza"), texto);
    // O `key_id` entra no documento — é o que seleciona a chave na verificação.
    assert_eq!(
        Manifest::from_json(&texto)
            .expect("manifesto válido")
            .key_id,
        Some(KEY_ID.to_string())
    );
    assert_eq!(assinatura.len(), 128);
    assert!(!assinatura.contains('\n'), "o .sig não tem quebra de linha");

    let confianca = TrustStore::new(ler_chaves(&format!("{KEY_ID}={}", publica())));
    assert_eq!(confianca.verify(KEY_ID, &texto, &assinatura), Ok(()));
}

#[test]
fn manifesto_publicado_nao_passa_por_alteracao() {
    let (_dir, entrada, saida) = preparar("alterado");
    assert!(assinar(&entrada, &saida).status.success());

    let texto = std::fs::read_to_string(saida.join("manifest.json")).expect("manifest.json");
    let assinatura =
        std::fs::read_to_string(saida.join("manifest.json.sig")).expect("manifest.json.sig");
    let alterado = texto.replace("\"1.0.0\"", "\"1.0.1\"");
    let confianca = TrustStore::new(ler_chaves(&format!("{KEY_ID}={}", publica())));
    assert!(matches!(
        confianca.verify(KEY_ID, &alterado, &assinatura),
        Err(SignatureError::Invalid { .. })
    ));
}

#[test]
fn sign_imprime_a_publica_e_nao_ha_modo_pubkey() {
    let (_dir, entrada, saida) = preparar("publica");
    let resultado = assinar(&entrada, &saida);
    assert!(resultado.status.success());
    let stdout = String::from_utf8_lossy(&resultado.stdout);
    // A pública sai do próprio `sign` no formato que a variable usa: `key_id=hex`.
    assert!(
        stdout.contains(&format!("public_key={KEY_ID}={}", publica())),
        "stdout: {stdout}"
    );
    assert_eq!(
        stdout
            .lines()
            .filter(|linha| linha.starts_with("public_key="))
            .count(),
        1
    );

    // O modo `pubkey` foi cortado: um terceiro caminho para ler a mesma chave não se pagava.
    let removido = rodar(&["pubkey"], None, None);
    assert!(!removido.status.success());
    assert!(String::from_utf8_lossy(&removido.stderr).contains("comando desconhecido"));
}

#[test]
fn verify_confere_o_que_sign_gravou() {
    let (_dir, entrada, saida) = preparar("verificado");
    assert!(assinar(&entrada, &saida).status.success());
    let dir = saida.display().to_string();

    let ok = rodar(
        &["verify", "--dir", &dir],
        None,
        Some(&format!("{KEY_ID}={}", publica())),
    );
    assert!(
        ok.status.success(),
        "verify falhou: {}",
        String::from_utf8_lossy(&ok.stderr)
    );

    // Chave errada reprova: é o que impede publicar manifesto que o executável recusaria.
    let outra = SigningKey::from_bytes(&[0x09; 32]);
    let errada = rodar(
        &["verify", "--dir", &dir],
        None,
        Some(&format!(
            "{KEY_ID}={}",
            hex(outra.verifying_key().as_bytes())
        )),
    );
    assert!(!errada.status.success());
}

#[test]
fn rotacao_com_duas_chaves_aceita_as_duas() {
    let (_dir, entrada, saida) = preparar("rotacao");
    assert!(assinar(&entrada, &saida).status.success());
    let dir = saida.display().to_string();

    // Sobreposição: o executável publicado na troca confia na chave antiga e na nova.
    let antiga = SigningKey::from_bytes(&[0x11; 32]);
    let lista = format!(
        "antiga={},{KEY_ID}={}",
        hex(antiga.verifying_key().as_bytes()),
        publica()
    );
    let sobreposicao = rodar(&["verify", "--dir", &dir], None, Some(&lista));
    assert!(
        sobreposicao.status.success(),
        "verify com lista falhou: {}",
        String::from_utf8_lossy(&sobreposicao.stderr)
    );
}

#[test]
fn sem_chave_privada_falha_com_mensagem_da_operacao() {
    let (_dir, entrada, saida) = preparar("sem-chave");
    let resultado = assinar_com_sem_chave(&entrada, &saida);
    assert!(!resultado.status.success());
    let erro = String::from_utf8_lossy(&resultado.stderr);
    assert!(erro.contains("WYD_LAUNCHER_SIGNING_KEY"), "stderr: {erro}");
    assert!(!saida.join("manifest.json").exists());
}

fn assinar_com_sem_chave(entrada: &Path, saida: &Path) -> Output {
    rodar(
        &[
            "sign",
            "--manifest",
            &entrada.display().to_string(),
            "--out",
            &saida.display().to_string(),
        ],
        None,
        None,
    )
}
