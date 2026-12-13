//! Despacho por rota: avaliadores em memória e caminho de banco.

use super::autenticacao::{autenticar, config_padrao, ConfigAuth};
use super::consulta;
use super::requisicao::{obter_corpo, obter_header, primeira_linha};
use super::resposta::{erro_json, resposta_health, Resposta};
use super::rotas::Rota;
use super::saude::resposta_saude;
use super::{canal, conta, conteudo, controle, economia, mercado, pessoa, portal};
use crate::infra::relogio::RelogioSistema;

use crate::adaptadores::saida::wyd_server::cliente_controle::ClienteControle;
use crate::aplicacao::porta::controle_remoto::ControleRemoto;
use crate::aplicacao::servico::idempotencia::RegistroIdempotencia;
use crate::bootstrap::banco::Banco;
use crate::dominio::idempotencia::chave::chave_valida;
use crate::dominio::idempotencia::{ContextoIdempotencia, Inicio};
use crate::dominio::moderacao::acao::CorpoModeracao;
use crate::dominio::moderacao::estado::RepositorioModeracao;
use crate::dominio::papel::Papel;
use crate::infra::log::Evento;

/// Estado opcional do avaliador em memória.
///
/// Cada rota fora das sondas só existe com o estado que ela consome: sem
/// `idempotencia` não há `GET /actions/{key}`, sem `moderacao` não há
/// `POST /accounts/{id}/moderation`. É o que separa a sonda de fumaça
/// ([`avaliar`]) do contrato completo.
pub struct EstadoMemoria<'a> {
    idempotencia: Option<&'a mut RegistroIdempotencia>,
    moderacao: Option<&'a mut RepositorioModeracao>,
}

impl<'a> EstadoMemoria<'a> {
    /// Só as sondas: nenhuma rota de ação em memória.
    pub fn sondas() -> Self {
        Self {
            idempotencia: None,
            moderacao: None,
        }
    }

    /// Consulta de ação por chave, sem moderação.
    pub fn com_idempotencia(registro: &'a mut RegistroIdempotencia) -> Self {
        Self {
            idempotencia: Some(registro),
            moderacao: None,
        }
    }

    /// Consulta de ação e `POST /accounts/{id}/moderation`.
    pub fn com_moderacao(
        idempotencia: &'a mut RegistroIdempotencia,
        moderacao: &'a mut RepositorioModeracao,
    ) -> Self {
        Self {
            idempotencia: Some(idempotencia),
            moderacao: Some(moderacao),
        }
    }

    fn completa(&self) -> bool {
        self.idempotencia.is_some() && self.moderacao.is_some()
    }

    fn par_moderacao(&mut self) -> Option<(&mut RegistroIdempotencia, &mut RepositorioModeracao)> {
        match (&mut self.idempotencia, &mut self.moderacao) {
            (Some(idempotencia), Some(moderacao)) => Some((*idempotencia, *moderacao)),
            _ => None,
        }
    }
}

/// Interpreta a requisição e devolve a resposta da sonda.
///
/// `/health` responde sempre 200; `/ready` responde 200 só quando `pronto`; as
/// demais rotas exigem autenticação de serviço (Admin) e `X-Trace-Id`.
pub fn avaliar(requisicao: &str, pronto: bool) -> Resposta {
    avaliar_com_estado(
        requisicao,
        pronto,
        &config_padrao(),
        EstadoMemoria::sondas(),
    )
}

