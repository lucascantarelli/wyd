//! Formato binário `capture.wydcap` versão 1 (`endpoint-de-captura.md` §4.2).
//!
//! Layout: magic `WYDCAP01`, `u16` versão = 1, `u16` tamanho do cabeçalho JSON, o cabeçalho e
//! registros sequenciais (`u8` direção, `u8` tipo, `u16` flags, `u64` seq, `u64` ts_ns, `u64`
//! offset do sentido, `u32` tamanho, payload, `u32` CRC32 do registro sem o CRC).

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use super::hash::{crc32, sha256_hex};

/// Magic dos oito primeiros bytes.
pub const MAGIC: [u8; 8] = *b"WYDCAP01";
/// Versão do formato.
pub const VERSAO: u16 = 1;
/// Direção `META` (sem bytes de jogo).
pub const DIR_META: u8 = 0;
/// Direção cliente → servidor.
pub const DIR_C2S: u8 = 1;
/// Direção servidor → cliente.
pub const DIR_S2C: u8 = 2;
/// Registro de dados.
pub const TIPO_DATA: u8 = 1;
/// Registro de marca.
pub const TIPO_MARK: u8 = 2;
/// Registro final.
pub const TIPO_END: u8 = 3;

/// Erro de escrita/leitura do arquivo.
#[derive(Debug)]
pub enum ErroCap {
    /// Falha de I/O.
    Io(std::io::Error),
    /// Magic diferente de `WYDCAP01`.
    Magic,
    /// Versão não suportada.
    Versao(u16),
    /// CRC de um registro não confere.
    Crc {
        /// Sequência do registro com CRC inválido.
        seq: u64,
    },
    /// Já existe captura no caminho: a spec não permite sobrescrever.
    JaExiste,
    /// `seq` ou offset com buraco.
    Seq {
        /// Valor esperado.
        esperado: u64,
        /// Valor lido.
        obtido: u64,
    },
    /// Arquivo termina sem `END`.
    SemFim,
    /// Registro truncado.
    Truncado,
}

impl std::fmt::Display for ErroCap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "io: {e}"),
            Self::Magic => write!(f, "magic inválido"),
            Self::Versao(v) => write!(f, "versão {v} não suportada"),
            Self::Crc { seq } => write!(f, "CRC não confere no seq {seq}"),
            Self::Seq { esperado, obtido } => write!(f, "seq {obtido}, esperado {esperado}"),
            Self::JaExiste => write!(f, "já existe captura no caminho; não sobrescrevo"),
            Self::SemFim => write!(f, "arquivo sem END"),
            Self::Truncado => write!(f, "registro truncado"),
        }
    }
}

impl std::error::Error for ErroCap {}

