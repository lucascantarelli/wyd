//! Decodificador do `.wyt` — raster cru da interface do cliente 7662.
//!
//! O leiaute é o medido em `deprecated/docs/cliente/formatos.md` §1 (captura de 2026-11-09,
//! 256/259 arquivos fecham a fórmula): magic `WT10`, versão `0x00020000`, largura em
//! `0x10`, altura em `0x12`, bits por pixel em `0x14` (24 = BGR, 32 = BGRA), pixels a
//! partir de `0x16` (22) e 8 bytes finais zero. O arquivo é **raster puro**: não há texto,
//! fonte, posição de controle nem evento — o `WYD.exe` desenha tudo por cima.
//!
//! Não há compressão e o decodificador **recusa** bpp diferente de 24/32 em vez de
//! adivinhar (o legado tem amostras de 8 e 16 bpp que não fecham a fórmula).

/// Magic dos quatro primeiros bytes.
pub const MAGIC: [u8; 4] = *b"WT10";
/// Offset do primeiro pixel.
pub const PIXEL_OFFSET: usize = 22;
/// Tamanho do marcador final (8 bytes zero).
pub const TRAILER_LEN: usize = 8;
/// Bytes por pixel aceitos: 3 (24 bpp, BGR) e 4 (32 bpp, BGRA).
pub const BPP_ACEITOS: [u8; 2] = [24, 32];

/// Erro de decodificação; nenhuma variante adivinha o que a captura não prova.
#[derive(Debug, PartialEq, Eq)]
pub enum WytError {
    /// Arquivo menor que o cabeçalho mais o marcador final.
    Curto {
        /// Tamanho recebido em bytes.
        tamanho: usize,
    },
    /// Os quatro primeiros bytes não são `WT10`.
    MagicInvalido([u8; 4]),
    /// bpp fora de 24/32 — o decodificador recusa, não chuta.
    BppNaoSuportado(u8),
    /// `22 + largura*altura*(bpp/8) + 8` não bate com o tamanho do arquivo.
    TamanhoDivergente {
        /// Tamanho calculado pelo cabeçalho.
        esperado: usize,
        /// Tamanho real do arquivo.
        obtido: usize,
    },
    /// Os 8 bytes finais não são zero.
    MarcadorFinalInvalido,
}

impl std::fmt::Display for WytError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Curto { tamanho } => write!(f, "arquivo curto: {tamanho} byte(s)"),
            Self::MagicInvalido(m) => write!(f, "magic inválido: {m:02x?}"),
            Self::BppNaoSuportado(bpp) => write!(f, "bpp não suportado: {bpp}"),
            Self::TamanhoDivergente { esperado, obtido } => {
                write!(f, "tamanho {obtido}, esperado {esperado}")
            }
            Self::MarcadorFinalInvalido => write!(f, "marcador final não é zero"),
        }
    }
}

impl std::error::Error for WytError {}

/// Imagem decodificada: dimensões, bits por pixel e o raster sem compressão.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wyt {
    /// Largura em pixels (`0x10`).
    pub largura: u16,
    /// Altura em pixels (`0x12`).
    pub altura: u16,
    /// Bits por pixel (`0x14`): 24 (BGR) ou 32 (BGRA).
    pub bpp: u8,
    /// Raster de `largura*altura*(bpp/8)` bytes, na ordem do arquivo.
    pub pixels: Vec<u8>,
}

impl Wyt {
    /// Bytes por pixel (3 ou 4).
    pub fn bytes_por_pixel(&self) -> usize {
        self.bpp as usize / 8
    }
}

