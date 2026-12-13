//! Verificação da assinatura Ed25519 destacada (`LLCH-03`, `ADR-LCH-0001` §3).
//!
//! A assinatura cobre os **bytes canônicos** do manifesto (RFC 8785, ver [`crate::canon`]) e vive no
//! arquivo irmão `manifest.json.sig`. Este módulo é o **único dono do formato**: verifica
//! ([`TrustStore::verify`]) e fornece o hexadecimal e o parser de chave que o assinador de release
//! (`crates/wyd-launcher/src/bin/wyd-manifest-sign.rs`) usa para gravar. Assinante e verificador
//! compartilham o código, então não podem divergir nem na canonização nem no encoding.
//!
//! **Encoding fixado aqui** (o ADR deixou para a primeira implementação): `manifest.json.sig` guarda
//! os 64 bytes da assinatura em **hexadecimal minúsculo** (128 caracteres), com espaço ou quebra de
//! linha nas pontas tolerados e nada mais. A chave pública embutida no launcher usa a mesma forma,
//! 64 caracteres hexadecimais minúsculos para 32 bytes. Forma diferente é recusada, não adivinhada.
//!
//! A chave pública pode ser **lista** (`key_id=hex,key_id=hex`): é o que permite rotação com
//! sobreposição — o executável publicado na troca aceita o manifesto assinado pela chave antiga e o
//! assinado pela nova, sem bloquear quem ainda não atualizou. Procedimento em
//! `planejamento-0.1.0/wyd-launcher/docs/specs/manifesto-e-patch.md` §3.2.

use ed25519_dalek::{Signature, VerifyingKey};

use crate::canon::{canonicalize_str, CanonError};

/// Identificador de chave e chave pública que o launcher confia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicKey {
    /// `key_id` publicado no manifesto de release; é o que seleciona a chave.
    pub key_id: String,
    /// 32 bytes da chave pública Ed25519 em 64 dígitos hexadecimais minúsculos.
    pub hex: String,
}

/// Conjunto de chaves confiadas. Rotação = lista nova no launcher, sem migration.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrustStore {
    keys: Vec<PublicKey>,
}

impl TrustStore {
    /// Monta o conjunto na ordem dada; `key_id` repetido é permitido e a primeira ocorrência vence.
    pub fn new(keys: impl IntoIterator<Item = PublicKey>) -> Self {
        Self {
            keys: keys.into_iter().collect(),
        }
    }

    /// Chaves confiadas, na ordem de inserção.
    pub fn keys(&self) -> &[PublicKey] {
        &self.keys
    }

    /// Verifica `manifest.json.sig` sobre a forma canônica de `manifest_json`.
    pub fn verify(
        &self,
        key_id: &str,
        manifest_json: &str,
        signature_file: &str,
    ) -> Result<(), SignatureError> {
        let chave = self
            .keys
            .iter()
            .find(|chave| chave.key_id == key_id)
            .ok_or_else(|| SignatureError::UnknownKey(key_id.to_string()))?;
        verificar(manifest_json, signature_file, chave)
    }
}

/// Lê um item de chave: `key_id=hex` ou só `hex`, que vale como `default`.
///
/// É o mesmo parser para a pública embutida e para a privada do assinador — duas leituras
/// diferentes do mesmo formato seriam divergência esperando para acontecer. O hexadecimal não é
/// validado aqui: quem decodifica é [`hex_fixo`], e chave fora do formato reprova na verificação.
#[must_use]
pub fn ler_chave(item: &str) -> Option<(String, String)> {
    let item = item.trim();
    if item.is_empty() {
        return None;
    }
    Some(match item.rsplit_once('=') {
        Some((key_id, hex)) => (key_id.trim().to_string(), hex.trim().to_string()),
        None => ("default".to_string(), item.to_string()),
    })
}