impl From<std::io::Error> for ErroCap {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// Cabeçalho JSON mínimo exigido pela spec §4.2.
#[derive(Debug, Clone)]
pub struct Cabecalho {
    /// Identificador da sessão.
    pub session_id: String,
    /// Cenário (`A1`, `A2`, `B`, `C`).
    pub scenario: String,
    /// Início em UTC, ISO-8601 (`AAAA-MM-DDTHH:MM:SSZ`).
    pub started_at_utc: String,
    /// Caminho completo do cliente (bruto fora do repositório).
    pub client_path: String,
    /// SHA-256 do cliente.
    pub client_sha256: String,
    /// Tamanho do cliente.
    pub client_size: u64,
    /// Versão do ECAP.
    pub ecap_version: String,
    /// Tipo do peer.
    pub peer_kind: String,
    /// Endereço do peer.
    pub peer_endpoint: String,
    /// Endereço de escuta.
    pub listen_endpoint: String,
    /// Operador.
    pub operator: String,
    /// Versão da ferramenta de captura.
    pub capture_tool_version: String,
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

impl Cabecalho {
    fn json(&self) -> String {
        format!(
            concat!(
                "{{\"session_id\":\"{}\",\"scenario\":\"{}\",\"started_at_utc\":\"{}\",",
                "\"client_path\":\"{}\",\"client_sha256\":\"{}\",\"client_size\":{},",
                "\"ecap_version\":\"{}\",\"peer_kind\":\"{}\",\"peer_endpoint\":\"{}\",",
                "\"listen_endpoint\":\"{}\",\"operator\":\"{}\",",
                "\"capture_tool_version\":\"{}\"}}"
            ),
            escape_json(&self.session_id),
            escape_json(&self.scenario),
            escape_json(&self.started_at_utc),
            escape_json(&self.client_path),
            escape_json(&self.client_sha256),
            self.client_size,
            escape_json(&self.ecap_version),
            escape_json(&self.peer_kind),
            escape_json(&self.peer_endpoint),
            escape_json(&self.listen_endpoint),
            escape_json(&self.operator),
            escape_json(&self.capture_tool_version),
        )
    }
}

/// Gravador de uma sessão. Mantém o arquivo aberto e a cópia para `sha256_prefix`.
pub struct Gravador {
    arquivo: File,
    seq: u64,
    ts_inicio: std::time::Instant,
    off_c2s: u64,
    off_s2c: u64,
    bytes_c2s: u64,
    bytes_s2c: u64,
    registros: u64,
    marcas: Vec<String>,
    tudo: Vec<u8>,
}

impl Gravador {
    /// Cria o arquivo e escreve magic, versão e cabeçalho.
    pub fn criar(caminho: &Path, cabecalho: &Cabecalho) -> Result<Self, ErroCap> {
        if let Some(pai) = caminho.parent() {
            std::fs::create_dir_all(pai)?;
        }
        // `create_new` falha se o arquivo existir: uma captura nunca é sobrescrita.
        let mut arquivo = match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(caminho)
        {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                return Err(ErroCap::JaExiste)
            }
            Err(e) => return Err(ErroCap::Io(e)),
        };
        let mut tudo = Vec::new();
        tudo.extend_from_slice(&MAGIC);
        tudo.extend_from_slice(&VERSAO.to_le_bytes());
        let json = cabecalho.json();
        tudo.extend_from_slice(&(json.len() as u16).to_le_bytes());
        tudo.extend_from_slice(json.as_bytes());
        arquivo.write_all(&tudo)?;
        Ok(Self {
            arquivo,
            seq: 0,
            ts_inicio: std::time::Instant::now(),
            off_c2s: 0,
            off_s2c: 0,
            bytes_c2s: 0,
            bytes_s2c: 0,
            registros: 0,
            marcas: Vec::new(),
            tudo,
        })
    }

    fn escrever(
        &mut self,
        direcao: u8,
        tipo: u8,
        offset: u64,
        payload: &[u8],
    ) -> Result<(), ErroCap> {
        let ts = self.ts_inicio.elapsed().as_nanos() as u64;
        let mut reg = Vec::with_capacity(8 + 4 + payload.len() + 4);
        reg.push(direcao);
        reg.push(tipo);
        reg.extend_from_slice(&0u16.to_le_bytes());
        reg.extend_from_slice(&self.seq.to_le_bytes());
        reg.extend_from_slice(&ts.to_le_bytes());
        reg.extend_from_slice(&offset.to_le_bytes());
        reg.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        reg.extend_from_slice(payload);
        let crc = crc32(&reg);
        reg.extend_from_slice(&crc.to_le_bytes());
        self.arquivo.write_all(&reg)?;
        self.arquivo.flush()?;
        self.tudo.extend_from_slice(&reg);
        self.seq += 1;
        self.registros += 1;
        Ok(())
    }

    /// Registra bytes de um sentido.
    pub fn dado(&mut self, direcao: u8, bytes: &[u8]) -> Result<(), ErroCap> {
        if direcao == DIR_C2S {
            let off = self.off_c2s;
            self.off_c2s += bytes.len() as u64;
            self.bytes_c2s += bytes.len() as u64;
            self.escrever(DIR_C2S, TIPO_DATA, off, bytes)
        } else {
            let off = self.off_s2c;
            self.off_s2c += bytes.len() as u64;
            self.bytes_s2c += bytes.len() as u64;
            self.escrever(DIR_S2C, TIPO_DATA, off, bytes)
        }
    }

    /// Registra uma marca de controle (`capture_start`, `handshake_end`, ...).
    pub fn marca(&mut self, evento: &str) -> Result<(), ErroCap> {
        let ts = self.ts_inicio.elapsed().as_nanos() as u64;
        let payload = format!("{{\"event\":\"{}\",\"at_ns\":{}}}", escape_json(evento), ts);
        self.escrever(DIR_META, TIPO_MARK, 0, payload.as_bytes())?;
        self.marcas.push(evento.to_string());
        Ok(())
    }

