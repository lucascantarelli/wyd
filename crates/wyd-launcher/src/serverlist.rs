//! Formato do `serverlist.bin` (7040 B) e do `sn.bin` (143 B) do cliente 7662.
//!
//! Porte fiel de `deprecated/tools/client/serverlist.mjs` e do leiaute medido em
//! `deprecated/docs/cliente/formatos.md` §3–§4. Cada célula de 64 B é ASCII
//! terminado em NUL com cada byte somado de [`OBFUSCATION_KEY[63 - i]`]; decodificar
//! é subtrair a mesma tabela na ordem invertida. O `.bin` nunca é versionado; a
//! entrada canônica é o registro `<grupo> <canal> <endereço>`.

/// Quantidade de grupos (servidores) que o cliente lista.
pub const GROUP_COUNT: usize = 10;
/// Canais por grupo (10 + cabeçalho).
pub const CHANNEL_COUNT: usize = 11;
/// Largura fixa de uma célula, em bytes.
pub const ADDR_LEN: usize = 64;
/// Tamanho exato do `serverlist.bin`.
pub const BIN_SIZE: usize = GROUP_COUNT * CHANNEL_COUNT * ADDR_LEN;

/// Tamanho exato do `sn.bin`.
pub const SN_SIZE: usize = 143;
/// Largura de um nome de slot no `sn.bin`.
pub const NAME_LEN: usize = 9;
/// Quantidade de slots no `sn.bin`.
pub const SN_SLOTS: usize = 11;
/// Offset dos contadores no `sn.bin`.
pub const COUNTER_OFFSET: usize = 99;

/// Tabela estática que o legado soma a cada byte (`Basedef.cpp:6927`).
pub const OBFUSCATION_KEY: [u8; ADDR_LEN] = [
    0xa4, 0xa1, 0xa4, 0xa4, 0xa4, 0xa7, 0xa4, 0xa9, 0xa4, 0xb1, 0xa4, 0xb2, 0xa4, 0xb5, 0xa4, 0xb7,
    0xa4, 0xb8, 0xa4, 0xba, 0xa4, 0xbb, 0xa4, 0xbc, 0xa4, 0xbd, 0xa4, 0xbe, 0xa4, 0xbf, 0xa4, 0xc1,
    0xa4, 0xc3, 0xa4, 0xc5, 0xa4, 0xc7, 0xa4, 0xcb, 0xa4, 0xcc, 0xa4, 0xd0, 0xa4, 0xd1, 0xa4, 0xd3,
    0xa4, 0xbf, 0xa4, 0xc4, 0xa4, 0xd3, 0xa4, 0xc7, 0xa4, 0xcc, 0xb0, 0xa1, 0xb3, 0xaa, 0xb4, 0xd9,
];

/// Erro de encode/decode do formato.
#[derive(Debug, PartialEq, Eq)]
pub enum ServerlistError {
    /// Tamanho de entrada inválido.
    TamanhoInvalido {
        /// Tamanho exigido pelo formato.
        esperado: usize,
        /// Tamanho recebido.
        obtido: usize,
    },
    /// Endereço não cabe na célula.
    EnderecoLongo {
        /// Grupo do canal com endereço longo.
        grupo: usize,
        /// Canal com endereço longo.
        canal: usize,
    },
    /// Slot fora do intervalo.
    SlotInvalido(usize),
    /// Nome de servidor não cabe no slot.
    NomeLongo {
        /// Slot com nome longo.
        slot: usize,
    },
    /// Identidade sem servidor para o slot.
    SemServidor(usize),
}

impl std::fmt::Display for ServerlistError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TamanhoInvalido { esperado, obtido } => {
                write!(f, "tamanho {obtido}, esperado {esperado}")
            }
            Self::EnderecoLongo { grupo, canal } => {
                write!(f, "endereço longo em grupo {grupo} canal {canal}")
            }
            Self::SlotInvalido(s) => write!(f, "slot inválido: {s}"),
            Self::NomeLongo { slot } => write!(f, "nome longo no slot {slot}"),
            Self::SemServidor(s) => write!(f, "identidade sem servidor.{s}"),
        }
    }
}

impl std::error::Error for ServerlistError {}

/// Uma entrada do registro `<grupo> <canal> <endereço>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entrada {
    /// Grupo (0..GROUP_COUNT).
    pub grupo: usize,
    /// Canal (0..CHANNEL_COUNT).
    pub canal: usize,
    /// Endereço (host ou URL de status).
    pub endereco: String,
}

/// Codifica a grade 10×11×64 com ofuscação por célula.
pub fn build(entries: &[Entrada]) -> Result<Vec<u8>, ServerlistError> {
    if entries.is_empty() {
        return Err(ServerlistError::TamanhoInvalido {
            esperado: 1,
            obtido: 0,
        });
    }
    let mut bin = vec![0u8; BIN_SIZE];
    for e in entries {
        if e.endereco.len() >= ADDR_LEN {
            return Err(ServerlistError::EnderecoLongo {
                grupo: e.grupo,
                canal: e.canal,
            });
        }
        let slot = (e.grupo * CHANNEL_COUNT + e.canal) * ADDR_LEN;
        let bytes = e.endereco.as_bytes();
        bin[slot..slot + bytes.len()].copy_from_slice(bytes);
    }
    // ofuscação: cada byte + key[63 - i].
    for slot in (0..BIN_SIZE).step_by(ADDR_LEN) {
        for i in 0..ADDR_LEN {
            bin[slot + i] = bin[slot + i].wrapping_add(OBFUSCATION_KEY[ADDR_LEN - 1 - i]);
        }
    }
    Ok(bin)
}

