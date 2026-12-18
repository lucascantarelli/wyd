//! Propriedade e fuzz determinísticos de tamanho (`P5`): sem dependência externa.
//!
//! Qualquer `Size` válido sobrevive ao pipeline de ofuscação e enquadramento; qualquer
//! `Size` inválido retorna erro tipado; bytes aleatórios não causam panic.

use wyd_protocol::{
    decode_in_place, encode_in_place, inspect, inspect_exact, split_frame, split_frame_exact,
    validate_size, verify_checksum, Action, ChecksumPolicy, FrameBuffer, FrameError, Header,
    Opcode, ProtocolError, TransformError, WirePayload, HEADER_SIZE,
};

/// Xorshift64 determinístico: a mesma seed gera os mesmos casos em toda execução.
struct Sorteio(u64);

impl Sorteio {
    fn proximo(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn byte(&mut self) -> u8 {
        self.proximo() as u8
    }

    fn entre(&mut self, min: usize, max: usize) -> usize {
        min + (self.proximo() as usize % (max - min + 1))
    }
}

fn cabecalho(size: u16, id: u16, client_tick: u32) -> Header {
    Header {
        size,
        key_word: 0,
        checksum: 0,
        message_type: Opcode::Action.wire(),
        id,
        client_tick,
    }
}

#[test]
fn qualquer_tamanho_valido_trafega_ida_e_volta_sem_panico() {
    let mut rng = Sorteio(0x9E37_79B9_7F4A_7C15);
    let mut tamanhos = vec![12usize, 13, 14, 15, 16, 255, 256, 257, 8191, 8192];
    for _ in 0..128 {
        tamanhos.push(HEADER_SIZE + rng.entre(0, 8192 - HEADER_SIZE));
    }

    for size in tamanhos {
        let key_word = rng.byte();
        let id = rng.proximo() as u16;
        let client_tick = rng.proximo() as u32;

        let mut clear = vec![0u8; size];
        cabecalho(size as u16, id, client_tick)
            .encode(&mut clear)
            .expect("cabeçalho cabe no tamanho declarado");
        for byte in &mut clear[HEADER_SIZE..] {
            *byte = rng.byte();
        }
        let plain = clear.clone();

        let (_, declarado) = split_frame(&plain).expect("Size válido");
        assert_eq!(declarado, size);

        let checksum = encode_in_place(&mut clear, key_word).expect("ofuscação de frame válido");
        assert_eq!(clear[2], key_word);
        assert_eq!(clear[3], checksum);

        let (_, declarado_no_fio) = split_frame(&clear).expect("Size e KeyWord ficam em claro");
        assert_eq!(declarado_no_fio, size);

        let computed = decode_in_place(&mut clear).expect("desofuscação de frame válido");
        assert_eq!(computed, checksum);
        verify_checksum(computed, clear[3], ChecksumPolicy::Strict)
            .expect("checksum calculado confere com o declarado");

        let (header, len) = split_frame_exact(&clear).expect("frame exato após desofuscação");
        assert_eq!(len, size);
        assert_eq!(usize::from(header.size), size);
        assert_eq!(header.key_word, key_word);
        assert_eq!(header.message_type, Opcode::Action.wire());
        assert_eq!(header.id, id);
        assert_eq!(header.client_tick, client_tick);
        assert_eq!(&clear[..2], &plain[..2], "Size fica em claro");
        assert_eq!(
            &clear[4..],
            &plain[4..],
            "cabeçalho e corpo voltam idênticos"
        );
        assert_eq!(
            inspect_exact(&clear).expect("opcode conhecido").opcode,
            Opcode::Action
        );
    }
}

#[test]
fn qualquer_tamanho_invalido_retorna_erro_tipado_sem_panico() {
    let mut rng = Sorteio(0xD1B5_4A32_D192_ED03);
    let mut invalidos = vec![0u16, 1, 11, 8193, u16::MAX];
    while invalidos.len() < 128 {
        let size = rng.proximo() as u16;
        if validate_size(size).is_err() {
            invalidos.push(size);
        }
    }

    for size in invalidos {
        let esperado = FrameError::SizeOutOfRange {
            size: usize::from(size),
        };
        assert_eq!(validate_size(size), Err(esperado));

        let mut buf = [0u8; HEADER_SIZE];
        cabecalho(size, 1, 7)
            .encode(&mut buf)
            .expect("cabeçalho cabe em 12 bytes");
        assert_eq!(split_frame(&buf), Err(esperado));
        assert_eq!(split_frame_exact(&buf), Err(esperado));
        assert_eq!(inspect(&buf), Err(ProtocolError::Frame(esperado)));
        assert_eq!(
            decode_in_place(&mut buf),
            Err(TransformError::InvalidSize { size })
        );

        let mut buf = [0u8; HEADER_SIZE];
        cabecalho(size, 1, 7)
            .encode(&mut buf)
            .expect("cabeçalho cabe em 12 bytes");
        assert_eq!(
            encode_in_place(&mut buf, 3),
            Err(TransformError::InvalidSize { size })
        );
    }
}

#[test]
fn bytes_aleatorios_nao_panica_em_decode_nem_enquadramento() {
    let mut rng = Sorteio(0xA076_1D64_78BD_642F);
    for _ in 0..256 {
        let len = rng.entre(0, 256);
        let bytes: Vec<u8> = (0..len).map(|_| rng.byte()).collect();
        let _ = Header::decode(&bytes);
        let _ = split_frame(&bytes);
        let _ = split_frame_exact(&bytes);
        let _ = inspect(&bytes);
        let _ = Action::decode(&bytes);
        let mut copy = bytes.clone();
        let _ = decode_in_place(&mut copy);
        let mut buffer = FrameBuffer::new();
        buffer.extend(&bytes);
        let _ = buffer.next_frame();
    }
}
