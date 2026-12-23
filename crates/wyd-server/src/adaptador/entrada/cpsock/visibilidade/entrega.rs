//! Montagem e despacho dos quadros de visibilidade para as filas dos observadores.
//!
//! O lock global só monta/enfileira os quadros; os avisos de log ficam guardados em [`Aviso`]
//! e são emitidos fora do lock por [`emitir`]. A falha de `CreateMob` é registrada uma vez por
//! lote em [`FalhasDeCreateMob`], compartilhada entre seleção, passo e teleporte.

use wyd_core::modelo::id::SessionId;
use wyd_protocol::payload::{Action, CreateMob, RemoveMob};

use super::super::selecao::client_id;
use super::super::servidor::log;
use super::fila::{FilaDeSaida, Quadro};
use crate::dominio::visibilidade::DeltaDeVisibilidade;

pub(super) struct Aviso {
    nivel: &'static str,
    campos: String,
}

impl Aviso {
    fn info(campos: String) -> Self {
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

pub(super) fn emitir(avisos: Vec<Aviso>) {
    for aviso in avisos {
        log(aviso.nivel, "login", &aviso.campos);
    }
}

pub(super) struct FalhasDeCreateMob {
    avisos: Vec<Aviso>,
    registrada: bool,
    total: usize,
}

impl FalhasDeCreateMob {
    pub(super) fn novo() -> Self {
        Self {
            avisos: Vec::new(),
            registrada: false,
            total: 0,
        }
    }

    fn registrar(&mut self, erro: &super::super::Erro) {
        if !self.registrada {
            self.avisos.push(aviso_de_falha(erro));
            self.registrada = true;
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

pub(super) struct ContagemDeMovimento {
    pub(super) acoes: usize,
    pub(super) remocoes: usize,
    pub(super) criacoes: usize,
}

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
    let (criacoes, pk_infos, total_falhas) = match tratar_criacao(&criar_mob, &mut falhas) {
        Some(mob) => {
            let id = client_id(sessao);
            for fila in alvos {
                fila.enviar(vec![Quadro::Criar(mob), Quadro::PkInfo(id)]);
            }
            (total, total, 0)
        }
        None => (0, 0, total),
    };
    let mut avisos = Vec::new();
    falhas.drenar_avisos(&mut avisos);
    avisos.push(Aviso::info(format!(
        "result=visibilidade_entrada sessao={} criacoes={criacoes} pk_infos={pk_infos} falhas_construcao={total_falhas}",
        sessao.get()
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
    let mut criacoes = 0usize;
    let mut pk_infos = 0usize;
    for presente in &presentes {
        if enfileirar_criacao(&mut quadros, presente, &mut falhas, true) {
            criacoes += 1;
            pk_infos += 1;
        }
    }
    fila.enviar(quadros);
    let mut avisos = Vec::new();
    falhas.drenar_avisos(&mut avisos);
    avisos.push(Aviso::info(format!(
        "result=visibilidade_presentes sessao={} criacoes={criacoes} pk_infos={pk_infos} falhas_construcao={}",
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
    let mut criacoes = 0usize;
    let mut pk_infos = 0usize;
    for mob in &criar {
        if enfileirar_criacao(&mut quadros, mob, &mut falhas, true) {
            criacoes += 1;
            pk_infos += 1;
        }
    }
    fila.enviar(quadros);
    let mut avisos = Vec::new();
    falhas.drenar_avisos(&mut avisos);
    avisos.push(Aviso::info(format!(
        "result=visibilidade_mover sessao={} remocoes={remocoes} criacoes={criacoes} pk_infos={pk_infos} falhas_construcao={}",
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
