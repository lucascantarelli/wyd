//! Vetores SHA-256 do verificador de integridade.

use wyd_launcher::sha256_hex;

#[test]
fn sha256_fixa_os_vetores_vazios_e_abc() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
