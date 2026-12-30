//! Guarda de cena: remove a sessão do registro ao fim da conexão.

use wyd_core::modelo::id::SessionId;

use super::entrega;
use super::CentralDeCena;

/// Remove a sessão do registro ao fim da conexão.
pub(crate) struct GuardaDeCena<'a> {
    central: &'a CentralDeCena,
    sessao: SessionId,
}

impl<'a> GuardaDeCena<'a> {
    pub(crate) fn nova(central: &'a CentralDeCena, sessao: SessionId) -> Self {
        Self { central, sessao }
    }
}

impl Drop for GuardaDeCena<'_> {
    fn drop(&mut self) {
        self.central.operacoes.esquecer_sessao(self.sessao.get());
        let aviso = {
            let mut mapa = self.central.trancar();
            let em_cena = mapa.remove(&self.sessao).is_some();
            self.central.esquecer_morto(self.sessao);
            if !em_cena {
                return;
            }
            let mut alvos = Vec::new();
            for item in mapa.values_mut() {
                if item.visiveis.remove(&self.sessao) {
                    alvos.push(item.fila.clone());
                }
            }
            (!alvos.is_empty()).then(|| entrega::anunciar_saida(self.sessao, alvos))
        };
        if let Some(aviso) = aviso {
            entrega::emitir(vec![aviso]);
        }
    }
}