/// Lê a chave pública — ou a lista de chaves — embutida em compile-time.
///
/// Itens separados por `,` ou `;`; item vazio é ignorado. A lista é o que permite rotação com
/// sobreposição: o executável publicado na troca aceita a assinatura da chave antiga e da nova.
pub fn ler_chaves(texto: &str) -> Vec<PublicKey> {
    texto
        .split([',', ';'])
        .filter_map(ler_chave)
        .map(|(key_id, hex)| PublicKey { key_id, hex })
        .collect()
}

/// Verifica uma assinatura destacada contra uma chave conhecida.
pub fn verificar(
    manifest_json: &str,
    signature_file: &str,
    chave: &PublicKey,
) -> Result<(), SignatureError> {
    let canonico = canonicalize_str(manifest_json)?;
    let assinatura: [u8; 64] =
        hex_fixo(signature_file).map_err(SignatureError::SignatureEncoding)?;
    let bytes_chave: [u8; 32] = hex_fixo(&chave.hex).map_err(SignatureError::KeyEncoding)?;

    let verificador = VerifyingKey::from_bytes(&bytes_chave)
        .map_err(|erro| SignatureError::PublicKey(erro.to_string()))?;
    verificador
        .verify_strict(canonico.as_bytes(), &Signature::from_bytes(&assinatura))
        .map_err(|_| SignatureError::Invalid {
            key_id: chave.key_id.clone(),
        })
}

/// Hexadecimal minúsculo — a única forma aceita para assinatura e chave pública.
#[must_use]
pub fn hexadecimal(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut saida = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(saida, "{byte:02x}");
    }
    saida
}

