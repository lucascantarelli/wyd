//! Configuração do jogo (`Config.bin`) — resolução, som, música, brilho, efeitos.
//!
//! O cliente lê `Config.bin` na própria pasta como uma struct de 30 bytes,
//! `struct SaveUpdatAndConfig { short Version; short Config[14]; }`: 2 bytes de versão
//! seguidos de 14 posições `i16`. O layout foi lido do código do cliente de referência
//! (`NewApp::Initialize`, `Projects/TMProject/NewApp.h`) e conferido contra o arquivo real
//! do cliente 7662 que está em `wyd-client/files/client/Config.bin` (`V`, 2026-12-04:
//! `Version = 7649`, `Config = [7, 2, 20, 20, -1, 49, 2, 1, 1, 1, 0, 0, 0, 1]`).
//!
//! Posições conhecidas — faixa que o launcher oferece e o que o cliente faz com o valor, com o
//! endereço em `WYD.exe` (`V`, desmontado em 2026-12-05):
//!
//! | Posição | Campo | Faixa do launcher | O que o cliente faz |
//! |---:|---|---|---|
//! | 0 | modo de vídeo | 1..=11 | índice da tabela [`MODOS`], aplicado em `0x54a59e`–`0x54a616`; se o modo não existe no sistema, volta ao padrão (`0x54a61f`) |
//! | 1 | suavização da malha | 0..=2 | vai para `0x616d18`; 3 ou mais cai para 2 (`0x54a30b`) e depois é **forçado em 1** (`0x54a522`) — não é opção |
//! | 2 | som dos efeitos | 0..=100 | aplicado em `+0x184` do objeto de som (`0x54a365`), **sem recorte** |
//! | 3 | música | 0..=100 | aplicado em `+0x188` (`0x54a378`), **sem recorte** |
//! | 4 | reservado | — | copiado e não usado (`0x54a38b`); preservado (`-1` no cliente real) |
//! | 5 | brilho | 0..=100 | recortado para 0..100 (`0x54a4e2`–`0x54a50e`) e usado no render |
//! | 6 | cursor | 1..=2 | `1` vira cursor do sistema; qualquer outro vira cursor do jogo (`0x54a52c`) |
//! | 7 | demo | 0..=1 | `ds:0x622c00` (`0x54a3b2`); não é escolha do jogador |
//! | 8 | janela | 0..=1 | **`0` = tela cheia, `≠0` = janela**: `sete` sobre `== 0` (`0x54a3dd`) escolhe `WS_POPUP` (`0x54a7a9`) ou a janela com moldura (`0x54a7b5`) |
//! | 9 | interface | 0..=2 | **forçado em 2** (`0x54a4af`) — não é opção |
//! | 10 | câmera giratória | 0..=1 | maior que 0 vira 1 (`0x54a43d`) |
//! | 11 | DXT | 0..=1 | `0` **liga** (`sete` em `0x54a4b9` → `ds:0x6103fc`) |
//! | 12 | teclado | 0..=2 | `ds:0x277c068` (`0x54a473`) |
//! | 13 | câmera | 0..=2 | **forçado em 1** (`0x54a4a5`) — não é opção |
//!
//! A faixa é a do **setter** — o que a janela oferece. Na **leitura** não há recorte: o cliente
//! aplica o `i16` que veio, e recusar o arquivo por causa de um valor fora dessa faixa jogaria
//! fora a configuração do jogador. [`ConfigJogo::parse`] só confere o tamanho.
//!
//! Regras do módulo:
//!
//! 1. **Nada é adivinhado.** Arquivo com tamanho diferente de 30 bytes (ou 30 + 2 de
//!    trailer legado) é recusado; o que está dentro é lido e devolvido byte a byte.
//! 2. **Fora da faixa não grava.** Cada `definir_*` valida antes de mudar; configurar valor
//!    que o cliente recortaria silenciosamente é [`ConfigError::Valor`]. O valor que já estava
//!    no arquivo não passa por essa checagem: só quem chama um `definir_*` é cobrado.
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

/// Versão escrita quando o arquivo não existe: a do `Config.bin` do cliente 7662 medido
/// (`V`, 2026-12-04). O fallback interno do cliente usa 7000 (`0x54a22b`), que é o estado
/// "arquivo ausente"; o launcher grava a versão do cliente instalado, não a do fallback.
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

