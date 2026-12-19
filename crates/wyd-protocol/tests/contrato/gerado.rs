//! Integridade das tabelas geradas: bytes congelados, pasta isolada e diff do gerador (`P4`).
//!
//! O teste fixa o digest FNV-1a dos bytes das duas tabelas e a lista de arquivos de
//! `src/gerado/`. Qualquer mudança de bytes exige atualização declarada deste arquivo e do plano. O
//! comando `wyd-protocol-gerar --verificar` prova que a entrada versionada em
//! `entrada/7662/` reproduz as tabelas sem diff; o caso negativo prova que o comando
//! reprova uma tabela divergente.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use wyd_protocol::gerado::{opcodes, palavras};

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
const BINARIO_DO_GERADOR: &str = env!("CARGO_BIN_EXE_wyd-protocol-gerar");

fn fnv1a_bytes(bytes: impl IntoIterator<Item = u8>) -> u64 {
    bytes.into_iter().fold(FNV_OFFSET, |digest, byte| {
        (digest ^ u64::from(byte)).wrapping_mul(FNV_PRIME)
    })
}

fn raiz_do_crate() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn tabelas_geradas_tem_bytes_congelados() {
    let base = raiz_do_crate();
    for (arquivo, esperado) in [
        ("src/gerado/opcodes.rs", 0x115f_eff6_b9da_5662),
        ("src/gerado/palavras.rs", 0x23b2_6761_31b6_c743),
    ] {
        let bytes = fs::read(base.join(arquivo)).expect("lê tabela gerada");
        assert_eq!(
            fnv1a_bytes(bytes),
            esperado,
            "digest FNV-1a divergente em {arquivo}; mudança de bytes exige atualização declarada do teste e do plano"
        );
    }

    let wires: Vec<u16> = opcodes::Opcode::ALL.iter().map(|op| op.wire()).collect();
    assert_eq!(wires.len(), 198);
    assert!(
        wires.windows(2).all(|par| par[0] < par[1]),
        "Opcode::ALL deve ficar em ordem de fio, sem duplicatas"
    );
    assert_eq!(palavras::KEY_TABLE.len(), 512);
    assert_eq!(&palavras::KEY_TABLE[..2], &[0x84, 0x87]);
    assert_eq!(palavras::KEY_TABLE[511], 0x19);
}

