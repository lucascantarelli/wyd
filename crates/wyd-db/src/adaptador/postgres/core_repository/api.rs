//! Operações de comércio, conteúdo, baú, quest, PIN e GM do adaptador.

use super::erros::map_erro_sql;
use super::{bau, commit, conteudo, leitura, ponte, quest, AdaptadorCore};
use crate::adaptador::postgres::conta as conta_sql;
use crate::adaptador::postgres::pin as pin_sql;
use crate::adaptador::postgres::ResultadoPinBanco;
use wyd_core::modelo::bonus::AlteracaoDeBonus;
use wyd_core::modelo::gm::GmAjuste;
use wyd_core::modelo::id::{AccountId, CharacterId, SessionId};
use wyd_core::porta::core_repository::StoreError;

use super::{
    AtributosDeChatBanco, ConteudoNpcBanco, EstadoQuestBanco, ItemCatalogoBanco, SkillCatalogoBanco,
};

impl AdaptadorCore {
    /// Transfere itens e ouro entre dois personagens na mesma transação (`G-06`).
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a sessão/personagem não confere, algum CAS
    /// de moeda ou slot diverge ou a escrita falha; nada muda em caso de erro.
    pub fn aplicar_troca_entre_jogadores(
        &self,
        troca: wyd_core::modelo::troca::TrocaEntrePersonagens,
    ) -> Result<(), StoreError> {
        ponte::bloquear(commit::aplicar_troca(&self.pool, troca))
    }

    /// Lê as definições habilitadas do mapa, os hashes dos templates e os itens de loja.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha ou uma coluna obrigatória está ausente.
    pub fn npcs_do_mapa(&self, map_id: i16) -> Result<ConteudoNpcBanco, StoreError> {
        ponte::bloquear(conteudo::npcs_do_mapa(&self.pool, map_id))
    }

    /// Lê o catálogo de itens e o override global de preço para o comércio de NPC.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha.
    pub fn catalogo_de_loja(&self) -> Result<Vec<ItemCatalogoBanco>, StoreError> {
        ponte::bloquear(conteudo::catalogo_de_loja(&self.pool))
    }

    /// Lê as skills habilitadas de `content.skill_catalog` para ataque e aprendizado.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha.
    pub fn catalogo_de_skills(&self) -> Result<Vec<SkillCatalogoBanco>, StoreError> {
        ponte::bloquear(conteudo::catalogo_de_skills(&self.pool))
    }

    /// Lê a moeda da conta e os itens do baú (`merchant=2`) na mesma consulta.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha.
    pub fn bau_da_conta(
        &self,
        account_id: AccountId,
    ) -> Result<wyd_core::modelo::personagem::BauDeConta, StoreError> {
        ponte::bloquear(bau::bau_da_conta(&self.pool, account_id))
    }

    /// Lê só a moeda do baú da conta (`0` quando falta carteira), sem consultar itens.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha.
    pub fn moeda_do_bau(&self, account_id: AccountId) -> Result<i64, StoreError> {
        ponte::bloquear(bau::moeda_do_bau(&self.pool, account_id))
    }

    /// Lê só o item de um slot do baú da conta, sem consultar moeda nem outros slots.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha.
    pub fn item_do_bau(
        &self,
        account_id: AccountId,
        slot: u8,
    ) -> Result<Option<wyd_core::modelo::personagem::ItemBau>, StoreError> {
        ponte::bloquear(bau::item_do_bau(&self.pool, account_id, slot))
    }

    /// Lê o tier e o progresso da quest do Campo de Treinamento.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha ou o personagem não existe.
    pub fn estado_da_quest(
        &self,
        character_id: CharacterId,
    ) -> Result<Option<EstadoQuestBanco>, StoreError> {
        ponte::bloquear(quest::estado_da_quest(&self.pool, character_id))
    }

    /// Aplica um ajuste de GM em uma transação (ferramenta de teste).
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a sessão/personagem não confere ou a escrita falha.
    pub fn aplicar_gm(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        ajuste: &GmAjuste,
    ) -> Result<(), StoreError> {
        ponte::bloquear(commit::aplicar_gm(
            &self.pool, sessao, conta, personagem, ajuste,
        ))
    }

    /// Persiste a alocação de pontos de `_MSG_ApplyBonus` em uma transação.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a sessão/personagem não confere, o CAS diverge
    /// ou a escrita falha; nada muda em caso de erro.
    pub fn aplicar_bonus(
        &self,
        sessao: SessionId,
        conta: AccountId,
        personagem: CharacterId,
        alteracao: &AlteracaoDeBonus,
    ) -> Result<(), StoreError> {
        ponte::bloquear(commit::aplicar_bonus(
            &self.pool, sessao, conta, personagem, alteracao,
        ))
    }

    /// Lê staff e guilda do personagem escopado à conta para o chat de jogo.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha.
    pub fn atributos_de_chat(
        &self,
        character_id: CharacterId,
        account_id: AccountId,
    ) -> Result<Option<AtributosDeChatBanco>, StoreError> {
        ponte::bloquear(leitura::atributos_de_chat(
            &self.pool,
            character_id,
            account_id,
        ))
    }

    /// Lê login canônico e hash da senha de uma conta ativa pelo login normalizado.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha.
    pub fn credencial_ativa(&self, login: &str) -> Result<Option<(String, String)>, StoreError> {
        ponte::bloquear(async {
            conta_sql::credencial_ativa(&self.pool, login)
                .await
                .map_err(|erro| map_erro_sql(&erro))
        })
    }

    /// Conta contas ativas visíveis ao login.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha.
    pub fn total_contas_ativas(&self) -> Result<i64, StoreError> {
        ponte::bloquear(async {
            conta_sql::total_ativas(&self.pool)
                .await
                .map_err(|erro| map_erro_sql(&erro))
        })
    }

    /// Informa se a conta ativa tem PIN no PostgreSQL; conta ausente é `Ok(None)`.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a leitura falha.
    pub fn pin_configurado(&self, login: &str) -> Result<Option<bool>, StoreError> {
        ponte::bloquear(async {
            pin_sql::configurado(&self.pool, login)
                .await
                .map_err(|erro| map_erro_sql(&erro))
        })
    }

    /// Confere ou cadastra o PIN na transação da conta, com falhas e bloqueio persistidos.
    ///
    /// `candidatos` são os PINs já normalizados; o último é usado como PIN novo somente no
    /// primeiro cadastro, onde o banco gera o hash Argon2id se `pin_hash` ainda for nulo.
    /// `max_falhas` e `bloqueio_segundos` vêm da política do chamador. O detalhe de
    /// auditoria nunca recebe o PIN nem o hash.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a transação ou a auditoria falha.
    pub fn conferir_pin(
        &self,
        login: &str,
        candidatos: &[String],
        max_falhas: i16,
        bloqueio_segundos: i64,
    ) -> Result<ResultadoPinBanco, StoreError> {
        ponte::bloquear(async {
            pin_sql::conferir(&self.pool, login, candidatos, max_falhas, bloqueio_segundos)
                .await
                .map_err(|erro| map_erro_sql(&erro))
        })
    }

    /// Grava o PIN novo e zera falhas/bloqueio, auditando a troca.
    ///
    /// # Errors
    ///
    /// Devolve [`StoreError`] quando a transação ou a auditoria falha.
    pub fn alterar_pin(
        &self,
        login: &str,
        novo_hash: &str,
    ) -> Result<ResultadoPinBanco, StoreError> {
        ponte::bloquear(async {
            pin_sql::alterar(&self.pool, login, novo_hash)
                .await
                .map_err(|erro| map_erro_sql(&erro))
        })
    }
}
