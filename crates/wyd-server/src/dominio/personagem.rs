//! Regras puras de criação e exclusão de personagem no CPSock.
//!
//! O domínio não conhece SQL nem socket: recebe os campos crus do cliente,
//! valida slot, classe e nome, e devolve os valores iniciais que o adaptador
//! persiste. O conjunto exato de caracteres aceitos pelo legado
//! (`BASE_CheckValidString`) é uma hipótese `H`; aqui usamos uma política
//! conservadora documentada em `lacunas.md` §30.

use wyd_core::dominio::personagem::Classe;

use super::basemob::{BaseMob, ItemInicial};
use super::encodacao::{codificar_cp1252, decodificar_cp1252};

/// Quantidade de vagas da tela de seleção.
pub const SLOTS: i16 = 4;
/// Tamanho máximo do nome em bytes CP1252 (os bytes 12..15 de `MobName` são PK/kills).
pub const NOME_MAX_BYTES: usize = 12;
/// Tamanho do campo `MobName` no fio.
pub const NOME_CAMPO_BYTES: usize = 16;

/// Motivo estável de recusa de criação ou exclusão.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecusaPersonagem {
    /// Slot fora de 0–3.
    SlotInvalido,
    /// Classe fora das quatro classes jogáveis (0–3).
    ClasseInvalida,
    /// Nome vazio, longo demais, fora do CP1252 ou com caractere proibido.
    NomeInvalido,
}

impl RecusaPersonagem {
    /// Rótulo estável para o log (`motivo=`).
    #[must_use]
    pub const fn como_str(self) -> &'static str {
        match self {
            Self::SlotInvalido => "slot_invalido",
            Self::ClasseInvalida => "classe_invalida",
            Self::NomeInvalido => "nome_invalido",
        }
    }
}

/// Personagem novo validado, pronto para a porta de persistência.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NovoPersonagem {
    /// Vaga 0–3.
    pub slot: i16,
    /// Nome já normalizado (sem espaços nas pontas).
    pub nome: String,
    /// Classe jogável.
    pub classe: Classe,
}

impl NovoPersonagem {
    /// Valida os campos crus de `CreateCharacter` e monta o personagem.
    ///
    /// # Errors
    ///
    /// Devolve [`RecusaPersonagem`] quando slot, classe ou nome não atendem à
    /// política.
    pub fn novo(
        slot: i32,
        nome: &[u8; NOME_CAMPO_BYTES],
        classe: i32,
    ) -> Result<Self, RecusaPersonagem> {
        Ok(Self {
            slot: validar_slot(slot)?,
            nome: nome_de_campo(nome)?,
            classe: validar_classe(classe)?,
        })
    }

    /// Código da classe no fio/banco (`0`–`3`).
    #[must_use]
    pub const fn codigo_classe(&self) -> i16 {
        match self.classe {
            Classe::TransKnight => 0,
            Classe::Foema => 1,
            Classe::BeastMaster => 2,
            Classe::Huntress => 3,
        }
    }

    /// `Equip[0].sIndex` da classe (rosto que a tela de seleção usa para desenhar o modelo).
    #[must_use]
    pub const fn face(&self) -> i16 {
        match self.classe {
            Classe::TransKnight => 1,
            Classe::Foema => 11,
            Classe::BeastMaster => 21,
            Classe::Huntress => 31,
        }
    }

    /// Ficha inicial de nível 1 da classe.
    #[must_use]
    pub const fn ficha(&self) -> wyd_core::dominio::personagem::Ficha {
        self.classe.ficha()
    }

    /// HP máximo no nível 1: `hp_base + hp_por_nivel`.
    #[must_use]
    pub fn hp_max(&self) -> i32 {
        let ficha = self.ficha();
        i32::try_from(self.classe.max_hp(1, ficha.constituicao)).unwrap_or(1)
    }

    /// MP máximo no nível 1: `mp_base + mp_por_nivel`.
    #[must_use]
    pub fn mp_max(&self) -> i32 {
        let ficha = self.ficha();
        i32::try_from(self.classe.max_mp(1, ficha.inteligencia)).unwrap_or(0)
    }

    /// `BaseMob` real embutido da classe.
    #[must_use]
    pub fn base_mob(&self) -> BaseMob {
        BaseMob::da_classe(self.classe)
    }

    /// Inventário inicial completo: equipamento, mochila e kill mark.
    #[must_use]
    pub fn itens_iniciais(&self) -> Vec<ItemInicial> {
        self.base_mob().itens_iniciais()
    }
}

/// Converte o código numérico do cliente para a classe jogável.
///
/// # Errors
///
/// Devolve [`RecusaPersonagem::ClasseInvalida`] fora de 0–3.
pub fn validar_classe(codigo: i32) -> Result<Classe, RecusaPersonagem> {
    usize::try_from(codigo)
        .ok()
        .and_then(|indice| Classe::TODAS.get(indice).copied())
        .ok_or(RecusaPersonagem::ClasseInvalida)
}

