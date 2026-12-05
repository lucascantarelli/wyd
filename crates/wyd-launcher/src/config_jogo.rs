//! Configuração do jogo (`Config.bin`) — resolução, som, música, brilho, efeitos.
//!
//! O cliente lê `Config.bin` na própria pasta como uma struct de 30 bytes,
//! `struct SaveUpdatAndConfig { short Version; short Config[14]; }`: 2 bytes de versão
//! seguidos de 14 posições `i16`. O layout foi lido do código do cliente de referência
//! (`NewApp::Initialize`, `Projects/TMProject/NewApp.h`) e conferido contra o arquivo real
//! do cliente 7662 que está em `wyd-client/files/client/Config.bin` (`V`, 2026-12-04:
//! `Version = 7649`, `Config = [7, 2, 20, 20, -1, 49, 2, 1, 1, 1, 0, 0, 0, 1]`).
//!
//! Posições conhecidas:
//!
//! | Posição | Campo | Faixa | Efeito no cliente |
//! |---:|---|---|---|
//! | 0 | modo de vídeo | 1..=11 | índice da tabela [`MODOS`] |
//! | 1 | suavização | 0..=2 | `TMSkinMesh::m_nSmooth` (3 ou mais cai para 2) |
//! | 2 | som | 0..=100 | 0 desliga o áudio de efeitos |
//! | 3 | música | 0..=100 | 0 desliga a música de fundo |
//! | 4 | reservado | — | preservado como veio (`-1` no cliente real) |
//! | 5 | brilho | 0..=100 | recortado para 0..100 pelo cliente |
//! | 6 | cursor | 1..=2 | cursor do jogo |
//! | 7 | demo | 0..=1 | `g_nPlayDemo` |
//! | 8 | janela | 0..=1 | `0` = tela cheia, `1` = janela |
//! | 9 | versão de UI | 0..=2 | `g_UIVer` |
//! | 10 | câmera giratória | 0..=1 | `m_bCameraRot` |
//! | 11 | DXT | 0..=1 | `D3DDevice::m_bDxt` (`0` liga) |
//! | 12 | tipo de teclado | 0..=2 | `g_nKeyType` |
//! | 13 | câmera | 0..=2 | `m_nCameraView` |
//!
//! Regras do módulo:
//!
//! 1. **Nada é adivinhado.** Arquivo com tamanho diferente de 30 bytes (ou 30 + 2 de
//!    trailer legado) é recusado, e posição desconhecida é preservada byte a byte.
//! 2. **Fora da faixa não grava.** Cada `definir_*` valida antes de mudar; configurar
//!    valor que o cliente recortaria silenciosamente é [`ConfigError::Valor`].
//! 3. **Gravação atômica com backup.** `Config.bin` meio escrito é pior que config
//!    velha: escreve `.tmp` ao lado, guarda `.bak` e troca por rename.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Nome do arquivo que o cliente lê na pasta do jogo.
pub const FILE_NAME: &str = "Config.bin";

/// Tamanho da struct `SaveUpdatAndConfig` (2 + 14 * 2).
pub const TAMANHO: usize = 30;

/// Tamanho aceito do arquivo quando o cliente oficial anexa o trailer de 2 bytes.
const TAMANHO_COM_TRAILER: usize = 32;

/// Versão escrita quando o arquivo não existe: a do cliente 7662 medido.
pub const VERSAO_PADRAO: i16 = 7649;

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
}

/// Tabela de resoluções do cliente, na ordem de `Config[0]`.
///
/// As cinco primeiras e as cinco seguintes repetem as mesmas resoluções; as posições
/// `1` e `6` são as entradas de 640 que o cliente trata como interface clássica.
pub const MODOS: [ModoVideo; 11] = [
    ModoVideo {
        indice: 1,
        largura: 640,
        altura: 480,
        bits: 32,
    },
    ModoVideo {
        indice: 2,
        largura: 800,
        altura: 600,
        bits: 32,
    },
    ModoVideo {
        indice: 3,
        largura: 1024,
        altura: 768,
        bits: 32,
    },
    ModoVideo {
        indice: 4,
        largura: 1280,
        altura: 1024,
        bits: 32,
    },
    ModoVideo {
        indice: 5,
        largura: 1600,
        altura: 1200,
        bits: 32,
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

/// Recusas da configuração do jogo.
#[derive(Debug)]
pub enum ConfigError {
    /// Arquivo ilegível ou não gravável.
    Io(io::Error),
    /// Tamanho diferente de 30 (ou 32 com trailer legado).
    Tamanho(usize),
    /// Modo de vídeo fora de `1..=11`.
    ModoInvalido(u8),
    /// Valor fora da faixa que o cliente aceita.
    Valor {
        /// Nome do campo.
        campo: &'static str,
        /// Valor recusado.
        valor: i64,
    },
    /// Arquivo ausente na pasta do jogo.
    Ausente(PathBuf),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "erro de E/S na configuração do jogo: {e}"),
            Self::Tamanho(n) => write!(
                f,
                "Config.bin com {n} byte(s); o cliente exige {TAMANHO} (ou {TAMANHO_COM_TRAILER} com trailer)"
            ),
            Self::ModoInvalido(n) => {
                write!(f, "modo de vídeo {n} fora de 1..={}", MODOS.len())
            }
            Self::Valor { campo, valor } => {
                write!(f, "`{campo}` recusado: {valor} fora da faixa do cliente")
            }
            Self::Ausente(p) => write!(f, "Config.bin ausente em {}", p.display()),
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            _ => None,
        }
    }
}