    /// Escreve o `END` e devolve o caminho final.
    pub fn fim(
        &mut self,
        completo: bool,
        motivo: &str,
        client_sha256_after: &str,
    ) -> Result<(), ErroCap> {
        let sha = sha256_hex(&self.tudo);
        let payload = format!(
            concat!(
                "{{\"complete\":{},\"reason\":\"{}\",\"records\":{},",
                "\"bytes_c2s\":{},\"bytes_s2c\":{},\"first_seq\":0,\"last_seq\":{},",
                "\"sha256_prefix\":\"{}\",\"client_sha256_after\":\"{}\"}}"
            ),
            completo,
            escape_json(motivo),
            self.registros + 1,
            self.bytes_c2s,
            self.bytes_s2c,
            self.seq,
            sha,
            escape_json(client_sha256_after),
        );
        self.escrever(DIR_META, TIPO_END, 0, payload.as_bytes())?;
        self.arquivo.sync_all()?;
        Ok(())
    }

    /// Bytes gravados por sentido.
    pub fn bytes_por_sentido(&self) -> (u64, u64) {
        (self.bytes_c2s, self.bytes_s2c)
    }

    /// Sequência corrente (número do próximo registro).
    pub fn seq(&self) -> u64 {
        self.seq
    }

    /// Registros escritos até agora (sem contar o `END`, que ainda não existe).
    pub fn registros(&self) -> u64 {
        self.registros
    }

    /// Marcas escritas até agora, em ordem.
    pub fn marcas(&self) -> &[String] {
        &self.marcas
    }
}

/// Resumo de uma captura verificada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resumo {
    /// O `END` declara captura completa.
    pub completo: bool,
    /// Motivo registrado no `END`.
    pub motivo: String,
    /// Total de registros.
    pub registros: u64,
    /// Bytes cliente → servidor.
    pub bytes_c2s: u64,
    /// Bytes servidor → cliente.
    pub bytes_s2c: u64,
    /// Marcas encontradas, em ordem.
    pub marcas: Vec<String>,
}

/// Lê e valida o arquivo: magic, versão, CRC, `seq` contíguo, offsets e presença de `END`.
pub fn verificar(caminho: &Path) -> Result<Resumo, ErroCap> {
    let bytes = ler_arquivo(caminho)?;
    let mut leitura = Leitura::novo(&bytes)?;
    let mut acumulador = Acumulador::novo();
    while let Some(registro) = leitura.registro()? {
        acumulador.aplicar(registro)?;
    }
    acumulador.concluir()
}

/// Carrega o arquivo inteiro: a verificação percorre os registros em memória.
fn ler_arquivo(caminho: &Path) -> Result<Vec<u8>, ErroCap> {
    let mut bytes = Vec::new();
    File::open(caminho)?.read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Um registro do arquivo, com o payload emprestado dos bytes lidos.
struct Registro<'a> {
    /// Sentido do tráfego (`DIR_*`).
    direcao: u8,
    /// Tipo do registro (`TIPO_*`).
    tipo: u8,
    /// Número de sequência declarado.
    seq: u64,
    /// Offset declarado dentro do sentido.
    offset: u64,
    /// Tamanho do payload em bytes.
    tamanho: usize,
    /// Payload do registro.
    payload: &'a [u8],
}

/// Cursor de leitura: confere cabeçalho e entrega um registro por vez.
struct Leitura<'a> {
    /// Arquivo inteiro em memória.
    bytes: &'a [u8],
    /// Posição do próximo registro.
    pos: usize,
}

impl<'a> Leitura<'a> {
    /// Confere magic e versão e posiciona no primeiro registro.
    fn novo(bytes: &'a [u8]) -> Result<Self, ErroCap> {
        if bytes.len() < 12 || bytes[0..8] != MAGIC {
            return Err(ErroCap::Magic);
        }
        let versao = u16::from_le_bytes([bytes[8], bytes[9]]);
        if versao != VERSAO {
            return Err(ErroCap::Versao(versao));
        }
        let cabecalho = u16::from_le_bytes([bytes[10], bytes[11]]) as usize;
        Ok(Self {
            bytes,
            pos: 12 + cabecalho,
        })
    }

