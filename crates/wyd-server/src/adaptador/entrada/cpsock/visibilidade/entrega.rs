//! Montagem e despacho dos quadros de visibilidade para as filas dos observadores.
//!
//! O lock global só monta/enfileira os quadros; os avisos de log ficam guardados em [`Aviso`]
//! e são emitidos fora do lock por [`emitir`]. A falha de `CreateMob` é registrada uma vez por
//! lote em [`FalhasDeCreateMob`], compartilhada entre seleção, passo e teleporte.

use wyd_core::modelo::id::SessionId;
use wyd_core::modelo::personagem::PersonagemResumo;
use wyd_core::modelo::posicao::Ponto;
use wyd_protocol::payload::{Action, CreateMob, RemoveMob};

use super::super::resposta;
use super::super::selecao::{client_id, i16_coordenada};
use super::super::servidor::log;
use super::fila::{FilaDeSaida, Quadro};
use crate::dominio::visibilidade::DeltaDeVisibilidade;

pub(super) struct Aviso {
    nivel: &'static str,
    campos: String,
}

impl Aviso {
    pub(super) fn info(campos: String) -> Self {
        Self {
            nivel: "info",
            campos,
        }
    }
}

pub(super) fn aviso_de_falha(erro: &super::super::Erro) -> Aviso {
    Aviso {
        nivel: "warn",
        campos: format!("result=visibilidade_construcao_falhou erro={erro}"),
    }
}

pub(super) fn mob_normal(
    personagem: &PersonagemResumo,
    sessao: SessionId,
    posicao: Ponto,
) -> Result<CreateMob, super::super::Erro> {
    let mut resumo = personagem.clone();
    resumo.pos_x = i16_coordenada(posicao.x);
    resumo.pos_y = i16_coordenada(posicao.y);
    resposta::create_mob(&resumo, client_id(sessao)).map(|mut mob| {
        mob.create_type = CreateMob::CREATE_NORMAL;
        mob
    })
}

pub(super) fn emitir(avisos: Vec<Aviso>) {
    for aviso in avisos {
        log(aviso.nivel, "login", &aviso.campos);
    }
}

pub(super) struct FalhasDeCreateMob {
    avisos: Vec<Aviso>,
    total: usize,
}

impl FalhasDeCreateMob {
    pub(super) fn novo() -> Self {
        Self {
            avisos: Vec::new(),
            total: 0,
        }
    }

    pub(super) fn registrar(&mut self, erro: &super::super::Erro) {
        if self.avisos.is_empty() {
            self.avisos.push(aviso_de_falha(erro));
        }
        self.total += 1;
    }

    fn registrar_ausencia(&mut self) {
        if self.avisos.is_empty() {
            self.avisos.push(Aviso {
                nivel: "warn",
                campos: String::from(
                    "result=visibilidade_construcao_falhou erro=criar_mob_ausente",
                ),
            });
        }
        self.total += 1;
    }

    pub(super) fn total(&self) -> usize {
        self.total
    }

    pub(super) fn drenar_avisos(&mut self, destino: &mut Vec<Aviso>) {
        destino.append(&mut self.avisos);
    }
}

fn tratar_criacao(
    resultado: &Result<CreateMob, super::super::Erro>,
    falhas: &mut FalhasDeCreateMob,
) -> Option<CreateMob> {
    match resultado {
        Ok(mob) => Some(*mob),
        Err(erro) => {
            falhas.registrar(erro);
            None
        }
    }
}

fn enfileirar_criacao(
    quadros: &mut Vec<Quadro>,
    resultado: &Result<CreateMob, super::super::Erro>,
    falhas: &mut FalhasDeCreateMob,
    incluir_pk_info: bool,
) -> bool {
    let Some(mob) = tratar_criacao(resultado, falhas) else {
        return false;
    };
    quadros.push(Quadro::Criar(mob));
    if incluir_pk_info {
        quadros.push(Quadro::PkInfo(mob.mob_id));
    }
    true
}

fn enfileirar_criacoes(
    quadros: &mut Vec<Quadro>,
    criacoes: &[Result<CreateMob, super::super::Erro>],
    falhas: &mut FalhasDeCreateMob,
) -> usize {
    let mut total = 0;
    for criacao in criacoes {
        if enfileirar_criacao(quadros, criacao, falhas, true) {
            total += 1;
        }
    }
    total
}

pub(super) struct ContagemDeMovimento {
    pub(super) acoes: usize,
    pub(super) remocoes: usize,
    pub(super) criacoes: usize,
}

