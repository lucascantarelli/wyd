use super::erro::ConfigError;
use super::modos::{ModoVideo, MODOS};
use super::{PADRAO, VERSAO_PADRAO};

/// Configuração efetiva do cliente, com as 14 posições preservadas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigJogo {
    /// Versão gravada no cabeçalho.
    pub(crate) versao: i16,
    /// Valores crus das 14 posições.
    pub(crate) bruto: [i16; 14],
    /// Trailer legado, preservado quando existia.
    pub(crate) trailer: [u8; 2],
    /// `true` quando o arquivo tinha o trailer de 2 bytes.
    pub(crate) tem_trailer: bool,
}

impl Default for ConfigJogo {
    fn default() -> Self {
        Self::padrao()
    }
}

impl ConfigJogo {
    /// Configuração padrão do cliente (800×600, som e música em 100, brilho 57).
    #[must_use]
    pub fn padrao() -> Self {
        Self {
            versao: VERSAO_PADRAO,
            bruto: PADRAO,
            trailer: [0, 0],
            tem_trailer: false,
        }
    }

    /// Reconstrói a partir dos 14 valores crus (usado pela janela e pelos testes).
    pub fn com_valores(valores: [i16; 14]) -> Result<Self, ConfigError> {
        let mut cfg = Self::padrao();
        cfg.bruto = valores;
        cfg.validar()?;
        Ok(cfg)
    }

    /// Recusa config que o cliente leria de forma degradada.
    fn validar(&self) -> Result<(), ConfigError> {
        let modo = self.modo_video_index();
        if modo < 1 || modo as usize > MODOS.len() {
            return Err(ConfigError::ModoInvalido(modo as u8));
        }
        for (indice, (campo, faixa)) in CAMPOS.iter().enumerate() {
            let valor = self.bruto[indice];
            if !faixa.contem(valor) {
                return Err(ConfigError::Valor {
                    campo,
                    valor: i64::from(valor),
                });
            }
        }
        if !(0..=2).contains(&self.bruto[13]) {
            return Err(ConfigError::Valor {
                campo: "câmera",
                valor: i64::from(self.bruto[13]),
            });
        }
        Ok(())
    }

    /// Versão gravada no cabeçalho.
    #[must_use]
    pub fn versao(&self) -> i16 {
        self.versao
    }

    /// Modo de vídeo como valor cru de `Config[0]`.
    #[must_use]
    pub fn modo_video_index(&self) -> i16 {
        self.bruto[0]
    }

    /// Modo de vídeo já resolvido na tabela.
    #[must_use]
    pub fn modo_video(&self) -> ModoVideo {
        MODOS
            .get(self.modo_video_index().saturating_sub(1) as usize)
            .copied()
            .unwrap_or(MODOS[1])
    }

    /// Largura × altura × bits que o cliente vai abrir.
    #[must_use]
    pub fn resolucao(&self) -> (u32, u32, u32) {
        let modo = self.modo_video();
        (modo.largura, modo.altura, modo.bits)
    }

    /// Suavização de malha (0..=2).
    #[must_use]
    pub fn suavizacao(&self) -> u8 {
        self.bruto[1].clamp(0, 2) as u8
    }

    /// Volume do som de efeitos (0..=100; 0 desliga).
    #[must_use]
    pub fn som(&self) -> u8 {
        self.bruto[2].clamp(0, 100) as u8
    }

    /// Volume da música (0..=100; 0 desliga).
    #[must_use]
    pub fn musica(&self) -> u8 {
        self.bruto[3].clamp(0, 100) as u8
    }

    /// Brilho da cena (0..=100).
    #[must_use]
    pub fn brilho(&self) -> u8 {
        self.bruto[5].clamp(0, 100) as u8
    }

    /// Cursor: `1` é o do sistema, `2` o do jogo (`0x54a52c`).
    #[must_use]
    pub fn cursor(&self) -> u8 {
        self.bruto[6].clamp(1, 2) as u8
    }

    /// `true` quando o cliente gira a câmera sozinho (`0x54a43d`).
    #[must_use]
    pub fn camera_giratoria(&self) -> bool {
        self.bruto[10] > 0
    }

    /// `true` quando o cliente abre em janela.
    #[must_use]
    pub fn janela(&self) -> bool {
        self.bruto[8] != 0
    }

    /// `true` quando o cliente usa aceleração DXT.
    #[must_use]
    pub fn dxt(&self) -> bool {
        // `D3DDevice::m_bDxt = nDXT == 0`: na config, 0 liga.
        self.bruto[11] == 0
    }