/// Decodifica um `.wyt`. Recusa o que não fecha a fórmula medida, sem adivinhar.
pub fn decode(bytes: &[u8]) -> Result<Wyt, WytError> {
    if bytes.len() < PIXEL_OFFSET + TRAILER_LEN {
        return Err(WytError::Curto {
            tamanho: bytes.len(),
        });
    }
    let mut magic = [0u8; 4];
    magic.copy_from_slice(&bytes[0..4]);
    if magic != MAGIC {
        return Err(WytError::MagicInvalido(magic));
    }
    let largura = u16::from_le_bytes([bytes[0x10], bytes[0x11]]);
    let altura = u16::from_le_bytes([bytes[0x12], bytes[0x13]]);
    let bpp = bytes[0x14];
    if !BPP_ACEITOS.contains(&bpp) {
        return Err(WytError::BppNaoSuportado(bpp));
    }
    let bytes_por_pixel = bpp as usize / 8;
    let esperado =
        PIXEL_OFFSET + largura as usize * altura as usize * bytes_por_pixel + TRAILER_LEN;
    if bytes.len() != esperado {
        return Err(WytError::TamanhoDivergente {
            esperado,
            obtido: bytes.len(),
        });
    }
    let fim_pixels = esperado - TRAILER_LEN;
    if bytes[fim_pixels..].iter().any(|&b| b != 0) {
        return Err(WytError::MarcadorFinalInvalido);
    }
    Ok(Wyt {
        largura,
        altura,
        bpp,
        pixels: bytes[PIXEL_OFFSET..fim_pixels].to_vec(),
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn montar(largura: u16, altura: u16, bpp: u8) -> Vec<u8> {
        let bytes_por_pixel = bpp as usize / 8;
        let mut v =
            vec![
                0u8;
                PIXEL_OFFSET + largura as usize * altura as usize * bytes_por_pixel + TRAILER_LEN
            ];
        v[0..4].copy_from_slice(&MAGIC);
        v[4..8].copy_from_slice(&0x0002_0000u32.to_le_bytes());
        v[0x10..0x12].copy_from_slice(&largura.to_le_bytes());
        v[0x12..0x14].copy_from_slice(&altura.to_le_bytes());
        v[0x14] = bpp;
        v
    }

    #[test]
    fn decodifica_24bpp() {
        let mut v = montar(2, 2, 24);
        v[PIXEL_OFFSET] = 0xaa;
        let wyt = decode(&v).unwrap();
        assert_eq!(wyt.largura, 2);
        assert_eq!(wyt.altura, 2);
        assert_eq!(wyt.bpp, 24);
        assert_eq!(wyt.bytes_por_pixel(), 3);
        assert_eq!(wyt.pixels.len(), 2 * 2 * 3);
        assert_eq!(wyt.pixels[0], 0xaa);
    }

    #[test]
    fn decodifica_32bpp() {
        let wyt = decode(&montar(3, 1, 32)).unwrap();
        assert_eq!(wyt.bytes_por_pixel(), 4);
        assert_eq!(wyt.pixels.len(), 12);
    }

    #[test]
    fn recusa_magic() {
        let mut v = montar(1, 1, 32);
        v[0] = b'X';
        assert_eq!(decode(&v), Err(WytError::MagicInvalido(*b"XT10")));
    }

    #[test]
    fn recusa_bpp_nao_suportado() {
        let mut v = montar(1, 1, 32);
        v[0x14] = 16;
        assert_eq!(decode(&v), Err(WytError::BppNaoSuportado(16)));
    }

    #[test]
    fn recusa_tamanho_divergente() {
        let mut v = montar(2, 2, 32);
        v.push(0);
        assert!(matches!(
            decode(&v),
            Err(WytError::TamanhoDivergente { .. })
        ));
    }

    #[test]
    fn recusa_marcador_final_nao_zero() {
        let mut v = montar(1, 1, 32);
        *v.last_mut().unwrap() = 1;
        assert_eq!(decode(&v), Err(WytError::MarcadorFinalInvalido));
    }

    #[test]
    fn recusa_curto() {
        assert!(matches!(decode(&[0u8; 10]), Err(WytError::Curto { .. })));
    }
}