/// O avaliador único do caminho em memória.
///
/// Mesma ordem do caminho de produção ([`avaliar_com_banco_e_controle`]):
/// sondas, rota (que decide o papel mínimo, `Moderator` só na moderação),
/// autenticação `401`/`403`/`400` e só então o efeito. `GET /actions/{key}`
/// devolve status e corpo gravados quando a chave foi concluída; sem o registro
/// (produção sem banco) a rota é `404`. Método fora das rotas de ação responde
/// `405` sem consumir token, como a sonda sempre respondeu.
pub fn avaliar_com_estado(
    requisicao: &str,
    pronto: bool,
    config: &ConfigAuth,
    mut estado: EstadoMemoria<'_>,
) -> Resposta {
    let (metodo, caminho) = primeira_linha(requisicao);
    if let Some(resposta) = resposta_saude(metodo, caminho, pronto) {
        return resposta;
    }

    let rota = Rota::reconhecer(metodo, caminho);
    let rota_moderacao = estado.completa() && matches!(rota, Some(Rota::Moderacao(_)));
    let rota_consulta = matches!(rota, Some(Rota::Consulta(_)));
    if !rota_moderacao && !rota_consulta && metodo != "GET" {
        return Resposta::nova(405, "{\"erro\":\"metodo\"}");
    }

    let minimo = if rota_moderacao {
        Papel::Moderator
    } else {
        Papel::Admin
    };
    let trace = match autenticar(config, requisicao, minimo) {
        Ok(trace) => trace,
        Err(resposta) => return resposta,
    };

    match (rota, rota_moderacao) {
        (Some(Rota::Consulta(chave)), _) => {
            consulta::consultar_memoria(&chave, estado.idempotencia.as_deref())
                .unwrap_or_else(|| Resposta::nova(404, "{\"erro\":\"rota\"}"))
        }
        (Some(Rota::Moderacao(conta)), true) => {
            let Some((idempotencia, moderacao)) = estado.par_moderacao() else {
                return Resposta::nova(404, "{\"erro\":\"rota\"}");
            };
            tratar_moderacao(
                requisicao,
                conta,
                &trace,
                idempotencia,
                moderacao,
                &RelogioSistema::novo(),
            )
        }
        _ => Resposta::nova(404, "{\"erro\":\"rota\"}"),
    }
}

/// Atende a requisição usando o pool e as transações de [`Banco`].
///
/// `GET /health` não toca no banco; `GET /ready` faz um `SELECT` real. As rotas
/// de ação usam autenticação de serviço (Admin para consulta, Moderator para
/// moderação) e exigem `X-Trace-Id`.
pub async fn avaliar_com_banco(requisicao: &str, banco: &Banco, config: &ConfigAuth) -> Resposta {
    let controle = ClienteControle::indisponivel();
    avaliar_com_banco_e_controle(requisicao, banco, config, &controle).await
}

/// Atende a requisição usando o pool e um cliente de controle explícito.
///
/// É a forma de produção e a usada pelos testes de kick/broadcast; o dublê
/// implementa [`ControleRemoto`] e nenhum teste precisa de um processo real do
/// `wyd-server`.
pub async fn avaliar_com_banco_e_controle(
    requisicao: &str,
    banco: &Banco,
    config: &ConfigAuth,
    canal: &dyn ControleRemoto,
) -> Resposta {
    let (metodo, caminho) = primeira_linha(requisicao);
    if metodo == "GET" && caminho == "/health" {
        return resposta_health();
    }
    if metodo == "GET" && caminho == "/ready" {
        return if banco.pronto().await {
            Resposta::nova(200, "{\"pronto\":true}")
        } else {
            Resposta::nova(503, "{\"erro\":\"ADM_DB_UNAVAILABLE\"}")
        };
    }

    let rota = Rota::reconhecer(metodo, caminho);
    let trace = obter_header(requisicao, "x-trace-id")
        .map(|trace| trace.trim().to_string())
        .unwrap_or_default();
    let resposta = despachar_rota(requisicao, caminho, banco, config, canal, rota.clone()).await;
    if let Some(rota) = rota {
        Evento::da_resposta(&trace, rota.acao(), rota.modelo(), &resposta).emitir();
    }
    resposta
}

