//! Endpoint de status do canal (`serv00.htm`) e sonda UDP.
//!
//! O cliente 7662 faz `GET` da URL da célula 0 do `serverlist.bin` na porta 80 e
//! consome o corpo com `sscanf(corpo, "%d", …)` em 10 destinos inicializados em
//! `-1`: um número por linha = contagem de jogadores online daquele canal. A
//! vírgula **para** a leitura (ver `deprecated/docs/cliente/formatos.md` §4.1), por
//! isso o corpo é separado por `\n`, nunca por `,`. A sonda UDP de 4 bytes
//! (`01 02 03 04`) é ecoada na mesma porta do CPSock (TCP e UDP convivem).

/// Corpo do `serv00.htm`: um contador por canal, um por linha, sem vírgula.
///
/// `contagens[i]` é a quantidade de sessões online no canal `i`. O resultado tem
/// no máximo `1023` caracteres úteis (uma leitura de `0x400` B do cliente) e
/// termina com `\n` após o último número.
pub fn render_status_body(contagens: &[usize]) -> String {
    let mut corpo = String::new();
    for (i, n) in contagens.iter().enumerate() {
        if i > 0 {
            corpo.push('\n');
        }
        corpo.push_str(&n.to_string());
    }
    if !contagens.is_empty() {
        corpo.push('\n');
    }
    corpo
}

/// Contagem de sessões online por canal. Identidade nesta fatia: o servidor não
/// agrega presença entre canais (cada linha conta `character_session` filtrada
/// por grupo e canal). Mantida como função nomeada para que o contrato do
/// endpoint de status tenha um ponto de extensão único.
pub fn online_por_canal(contagens: &[usize]) -> Vec<usize> {
    contagens.to_vec()
}

/// Eco da sonda UDP: devolve os bytes recebidos sem alteração.
///
/// O cliente só considera o canal acessível quando o mesmo datagrama de 4 bytes
/// (`01 02 03 04`) volta. Porta TCP e UDP convivem no CPSock.
pub fn eco_udp(datagrama: &[u8]) -> Vec<u8> {
    datagrama.to_vec()
}

/// Constante da sonda UDP do cliente 7662.
pub const SONDA_UDP: [u8; 4] = [0x01, 0x02, 0x03, 0x04];

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn corpo_um_numero_por_linha() {
        let corpo = render_status_body(&[0, 0]);
        assert_eq!(corpo, "0\n0\n");
    }

    #[test]
    fn corpo_sem_virgula() {
        let corpo = render_status_body(&[3, 7, 12]);
        assert!(!corpo.contains(','));
        assert_eq!(corpo, "3\n7\n12\n");
    }

    #[test]
    fn corpo_vazio() {
        assert_eq!(render_status_body(&[]), "");
    }

    #[test]
    fn online_por_canal_nao_agrega() {
        assert_eq!(online_por_canal(&[5, 2]), vec![5, 2]);
    }

    #[test]
    fn eco_udp_devolve_mesmos_bytes() {
        assert_eq!(eco_udp(&SONDA_UDP), SONDA_UDP.to_vec());
        assert_eq!(eco_udp(&[0xaa, 0xbb]), vec![0xaa, 0xbb]);
    }

    #[test]
    fn corpo_cabe_em_uma_leitura() {
        // 10 canais com contadores de até 4 dígitos + 10 '\n' < 1024.
        let contagens = [9999usize; 10];
        let corpo = render_status_body(&contagens);
        assert!(corpo.len() < 1024, "corpo tem {} bytes", corpo.len());
    }
}