/// Relatório de uma gravação de `Config.bin`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gravacao {
    /// Caminho gravado.
    pub path: PathBuf,
    /// `false` quando o conteúdo era idêntico e nada foi reescrito.
    pub changed: bool,
    /// Bytes do arquivo resultante.
    pub bytes: usize,
    /// Backup criado na troca, quando havia arquivo anterior diferente.
    pub backup: Option<PathBuf>,
}

/// Configuração efetiva do cliente, com as 14 posições preservadas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigJogo {
    versao: i16,
    bruto: [i16; 14],
    trailer: [u8; 2],
    tem_trailer: bool,
}

/// Defaults do cliente quando `Config.bin` não existe (mesmos do `NewApp`).
const PADRAO: [i16; 14] = [7, 2, 0, 0, -1, 57, 2, 1, 1, 1, 0, 0, 0, 1];

impl Default for ConfigJogo {
    fn default() -> Self {
        Self::padrao()
    }
}

impl ConfigJogo {
    /// Configuração padrão do cliente (800×600, som e música desligados, brilho 57).
    #[must_use]
    pub fn padrao() -> Self {
        Self {
            versao: VERSAO_PADRAO,
            bruto: PADRAO,
            trailer: [0, 0],
            tem_trailer: false,
        }
    }

    /// Lê a struct de 30 bytes (aceita o trailer legado de 2 bytes, preservado).
    pub fn parse(bytes: &[u8]) -> Result<Self, ConfigError> {
        if bytes.len() != TAMANHO && bytes.len() != TAMANHO_COM_TRAILER {
            return Err(ConfigError::Tamanho(bytes.len()));
        }
        let versao = i16::from_le_bytes([bytes[0], bytes[1]]);
        let mut bruto = [0i16; 14];
        for (indice, slot) in bruto.iter_mut().enumerate() {
            let inicio = 2 + indice * 2;
            *slot = i16::from_le_bytes([bytes[inicio], bytes[inicio + 1]]);
        }
        let mut trailer = [0u8; 2];
        let tem_trailer = bytes.len() == TAMANHO_COM_TRAILER;
        if tem_trailer {
            trailer.copy_from_slice(&bytes[TAMANHO..TAMANHO_COM_TRAILER]);
        }
        let cfg = Self {
            versao,
            bruto,
            trailer,
            tem_trailer,
        };
        cfg.validar()?;
        Ok(cfg)
    }

    /// Serializa na forma exata que o cliente lê, mantendo o trailer quando existia.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(if self.tem_trailer {
            TAMANHO_COM_TRAILER
        } else {
            TAMANHO
        });
        bytes.extend_from_slice(&self.versao.to_le_bytes());
        for slot in self.bruto {
            bytes.extend_from_slice(&slot.to_le_bytes());
        }
        if self.tem_trailer {
            bytes.extend_from_slice(&self.trailer);
        }
        bytes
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
/// A posição 4 é reservada no cliente (`-1`) e só é preservada; as demais são
/// editáveis dentro da faixa que o cliente aceita sem recortar.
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

/// Lê `<dir>/Config.bin`.
pub fn ler(dir: &Path) -> Result<ConfigJogo, ConfigError> {
    let caminho = dir.join(FILE_NAME);
    let bytes = match fs::read(&caminho) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Err(ConfigError::Ausente(caminho));
        }
        Err(e) => return Err(ConfigError::Io(e)),
    };
    ConfigJogo::parse(&bytes)
}

/// Lê a config do jogo ou devolve a padrão quando o arquivo ainda não existe.
///
/// A janela abre com alguma configuração mesmo em instalação nova; o motivo do
/// fallback volta junto para aparecer no rodapé.
pub fn ler_ou_padrao(dir: &Path) -> (ConfigJogo, Option<String>) {
    match ler(dir) {
        Ok(cfg) => (cfg, None),
        Err(ConfigError::Ausente(caminho)) => (
            ConfigJogo::padrao(),
            Some(format!(
                "Config.bin ainda não existe ({}); usando o padrão",
                caminho.display()
            )),
        ),
        Err(e) => (
            ConfigJogo::padrao(),
            Some(format!("Config.bin recusado: {e}")),
        ),
    }
}

