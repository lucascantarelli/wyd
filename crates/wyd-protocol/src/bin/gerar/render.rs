//! Renderização determinística das tabelas geradas (`opcodes.rs` e `palavras.rs`).
//!
//! O layout de saída segue o rustfmt do crate; o teste de diff compara o resultado
//! com os arquivos versionados em `src/gerado/`.

use std::fmt::Write as _;

use crate::entrada::OpcodeEntrada;

const CABECALHO_OPCODES: &str = r#"/// Bit de direção do jogo para o cliente (`0x0100`).
pub const FLAG_GAME2CLIENT: u16 = 0x0100;
/// Bit de direção do cliente para o jogo (`0x0200`).
pub const FLAG_CLIENT2GAME: u16 = 0x0200;
/// Bit de direção do banco para o jogo (`0x0400`).
pub const FLAG_DB2GAME: u16 = 0x0400;
/// Bit de direção do jogo para o banco (`0x0800`).
pub const FLAG_GAME2DB: u16 = 0x0800;
/// Bit de direção do banco para o processo NP (`0x1000`).
pub const FLAG_DB2NP: u16 = 0x1000;
/// Bit de direção do processo NP para o banco (`0x2000`).
pub const FLAG_NP2DB: u16 = 0x2000;
/// Bit de mensagem nova (`0x4000`).
pub const FLAG_NEW: u16 = 0x4000;

/// Direção de tráfego declarada nos bits `FLAG_*` do `Type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Flow {
    /// Do jogo para o cliente.
    Game2Client,
    /// Do cliente para o jogo.
    Client2Game,
    /// Do banco para o jogo.
    Db2Game,
    /// Do jogo para o banco.
    Game2Db,
    /// Do banco para o processo NP.
    Db2Np,
    /// Do processo NP para o banco.
    Np2Db,
    /// Bit de mensagem nova, sem direção fixa.
    New,
}

/// Identificador de mensagem do protocolo (valor de fio já com os bits de direção).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Opcode {
"#;

const FIM_ENUM_IMPL: &str = r#"}

