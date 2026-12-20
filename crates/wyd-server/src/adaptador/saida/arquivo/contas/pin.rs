//! PIN no adaptador de contas em arquivo: Argon2id, tentativas e troca.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use argon2::password_hash::{phc::PasswordHash, PasswordVerifier};
use argon2::{Argon2, PasswordHasher};

use crate::dominio::login::normalizar_login;
use crate::dominio::pin::{self, ErroPin, ResultadoPin};

use super::Contas;

/// Estado de tentativas de PIN de uma conta (em memória do processo).
#[derive(Debug, Default)]
pub(super) struct Tentativas {
    falhas: u8,
    bloqueado_ate: Option<Instant>,
}

impl Tentativas {
    /// Indica se o bloqueio atual ainda está ativo.
    fn bloqueada(&self, agora: Instant) -> bool {
        self.bloqueado_ate.is_some_and(|ate| agora < ate)
    }

    fn limpar(&mut self) {
        self.falhas = 0;
        self.bloqueado_ate = None;
    }

    fn registrar_falha(&mut self, agora: Instant) -> ErroPin {
        self.falhas = self.falhas.saturating_add(1);
        if self.falhas >= pin::MAX_FALHAS {
            self.bloqueado_ate = Some(agora + Duration::from_secs(pin::BLOQUEIO_SEGUNDOS));
            ErroPin::Bloqueado
        } else {
            ErroPin::Incorreto
        }
    }
}

fn lock<'a, T>(mutex: &'a Mutex<T>) -> std::sync::MutexGuard<'a, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn hash_do_pin(digitos: &str) -> Result<String, ErroPin> {
    Argon2::default()
        .hash_password(digitos.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|_| ErroPin::Incorreto)
}

impl Contas {
    /// Confere se a conta tem um hash de PIN carregado.
    pub(super) fn pin_configurado(&self, login: &str) -> bool {
        let procurado = normalizar_login(login);
        let registros = lock(&self.registros);
        registros
            .iter()
            .find(|registro| normalizar_login(&registro.login) == procurado)
            .is_some_and(|registro| registro.pin_hash.is_some())
    }

    /// Verifica o PIN existente ou cadastra o primeiro (hash Argon2id).
    pub(super) fn conferir_pin(
        &self,
        login: &str,
        digitos: &[u8],
    ) -> Result<ResultadoPin, ErroPin> {
        let lista = pin::candidatos(digitos)?;
        let procurado = normalizar_login(login);
        let agora = Instant::now();
        let mut registros = lock(&self.registros);
        let indice = registros
            .iter()
            .position(|registro| normalizar_login(&registro.login) == procurado)
            .ok_or(ErroPin::Incorreto)?;
        let mut tentativas = lock(&self.tentativas);
        let estado = tentativas.entry(procurado).or_default();
        if estado.bloqueada(agora) {
            return Err(ErroPin::Bloqueado);
        }
        if estado.bloqueado_ate.is_some() {
            estado.limpar();
        }
        let atual = registros[indice].pin_hash.clone();
        match atual {
            None => {
                let novo = lista.last().cloned().ok_or(ErroPin::Formato)?;
                registros[indice].pin_hash = Some(hash_do_pin(&novo)?);
                estado.limpar();
                Ok(ResultadoPin::Cadastrado)
            }
            Some(hash) => {
                let parsed = PasswordHash::new(&hash).map_err(|_| ErroPin::Incorreto)?;
                let confere = lista.iter().any(|candidato| {
                    Argon2::default()
                        .verify_password(candidato.as_bytes(), &parsed)
                        .is_ok()
                });
                if confere {
                    estado.limpar();
                    Ok(ResultadoPin::Conferido)
                } else {
                    Err(estado.registrar_falha(agora))
                }
            }
        }
    }

    /// Grava o PIN novo (já provado o atual no fluxo de troca).
    pub(super) fn alterar_pin(&self, login: &str, novo: &[u8]) -> Result<ResultadoPin, ErroPin> {
        let pin = pin::normalizar(novo)?;
        let procurado = normalizar_login(login);
        let mut registros = lock(&self.registros);
        let registro = registros
            .iter_mut()
            .find(|registro| normalizar_login(&registro.login) == procurado)
            .ok_or(ErroPin::Incorreto)?;
        registro.pin_hash = Some(hash_do_pin(&pin)?);
        let mut tentativas = lock(&self.tentativas);
        tentativas.entry(procurado).or_default().limpar();
        Ok(ResultadoPin::Alterado)
    }
}
