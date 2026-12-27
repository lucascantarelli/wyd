//! `ficha.md` da sessão de captura (spec §6.3).

use std::path::Path;

use wyd_server::adaptador::captura::ecap::Resumo;

use crate::sessao::{campo, json_unesc};

/// O que o fecho mediu, para a `ficha.md` (spec §6.3).
pub(crate) struct Fechamento<'a> {
    pub(crate) resumo: &'a Resumo,
    pub(crate) sha_captura: &'a str,
    pub(crate) sha_depois: &'a str,
    pub(crate) tamanho_depois: u64,
    pub(crate) mudou: bool,
    pub(crate) restauracao: &'a str,
}

/// Escreve a `ficha.md` da sessão, fora do repositório (spec §6.3).
pub(crate) fn escrever_ficha(
    dir: &Path,
    pares: &[(String, String)],
    fechamento: &Fechamento<'_>,
) -> Result<(), String> {
    let resumo = fechamento.resumo;
    let v = |c: &str| campo(pares, c).map(|s| json_unesc(&s)).unwrap_or_default();
    let marcas = if resumo.marcas.is_empty() {
        "(nenhuma)".to_string()
    } else {
        resumo.marcas.join(", ")
    };
    // Linha por marca para o operador preencher o que a tela mostrava; a CLI não sabe o que
    // apareceu no cliente e não inventa.
    let tabela_marcas = if resumo.marcas.is_empty() {
        "| (nenhuma) |  |  |".to_string()
    } else {
        resumo
            .marcas
            .iter()
            .map(|m| format!("| `{m}` |  |  |"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let medido = if resumo.completo {
        "- `handshake_end` e byte nos dois sentidos registrados: a captura é completa; falta a segunda leitura.\n"
    } else {
        "- Sem `handshake_end` ou sem byte nos dois sentidos, a captura é registro e não prova do handshake.\n"
    };
    let texto = format!(
        "# Ficha de captura — sessão {sessao}\n\n\
         > Gerada pela CLI `wyd-captura`. O bruto fica fora do repositório (spec §4.4); nenhum\n\
         > conteúdo do cliente é copiado para o repositório.\n\n\
         | Campo | Valor |\n|---|---|\n\
         | Sessão | {sessao} |\n\
         | Início (UTC) | {inicio} |\n\
         | Cenário | {cenario} |\n\
         | Operador | {operador} |\n\
         | Peer | {peer} |\n\
         | Escuta | {listen} |\n\
         | Cliente | {cliente} |\n\
         | SHA-256 do cliente (antes) | {sha_antes} |\n\
         | SHA-256 do cliente (depois) | {sha_depois} |\n\
         | Tamanho do cliente (depois) | {tamanho_depois} |\n\
         | `client_changed` | {mudou} |\n\
         | Restauração automática | {restauracao} |\n\
         | Bruto | {capturado} |\n\
         | SHA-256 do bruto | {sha_captura} |\n\
         | Completa | {completo} |\n\
         | Motivo | {motivo} |\n\
         | Registros | {registros} |\n\
         | Bytes cliente→servidor | {c2s} |\n\
         | Bytes servidor→cliente | {s2c} |\n\
         | Marcas | {marcas} |\n\
         | Descarte do bruto | 30 dias após a segunda leitura (data: ________) |\n\
         | Frame anonimizado | ________ (o destino em `tests/golden/` é planejamento) |\n\n\
         ## Passos do operador (preencher)\n\n\
         | Marca | O que a tela mostrava | Texto literal (quando houver) |\n\
         |---|---|---|\n\
         {tabela_marcas}\n\n\
         ## O que não foi medido\n\n\
         {medido}\
         - A segunda leitura por QA designado não foi feita; quem capturou não assina a própria captura.\n\
         - O bruto contém bytes de fio e metadados; anonimização e golden são o passo seguinte.\n\n\
         ## Segunda leitura\n\n\
         | Campo | Valor |\n|---|---|\n\
         | Quem conferiu (QA) | ________ |\n\
         | Quando (UTC) | ________ |\n\
         | O que refez | ________ |\n\
         | ID do golden | ________ (só na aceitação) |\n",
        sha_captura = fechamento.sha_captura,
        sha_depois = fechamento.sha_depois,
        tamanho_depois = fechamento.tamanho_depois,
        mudou = fechamento.mudou,
        restauracao = fechamento.restauracao,
        sessao = v("session_id"),
        inicio = v("started_at_utc"),
        cenario = v("scenario"),
        operador = v("operator"),
        peer = v("peer"),
        listen = v("listen"),
        cliente = v("client"),
        sha_antes = v("client_sha256"),
        capturado = v("capture"),
        completo = resumo.completo,
        motivo = resumo.motivo,
        registros = resumo.registros,
        c2s = resumo.bytes_c2s,
        s2c = resumo.bytes_s2c,
        tabela_marcas = tabela_marcas,
        medido = medido,
    );
    std::fs::write(dir.join("ficha.md"), texto).map_err(|e| e.to_string())
}