/// Defaults do cliente quando `Config.bin` não existe: o bloco que `WYD.exe` grava em
/// `0x54a22b`–`0x54a2b2` (`V`, 2026-12-05), com som e música em 100 e brilho 57.
const PADRAO: [i16; 14] = [7, 2, 100, 100, -1, 57, 2, 1, 1, 1, 0, 0, 0, 1];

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
        // Sem `validar()`: o cliente aplica o `i16` que veio (recorta só o brilho) e um
        // arquivo do jogador com valor fora da faixa da janela não pode ser descartado.
        Ok(Self {
            versao,
            bruto,
            trailer,
            tem_trailer,
        })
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
///
/// Não revalida faixas: quem protege a gravação são os `definir_*` (a janela não escolhe valor
/// fora da faixa), e revalidar aqui recusaria salvar a configuração de um jogador que veio do
/// cliente com valor que o cliente aplica.
pub fn salvar(dir: &Path, cfg: &ConfigJogo) -> Result<Gravacao, ConfigError> {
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

    /// Snapshot do `Config.bin` do cliente 7662 medido em 2026-12-04 (`V`). O arquivo no disco de
    /// trabalho hoje tem `Config[2] = Config[3] = 0` (regravado depois da medição); o snapshot é
    /// a referência do formato, não o estado atual da pasta.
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
        assert_eq!(
            cfg.som(),
            100,
            "valor recusado não muda o padrão do cliente"
        );
    }

    #[test]
    fn cursor_e_camera_giratoria_gravam_na_posicao_do_cliente() {
        let mut cfg = ConfigJogo::padrao();
        cfg.definir_cursor(1).expect("cursor do sistema");
        cfg.definir_camera_giratoria(true).expect("câmera");
        assert_eq!(cfg.cursor(), 1);
        assert!(cfg.camera_giratoria());
        assert_eq!(cfg.valores()[6], 1, "posição 6 do Config.bin");
        assert_eq!(cfg.valores()[10], 1, "posição 10 do Config.bin");

        cfg.definir_cursor(2).expect("cursor do jogo");
        cfg.definir_camera_giratoria(false).expect("sem câmera");
        assert_eq!((cfg.cursor(), cfg.camera_giratoria()), (2, false));
        assert_eq!((cfg.valores()[6], cfg.valores()[10]), (2, 0));

        // Fora de 1..=2 o cliente não distingue: o setter recusa em vez de gravar.
        assert!(cfg.definir_cursor(0).is_err());
        assert!(cfg.definir_cursor(3).is_err());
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

        assert_eq!(cfg.resolucao(), (1024, 768, 16));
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
    fn modos_batem_com_a_tabela_do_cliente() {
        // `(largura, altura, bpp)` na ordem de `Config[0]`, lida da inicialização em
        // `0x54a062`–`0x54a1a2` (`V`, 2026-12-05).
        let esperado = [
            (640, 480, 16),
            (1600, 900, 255),
            (1024, 768, 16),
            (1280, 1024, 16),
            (1600, 1200, 16),
            (640, 480, 32),
            (800, 600, 32),
            (1024, 768, 32),
            (1280, 1024, 32),
            (1600, 1200, 32),
            (3200, 2400, 32),
        ];
        assert_eq!(MODOS.len(), esperado.len());
        for (posicao, (largura, altura, bits)) in esperado.iter().enumerate() {
            let modo = MODOS[posicao];
            assert_eq!(modo.indice as usize, posicao + 1);
            assert_eq!(
                (modo.largura, modo.altura, modo.bits),
                (*largura, *altura, *bits),
                "modo {}",
                posicao + 1
            );
            assert!(modo.descricao().contains('×'));
        }
        // O índice 2 declara 255 bits, que não existe em `DEVMODE`: a descrição avisa.
        assert!(MODOS[1].descricao().contains("padrão do desktop"));
        assert!(MODOS[0].descricao().contains("16 bits"));

        let mut cfg = ConfigJogo::padrao();
        cfg.definir_modo_video(11).expect("modo 11");
        assert_eq!(cfg.resolucao(), (3200, 2400, 32));
    }

    #[test]
    fn defaults_batem_com_o_bloco_do_cliente_sem_arquivo() {
        // `WYD.exe` em `0x54a22b`–`0x54a2b2`: versão 7000 (o launcher grava 7649, a do cliente
        // instalado) e `Config = [7,2,100,100,-1,57,2,1,1,1,0,0,0,1]`.
        assert_eq!(PADRAO, [7, 2, 100, 100, -1, 57, 2, 1, 1, 1, 0, 0, 0, 1]);
        let padrao = ConfigJogo::padrao();
        assert_eq!(padrao.valores(), PADRAO);
        assert_eq!(padrao.versao(), VERSAO_PADRAO);
        assert_eq!((padrao.som(), padrao.musica()), (100, 100));
        assert!(padrao.janela(), "Config[8] = 1 é janela");
    }

    #[test]
    fn tela_cheia_e_o_zero_do_config8() {
        // `Config[8] == 0` → flag 1 → `WS_POPUP` (`0x54a3dd`/`0x54a7a9`); `!= 0` →
        // `0x00CA0000` (`0x54a7b5`). Zero é tela cheia, não janela.
        let mut cfg = ConfigJogo::padrao();
        assert!(cfg.janela());
        cfg.definir_janela(false).expect("tela cheia");
        assert_eq!(cfg.valores()[8], 0);
        assert!(!cfg.janela());
        cfg.definir_janela(true).expect("janela");
        assert_eq!(cfg.valores()[8], 1);
        assert!(cfg.janela());
    }

    #[test]
    fn config_fora_da_faixa_da_ui_e_lida_e_preservada() {
        // O cliente aplica som e música sem recorte (`0x54a365`/`0x54a378`) e só recorta o
        // brilho; um arquivo com 150/255 não pode ser recusado nem reescrito com outro valor.
        let mut bytes = REAL;
        bytes[6] = 0x96; // Config[2] = 150
        bytes[7] = 0x00;
        bytes[12] = 0xff; // Config[5] = 255
        bytes[13] = 0x00;
        let cfg = ConfigJogo::parse(&bytes).expect("arquivo do cliente é aceito");
        assert_eq!(cfg.valores()[2], 150);
        assert_eq!(cfg.som(), 100, "a janela mostra a faixa que ela oferece");
        assert_eq!(cfg.brilho(), 100);
        assert_eq!(cfg.to_bytes(), bytes.to_vec(), "byte a byte preservado");

        let dir = tmpdir("fora-da-faixa");
        let gravacao = salvar(&dir, &cfg).expect("salva o que veio do cliente");
        assert!(gravacao.changed);
        assert_eq!(fs::read(dir.join(FILE_NAME)).expect("lê"), bytes.to_vec());
        fs::remove_dir_all(&dir).ok();
    }
}
