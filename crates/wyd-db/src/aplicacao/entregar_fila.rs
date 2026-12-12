//! Orquestração do dreno da fila de entregas.
//!
//! Encapsula a chamada a `crate::porta::entrega::drenar` com a política de lote e
//! o tratamento do relatório resultante. A política de shutdown mora no chamador
//! (`wyd-server`); aqui fica apenas a fachada do agregado de entrega.