/// Converte o slot do cliente para `SMALLINT` 0–3.
///
/// # Errors
///
/// Devolve [`RecusaPersonagem::SlotInvalido`] fora de 0–3.
pub fn validar_slot(slot: i32) -> Result<i16, RecusaPersonagem> {
    i16::try_from(slot)
        .ok()
        .filter(|valor| (0..SLOTS).contains(valor))
        .ok_or(RecusaPersonagem::SlotInvalido)
}

/// Lê o nome CP1252 do campo `MobName[16]`, ignorando o que vem depois do
/// primeiro `NUL`, e valida a política conservadora.
///
/// # Errors
///
/// Devolve [`RecusaPersonagem::NomeInvalido`] para campo vazio, byte fora do
/// CP1252, nome acima de 12 bytes ou caractere fora de letras/dígitos/`_`/`-`.
pub fn nome_de_campo(campo: &[u8; NOME_CAMPO_BYTES]) -> Result<String, RecusaPersonagem> {
    let fim = campo
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(campo.len());
    let texto = decodificar_cp1252(&campo[..fim]).map_err(|_| RecusaPersonagem::NomeInvalido)?;
    let texto = texto.trim();
    if texto.is_empty() {
        return Err(RecusaPersonagem::NomeInvalido);
    }
    let bytes = codificar_cp1252(texto).map_err(|_| RecusaPersonagem::NomeInvalido)?;
    if bytes.is_empty() || bytes.len() > NOME_MAX_BYTES {
        return Err(RecusaPersonagem::NomeInvalido);
    }
    if !texto
        .chars()
        .all(|ch| ch.is_alphanumeric() || ch == '_' || ch == '-')
    {
        return Err(RecusaPersonagem::NomeInvalido);
    }
    Ok(texto.to_owned())
}

/// Normaliza um nome para comparação de exclusão (caixa baixa e espaços das pontas).
#[must_use]
pub fn normalizar_nome(nome: &str) -> String {
    nome.trim().to_lowercase()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn campo(texto: &str) -> [u8; NOME_CAMPO_BYTES] {
        let mut campo = [0u8; NOME_CAMPO_BYTES];
        let bytes = codificar_cp1252(texto).expect("CP1252");
        campo[..bytes.len()].copy_from_slice(&bytes);
        campo
    }

    #[test]
    fn cria_personagem_com_nome_e_classe_validos() {
        let novo = NovoPersonagem::novo(2, &campo("AutoTeste"), 3).expect("válido");
        assert_eq!(novo.slot, 2);
        assert_eq!(novo.nome, "AutoTeste");
        assert_eq!(novo.classe, Classe::Huntress);
        assert_eq!(novo.face(), 31);
        assert_eq!(novo.ficha().hp_base, 75);
        assert_eq!((novo.hp_max(), novo.mp_max()), (77, 61));
        let itens = novo.itens_iniciais();
        assert_eq!(itens.len(), 12);
        assert_eq!(
            itens.iter().find(|item| item.item_index == 547),
            Some(&ItemInicial {
                slot: 79,
                item_index: 547,
                qty: 1,
            })
        );
        assert_eq!(novo.base_mob().coin, 5_000_000);
        assert_eq!((novo.base_mob().spx, novo.base_mob().spy), (2096, 2096));
    }

    #[test]
    fn aceita_acento_cp1252_e_remove_espacos_das_pontas() {
        let mut bruto = campo(" Caçadora ");
        bruto[15] = b'X';
        let nome = nome_de_campo(&bruto).expect("nome");
        assert_eq!(nome, "Caçadora");
    }

    #[test]
    fn recusa_slot_classe_e_nome_invalidos() {
        for slot in [-1, 4, 99] {
            assert_eq!(validar_slot(slot), Err(RecusaPersonagem::SlotInvalido));
        }
        for classe in [-1, 4, 5] {
            assert_eq!(
                validar_classe(classe),
                Err(RecusaPersonagem::ClasseInvalida)
            );
        }
        assert_eq!(
            nome_de_campo(&[0u8; NOME_CAMPO_BYTES]),
            Err(RecusaPersonagem::NomeInvalido)
        );
        assert_eq!(
            nome_de_campo(&campo("Com Espaco")),
            Err(RecusaPersonagem::NomeInvalido)
        );
        assert_eq!(
            nome_de_campo(&campo("Nome!")),
            Err(RecusaPersonagem::NomeInvalido)
        );
        assert!(nome_de_campo(&campo("123456789012")).is_ok());
        assert_eq!(
            nome_de_campo(&campo("1234567890123")),
            Err(RecusaPersonagem::NomeInvalido)
        );
        let mut invalido = [0u8; NOME_CAMPO_BYTES];
        invalido[0] = 0x81;
        assert_eq!(
            nome_de_campo(&invalido),
            Err(RecusaPersonagem::NomeInvalido)
        );
    }
}

#[cfg(test)]
#[path = "personagem_kit_testes.rs"]
mod kit_testes;