/// Grava `<dir>/Config.bin` de forma atômica, com `.bak` do anterior.
///
/// Conteúdo idêntico não é reescrito (`changed = false`); troca de valor guarda o
/// arquivo anterior em `Config.bin.bak`, como o resto do launcher faz.
pub fn salvar(dir: &Path, cfg: &ConfigJogo) -> Result<Gravacao, ConfigError> {
    cfg.validar()?;
    let destino = dir.join(FILE_NAME);
    let bytes = cfg.to_bytes();
    let anterior = fs::read(&destino).ok();
    if anterior.as_deref() == Some(bytes.as_slice()) {
        return Ok(Gravacao {
            path: destino,
            changed: false,
            bytes: bytes.len(),
            backup: None,
        });
    }
    let mut backup = None;
    if let Some(anterior) = &anterior {
        let caminho_bak = dir.join(format!("{FILE_NAME}.bak"));
        fs::write(&caminho_bak, anterior).map_err(ConfigError::Io)?;
        backup = Some(caminho_bak);
    }
    let tmp = dir.join(format!("{FILE_NAME}.tmp"));
    fs::write(&tmp, &bytes).map_err(ConfigError::Io)?;
    trocar(&tmp, &destino).map_err(ConfigError::Io)?;
    Ok(Gravacao {
        path: destino,
        changed: true,
        bytes: bytes.len(),
        backup,
    })
}