async fn despachar_rota(
    requisicao: &str,
    caminho: &str,
    banco: &Banco,
    config: &ConfigAuth,
    canal: &dyn ControleRemoto,
    rota: Option<Rota>,
) -> Resposta {
    let minimo = rota.as_ref().map(Rota::papel).unwrap_or(Papel::Admin);
    let trace = match autenticar(config, requisicao, minimo) {
        Ok(trace) => trace,
        Err(resposta) => return resposta,
    };
    let Some(rota) = rota else {
        return if requisicao.starts_with("GET ") {
            Resposta::nova(404, "{\"erro\":\"rota\"}")
        } else {
            Resposta::nova(405, "{\"erro\":\"metodo\"}")
        };
    };
    match rota {
        Rota::Conta => conta::tratar_conta(requisicao, &trace, banco).await,
        Rota::Consulta(chave) => consulta::consultar_banco(&chave, banco).await,
        Rota::Kick(sessao) => controle::tratar_kick(requisicao, sessao, &trace, banco, canal).await,
        Rota::Broadcast => controle::tratar_broadcast(requisicao, &trace, banco, canal).await,
        Rota::Canal(coordenada) => canal::tratar_canal(requisicao, coordenada, &trace, banco).await,
        Rota::Imposto(code) => economia::tratar_imposto(requisicao, code, &trace, banco).await,
        Rota::Preco { item, npc } => {
            economia::tratar_preco(requisicao, item, npc, &trace, banco).await
        }
        Rota::Custodia(personagem) => {
            mercado::tratar_custodia(requisicao, personagem, &trace, banco).await
        }
        Rota::Entrega(custodia) => {
            mercado::tratar_escrow(
                requisicao,
                custodia,
                mercado::RotaEscrow::Entregar,
                &trace,
                banco,
            )
            .await
        }
        Rota::Devolucao(custodia) => {
            mercado::tratar_escrow(
                requisicao,
                custodia,
                mercado::RotaEscrow::Devolver,
                &trace,
                banco,
            )
            .await
        }
        Rota::Cancelamento(custodia) => {
            mercado::tratar_escrow(
                requisicao,
                custodia,
                mercado::RotaEscrow::Cancelar,
                &trace,
                banco,
            )
            .await
        }
        Rota::Moderacao(conta) => tratar_moderacao_banco(requisicao, conta, &trace, banco).await,
        Rota::Carteira(conta) => tratar_carteira_banco(requisicao, conta, &trace, banco).await,
        Rota::Conteudo(recurso) => conteudo::tratar(&recurso, caminho, &trace, banco).await,
        Rota::SessaoCriar => pessoa::tratar_criar(requisicao, &trace, banco).await,
        Rota::SessaoLer(hash) => pessoa::tratar_ler(&hash, &trace, banco).await,
        Rota::SessaoRevogar(hash) => pessoa::tratar_revogar(&hash, &trace, banco).await,
        Rota::SessoesListar(conta) => pessoa::tratar_listar(conta, &trace, banco).await,
        Rota::SessoesRevogarTodas(conta) => {
            pessoa::tratar_revogar_todas(conta, &trace, banco).await
        }
        Rota::SessaoRevogarDaPessoa { conta, sessao } => {
            pessoa::tratar_revogar_da_pessoa(conta, sessao, &trace, banco).await
        }
        Rota::Portal(recurso) => portal::tratar(&recurso, requisicao, caminho, &trace, banco).await,
    }
}

/// Lê `X-Staff-Person-Id` e `Idempotency-Key`, no envelope do C4.
pub(super) fn staff_e_chave(requisicao: &str, trace: &str) -> Result<(i64, String), Resposta> {
    let staff = obter_header(requisicao, "x-staff-person-id")
        .and_then(|v| v.trim().parse::<i64>().ok())
        .filter(|staff| *staff > 0)
        .ok_or_else(|| erro_json(400, "ADM_INVALID_HEADER", trace))?;
    let chave = match obter_header(requisicao, "idempotency-key") {
        None => return Err(erro_json(428, "ADM_IDEMPOTENCY_REQUIRED", trace)),
        Some(chave) if !chave_valida(chave.trim()) => {
            return Err(erro_json(400, "ADM_INVALID_HEADER", trace))
        }
        Some(chave) => chave.trim().to_string(),
    };
    Ok((staff, chave))
}

pub(crate) mod carteira;
pub(crate) mod moderacao;
mod testes;

use carteira::tratar_carteira_banco;
use moderacao::{tratar_moderacao, tratar_moderacao_banco};