/// `Ok(bytes)` só para hexadecimal minúsculo do tamanho exato, com espaço nas pontas tolerado;
/// o erro devolve o tamanho medido (depois do `trim`) para a mensagem.
pub fn hex_fixo<const N: usize>(texto: &str) -> Result<[u8; N], usize> {
    let limpo = texto.trim();
    if limpo.len() != N * 2 {
        return Err(limpo.len());
    }
    let mut saida = [0u8; N];
    let (pares, _) = limpo.as_bytes().as_chunks::<2>();
    for (posicao, par) in pares.iter().enumerate() {
        let (Some(alto), Some(baixo)) = (valor_hex(par[0]), valor_hex(par[1])) else {
            return Err(limpo.len());
        };
        saida[posicao] = alto << 4 | baixo;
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

/// Falha de verificação — sempre antes de qualquer leitura de arquivo do patch.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SignatureError {
    /// Arquivo de assinatura com tamanho diferente de 128 hex.
    #[error("`manifest.json.sig` fora do formato (hex minúsculo, 128 caracteres): medido {0}")]
    SignatureEncoding(usize),
    /// Chave pública com tamanho diferente de 64 hex.
    #[error("chave pública fora do formato (hex minúsculo, 64 caracteres): medido {0}")]
    KeyEncoding(usize),
    /// `key_id` que não está no armazém de confiança.
    #[error("chave desconhecida: {0}")]
    UnknownKey(String),
    /// Chave pública que não é um ponto Ed25519 válido.
    #[error("chave pública inválida: {0}")]
    PublicKey(String),
    /// Assinatura que não confere com a chave indicada.
    #[error("assinatura não confere com a chave {key_id}")]
    Invalid {
        /// Identificador da chave usada na conferência.
        key_id: String,
    },
    /// Falha de canonização do documento assinado.
    #[error(transparent)]
    Canon(#[from] CanonError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    const MANIFESTO: &str = r#"{"schema":1,"channel":"stable","version":"1.0.0","client_build":"04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8","min_version":"1.0.0","files":[{"path":"client/UI/tabela.bin","size":64,"sha256":"c1d8bb944d06dd641f1c13d75e1d4d0bbca3bf906a15264eeb0119c9ab8c810e"}]}"#;

    fn par(seed: u8) -> (SigningKey, PublicKey) {
        let assinador = SigningKey::from_bytes(&[seed; 32]);
        let chave = PublicKey {
            key_id: format!("teste-{seed}"),
            hex: hexadecimal(assinador.verifying_key().as_bytes()),
        };
        (assinador, chave)
    }

    fn assinar(assinador: &SigningKey, manifesto: &str) -> String {
        let canonico = canonicalize_str(manifesto).expect("canonizar");
        hexadecimal(&assinador.sign(canonico.as_bytes()).to_bytes())
    }

    #[test]
    fn aceita_assinatura_valida() {
        let (assinador, chave) = par(7);
        let sig = assinar(&assinador, MANIFESTO);
        assert_eq!(super::verificar(MANIFESTO, &sig, &chave), Ok(()));
    }

    #[test]
    fn aceita_manifesto_reindentado() {
        let (assinador, chave) = par(7);
        let sig = assinar(&assinador, MANIFESTO);
        let indentado = MANIFESTO.replace(",", ",\n  ");
        assert_eq!(super::verificar(&indentado, &sig, &chave), Ok(()));
    }

    #[test]
    fn recusa_assinatura_de_outra_chave() {
        let (assinador, _) = par(7);
        let (_, outra) = par(9);
        let sig = assinar(&assinador, MANIFESTO);
        assert!(matches!(
            super::verificar(MANIFESTO, &sig, &outra),
            Err(SignatureError::Invalid { .. })
        ));
    }

    #[test]
    fn recusa_manifesto_alterado() {
        let (assinador, chave) = par(7);
        let sig = assinar(&assinador, MANIFESTO);
        let alterado = MANIFESTO.replace("\"1.0.0\"", "\"1.0.1\"");
        assert!(matches!(
            super::verificar(&alterado, &sig, &chave),
            Err(SignatureError::Invalid { .. })
        ));
    }

    #[test]
    fn recusa_assinatura_fora_do_formato() {
        let (_, chave) = par(7);
        for sig in ["", "00", &"a".repeat(128).to_uppercase()] {
            assert!(matches!(
                super::verificar(MANIFESTO, sig, &chave),
                Err(SignatureError::SignatureEncoding(_))
            ));
        }
    }

    #[test]
    fn recusa_chave_fora_do_formato() {
        let (assinador, _) = par(7);
        let sig = assinar(&assinador, MANIFESTO);
        let chave = PublicKey {
            key_id: "quebrada".to_string(),
            hex: "abc".to_string(),
        };
        assert!(matches!(
            super::verificar(MANIFESTO, &sig, &chave),
            Err(SignatureError::KeyEncoding(_))
        ));
    }

    #[test]
    fn trust_store_recusa_chave_desconhecida() {
        let (assinador, chave) = par(7);
        let sig = assinar(&assinador, MANIFESTO);
        let store = TrustStore::new([chave]);
        assert_eq!(
            store.verify("nao-existe", MANIFESTO, &sig),
            Err(SignatureError::UnknownKey("nao-existe".to_string()))
        );
        assert_eq!(store.keys().len(), 1);
    }

    #[test]
    fn ler_chave_aceita_com_e_sem_key_id() {
        // O mesmo parser serve à pública embutida e à privada do assinador.
        assert_eq!(
            ler_chave("  abc  "),
            Some(("default".to_string(), "abc".to_string()))
        );
        assert_eq!(
            ler_chave("launcher-2=aabb"),
            Some(("launcher-2".to_string(), "aabb".to_string()))
        );
        assert_eq!(ler_chave("   "), None);
    }

    #[test]
    fn le_lista_de_rotacao_e_ignora_vazio() {
        let chaves = ler_chaves("antiga=aa, ; nova=bb;");
        assert_eq!(chaves.len(), 2);
        assert_eq!(chaves[0].key_id, "antiga");
        assert_eq!(chaves[1].key_id, "nova");
        assert!(ler_chaves("   ").is_empty());
    }

    #[test]
    fn tolera_quebra_de_linha_nas_pontas() {
        let (assinador, chave) = par(7);
        let sig = format!("{}\n", assinar(&assinador, MANIFESTO));
        assert_eq!(super::verificar(MANIFESTO, &sig, &chave), Ok(()));
    }
}