#[test]
fn gerado_fica_isolado_e_documenta_origem() {
    let base = raiz_do_crate();
    let dir = base.join("src/gerado");

    let mut arquivos: Vec<String> = fs::read_dir(&dir)
        .expect("src/gerado existe")
        .map(|entrada| {
            entrada
                .expect("entrada legível")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    arquivos.sort();
    assert_eq!(arquivos, ["mod.rs", "opcodes.rs", "palavras.rs"]);

    assert!(!base.join("src/wire/generated").exists());
    assert!(!base.join("src/codec/generated").exists());

    let mod_rs = fs::read_to_string(dir.join("mod.rs")).expect("mod.rs legível");
    assert!(mod_rs.contains("wyd-protocol-gerar"));
    assert!(mod_rs.contains("entrada/7662"));
    assert!(mod_rs.contains("7662"));
    assert!(mod_rs.contains("--verificar"));
    assert!(mod_rs.contains("cargo test -p wyd-protocol --all-targets"));

    let opcodes_rs = fs::read_to_string(dir.join("opcodes.rs")).expect("opcodes.rs legível");
    assert!(opcodes_rs.contains("GERADO"));
    assert!(opcodes_rs.contains("Basedef.h v7662"));
    assert!(opcodes_rs.contains("entrada/7662/opcodes.tsv"));

    let palavras_rs = fs::read_to_string(dir.join("palavras.rs")).expect("palavras.rs legível");
    assert!(palavras_rs.contains("GERADO"));
    assert!(palavras_rs.contains("CPSock.cpp v7662"));
    assert!(palavras_rs.contains("entrada/7662/palavras.txt"));
}

#[test]
fn gerador_versionado_reproduz_as_tabelas_sem_diff() {
    let base = raiz_do_crate();
    let opcodes_tsv =
        fs::read_to_string(base.join("entrada/7662/opcodes.tsv")).expect("entrada de opcodes");
    let palavras_txt =
        fs::read_to_string(base.join("entrada/7662/palavras.txt")).expect("entrada de palavras");
    assert!(opcodes_tsv.contains("# versao 7662"));
    assert!(palavras_txt.contains("# versao 7662"));

    let saida = Command::new(BINARIO_DO_GERADOR)
        .arg("--verificar")
        .output()
        .expect("executa o comando gerador");
    assert!(
        saida.status.success(),
        "o gerador versionado tem diff:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&saida.stdout),
        String::from_utf8_lossy(&saida.stderr)
    );
    assert!(
        String::from_utf8_lossy(&saida.stdout).contains("sem diff"),
        "stdout do gerador: {}",
        String::from_utf8_lossy(&saida.stdout)
    );
}

#[test]
fn gerador_de_diff_reprova_tabela_divergente() {
    let origem = raiz_do_crate();
    let temp = std::env::temp_dir().join(format!("wyd-protocol-gerar-diff-{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp);
    fs::create_dir_all(temp.join("entrada/7662")).expect("cria entrada temporária");
    fs::create_dir_all(temp.join("src/gerado")).expect("cria saída temporária");
    for relativo in [
        "entrada/7662/opcodes.tsv",
        "entrada/7662/palavras.txt",
        "src/gerado/opcodes.rs",
        "src/gerado/palavras.rs",
    ] {
        fs::copy(origem.join(relativo), temp.join(relativo)).expect("copia arquivo para temp");
    }
    let caminho = temp.join("src/gerado/opcodes.rs");
    let original = fs::read_to_string(&caminho).expect("lê opcodes temporário");
    let divergente = original.replacen(
        "Opcode::MessagePanel => 0x0101,",
        "Opcode::MessagePanel => 0x0102,",
        1,
    );
    assert_ne!(original, divergente, "a troca precisa mudar a tabela");
    fs::write(&caminho, divergente).expect("grava tabela divergente");

    let saida = Command::new(BINARIO_DO_GERADOR)
        .args(["--verificar", "--raiz"])
        .arg(&temp)
        .output()
        .expect("executa o comando gerador");
    let stderr = String::from_utf8_lossy(&saida.stderr).into_owned();
    let _ = fs::remove_dir_all(&temp);

    assert!(
        !saida.status.success(),
        "o diff divergente precisa reprovar; stdout: {}",
        String::from_utf8_lossy(&saida.stdout)
    );
    assert!(stderr.contains("opcodes.rs"), "stderr: {stderr}");
    assert!(stderr.contains("linha"), "stderr: {stderr}");
    assert!(
        stderr.contains("-             Opcode::MessagePanel => 0x0101,"),
        "stderr: {stderr}"
    );
    assert!(
        stderr.contains("+             Opcode::MessagePanel => 0x0102,"),
        "stderr: {stderr}"
    );
}

fn escrever_entrada(temp: &Path, opcodes: &str, palavras: &str) {
    fs::create_dir_all(temp.join("entrada/7662")).expect("cria entrada temporária");
    fs::write(temp.join("entrada/7662/opcodes.tsv"), opcodes).expect("grava opcodes");
    fs::write(temp.join("entrada/7662/palavras.txt"), palavras).expect("grava palavras");
}

#[test]
fn gerador_aceita_colunas_opcionais_e_reprova_uso_e_entrada_invalidos() {
    for (argumentos, trecho) in [
        (
            vec!["--desconhecido"],
            "argumento desconhecido `--desconhecido`",
        ),
        (vec!["--raiz"], "`--raiz` exige um diretório"),
    ] {
        let saida = Command::new(BINARIO_DO_GERADOR)
            .args(&argumentos)
            .output()
            .expect("executa o comando gerador");
        let stderr = String::from_utf8_lossy(&saida.stderr);
        assert_eq!(saida.status.code(), Some(2), "stderr: {stderr}");
        assert!(stderr.contains("uso:"), "stderr: {stderr}");
        assert!(stderr.contains(trecho), "stderr: {stderr}");
    }

    let temp = std::env::temp_dir().join(format!(
        "wyd-protocol-gerar-invalida-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&temp);
    let opcodes_ok = "# versao 7662\n_MSG_OK\tOk\t0x0101\tGame2Client\t\n";
    let palavras_ok = "# versao 7662\n84 87\n";
    let casos = [
        (
            "# versao 7661\n_MSG_OK\tOk\t0x0101\tGame2Client\t\n",
            palavras_ok,
            "versão `7661` não suportada",
        ),
        ("sem cabecalho\n", palavras_ok, "falta o cabeçalho"),
        (
            "# versao 7662\n_MSG_OK\tOk\n",
            palavras_ok,
            "esperado de 3 a 5 colunas",
        ),
        (
            "# versao 7662\nMSG_OK\tOk\t0x0101\tGame2Client\t\n",
            palavras_ok,
            "não começa com `_MSG_`",
        ),
        (
            "# versao 7662\n_MSG_OK\t1Ok\t0x0101\tGame2Client\t\n",
            palavras_ok,
            "variante inválida",
        ),
        (
            "# versao 7662\n_MSG_A\tA\t0x0101\tGame2Client\t\n_MSG_B\tA\t0x0102\tGame2Client\t\n",
            palavras_ok,
            "variante duplicada",
        ),
        (
            "# versao 7662\n_MSG_OK\tOk\t0101\tGame2Client\t\n",
            palavras_ok,
            "deve começar com `0x`",
        ),
        (
            "# versao 7662\n_MSG_OK\tOk\t0xZZZZ\tGame2Client\t\n",
            palavras_ok,
            "não é hexadecimal",
        ),
        (
            "# versao 7662\n_MSG_OK\tOk\t0x101\tGame2Client\t\n",
            palavras_ok,
            "deve ter 4 dígitos hexadecimais",
        ),
        (
            "# versao 7662\n_MSG_A\tA\t0x0101\tGame2Client\t\n_MSG_B\tB\t0x0101\tGame2Client\t\n",
            palavras_ok,
            "valor de fio duplicado",
        ),
        (
            "# versao 7662\n_MSG_OK\tOk\t0x0101\tOutro\t\n",
            palavras_ok,
            "fluxo desconhecido",
        ),
        (
            "# versao 7662\n_MSG_OK\tOk\t0x0101\tGame2Client,Game2Client\t\n",
            palavras_ok,
            "fluxo duplicado",
        ),
        ("# versao 7662\n", palavras_ok, "nenhum opcode na entrada"),
        (
            opcodes_ok,
            "# versao 7661\n84 87\n",
            "versão `7661` não suportada",
        ),
        (opcodes_ok, "# versao 7662\nzz\n", "byte inválido"),
        (opcodes_ok, "# versao 7662\n", "nenhum byte na entrada"),
    ];
    for (opcodes, palavras, trecho) in casos {
        escrever_entrada(&temp, opcodes, palavras);
        let saida = Command::new(BINARIO_DO_GERADOR)
            .args(["--raiz"])
            .arg(&temp)
            .output()
            .expect("executa o comando gerador");
        let stderr = String::from_utf8_lossy(&saida.stderr);
        assert_eq!(saida.status.code(), Some(2), "{trecho}: {stderr}");
        assert!(stderr.contains("erro:"), "{trecho}: {stderr}");
        assert!(stderr.contains(trecho), "{trecho}: {stderr}");
    }

    escrever_entrada(&temp, opcodes_ok, palavras_ok);
    let saida = Command::new(BINARIO_DO_GERADOR)
        .args(["--verificar", "--raiz"])
        .arg(&temp)
        .output()
        .expect("executa o comando gerador");
    let stderr = String::from_utf8_lossy(&saida.stderr);
    assert_eq!(saida.status.code(), Some(1), "stderr: {stderr}");
    assert!(stderr.contains("não lê o arquivo"), "stderr: {stderr}");

    let opcodes_opcionais = "# versao 7662\n\
        _MSG_SEM_FLUXO\tSemFluxo\t0x0101\n\
        _MSG_SO_DIRECAO\tSoDirecao\t0x0102\tGame2Client\n\
        _MSG_COM_NOTA\tComNota\t0x0103\tGame2Client,Client2Game\tnota\n";
    escrever_entrada(&temp, opcodes_opcionais, palavras_ok);
    let saida = Command::new(BINARIO_DO_GERADOR)
        .args(["--raiz"])
        .arg(&temp)
        .output()
        .expect("executa o comando gerador");
    assert!(
        saida.status.success(),
        "colunas opcionais precisam gerar: {}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let gerado = fs::read_to_string(temp.join("src/gerado/opcodes.rs")).expect("lê opcodes gerado");
    assert!(gerado.contains("Opcode::SemFluxo => &[],"), "{gerado}");
    assert!(
        gerado.contains("Opcode::SoDirecao => &[Flow::Game2Client],"),
        "{gerado}"
    );
    assert!(
        gerado.contains("Opcode::ComNota => &[Flow::Game2Client, Flow::Client2Game],"),
        "{gerado}"
    );
    assert!(gerado.contains("// nota"), "{gerado}");

    let saida = Command::new(BINARIO_DO_GERADOR)
        .args(["--verificar", "--raiz"])
        .arg(&temp)
        .output()
        .expect("executa o comando gerador");
    let _ = fs::remove_dir_all(&temp);
    assert!(
        saida.status.success(),
        "gerador deve verificar sem diff: {}",
        String::from_utf8_lossy(&saida.stderr)
    );
}
