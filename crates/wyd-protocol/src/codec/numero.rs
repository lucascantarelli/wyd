//! Primitivas numéricas little-endian do fio.
//!
//! `WireField` lê e escreve campos escalares e arrays de tamanho fixo sem
//! assumir alinhamento nem `repr(C)`. O contrato de payload valida o tamanho
//! e os offsets antes de qualquer leitura.

/// Leitura/escrita little-endian de um campo do pacote.
///
/// `read` só é chamado depois de `check_len` confirmar o tamanho do pacote, e
/// todo offset é menor que o tamanho declarado — logo não há acesso fora do buffer.
pub trait WireField: Sized {
    /// Tamanho do campo em bytes.
    const LEN: usize;
    /// Lê o campo em `off`.
    fn read(buf: &[u8], off: usize) -> Self;
    /// Escreve o campo em `off`.
    fn write(self, buf: &mut [u8], off: usize);
}

macro_rules! wire_scalar {
    ($ty:ty, $len:expr) => {
        impl WireField for $ty {
            const LEN: usize = $len;

            fn read(buf: &[u8], off: usize) -> Self {
                let mut raw = [0u8; $len];
                raw.copy_from_slice(&buf[off..off + $len]);
                <$ty>::from_le_bytes(raw)
            }

            fn write(self, buf: &mut [u8], off: usize) {
                buf[off..off + $len].copy_from_slice(&self.to_le_bytes());
            }
        }
    };
}

wire_scalar!(u8, 1);
wire_scalar!(i16, 2);
wire_scalar!(u16, 2);
wire_scalar!(i32, 4);
wire_scalar!(u32, 4);
wire_scalar!(i64, 8);

impl<const N: usize> WireField for [u8; N] {
    const LEN: usize = N;

    fn read(buf: &[u8], off: usize) -> Self {
        let mut raw = [0u8; N];
        raw.copy_from_slice(&buf[off..off + N]);
        raw
    }

    fn write(self, buf: &mut [u8], off: usize) {
        buf[off..off + N].copy_from_slice(&self);
    }
}

impl<const N: usize> WireField for [u16; N] {
    const LEN: usize = N * 2;

    fn read(buf: &[u8], off: usize) -> Self {
        let mut raw = [0u16; N];
        for (index, slot) in raw.iter_mut().enumerate() {
            *slot = u16::read(buf, off + index * 2);
        }
        raw
    }

    fn write(self, buf: &mut [u8], off: usize) {
        for (index, value) in self.iter().enumerate() {
            u16::write(*value, buf, off + index * 2);
        }
    }
}

impl<const N: usize> WireField for [i16; N] {
    const LEN: usize = N * 2;

    fn read(buf: &[u8], off: usize) -> Self {
        let mut raw = [0i16; N];
        for (index, slot) in raw.iter_mut().enumerate() {
            *slot = i16::read(buf, off + index * 2);
        }
        raw
    }

    fn write(self, buf: &mut [u8], off: usize) {
        for (index, value) in self.iter().enumerate() {
            i16::write(*value, buf, off + index * 2);
        }
    }
}

impl<const N: usize> WireField for [i32; N] {
    const LEN: usize = N * 4;

    fn read(buf: &[u8], off: usize) -> Self {
        let mut raw = [0i32; N];
        for (index, slot) in raw.iter_mut().enumerate() {
            *slot = i32::read(buf, off + index * 4);
        }
        raw
    }

    fn write(self, buf: &mut [u8], off: usize) {
        for (index, value) in self.iter().enumerate() {
            i32::write(*value, buf, off + index * 4);
        }
    }
}
