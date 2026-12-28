//! Leitura e verificação do arquivo `capture.wydcap`.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use super::super::hash::crc32;
use super::{ErroCap, DIR_C2S, DIR_S2C, MAGIC, TIPO_DATA, TIPO_END, TIPO_MARK, VERSAO};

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

/// Captura validada com os fluxos crus concatenados por sentido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fluxo {
    /// Resumo devolvido por [`verificar`].
    pub resumo: Resumo,
    /// Bytes cliente → servidor na ordem gravada.
    pub bytes_c2s: Vec<u8>,
    /// Bytes servidor → cliente na ordem gravada.
    pub bytes_s2c: Vec<u8>,
}

/// Lê e valida o arquivo: magic, versão, CRC, `seq` contíguo, offsets e presença de `END`.
pub fn verificar(caminho: &Path) -> Result<Resumo, ErroCap> {
    let (resumo, _, _) = ler_captura(caminho, false)?;
    Ok(resumo)
}

/// Valida o arquivo e devolve o resumo com os fluxos crus por sentido.
pub fn ler_fluxo(caminho: &Path) -> Result<Fluxo, ErroCap> {
    let (resumo, bytes_c2s, bytes_s2c) = ler_captura(caminho, true)?;
    Ok(Fluxo {
        resumo,
        bytes_c2s,
        bytes_s2c,
    })
}

fn ler_captura(caminho: &Path, coletar: bool) -> Result<(Resumo, Vec<u8>, Vec<u8>), ErroCap> {
    let bytes = ler_arquivo(caminho)?;
    let mut leitura = Leitura::novo(&bytes)?;
    let mut acumulador = Acumulador::novo(coletar);
    while let Some(registro) = leitura.registro()? {
        acumulador.aplicar(registro)?;
    }
    acumulador.concluir()
}

fn ler_arquivo(caminho: &Path) -> Result<Vec<u8>, ErroCap> {
    let mut bytes = Vec::new();
    File::open(caminho)?.read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Um registro do arquivo, com o payload emprestado dos bytes lidos.
struct Registro<'a> {
    direcao: u8,
    tipo: u8,
    seq: u64,
    offset: u64,
    tamanho: usize,
    payload: &'a [u8],
}

/// Cursor de leitura: confere cabeçalho e entrega um registro por vez.
struct Leitura<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Leitura<'a> {
    fn novo(bytes: &'a [u8]) -> Result<Self, ErroCap> {
        if bytes.len() < 12 || bytes[0..8] != MAGIC {
            return Err(ErroCap::Magic);
        }
        let versao = u16::from_le_bytes([bytes[8], bytes[9]]);
        if versao != VERSAO {
            return Err(ErroCap::Versao(versao));
        }
        let cabecalho = u16::from_le_bytes([bytes[10], bytes[11]]) as usize;
        let pos = 12 + cabecalho;
        if pos > bytes.len() {
            return Err(ErroCap::Truncado);
        }
        Ok(Self { bytes, pos })
    }

    fn registro(&mut self) -> Result<Option<Registro<'a>>, ErroCap> {
        if self.pos >= self.bytes.len() {
            return Ok(None);
        }
        if self.bytes.len() - self.pos < 32 {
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
        let fim = self
            .pos
            .checked_add(tamanho)
            .and_then(|pos| pos.checked_add(4))
            .ok_or(ErroCap::Truncado)?;
        if self.bytes.len() < fim {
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

struct Acumulador {
    seq_esperado: u64,
    off_c2s: u64,
    off_s2c: u64,
    marcas: Vec<String>,
    resumo: Resumo,
    achou_fim: bool,
    coletar: bool,
    fluxo_c2s: Vec<u8>,
    fluxo_s2c: Vec<u8>,
}

impl Acumulador {
    fn novo(coletar: bool) -> Self {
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
            coletar,
            fluxo_c2s: Vec::new(),
            fluxo_s2c: Vec::new(),
        }
    }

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
            TIPO_DATA => {
                self.contar_bytes(&registro)?;
                if self.coletar {
                    match registro.direcao {
                        DIR_C2S => self.fluxo_c2s.extend_from_slice(registro.payload),
                        DIR_S2C => self.fluxo_s2c.extend_from_slice(registro.payload),
                        _ => {}
                    }
                }
            }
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

    fn concluir(mut self) -> Result<(Resumo, Vec<u8>, Vec<u8>), ErroCap> {
        if !self.achou_fim {
            return Err(ErroCap::SemFim);
        }
        self.resumo.marcas = self.marcas;
        Ok((self.resumo, self.fluxo_c2s, self.fluxo_s2c))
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
