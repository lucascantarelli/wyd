//! Integração HTTP: rota `/serv00.htm` consome `wyd_server::status`.

use wyd_server::health::avaliar;

#[test]
fn serv00_retorna_corpo_de_status() {
    let resposta = avaliar("GET /serv00.htm HTTP/1.1", true, &[3, 7, 12]);
    assert_eq!(resposta.status, 200);
    assert_eq!(resposta.corpo, "3\n7\n12\n");
}

#[test]
fn serv00_sem_virgula() {
    let resposta = avaliar("GET /serv00.htm HTTP/1.1", true, &[1, 2, 3]);
    assert!(!resposta.corpo.contains(','));
}

#[test]
fn serv00_vazio() {
    let resposta = avaliar("GET /serv00.htm HTTP/1.1", true, &[]);
    assert_eq!(resposta.status, 200);
    assert_eq!(resposta.corpo, "");
}