/// Decodifica o `.bin` em grade `[grupo][canal] = endereço`.
pub fn decode(bin: &[u8]) -> Result<Vec<Vec<String>>, ServerlistError> {
    if bin.len() != BIN_SIZE {
        return Err(ServerlistError::TamanhoInvalido {
            esperado: BIN_SIZE,
            obtido: bin.len(),
        });
    }
    let mut grid = vec![vec![String::new(); CHANNEL_COUNT]; GROUP_COUNT];
    for (group, row) in grid.iter_mut().enumerate() {
        for (channel, cell) in row.iter_mut().enumerate() {
            let slot = (group * CHANNEL_COUNT + channel) * ADDR_LEN;
            let mut bytes = [0u8; ADDR_LEN];
            for i in 0..ADDR_LEN {
                bytes[i] = bin[slot + i].wrapping_sub(OBFUSCATION_KEY[ADDR_LEN - 1 - i]);
            }
            let end = bytes.iter().position(|&b| b == 0).unwrap_or(ADDR_LEN);
            *cell = String::from_utf8_lossy(&bytes[..end]).to_string();
        }
    }
    Ok(grid)
}

/// Células preenchidas do `.bin`, no formato do `servers.txt`.
pub fn filled(grid: &[Vec<String>]) -> Vec<String> {
    let mut lines = Vec::new();
    for (group, channels) in grid.iter().enumerate() {
        for (channel, addr) in channels.iter().enumerate() {
            if !addr.is_empty() {
                lines.push(format!("{group} {channel} {addr}"));
            }
        }
    }
    lines
}

/// Canal de jogo conectável, lido da grade `[grupo][canal]`.
///
/// Só as células de canal (1..`CHANNEL_COUNT`) entram: a célula 0 de cada grupo é a URL de
/// status do `serv00.htm`, não um canal ao qual o launcher se conecte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanalJogo {
    /// Grupo (0..GROUP_COUNT).
    pub grupo: usize,
    /// Canal (1..CHANNEL_COUNT).
    pub canal: usize,
    /// Endereço do canal.
    pub endereco: String,
}

/// Erro de validação de canal.
#[derive(Debug, PartialEq, Eq)]
pub enum ListaError {
    /// Canal fora de `1..CHANNEL_COUNT`.
    CanalForaDoIntervalo {
        /// Canal pedido.
        canal: usize,
    },
    /// Grupo fora de `0..GROUP_COUNT`.
    GrupoForaDoIntervalo {
        /// Grupo pedido.
        grupo: usize,
    },
    /// Canal 0 é a URL de status, não um canal conectável.
    CelulaDeStatus {
        /// Grupo dono da célula de status.
        grupo: usize,
    },
}

impl std::fmt::Display for ListaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CanalForaDoIntervalo { canal } => write!(f, "canal {canal} fora do intervalo"),
            Self::GrupoForaDoIntervalo { grupo } => write!(f, "grupo {grupo} fora do intervalo"),
            Self::CelulaDeStatus { grupo } => {
                write!(f, "grupo {grupo}: canal 0 é a célula de status")
            }
        }
    }
}

impl std::error::Error for ListaError {}

/// Recusa grupo/canal inválido antes de qualquer tentativa de conexão.
///
/// Regra da fatia `WYDLCH-F2` (DoD "canal inválido é recusado"): canal 0 é a URL de status e
/// não é conectável; grupo e canal fora da grade também não.
pub fn validar_canal(grupo: usize, canal: usize) -> Result<(), ListaError> {
    if grupo >= GROUP_COUNT {
        return Err(ListaError::GrupoForaDoIntervalo { grupo });
    }
    if canal == 0 {
        return Err(ListaError::CelulaDeStatus { grupo });
    }
    if canal >= CHANNEL_COUNT {
        return Err(ListaError::CanalForaDoIntervalo { canal });
    }
    Ok(())
}

/// Canais preenchidos da grade, prontos para a lista de conexão.
///
/// Lista vazia devolve vetor vazio (estado vazio do DoD), não erro: um cliente sem canal
/// configurado mostra a lista vazia e o launcher não tenta conectar.
pub fn canais_do_grid(grid: &[Vec<String>]) -> Vec<CanalJogo> {
    let mut canais = Vec::new();
    for (grupo, linha) in grid.iter().enumerate() {
        for (canal, endereco) in linha.iter().enumerate() {
            if canal == 0 || endereco.is_empty() {
                continue;
            }
            canais.push(CanalJogo {
                grupo,
                canal,
                endereco: endereco.clone(),
            });
        }
    }
    canais
}

