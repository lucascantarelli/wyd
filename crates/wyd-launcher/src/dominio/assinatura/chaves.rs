use super::verificacao::{verificar, SignatureError};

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
/// validado aqui: quem decodifica é [`super::verificacao::hex_fixo`], e chave fora do formato
/// reprova na verificação.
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
