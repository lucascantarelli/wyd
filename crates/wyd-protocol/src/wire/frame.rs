//! Compatibilidade: reexporta o enquadramento de [`crate::quadro`].

pub use crate::modelo::limites::INITCODE;
pub use crate::quadro::{
    inspect, inspect_exact, split_frame, split_frame_exact, validate_size, FrameError, ValidFrame,
};