/// Renomeia `origem` sobre `destino`, tolerando o Windows, que não sobrescreve no rename.
fn trocar(origem: &Path, destino: &Path) -> io::Result<()> {
    match fs::rename(origem, destino) {
        Ok(()) => Ok(()),
        Err(primeiro) => {
            // No Windows o rename falha se o destino existe; remover e repetir é o
            // único caminho sem API específica de plataforma. O conteúdo já está no
            // `.tmp` e no `.bak`, então a janela sem arquivo é de microssegundos.
            match fs::remove_file(destino) {
                Ok(()) => fs::rename(origem, destino),
                Err(_) => Err(primeiro),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    /// Bytes reais do cliente 7662 (`V`, 2026-12-04).
    const REAL: [u8; 30] = [
        0xe1, 0x1d, 0x07, 0x00, 0x02, 0x00, 0x14, 0x00, 0x14, 0x00, 0xff, 0xff, 0x31, 0x00, 0x02,
        0x00, 0x01, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00,
    ];

    fn tmpdir(tag: &str) -> PathBuf {
        static N: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "wyd-config-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("tmp");
        dir
    }

    #[test]
    fn le_o_arquivo_real_do_cliente_7662() {
        let cfg = ConfigJogo::parse(&REAL).expect("config real");
        assert_eq!(cfg.versao(), 7649);
        assert_eq!(cfg.modo_video_index(), 7);
        assert_eq!(cfg.resolucao(), (800, 600, 32));
        assert_eq!(cfg.som(), 20);
        assert_eq!(cfg.musica(), 20);
        assert_eq!(cfg.brilho(), 49);
        assert!(cfg.janela(), "Config[8] = 1 é janela");
        assert_eq!(cfg.valores()[4], -1, "posição reservada preservada");
    }

    #[test]
    fn ida_e_volta_preserva_todos_os_bytes() {
        let cfg = ConfigJogo::parse(&REAL).expect("config real");
        assert_eq!(cfg.to_bytes(), REAL.to_vec());
    }

    #[test]
    fn trailer_legado_de_dois_bytes_e_preservado() {
        let mut com_trailer = REAL.to_vec();
        com_trailer.extend_from_slice(&[0xaa, 0xbb]);
        let cfg = ConfigJogo::parse(&com_trailer).expect("com trailer");
        assert_eq!(cfg.to_bytes(), com_trailer);
    }

    #[test]
    fn tamanho_errado_recusa_com_o_numero() {
        match ConfigJogo::parse(&REAL[..29]) {
            Err(ConfigError::Tamanho(29)) => {}
            outro => panic!("esperava recusa de tamanho, veio {outro:?}"),
        }
    }

    #[test]
    fn modo_de_video_fora_da_tabela_recusa() {
        let mut valores = PADRAO;
        valores[0] = 12;
        assert!(matches!(
            ConfigJogo::com_valores(valores),
            Err(ConfigError::ModoInvalido(12))
        ));
    }

    #[test]
    fn campo_fora_da_faixa_recusa_sem_gravar() {
        let mut cfg = ConfigJogo::padrao();
        assert!(matches!(
            cfg.definir_som(101),
            Err(ConfigError::Valor {
                campo: "som",
                valor: 101
            })
        ));
        assert_eq!(cfg.som(), 0, "valor recusado não muda a config");
    }

    #[test]
    fn define_resolucao_som_musica_brilho_e_efeitos() {
        let mut cfg = ConfigJogo::padrao();
        cfg.definir_modo_video(3).expect("modo");
        cfg.definir_som(80).expect("som");
        cfg.definir_musica(40).expect("música");
        cfg.definir_brilho(65).expect("brilho");
        cfg.definir_suavizacao(2).expect("suavização");
        cfg.definir_janela(false).expect("tela cheia");
        cfg.definir_dxt(true).expect("dxt");

        assert_eq!(cfg.resolucao(), (1024, 768, 32));
        assert_eq!((cfg.som(), cfg.musica(), cfg.brilho()), (80, 40, 65));
        assert_eq!(cfg.suavizacao(), 2);
        assert!(!cfg.janela());
        assert!(cfg.dxt());
        assert_eq!(
            cfg.valores()[11],
            0,
            "DXT ligado grava 0, como o cliente lê"
        );

        let redeserializado = ConfigJogo::parse(&cfg.to_bytes()).expect("roundtrip");
        assert_eq!(redeserializado, cfg);
    }

    #[test]
    fn valores_que_o_cliente_recortaria_recusam() {
        let mut cfg = ConfigJogo::padrao();
        for (resultado, campo) in [
            (cfg.definir_modo_video(0), "modo de vídeo"),
            (cfg.definir_suavizacao(3), "suavização"),
            (cfg.definir_musica(200), "música"),
            (cfg.definir_brilho(255), "brilho"),
        ] {
            match resultado {
                Err(ConfigError::Valor { campo: nome, .. }) => assert_eq!(nome, campo),
                outro => panic!("esperava recusa de `{campo}`, veio {outro:?}"),
            }
        }
    }

    #[test]
    fn ler_sem_arquivo_devolve_padrao_com_motivo() {
        let dir = tmpdir("sem-arquivo");
        let (cfg, motivo) = ler_ou_padrao(&dir);
        assert_eq!(cfg, ConfigJogo::padrao());
        assert!(motivo.unwrap_or_default().contains("ainda não existe"));
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn salvar_grava_e_nao_reescreve_igual() {
        let dir = tmpdir("salvar");
        let mut cfg = ConfigJogo::parse(&REAL).expect("real");
        cfg.definir_som(70).expect("som");

        let primeiro = salvar(&dir, &cfg).expect("grava");
        assert!(primeiro.changed);
        assert!(
            primeiro.backup.is_none(),
            "primeira escrita não tem anterior"
        );
        assert_eq!(ler(&dir).expect("lê"), cfg);

        let segundo = salvar(&dir, &cfg).expect("regrava");
        assert!(!segundo.changed, "conteúdo idêntico não é reescrito");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn salvar_guarda_backup_do_anterior() {
        let dir = tmpdir("backup");
        let original = ConfigJogo::parse(&REAL).expect("real");
        salvar(&dir, &original).expect("grava original");

        let mut novo = original;
        novo.definir_som(5).expect("som");
        let gravacao = salvar(&dir, &novo).expect("troca");

        let backup = gravacao.backup.expect("backup criado");
        assert_eq!(fs::read(backup).expect("lê bak"), REAL.to_vec());
        assert_eq!(ler(&dir).expect("lê"), novo);
        assert!(
            !dir.join(format!("{FILE_NAME}.tmp")).exists(),
            "tmp não sobra"
        );
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn arquivo_ilegivel_nao_vira_panico() {
        let dir = tmpdir("lixo");
        fs::write(dir.join(FILE_NAME), [0xff, 0x00, 0x01]).expect("escreve");
        let (cfg, motivo) = ler_ou_padrao(&dir);
        assert_eq!(cfg, ConfigJogo::padrao());
        assert!(motivo.unwrap_or_default().contains("recusado"));
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn todos_os_modos_tem_rotulo_e_resolucao() {
        for modo in MODOS {
            assert!(modo.indice >= 1 && modo.indice <= 11);
            assert!(modo.largura >= 640 && modo.altura >= 480);
            assert_eq!(modo.bits, 32);
            assert!(modo.rotulo().contains('×'));
        }
        let mut cfg = ConfigJogo::padrao();
        cfg.definir_modo_video(11).expect("modo 11");
        assert_eq!(cfg.resolucao(), (3200, 2400, 32));
    }
}
