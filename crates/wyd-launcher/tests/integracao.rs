//! Alvo `integracao` — módulos compostos, disco temporário, servidor local e processo real.
//!
//! `atualizacao` sobe um servidor HTTP em `127.0.0.1`; `assinador` roda o binário assinador
//! como processo; `patch` escreve em diretório temporário; `serverlist_integracao` compõe
//! construção e decodificação do formato; `processo` observa o recolhimento e os descritores do
//! cliente iniciado pelo `ProcessoLocal`.
//!
//! Os assuntos ficam em `tests/integracao/`.

#[path = "integracao/assinador.rs"]
mod assinador;

#[path = "integracao/atualizacao.rs"]
mod atualizacao;

#[path = "integracao/canais.rs"]
mod canais;

#[path = "integracao/patch.rs"]
mod patch;

#[path = "integracao/patch_duble.rs"]
mod patch_duble;

#[path = "integracao/processo.rs"]
mod processo;

#[path = "integracao/serverlist_integracao.rs"]
mod serverlist_integracao;
