//! Gravador de uma sessão `capture.wydcap`.

use std::fs::File;
use std::io::Write;
use std::path::Path;

use super::super::hash::{crc32, sha256_hex};
use super::formato::{escape_json_payload, payload_fim, Cabecalho, ResumoFim};
use super::{ErroCap, DIR_C2S, DIR_META, DIR_S2C, MAGIC, TIPO_DATA, TIPO_END, TIPO_MARK, VERSAO};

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
        let payload = escape_json_payload(evento, ts);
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
        let payload = payload_fim(&ResumoFim {
            completo,
            motivo,
            registros: self.registros + 1,
            bytes_c2s: self.bytes_c2s,
            bytes_s2c: self.bytes_s2c,
            seq: self.seq,
            sha: &sha,
            client_sha256_after,
        });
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