impl Opcode {
    /// Todas as constantes catalogadas, em ordem de valor de fio.
    pub const ALL: &'static [Opcode] = &[
"#;

pub(super) fn gerar_opcodes(opcodes: &[OpcodeEntrada]) -> String {
    let mut saida = String::new();
    writeln!(
        saida,
        "//! Catálogo de `Type` do protocolo CPSock — GERADO, não editar à mão."
    )
    .expect("String");
    writeln!(saida, "//!").expect("String");
    writeln!(
        saida,
        "//! Fonte canônica: {} constantes `_MSG_*`, tabelas congeladas; fonte histórica Basedef.h v7662.",
        opcodes.len()
    )
    .expect("String");
    writeln!(
        saida,
        "//! Gerado a partir de `entrada/7662/opcodes.tsv` pelo comando"
    )
    .expect("String");
    writeln!(
        saida,
        "//! `cargo run -p wyd-protocol --bin wyd-protocol-gerar`; a verificação de diff é"
    )
    .expect("String");
    writeln!(
        saida,
        "//! `cargo run -p wyd-protocol --bin wyd-protocol-gerar -- --verificar`."
    )
    .expect("String");
    writeln!(saida, "//!").expect("String");
    writeln!(
        saida,
        "//! O valor de fio inclui os bits de direção (`FLAG_*`); `Opcode::wire()` devolve o"
    )
    .expect("String");
    writeln!(saida, "//! valor exato que trafega no `HEADER.Type`.").expect("String");
    writeln!(saida).expect("String");
    saida.push_str(CABECALHO_OPCODES);

    for opcode in opcodes {
        writeln!(
            saida,
            "    /// Mensagem `{}` (valor de fio `{:#06x}`).",
            opcode.constante, opcode.wire
        )
        .expect("String");
        writeln!(saida, "    {},", opcode.variante).expect("String");
    }
    saida.push_str(FIM_ENUM_IMPL);
    for opcode in opcodes {
        writeln!(saida, "        Opcode::{},", opcode.variante).expect("String");
    }
    saida.push_str("    ];\n\n");
    saida.push_str("    /// Valor exato transmitido em `HEADER.Type`.\n");
    saida.push_str("    #[must_use]\n");
    saida.push_str("    pub const fn wire(self) -> u16 {\n");
    saida.push_str("        match self {\n");
    for opcode in opcodes {
        writeln!(
            saida,
            "            Opcode::{} => {:#06x},",
            opcode.variante, opcode.wire
        )
        .expect("String");
    }
    saida.push_str("        }\n    }\n\n");
    saida.push_str(
        "    /// Nome da constante original em `Basedef.h` (rastreabilidade com o legado).\n",
    );
    saida.push_str("    #[must_use]\n");
    saida.push_str("    pub const fn const_name(self) -> &'static str {\n");
    saida.push_str("        match self {\n");
    for opcode in opcodes {
        writeln!(
            saida,
            "            Opcode::{} => \"{}\",",
            opcode.variante, opcode.constante
        )
        .expect("String");
    }
    saida.push_str("        }\n    }\n\n");
    saida.push_str("    /// Direções declaradas na constante original.\n");
    saida.push_str("    #[must_use]\n");
    saida.push_str("    pub const fn flows(self) -> &'static [Flow] {\n");
    saida.push_str("        match self {\n");
    for opcode in opcodes {
        escrever_fluxos(&mut saida, opcode);
    }
    saida.push_str("        }\n    }\n\n");
    saida.push_str("    /// Resolve um valor de fio para a constante correspondente.\n");
    saida.push_str("    #[must_use]\n");
    saida.push_str("    pub ");
    saida.push_str("fn from_wire(value: u16) -> Option<Opcode> {\n");
    saida.push_str("        match value {\n");
    for opcode in opcodes {
        writeln!(
            saida,
            "            {:#06x} => Some(Opcode::{}),",
            opcode.wire, opcode.variante
        )
        .expect("String");
    }
    saida.push_str("            _ => None,\n        }\n    }\n}\n");
    saida
}

fn escrever_fluxos(saida: &mut String, opcode: &OpcodeEntrada) {
    for linha in &opcode.observacao {
        writeln!(saida, "            // {linha}").expect("String");
    }
    let lista = opcode
        .fluxos
        .iter()
        .map(|fluxo| format!("Flow::{fluxo}"))
        .collect::<Vec<_>>()
        .join(", ");
    let corpo = format!("&[{lista}]");
    let arm = format!("Opcode::{} => ", opcode.variante);
    if opcode.fluxos.is_empty() {
        writeln!(saida, "            {arm}&[],").expect("String");
    } else if lista.len() <= 60 {
        let linha = format!("            {arm}{corpo},");
        if linha.len() <= 100 {
            writeln!(saida, "{linha}").expect("String");
        } else {
            writeln!(saida, "            {arm}{{").expect("String");
            writeln!(saida, "                {corpo}").expect("String");
            writeln!(saida, "            }}").expect("String");
        }
    } else {
        writeln!(saida, "            {arm}&[").expect("String");
        for fluxo in &opcode.fluxos {
            writeln!(saida, "                Flow::{fluxo},").expect("String");
        }
        writeln!(saida, "            ],").expect("String");
    }
}

pub(super) fn gerar_palavras(palavras: &[u8]) -> String {
    let mut saida = String::new();
    writeln!(
        saida,
        "//! Tabela de ofuscação `pKeyWord[{}]` — GERADO, não editar à mão.",
        palavras.len()
    )
    .expect("String");
    writeln!(saida, "//!").expect("String");
    writeln!(
        saida,
        "//! Fonte canônica: tabela `pKeyWord[{}]` congelada; fonte histórica CPSock.cpp v7662.",
        palavras.len()
    )
    .expect("String");
    writeln!(
        saida,
        "//! Gerado a partir de `entrada/7662/palavras.txt` pelo comando"
    )
    .expect("String");
    writeln!(
        saida,
        "//! `cargo run -p wyd-protocol --bin wyd-protocol-gerar`; a verificação de diff é"
    )
    .expect("String");
    writeln!(
        saida,
        "//! `cargo run -p wyd-protocol --bin wyd-protocol-gerar -- --verificar`."
    )
    .expect("String");
    writeln!(
        saida,
        "//! Bytes pares = semente (`KeyWord`), ímpares = byte de transformação (`Trans`)."
    )
    .expect("String");
    writeln!(saida).expect("String");
    writeln!(
        saida,
        "/// Tabela `pKeyWord[{}]`: pares são semente e bytes ímpares são a transformação.",
        palavras.len()
    )
    .expect("String");
    writeln!(saida, "pub const KEY_TABLE: [u8; {}] = [", palavras.len()).expect("String");
    for bloco in palavras.chunks(16) {
        let linha = bloco
            .iter()
            .map(|byte| format!("0x{byte:02x},"))
            .collect::<Vec<_>>()
            .join(" ");
        writeln!(saida, "    {linha}").expect("String");
    }
    saida.push_str("];\n");
    saida
}
