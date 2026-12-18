//! Alvo `aplicacao` — composição das fórmulas em casos de uso (`S3`).
//!
//! Prova pelo crate público que a aplicação chama as fórmulas do domínio na ordem documentada:
//! ataque compõe acerto e dano, drop aplica o divisor efetivo do conteúdo, progressão aplica a
//! EXP e calcula o que falta, e as fachadas `economy`/`movement` expõem as fórmulas da `S3`.

#[path = "aplicacao/composicao.rs"]
mod composicao;