/// Em `CriarEAcao`, a ausência de `criar_mob` é registrada como falha de construção e o lote
/// não enfileira quadros, sem pânico.
pub(super) fn despachar_movimento(
    fila: &FilaDeSaida,
    delta: DeltaDeVisibilidade,
    criar_mob: Option<&Result<CreateMob, super::super::Erro>>,
    id_mob: u16,
    tick: u32,
    action: &Action,
    falhas: &mut FalhasDeCreateMob,
) -> ContagemDeMovimento {
    let mut quadros = Vec::new();
    let mut contagem = ContagemDeMovimento {
        acoes: 0,
        remocoes: 0,
        criacoes: 0,
    };
    if delta == DeltaDeVisibilidade::CriarEAcao {
        let Some(resultado) = criar_mob else {
            falhas.registrar_ausencia();
            return contagem;
        };
        if !enfileirar_criacao(&mut quadros, resultado, falhas, false) {
            return contagem;
        }
        contagem.criacoes = 1;
    }
    quadros.push(Quadro::Acao {
        id: id_mob,
        tick,
        action: *action,
    });
    contagem.acoes = 1;
    if delta == DeltaDeVisibilidade::AcaoERemover {
        quadros.push(Quadro::Remover {
            id: id_mob,
            tipo: RemoveMob::OUT_OF_VIEW,
        });
        contagem.remocoes = 1;
    }
    fila.enviar(quadros);
    contagem
}

pub(super) fn anunciar_pk_info_proprio(sessao: SessionId, fila: &FilaDeSaida) -> Aviso {
    fila.enviar(vec![Quadro::PkInfo(client_id(sessao))]);
    Aviso::info(format!(
        "result=visibilidade_pk_proprio sessao={} pk_infos=1",
        sessao.get()
    ))
}

pub(super) fn anunciar_entrada(
    sessao: SessionId,
    alvos: Vec<FilaDeSaida>,
    criar_mob: Result<CreateMob, super::super::Erro>,
) -> Vec<Aviso> {
    let total = alvos.len();
    let mut falhas = FalhasDeCreateMob::novo();
    let (criacoes, pk_infos) = match tratar_criacao(&criar_mob, &mut falhas) {
        Some(mob) => {
            let id = client_id(sessao);
            for fila in alvos {
                fila.enviar(vec![Quadro::Criar(mob), Quadro::PkInfo(id)]);
            }
            (total, total)
        }
        None => (0, 0),
    };
    let mut avisos = Vec::new();
    falhas.drenar_avisos(&mut avisos);
    avisos.push(Aviso::info(format!(
        "result=visibilidade_entrada sessao={} criacoes={criacoes} pk_infos={pk_infos} falhas_construcao={}",
        sessao.get(),
        falhas.total()
    )));
    avisos
}

pub(super) fn revelar_presentes(
    sessao: SessionId,
    fila: &FilaDeSaida,
    presentes: Vec<Result<CreateMob, super::super::Erro>>,
) -> Vec<Aviso> {
    let mut quadros = Vec::new();
    let mut falhas = FalhasDeCreateMob::novo();
    let criacoes = enfileirar_criacoes(&mut quadros, &presentes, &mut falhas);
    fila.enviar(quadros);
    let mut avisos = Vec::new();
    falhas.drenar_avisos(&mut avisos);
    avisos.push(Aviso::info(format!(
        "result=visibilidade_presentes sessao={} criacoes={criacoes} pk_infos={criacoes} falhas_construcao={}",
        sessao.get(),
        falhas.total()
    )));
    avisos
}

pub(super) fn atualizar_vista_do_mover(
    sessao: SessionId,
    fila: &FilaDeSaida,
    remover: Vec<u16>,
    criar: Vec<Result<CreateMob, super::super::Erro>>,
) -> Vec<Aviso> {
    let mut quadros = Vec::new();
    let mut remocoes = 0usize;
    for id_mob in remover {
        quadros.push(Quadro::Remover {
            id: id_mob,
            tipo: RemoveMob::OUT_OF_VIEW,
        });
        remocoes += 1;
    }
    let mut falhas = FalhasDeCreateMob::novo();
    let criacoes = enfileirar_criacoes(&mut quadros, &criar, &mut falhas);
    fila.enviar(quadros);
    let mut avisos = Vec::new();
    falhas.drenar_avisos(&mut avisos);
    avisos.push(Aviso::info(format!(
        "result=visibilidade_mover sessao={} remocoes={remocoes} criacoes={criacoes} pk_infos={criacoes} falhas_construcao={}",
        sessao.get(),
        falhas.total()
    )));
    avisos
}

pub(super) fn anunciar_saida(sessao: SessionId, alvos: Vec<FilaDeSaida>) -> Aviso {
    let id = client_id(sessao);
    let remocoes = alvos.len();
    for fila in alvos {
        fila.enviar(vec![Quadro::Remover {
            id,
            tipo: RemoveMob::LOGOUT,
        }]);
    }
    Aviso::info(format!(
        "result=visibilidade_saida sessao={} remocoes={remocoes}",
        sessao.get()
    ))
}

#[cfg(test)]
mod testes;
