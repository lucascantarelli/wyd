/// Um modo de vídeo da tabela do cliente; `indice` é o valor gravado em `Config[0]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModoVideo {
    /// Valor de `Config[0]` (1-based, como o cliente indexa).
    pub indice: u8,
    /// Largura em pixels.
    pub largura: u32,
    /// Altura em pixels.
    pub altura: u32,
    /// Bits por pixel.
    pub bits: u32,
}

impl ModoVideo {
    /// Rótulo curto para a janela e para o log (`1024×768`).
    #[must_use]
    pub fn rotulo(&self) -> String {
        format!("{}×{}", self.largura, self.altura)
    }

    /// Descrição para a lista da janela: resolução e profundidade de cor que o cliente pede.
    #[must_use]
    pub fn descricao(&self) -> String {
        match self.bits {
            16 => format!("{} · 16 bits", self.rotulo()),
            32 => format!("{} · 32 bits", self.rotulo()),
            // `255` não existe em `DEVMODE`: a procura do cliente falha e ele fica no modo do
            // desktop (ver a nota da tabela abaixo).
            _ => format!("{} · padrão do desktop", self.rotulo()),
        }
    }
}

/// Tabela de resoluções do cliente, na ordem de `Config[0]`.
///
/// `V`, 2026-12-05: o cliente inicializa uma tabela local de 11 entradas de 12 bytes
/// `(largura, altura, bpp)` em `0x54a062`–`0x54a1a2` e, para o índice escolhido, procura o modo
/// do sistema comparando exatamente esses três campos com o `DEVMODE` de cada modo enumerado
/// (`0x54d9cf`–`0x54d9e5`, campos `+0x6c`/`+0x70`/`+0x68`). Se não acha, volta ao modo padrão
/// (`0x54a61f`).
///
/// Os índices 1–5 pedem **16 bits** e 6–11 pedem 32. O índice 2 declara 255 bits, que não existe
/// em `DEVMODE`: a procura nunca casa e o cliente segue com a resolução do desktop (`H` — o
/// valor 255 é `V`; o efeito exato de `ChangeDisplaySettingsA` recusar a profundidade não foi
/// exercitado).
pub const MODOS: [ModoVideo; 11] = [
    ModoVideo {
        indice: 1,
        largura: 640,
        altura: 480,
        bits: 16,
    },
    ModoVideo {
        indice: 2,
        largura: 1600,
        altura: 900,
        bits: 255,
    },
    ModoVideo {
        indice: 3,
        largura: 1024,
        altura: 768,
        bits: 16,
    },
    ModoVideo {
        indice: 4,
        largura: 1280,
        altura: 1024,
        bits: 16,
    },
    ModoVideo {
        indice: 5,
        largura: 1600,
        altura: 1200,
        bits: 16,
    },
    ModoVideo {
        indice: 6,
        largura: 640,
        altura: 480,
        bits: 32,
    },
    ModoVideo {
        indice: 7,
        largura: 800,
        altura: 600,
        bits: 32,
    },
    ModoVideo {
        indice: 8,
        largura: 1024,
        altura: 768,
        bits: 32,
    },
    ModoVideo {
        indice: 9,
        largura: 1280,
        altura: 1024,
        bits: 32,
    },
    ModoVideo {
        indice: 10,
        largura: 1600,
        altura: 1200,
        bits: 32,
    },
    ModoVideo {
        indice: 11,
        largura: 3200,
        altura: 2400,
        bits: 32,
    },
];