    /// Lê o próximo registro; `None` quando o arquivo acabou.
    ///
    /// Recusa registro truncado e CRC divergente antes de devolver o registro.
    fn registro(&mut self) -> Result<Option<Registro<'a>>, ErroCap> {
        if self.pos >= self.bytes.len() {
            return Ok(None);
        }
        if self.bytes.len() - self.pos < 8 + 4 + 4 {
            return Err(ErroCap::Truncado);
        }
        let inicio = self.pos;
        let direcao = self.bytes[self.pos];
        let tipo = self.bytes[self.pos + 1];
        let seq = u64::from_le_bytes(self.bytes[self.pos + 4..self.pos + 12].try_into().unwrap());
        let offset =
            u64::from_le_bytes(self.bytes[self.pos + 20..self.pos + 28].try_into().unwrap());
        let tamanho =
            u32::from_le_bytes(self.bytes[self.pos + 28..self.pos + 32].try_into().unwrap())
                as usize;
        self.pos += 32;
        if self.bytes.len() < self.pos + tamanho + 4 {
            return Err(ErroCap::Truncado);
        }
        let payload = &self.bytes[self.pos..self.pos + tamanho];
        self.pos += tamanho;
        let crc_lido = u32::from_le_bytes(self.bytes[self.pos..self.pos + 4].try_into().unwrap());
        self.pos += 4;
        if crc32(&self.bytes[inicio..self.pos - 4]) != crc_lido {
            return Err(ErroCap::Crc { seq });
        }
        Ok(Some(Registro {
            direcao,
            tipo,
            seq,
            offset,
            tamanho,
            payload,
        }))
    }
}

/// Estado acumulado enquanto os registros são aplicados no resumo.
struct Acumulador {
    /// Sequência que o próximo registro deve declarar.
    seq_esperado: u64,
    /// Offset contínuo do sentido cliente → servidor.
    off_c2s: u64,
    /// Offset contínuo do sentido servidor → cliente.
    off_s2c: u64,
    /// Marcas encontradas, em ordem.
    marcas: Vec<String>,
    /// Resumo em construção (sem as marcas até o `END`).
    resumo: Resumo,
    /// O `END` já apareceu.
    achou_fim: bool,
}

impl Acumulador {
    /// Acumulador vazio, pronto para o primeiro registro.
    fn novo() -> Self {
        Self {
            seq_esperado: 0,
            off_c2s: 0,
            off_s2c: 0,
            marcas: Vec::new(),
            resumo: Resumo {
                completo: false,
                motivo: String::new(),
                registros: 0,
                bytes_c2s: 0,
                bytes_s2c: 0,
                marcas: Vec::new(),
            },
            achou_fim: false,
        }
    }

    /// Confere `seq`, soma o registro no resumo e trata cada tipo.
    fn aplicar(&mut self, registro: Registro<'_>) -> Result<(), ErroCap> {
        if registro.seq != self.seq_esperado {
            return Err(ErroCap::Seq {
                esperado: self.seq_esperado,
                obtido: registro.seq,
            });
        }
        self.seq_esperado += 1;
        self.resumo.registros += 1;
        match registro.tipo {
            TIPO_DATA => self.contar_bytes(&registro)?,
            TIPO_MARK => {
                if let Some(evento) = extrair_campo(registro.payload, "event") {
                    self.marcas.push(evento);
                }
            }
            TIPO_END => {
                self.achou_fim = true;
                self.resumo.completo = registro
                    .payload
                    .windows(15)
                    .any(|janela| janela == b"\"complete\":true");
                self.resumo.motivo = extrair_campo(registro.payload, "reason").unwrap_or_default();
            }
            _ => {}
        }
        Ok(())
    }

    /// Soma os bytes no sentido do registro, exigindo offset contínuo.
    fn contar_bytes(&mut self, registro: &Registro<'_>) -> Result<(), ErroCap> {
        let (esperado, somado) = if registro.direcao == DIR_C2S {
            (&mut self.off_c2s, &mut self.resumo.bytes_c2s)
        } else {
            (&mut self.off_s2c, &mut self.resumo.bytes_s2c)
        };
        if registro.offset != *esperado {
            return Err(ErroCap::Seq {
                esperado: *esperado,
                obtido: registro.offset,
            });
        }
        *esperado += registro.tamanho as u64;
        *somado += registro.tamanho as u64;
        Ok(())
    }