    /// Altera um slot só se o valor couber na faixa do campo.
    fn definir(
        &mut self,
        indice: usize,
        campo: &'static str,
        valor: i64,
    ) -> Result<(), ConfigError> {
        let faixa = if indice == 0 {
            Faixa::nova(1, MODOS.len() as i16)
        } else {
            CAMPOS[indice].1
        };
        if !faixa.contem(valor as i16) || valor < i64::from(i16::MIN) || valor > i64::from(i16::MAX)
        {
            return Err(ConfigError::Valor { campo, valor });
        }
        self.bruto[indice] = valor as i16;
        Ok(())
    }

    /// Troca o modo de vídeo (`1..=11`).
    pub fn definir_modo_video(&mut self, indice: u8) -> Result<(), ConfigError> {
        self.definir(0, "modo de vídeo", i64::from(indice))
    }

    /// Troca a suavização (`0..=2`).
    pub fn definir_suavizacao(&mut self, valor: u8) -> Result<(), ConfigError> {
        self.definir(1, "suavização", i64::from(valor))
    }

    /// Troca o volume dos efeitos (`0..=100`).
    pub fn definir_som(&mut self, valor: u8) -> Result<(), ConfigError> {
        self.definir(2, "som", i64::from(valor))
    }

    /// Troca o volume da música (`0..=100`).
    pub fn definir_musica(&mut self, valor: u8) -> Result<(), ConfigError> {
        self.definir(3, "música", i64::from(valor))
    }

    /// Troca o brilho (`0..=100`).
    pub fn definir_brilho(&mut self, valor: u8) -> Result<(), ConfigError> {
        self.definir(5, "brilho", i64::from(valor))
    }

    /// Escolhe o cursor: `1` sistema, `2` jogo (`0x54a52c`).
    pub fn definir_cursor(&mut self, valor: u8) -> Result<(), ConfigError> {
        self.definir(6, "cursor", i64::from(valor))
    }

    /// Liga/desliga a câmera giratória (`0`/`1`; o cliente trata `>0` como ligada).
    pub fn definir_camera_giratoria(&mut self, ligada: bool) -> Result<(), ConfigError> {
        self.definir(10, "câmera giratória", i64::from(u8::from(ligada)))
    }

    /// Escolhe janela (`true`) ou tela cheia (`false`).
    pub fn definir_janela(&mut self, janela: bool) -> Result<(), ConfigError> {
        self.definir(8, "janela", i64::from(u8::from(janela)))
    }

    /// Liga/desliga a aceleração DXT.
    pub fn definir_dxt(&mut self, ligado: bool) -> Result<(), ConfigError> {
        // Grava 0 para ligado, como o cliente lê.
        self.definir(11, "dxt", i64::from(u8::from(!ligado)))
    }

    /// Valores crus das 14 posições, para diagnóstico e para a janela.
    #[must_use]
    pub fn valores(&self) -> [i16; 14] {
        self.bruto
    }
}

/// Faixa fechada aceita por um campo.
#[derive(Debug, Clone, Copy)]
struct Faixa {
    min: i16,
    max: i16,
}

impl Faixa {
    const fn nova(min: i16, max: i16) -> Self {
        Self { min, max }
    }

    fn contem(&self, valor: i16) -> bool {
        valor >= self.min && valor <= self.max
    }
}

/// Nome e faixa de cada posição de `Config`, na ordem do arquivo.
///
/// A faixa é a que o **launcher** oferece (a mesma do formulário da janela); o cliente aplica o
/// valor sem validar, com exceção do brilho, que ele mesmo recorta em 0..100. A posição 4 é
/// reservada no cliente (`-1`) e só é preservada.
const CAMPOS: [(&str, Faixa); 14] = [
    ("modo de vídeo", Faixa::nova(1, 11)),
    ("suavização", Faixa::nova(0, 2)),
    ("som", Faixa::nova(0, 100)),
    ("música", Faixa::nova(0, 100)),
    ("reservado", Faixa::nova(i16::MIN, i16::MAX)),
    ("brilho", Faixa::nova(0, 100)),
    ("cursor", Faixa::nova(1, 2)),
    ("demo", Faixa::nova(0, 1)),
    ("janela", Faixa::nova(0, 1)),
    ("versão de UI", Faixa::nova(0, 2)),
    ("câmera giratória", Faixa::nova(0, 1)),
    ("dxt", Faixa::nova(0, 1)),
    ("teclado", Faixa::nova(0, 2)),
    ("câmera", Faixa::nova(0, 2)),
];