/// Resultado de `parse_sn`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnInfo {
    /// Primeiro byte do slot 0 (medido 0xd6).
    pub first_byte: u8,
    /// 11 nomes de slot.
    pub names: Vec<String>,
    /// 11 contadores int32 LE.
    pub counters: Vec<i32>,
}

/// Lê o `sn.bin` (143 B).
pub fn parse_sn(buf: &[u8]) -> Result<SnInfo, ServerlistError> {
    if buf.len() != SN_SIZE {
        return Err(ServerlistError::TamanhoInvalido {
            esperado: SN_SIZE,
            obtido: buf.len(),
        });
    }
    let mut names = Vec::with_capacity(SN_SLOTS);
    for slot in 0..SN_SLOTS {
        let start = slot * NAME_LEN;
        let slice = &buf[start..start + NAME_LEN];
        let end = slice.iter().position(|&b| b == 0).unwrap_or(NAME_LEN);
        names.push(String::from_utf8_lossy(&slice[..end]).to_string());
    }
    let mut counters = Vec::with_capacity(SN_SLOTS);
    for slot in 0..SN_SLOTS {
        let off = COUNTER_OFFSET + slot * 4;
        let v = i32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]]);
        counters.push(v);
    }
    Ok(SnInfo {
        first_byte: buf[0],
        names,
        counters,
    })
}

/// Canais desenhados pelo cliente: `contadores[0] - 1`.
pub fn channel_row_count(sn: &SnInfo) -> usize {
    (sn.counters[0] - 1).max(0) as usize
}

/// Gera `sn.bin`. `groups` = grupos usados; `names` = identidade (slot -> nome).
pub fn build_sn(
    groups: &[usize],
    previous: Option<&SnInfo>,
    names: &std::collections::BTreeMap<usize, String>,
) -> Result<Vec<u8>, ServerlistError> {
    let mut buf = vec![0u8; SN_SIZE];
    // slot 0 cabeçalho reservado.
    buf[0] = previous.map(|p| p.first_byte).unwrap_or(0xd6);
    let reserved = b"eserved";
    buf[1..1 + reserved.len()].copy_from_slice(reserved);
    let canais = previous.map(channel_row_count).unwrap_or(2);
    let cnt0 = (canais + 1) as i32;
    write_i32_le(&mut buf, COUNTER_OFFSET, cnt0);
    for &group in groups {
        let slot = group;
        if !(1..SN_SLOTS).contains(&slot) {
            continue;
        }
        let nome = names.get(&slot).ok_or(ServerlistError::SemServidor(slot))?;
        if nome.len() > NAME_LEN - 1 {
            return Err(ServerlistError::NomeLongo { slot });
        }
        let off = slot * NAME_LEN;
        let b = nome.as_bytes();
        buf[off..off + b.len()].copy_from_slice(b);
        write_i32_le(&mut buf, COUNTER_OFFSET + slot * 4, (group + 1) as i32);
    }
    Ok(buf)
}

fn write_i32_le(buf: &mut [u8], off: usize, v: i32) {
    let b = v.to_le_bytes();
    buf[off..off + 4].copy_from_slice(&b);
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn build_decode_roundtrip() {
        let entries = vec![
            Entrada {
                grupo: 0,
                canal: 0,
                endereco: "http://127.0.0.1/serv00.htm".into(),
            },
            Entrada {
                grupo: 0,
                canal: 1,
                endereco: "127.0.0.1".into(),
            },
            Entrada {
                grupo: 0,
                canal: 2,
                endereco: "127.0.0.2".into(),
            },
        ];
        let bin = build(&entries).unwrap();
        assert_eq!(bin.len(), BIN_SIZE);
        let grid = decode(&bin).unwrap();
        assert_eq!(grid[0][0], "http://127.0.0.1/serv00.htm");
        assert_eq!(grid[0][1], "127.0.0.1");
        assert_eq!(grid[0][2], "127.0.0.2");
        assert_eq!(
            filled(&grid),
            vec![
                "0 0 http://127.0.0.1/serv00.htm".to_string(),
                "0 1 127.0.0.1".to_string(),
                "0 2 127.0.0.2".to_string(),
            ]
        );
    }

    #[test]
    fn decode_tamanho_invalido() {
        assert!(decode(&[0u8; 10]).is_err());
    }

    #[test]
    fn build_sn_roundtrip() {
        let mut names = BTreeMap::new();
        names.insert(1, "WYD".to_string());
        let sn = build_sn(&[1], None, &names).unwrap();
        assert_eq!(sn.len(), SN_SIZE);
        let info = parse_sn(&sn).unwrap();
        assert_eq!(info.first_byte, 0xd6);
        assert_eq!(info.names[1], "WYD");
        assert_eq!(info.counters[1], 2);
        assert_eq!(channel_row_count(&info), 2);
    }

    #[test]
    fn parse_sn_tamanho_invalido() {
        assert!(parse_sn(&[0u8; 10]).is_err());
    }

    #[test]
    fn build_sn_sem_servidor_erro() {
        let names = BTreeMap::new();
        assert!(build_sn(&[1], None, &names).is_err());
    }
}
