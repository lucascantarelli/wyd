//! Verificação local de paridade com o `serverlist.bin` capturado (gitignored).
//! Rode com `cargo test --test paridade_local -- --ignored`.

use std::fs;
use wyd_launcher::serverlist::decode;

#[test]
#[ignore]
fn decodifica_bin_real() {
    let bytes = fs::read("../../wyd-client/files/client/serverlist.bin").unwrap();
    let grid = decode(&bytes).unwrap();
    let mut n = 0;
    for (g, chs) in grid.iter().enumerate() {
        for (c, addr) in chs.iter().enumerate() {
            if !addr.is_empty() {
                println!("grupo {} canal {} => {}", g, c, addr);
                n += 1;
            }
        }
    }
    assert!(n > 0, "nenhuma célula preenchida");
}
