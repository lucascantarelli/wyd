//! Codificação persistente dos dois adicionais internos de um item.
//!
//! O schema atual guarda `game.character_item.flags` (i32) como metadado sem semântica.
//! Este módulo define a semântica única: os bits 0..7 e 8..15 levam o primeiro par
//! `(efeito, valor)` e os bits 16..23 e 24..31 levam o segundo. Cada efeito é um código
//! `EF_*` do cliente 7662; `[0, 0]` fica vazio. Os códigos abaixo foram lidos do
//! `ItemList.bin` local (`ItemList` → `item_catalog.effect_names`).

/// `EF_DAMAGE`: dano adicional.
pub const EF_DAMAGE: u8 = 2;
/// `EF_AC`: defesa adicional.
pub const EF_AC: u8 = 3;
/// `EF_HP`: HP adicional.
pub const EF_HP: u8 = 4;
/// `EF_ATTSPEED`: velocidade de ataque adicional.
pub const EF_ATTSPEED: u8 = 26;
/// `EF_CRITICAL`: crítico adicional.
pub const EF_CRITICAL: u8 = 42;
/// `EF_HPADD`: HP máximo adicional.
pub const EF_HPADD: u8 = 45;
/// `EF_MPADD`: MP máximo adicional.
pub const EF_MPADD: u8 = 46;
/// `EF_RESISTALL`: imunidade/resistência a todos os elementos.
pub const EF_RESISTALL: u8 = 54;
/// `EF_MAGIC`: ataque mágico adicional.
pub const EF_MAGIC: u8 = 60;

/// Par `(efeito, valor)` vazio.
pub const PAR_VAZIO: [u8; 2] = [0, 0];

/// Empacota dois adicionais em `flags` (i32) para persistência.
///
/// Cada par ocupa 16 bits como `efeito` no byte baixo e `valor` no byte alto. O
/// empacotamento preserva os 32 bits mesmo quando o valor do segundo par tem o bit 7
/// ligado (o `i32` resultante fica negativo); `desempacotar` lê os bits sem sinal.
#[must_use]
pub const fn empacotar(a: [u8; 2], b: [u8; 2]) -> i32 {
    let bits = (a[0] as u32) | ((a[1] as u32) << 8) | ((b[0] as u32) << 16) | ((b[1] as u32) << 24);
    bits as i32
}

/// Desempacota os dois adicionais persistidos em `flags`.
///
/// Um efeito sem valor (`0` ou valor `0`) volta como [`PAR_VAZIO`].
#[must_use]
pub const fn desempacotar(flags: i32) -> [[u8; 2]; 2] {
    let bits = flags as u32;
    let pares = [
        [(bits & 0xFF) as u8, ((bits >> 8) & 0xFF) as u8],
        [((bits >> 16) & 0xFF) as u8, ((bits >> 24) & 0xFF) as u8],
    ];
    [normalizar(pares[0]), normalizar(pares[1])]
}

const fn normalizar(par: [u8; 2]) -> [u8; 2] {
    if par[0] == 0 || par[1] == 0 {
        PAR_VAZIO
    } else {
        par
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn empacota_e_desempacota_dois_pares() {
        let flags = empacotar([EF_DAMAGE, 30], [EF_MAGIC, 10]);
        assert!(flags > 0);
        assert_eq!(desempacotar(flags), [[EF_DAMAGE, 30], [EF_MAGIC, 10]]);
        assert_eq!(desempacotar(0), [PAR_VAZIO, PAR_VAZIO]);
        assert_eq!(
            desempacotar(empacotar([EF_AC, 50], PAR_VAZIO)),
            [[EF_AC, 50], PAR_VAZIO]
        );
    }

    #[test]
    fn efeito_sem_valor_ou_valor_sem_efeito_fica_vazio() {
        assert_eq!(desempacotar(empacotar([EF_HP, 0], [0, 50])), [PAR_VAZIO; 2]);
    }

    #[test]
    fn valor_alto_preserva_os_bits_no_round_trip() {
        let flags = empacotar([EF_DAMAGE, 30], [EF_HPADD, 200]);
        assert!(flags < 0);
        assert_eq!(desempacotar(flags), [[EF_DAMAGE, 30], [EF_HPADD, 200]]);
    }
}