    /// Fecha o resumo, exigindo que o arquivo tenha terminado com `END`.
    fn concluir(mut self) -> Result<Resumo, ErroCap> {
        if !self.achou_fim {
            return Err(ErroCap::SemFim);
        }
        self.resumo.marcas = self.marcas;
        Ok(self.resumo)
    }
}

fn extrair_campo(json: &[u8], campo: &str) -> Option<String> {
    let texto = String::from_utf8_lossy(json);
    let agulha = format!("\"{campo}\":\"");
    let inicio = texto.find(&agulha)? + agulha.len();
    let resto = &texto[inicio..];
    let fim = resto.find('"')?;
    Some(resto[..fim].to_string())
}

/// Caminho do bruto dentro da pasta da sessão.
pub fn caminho_bruto(raiz: &Path, sessao: &str) -> PathBuf {
    raiz.join(sessao).join("capture.wydcap")
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn cabecalho() -> Cabecalho {
        Cabecalho {
            session_id: "s1".into(),
            scenario: "A1".into(),
            started_at_utc: "2026-12-03T00:00:00Z".into(),
            client_path: "C:\\WYD.exe".into(),
            client_sha256: "abc".into(),
            client_size: 1,
            ecap_version: "0.1.0".into(),
            peer_kind: "A".into(),
            peer_endpoint: "127.0.0.1:9000".into(),
            listen_endpoint: "127.0.0.1:1234".into(),
            operator: "op".into(),
            capture_tool_version: "0.1.0".into(),
        }
    }

    fn temp(nome: &str) -> PathBuf {
        let n = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("wydcap-{nome}-{n}.wydcap"))
    }

    #[test]
    fn grava_e_verifica() {
        let caminho = temp("ok");
        let mut g = Gravador::criar(&caminho, &cabecalho()).unwrap();
        g.marca("capture_start").unwrap();
        g.dado(DIR_C2S, b"hello").unwrap();
        g.dado(DIR_S2C, b"world").unwrap();
        g.marca("handshake_end").unwrap();
        g.marca("capture_stop").unwrap();
        g.fim(true, "stop", "abc").unwrap();
        let r = verificar(&caminho).unwrap();
        assert!(r.completo);
        assert_eq!(r.bytes_c2s, 5);
        assert_eq!(r.bytes_s2c, 5);
        assert_eq!(
            r.marcas,
            vec!["capture_start", "handshake_end", "capture_stop"]
        );
        assert_eq!(r.registros, 6);
        let _ = std::fs::remove_file(&caminho);
    }

    #[test]
    fn nao_sobrescreve_captura_existente() {
        let caminho = temp("existe");
        let mut g = Gravador::criar(&caminho, &cabecalho()).unwrap();
        g.dado(DIR_C2S, b"original").unwrap();
        g.fim(false, "stop", "").unwrap();
        drop(g);
        let antes = std::fs::read(&caminho).unwrap();
        assert!(matches!(
            Gravador::criar(&caminho, &cabecalho()),
            Err(ErroCap::JaExiste)
        ));
        assert_eq!(std::fs::read(&caminho).unwrap(), antes);
        let _ = std::fs::remove_file(&caminho);
    }

    #[test]
    fn arquivo_sem_end_falha() {
        let caminho = temp("semfim");
        let mut g = Gravador::criar(&caminho, &cabecalho()).unwrap();
        g.dado(DIR_C2S, b"x").unwrap();
        drop(g);
        assert!(matches!(verificar(&caminho), Err(ErroCap::SemFim)));
        let _ = std::fs::remove_file(&caminho);
    }

    #[test]
    fn magic_errado_falha() {
        let caminho = temp("magic");
        std::fs::write(&caminho, b"NOPE!!!!\0\0\0\0").unwrap();
        assert!(matches!(verificar(&caminho), Err(ErroCap::Magic)));
        let _ = std::fs::remove_file(&caminho);
    }
}
