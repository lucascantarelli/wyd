> Pergunta: "quais unidades de código o `wyd-core` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-core`
> Dono: equipe do wyd-core

**Estado:** implementado em 2026-12-16 e ampliado em 2026-12-17 com `OpenSessionWithHandoff` (`C0`, `C1`, `C2`, `C3`, `C4` e `C6` aplicadas; o contrato C4 `CoreRepository`/`UnitOfWork` foi implementado em `modelo/sessao.rs`, `porta/core_repository.rs` e `aplicacao/sessao.rs`; nenhum marcador vazio; `modelo/` e `dominio/` por assunto com wrappers de compatibilidade; `aplicacao/tick.rs` e `sistema/*.rs` com a orquestração e um sistema por arquivo; `tests/qualidade/guardas.rs` fecha importação, termos proibidos (drivers, I/O e SQL), dependência de produção do `Cargo.toml` e teto de 300 por nome; a persistência de entidades fica em `Simulacao::checkpoint` explícito no release (`LCORE-02`), sem gravação por tick, e o contrato C4 cobre sessão/personagem (incluindo `SaveCharacterPosition`) com dublês; 57 `.rs` em `src/`, 2715 linhas, maior 242 (`aplicacao/sessao.rs`), 74 funções `pub fn`; 68 testes verdes: 20 lib + 48 unidade em 8 arquivos; `tick.rs` 12, `portas.rs` 4, `guardas.rs` 6 e `sessao.rs` 15; `PortaDePersistencia` restrita a `salvar` e `RepositorioEmMemoria::carregar` no adaptador de teste; números em `planejamento-0.1.0/wyd-core/docs/planos/metricas.md`).

## `modelo` e `dominio` (`C2`)

- **Responsabilidade:** tipos de valor em `modelo/{id,atributos,posicao,mundo,sessao,sorteio}.rs` e regra pura por assunto em `dominio/{personagem,combate,habilidade,missao,cena,ia}`.
- **Invariantes:** `modelo` não contém regra; `dominio` não importa `porta`, `adaptador`, `tokio` ou `sqlx`; a fórmula de dano continua vindo do `wyd-sim`; a guarda da `C6` em `tests/qualidade/guardas.rs` verifica essas proibições e o teto de 300 no estado atual.
- **Depende de:** `wyd-sim` (somente no reexport de dano), `modelo`.
- **Testes:** inline nos módulos de domínio e em `tests/unidade/`.
- **Risco:** alto — é a regra de jogo pura.

## `aplicacao/tick` e `sistema` (`C3`/`C4`, 2026-12-16)

- **Responsabilidade:** `aplicacao/tick.rs` (194 linhas) orquestra o tick na ordem fixa `ORDEM_DOS_SISTEMAS` e injeta as portas via `Simulacao::com_portas`; `sistema/` executa um passo por arquivo: `mod.rs` (160) define `ContextoDoSistema`, `NomeDoSistema`, `ErroDoSistema`, `ErroRegistrado` e o despacho; `entrada.rs` (15) consome o sorteio e lê o relógio; `movimento.rs` (41) aplica deslocamento com soma verificada e limite da cena; `combate.rs` (13), `habilidade.rs` (13) e `ia.rs` (13) são passos explícitos sem regra de jogo nesta fatia (`C5`); `saida.rs` (17) publica o evento `tick` (`C4`), sem gravar persistência (`LCORE-02`).
- **API:** `Simulacao::{nova,com_portas,cena,mundo,mundo_mut,tick,avancar,checkpoint,ordem_do_ultimo_tick,erros_do_ultimo_tick,instante_do_ultimo_tick,drenar_eventos,resumo}`; `Sorteio::{novo,proximo,estado}` em `modelo/sorteio.rs` (41) e reexportado por `aplicacao::tick`; a fachada `tick/mod.rs` (7) preserva `wyd_core::tick::{Simulacao, Sorteio}` (usada pelo `wyd-server`).
- **Invariantes:** sem `sleep`, relógio real, SQL ou I/O de sistema; `Simulacao::nova` usa adaptadores em memória e relógio zero (API e resumo de regressão preservados); `Simulacao::com_portas` aceita portas/relógio falsos (`Send + 'static`) e mantém o motor `Send` para o `wyd-server`; mesma semente → mesma sequência; ordem por `BTreeMap` de `EntityId`; `entrada` lê o relógio uma vez por tick e `saida` publica `Evento { assunto: "tick", origem: None }` sem gravar persistência; `Simulacao::checkpoint` grava as entidades em ordem determinística no release da sessão (`LCORE-02`), devolve todas as falhas em ordem como `FalhaDePersistencia` sem impedir as gravações seguintes e é no-op em mundo vazio; o tick não chama `checkpoint`; erro de um sistema (`DeslocamentoInvalido` por overflow de `i32`) é registrado em `erros_do_ultimo_tick` e não interrompe o lote nem os sistemas seguintes.
- **Depende de:** `modelo` (`mundo`, `sorteio`), `dominio/cena`, `porta/{eventos,persistencia,relogio}` e `adaptador/memoria` (padrões de `nova`); as portas são injetadas por `com_portas`, eventos/relógio são consumidos por `entrada`/`saida` no tick e a persistência por `Simulacao::checkpoint` (`C4`/`LCORE-02`).
- **Testes:** `tests/unidade/tick.rs` (12: determinismo, semente, limites, regressão, cena vazia/semente zero, ordem/resultado, `erro_de_sistema_nao_interrompe_o_lote`, `tick_liga_relogio_e_eventos_falsos_sem_gravar_persistencia`, `checkpoint_grava_entidades_em_ordem_deterministica`, `falha_de_persistencia_no_checkpoint_nao_para_as_seguintes` e `checkpoint_devolve_todas_as_falhas_em_ordem_deterministica`).
- **Risco:** alto — tick é a espinha dorsal.

## `entities` (compatibilidade) e `modelo`

- **Responsabilidade:** ECS mínimo em memória; criação, remoção, leitura e iteração determinística; os tipos de valor moram em `modelo/` e `entities` mantém o caminho histórico.
- **API:** `EntityId::get`; `Ponto::novo`; `Mundo::new/spawn/despawn/get/get_mut/len/is_empty/iter/ids/resumo`.
- **Invariantes:** sem I/O; ordem de iteração é a dos identificadores; componentes da fatia: posição, deslocamento e vida.
- **Depende de:** nenhum.
- **Testes:** `tests/unidade/tick.rs::mundo_faz_crud_e_a_ordem_e_a_dos_identificadores`.
- **Risco:** médio.

## `scene` (compatibilidade) e `dominio/cena`

- **Responsabilidade:** contêiner de limites retangulares da cena; limitar posição ao plano; a regra pura mora em `dominio/cena/area.rs`.
- **API:** `Cena::nova/contem/limitar`.
- **Invariantes:** mapa, colisão e tiles não existem nesta fatia (dependem do catálogo de mapas no `wyd-db`); a ausência é declarada.
- **Depende de:** `modelo`.
- **Testes:** `tests/unidade/tick.rs::posicao_e_limitada_a_cena` e `tests/unidade/combate.rs::cena_limita_bordas_e_dimensao_zero`; a regra pura fica em `dominio/cena/area.rs`.
- **Risco:** médio.

## `combat` (compatibilidade) e `dominio/combate`

- **Responsabilidade:** alcance Chebyshev, desgaste, morte e reexportação da cadeia de dano do `wyd-sim`; ataque, defesa e morte moram em `dominio/combate/`.
- **API:** `AttackRules::new/distance/in_range`; `Durability::new/current/wear/usable`; `sem_vida`; reexports de `damage_chain`, `attack_power`, `effective_defense`, `damage_after_absorb`, `DamageInput`, `STAT_SOURCE`, `Bps`, `mul_bps`.
- **Invariantes:** fórmula vem do `wyd-sim` (não recalcula); sem `f32`/`f64`, relógio ou aleatório; alcance zero é recusado.
- **Depende de:** `wyd-sim`, `modelo`.
- **Testes:** inline (`dominio::combate::tests`, `ataque` e `defesa`), `formula_reexportada_e_a_do_sim`, `morte_so_em_vida_zero` e `tests/unidade/combate.rs` (alvo/alcance Chebyshev na fronteira, morte e durabilidade zeradas).
- **Risco:** alto — combate é regra.

## `ai` (compatibilidade) e `dominio/ia`

- **Responsabilidade:** política determinística de mob: perseguir, atacar, ocioso ou morto; percepção em `dominio/ia/percepcao.rs` e decisão em `dominio/ia/decisao.rs`.
- **API:** `EstadoMob`, `Percepcao`, `passo`, `trajetoria`.
- **Invariantes:** sem relógio nem aleatório; vida zero encerra; recebe distância e alcance por entrada.
- **Depende de:** `dominio/combate` (`sem_vida`).
- **Testes:** inline (`dominio::ia::decisao::tests`) e `tests/unidade/combate.rs::morte_zera_durabilidade_e_encerra_ia`.
- **Risco:** médio.

## `classes` (compatibilidade) e `dominio/personagem`

- **Responsabilidade:** catálogo fechado das quatro classes, ficha do nível 1, estilo, HP/MP máximos, linhagem e progressão; a classe é separada da habilidade.
- **API:** `Classe::{TODAS, nome, ficha, estilo, max_hp, max_mp}`; `Estilo`; `Ficha`.
- **Invariantes:** somente as quatro classes do cliente (`TK`, `FM`, `BM`, `HT`); sem raça; `ClassMaster`/Arch fora desta fatia.
- **Depende de:** nenhum.
- **Testes:** inline (`dominio::personagem::{classe,progressao,linhagem}`) e `tests/unidade/classes.rs`.
- **Fonte:** `deprecated/docs/wyd/classes.md` §1.1 (`Basedef.cpp` e `BaseMob` do 7662).
- **Risco:** médio.

## `skills` (compatibilidade) e `dominio/habilidade`

- **Responsabilidade:** aquisição de skill, degraus e rejeições tipadas; alvo, custo e efeito separados em `dominio/habilidade/`.
- **API:** `Degrau`, `Skill`, `ErroSkill`, `Personagem::novo`, `aprender`.
- **Invariantes:** classe e linhagem; máximo de 24 skills; 9ª exige a 8ª da mesma linhagem; custo, nível mínimo e fama mínima vêm da ficha de entrada; catálogo de conteúdo é do `wyd-db`.
- **Depende de:** `dominio/personagem`.
- **Testes:** inline (`dominio::habilidade::tests`) e `tests/unidade/skills_quests.rs` (rejeições `JaAprendida` e `Prerequisito`).
- **Fonte:** `deprecated/docs/wyd/skills.md` §1–§2. O catálogo das 12 linhagens e os limiares das 10ª–12ª ficam `H` até o conteúdo do `wyd-db`.
- **Risco:** alto — skill é regra.

## `quests` (compatibilidade) e `dominio/missao`

- **Responsabilidade:** objetivos contáveis, progresso monotônico e estado da quest em `dominio/missao/estado.rs`.
- **API:** `Objetivo::novo/progredir/concluido`; `EstadoQuest`; `Quest::nova/aceitar/progredir`.
- **Invariantes:** progresso satura no alvo; quest sem objetivo não ativa; objetivo desconhecido não muda estado; recompensa e texto não são inventados.
- **Depende de:** nenhum.
- **Testes:** inline (`dominio::missao::estado::tests`) e `tests/unidade/skills_quests.rs` (aceite único, progresso antes/depois do aceite e conclusão).
- **Fonte:** modelo de quest do manual de sistemas/quests; catálogo, recompensa e conteúdo ficam `H` no `wyd-db`.
- **Risco:** médio.

## `porta/eventos` e `adaptador/memoria/barramento`

- **Responsabilidade:** porta de eventos internos e barramento em memória determinístico (`C0`), ligada ao `saida` do tick na `C4`.
- **API:** `Evento { assunto, origem }`; `PortaDeEventos::{publicar, drenar}`; `BarramentoEmMemoria::novo`.
- **Invariantes:** FIFO; sem payload pessoal; sem paralelismo de despacho.
- **Depende de:** `modelo` apenas para `EntityId` (compatibilidade em `entities`).
- **Testes:** `tests/unidade/portas.rs::barramento_preserva_ordem_e_drena` e `tests/unidade/tick.rs::tick_liga_relogio_e_eventos_falsos_sem_gravar_persistencia`.
- **Fonte:** decisão do dono de 2026-12-14 (`checklist-aceite-donos.md` §3.2; plano §8.1, opção A). Não é regra de manual.
- **Risco:** baixo.

## `porta/persistencia` e `adaptador/memoria/repositorio`

- **Responsabilidade:** porta de persistência de entidades e repositório em memória para teste (`C0`), injetada em `Simulacao` e chamada por `Simulacao::checkpoint` no release da sessão (`C4`/`LCORE-02`), nunca no tick.
- **API:** `ErroPersistencia::{Indisponivel, Invalida}`; `FalhaDePersistencia { entidade, motivo }`; `PortaDePersistencia::salvar`; `RepositorioEmMemoria::{novo, carregar}`; `Simulacao::checkpoint`.
- **Invariantes:** sem `sqlx`, SQL ou driver; `RepositorioEmMemoria::carregar` devolve `None` para id ausente; salvar o mesmo id substitui; `BTreeMap` determinístico; o tick não grava; o checkpoint grava em ordem determinística, devolve todas as falhas em ordem como `FalhaDePersistencia` sem impedir as gravações seguintes e é no-op em mundo vazio.
- **Depende de:** `modelo` (compatibilidade em `entities`).
- **Testes:** `tests/unidade/portas.rs` (guardar, atualizar, ausente) e `tests/unidade/tick.rs::{tick_liga_relogio_e_eventos_falsos_sem_gravar_persistencia, checkpoint_grava_entidades_em_ordem_deterministica, falha_de_persistencia_no_checkpoint_nao_para_as_seguintes, checkpoint_devolve_todas_as_falhas_em_ordem_deterministica}`.
- **Fonte:** decisão do dono de 2026-12-14 (`checklist-aceite-donos.md` §3.2; plano §8.1, opção A) e `LCORE-02` (checkpoint no release, sem checkpoint periódico); adaptador de memória é só de teste/simulação.
- **Escopo:** a porta de entidades é `PortaDePersistencia` (`C0`), chamada no checkpoint explícito; o contrato C4 de sessão/personagem (`CoreRepository`/`UnitOfWork`) foi implementado em 2026-12-16 e está documentado na seção seguinte, sem substituir o checkpoint de entidades.
- **Risco:** alto — fronteira de persistência.

## `modelo/sessao`, `porta/core_repository` e `aplicacao/sessao` (contrato C4, 2026-12-16)

- **Responsabilidade:** o core define a forma dos snapshots de sessão/personagem, da unidade de trabalho, do recibo e dos erros tipados; `aplicacao/sessao.rs` escolhe a operação, valida o que já pode decidir pelo estado lido e chama `commit`; o adaptador do `wyd-db` é dono da transação, do SQL e do mapeamento de constraint.
- **API:** `SessionId`, `AccountId`, `CharacterId` (IDs fortes em `modelo/id.rs`); `ReleaseReason`; `SessionSnapshot`; `CharacterSnapshot`; `CommitReceipt`; `Operacao::{OpenSession, OpenSessionWithHandoff, SelectCharacter, ReleaseSession, SaveCharacterPosition}`; `UnitOfWork::{nova, acrescentar, operacoes}`; `CoreRepository::{load_session, load_character, commit}`; `StoreError::{NotFound, VersionConflict, InvariantViolation, Unavailable, CommitUncertain}`; `InvariantViolation` (inclui `InvalidPosition`); `abrir_sessao`, `selecionar_personagem`, `salvar_posicao_personagem`, `liberar_sessao`.
- **Invariantes:** sem SQL, driver, linha ou conexão no core; ausência é `Ok(None)`; `commit` recebe as operações na ordem e a UoW é atômica (falha desfaz todas); a pré-condição que o core já rejeita não chama `commit`; a liberação repetida com o mesmo motivo é idempotente e não sobrescreve o instante; `CommitUncertain` exige nova leitura de `load_session`/`load_character` e nunca reenvia a UoW; `SaveCharacterPosition` exige personagem selecionado e posição `SMALLINT` não negativa (`InvalidPosition` caso contrário); `PortaDePersistencia` e `Simulacao::checkpoint` seguem sem gravação por tick (`LCORE-02`).
- **Depende de:** `modelo/id`, `modelo/sessao` e `porta/core_repository`; nenhum crate externo; sem `wyd-db` ou `sqlx`.
- **Testes:** `tests/unidade/sessao.rs` (15 testes com repositório falso: `ausencia_de_sessao_e_personagem_e_none_nunca_erro`, `commit_recebe_operacoes_na_ordem_e_grava_as_duas`, `unidade_de_trabalho_falha_sem_gravar_nenhuma_operacao`, `pre_condicao_do_core_rejeita_sem_chamar_commit`, `selecao_e_liberacao_gravam_a_operacao_e_devolvem_o_estado_final`, `salvar_posicao_grava_apos_selecao_e_devolve_sessao`, `salvar_posicao_recusa_sessao_sem_personagem_sem_commit`, `commit_incerto_exige_nova_leitura_e_nao_reenvia_unidade`, `liberacao_repetida_do_mesmo_motivo_e_idempotente`, `abertura_duplicada_de_conta_vira_already_live` e `erro_de_leitura_propaga_sem_chamar_commit`).
- **Fonte:** `wyd-core-0.1.0.md` §3.2 (`LCORE-02`/`LCORE-04`); `wyd-db/docs/guia-desenvolvedor/portas-e-contratos.md` §5; `RF-CORE-006`.
- **Escopo:** o contrato cobre sessão, seleção de personagem, liberação e gravação de posição do personagem selecionado; não cobre pessoa, inventário, economia, cena nem criação de personagem. O adaptador PostgreSQL que implementa `CoreRepository` foi entregue no `wyd-db` em 2026-12-16 em `adaptador/postgres/core_repository/`, com 13 cenários PostgreSQL no alvo `sistema` em 2026-12-17; nenhum DDL foi alterado.
- **Risco:** alto — fronteira de persistência.

## `porta/relogio` e `adaptador/memoria/relogio` (`C4`)

- **Responsabilidade:** porta de leitura do instante em milissegundos e relógio determinístico em memória; o core não lê relógio real.
- **API:** `Relogio::agora_ms`; `RelogioEmMemoria::{novo, em, definir_ms, avancar_ms}` e `RelogioEmMemoria::agora_ms`.
- **Invariantes:** leitura por `&self` com `Cell`; `definir_ms`/`avancar_ms` explícitos (saturação em `u64`); sem `SystemTime`, `Instant` ou relógio real no core; cada tick lê uma vez e guarda em `instante_do_ultimo_tick`.
- **Depende de:** nenhum.
- **Testes:** `tests/unidade/portas.rs::relogio_em_memoria_avanca_sem_relogio_real` e `tests/unidade/tick.rs::tick_liga_relogio_e_eventos_falsos_sem_gravar_persistencia` (relógio falso com dois instantes).
- **Fonte:** decisão do dono de 2026-12-14 (plano §4/§5, `C4`); contrato técnico `RF-CORE-001`/`RF-CORE-008`.
- **Risco:** baixo.

## Guardas de camadas e teto (`C6`, 2026-12-16)

- **Responsabilidade:** `tests/qualidade/guardas.rs` (6 testes) varre todos os `.rs` de `src/` e o
  `Cargo.toml` e valida importação entre camadas/domínio, termos proibidos (drivers, I/O e SQL),
  dependência de produção restrita a `wyd-sim` e teto de 300 linhas por módulo.
- **Regras:** `modelo` só importa `modelo`; `dominio` importa `dominio`/`modelo` e `wyd_sim`; `porta`
  importa `porta`/`modelo`/`dominio`; `adaptador` importa `adaptador`/`modelo`/`porta`; `aplicacao`
  importa `aplicacao`/`dominio`/`modelo`/`porta`/`sistema` e `adaptador` somente via `adaptador::memoria`;
  `sistema` importa `sistema`/`dominio`/`modelo`/`porta`; fachadas de topo e `lib.rs` reexportam apenas
  camadas internas permitidas; termos proibidos (drivers como `sqlx`/`tokio`, I/O
  `std::net`/`env`/`fs`/`process`/`time`/`io` e SQL `SELECT`/`INSERT`/`UPDATE`/`DELETE` e DDL
  `CREATE TABLE`/`DROP TABLE`/`ALTER TABLE`/`TRUNCATE TABLE`) reprovam em qualquer camada; `Cargo.toml [dependencies]` só aceita `wyd-sim`; `wyd_sim` só é
  aceito em `dominio/`.
- **Invariantes:** a guarda falha de fato em árvore/manifesto sintéticos: 300 linhas passam, 301 reprovam
  pelo nome (`dominio/grande.rs (301 linhas)`), `dominio` → `porta`, `modelo` → `dominio`, `porta` →
  `adaptador`, `aplicacao` → `adaptador` fora de `memoria`, `sqlx`/`tokio`/`std::net`, `SELECT` e
  dependência extra/driver no `Cargo.toml` reprovam pelo arquivo/linha; comentários e blocos
  `#[cfg(test)]` ficam fora da varredura; o estado atual de `src/` e `Cargo.toml` não tem violação e
  nenhum arquivo de `src/` passa de 300.
- **Depende de:** nenhum crate extra; os testes leem `src/` e `Cargo.toml` com `std::fs`.
- **Testes:** `src_nao_quebra_importacao_entre_camadas`,
  `guarda_de_importacao_reprova_camada_termo_e_sql`, `src_fica_no_teto_de_300_linhas`,
  `guarda_de_teto_reprova_pelo_nome_do_modulo`, `dependencias_de_producao_ficam_so_em_wyd_sim` e
  `guarda_de_dependencia_reprova_driver_e_dependencia_extra`.
- **Risco:** baixo — guarda de arquitetura, sem regra de jogo.

## Módulos removidos na `C0`

- `observability`: saiu do core; métrica é do `wyd-server` (decisão A de 2026-12-14).
- `validation`: saiu do core; validação vira erro tipado na borda de cada regra.

## Matriz `C0` — regra → módulo → teste → fonte

| Regra | Módulo | Teste | Fonte |
|---|---|---|---|
| Tick determinístico e ordem do ECS | `aplicacao/tick`, `sistema`, `modelo/mundo` (compat. `entities`/`tick`) | `tests/unidade/tick.rs` + inline | `H` — contrato técnico `RF-CORE-001/002`; manual não define tick |
| Ordem e erro no lote do tick | `aplicacao/tick`, `sistema/{mod,entrada,movimento,combate,habilidade,ia,saida}` | `tests/unidade/tick.rs::{sistemas_rodam_na_ordem_fixa_e_o_resultado_fica_estavel, erro_de_sistema_nao_interrompe_o_lote, tick_liga_relogio_e_eventos_falsos_sem_gravar_persistencia}` | `H` — contrato técnico `RF-CORE-001/002` (`C3`/`C4`) |
| Limites da cena | `dominio/cena` (compat. `scene`) | `tests/unidade/tick.rs::posicao_e_limitada_a_cena` + `tests/unidade/combate.rs::cena_limita_bordas_e_dimensao_zero` | `H` — catálogo de mapas/colisão bloqueado (`RF-CORE-003`) |
| Quatro classes, ficha, estilo e HP/MP | `dominio/personagem` (compat. `classes`) | `tests/unidade/classes.rs` + inline | `deprecated/docs/wyd/classes.md` §1.1 |
| Linhagens | `dominio/habilidade` (compat. `skills`) | `tests/unidade/skills_quests.rs::oitava_guarda_a_linhagem_da_nona` + `linhagem_comportamento` | `deprecated/docs/wyd/skills.md` §1–§2; catálogo das 12 linhagens `H` |
| Skills, degraus, custo, fama, nível e limite de 24 | `dominio/habilidade` (compat. `skills`) | `tests/unidade/skills_quests.rs` + inline | `deprecated/docs/wyd/skills.md` §1–§2; limiares 10ª–12ª vêm da ficha de entrada |
| Quests, progresso e conclusão | `dominio/missao` (compat. `quests`) | `tests/unidade/skills_quests.rs` + inline | Manual de sistemas/quests; conteúdo e recompensa `H` no `wyd-db` |
| Cadeia de dano | `dominio/combate` (compat. `combat`, reexporta `wyd-sim`) | inline `formula_reexportada_e_a_do_sim` + fixtures do sim | `deprecated/docs/wyd/skills.md` §5; `deprecated/crates/wyd-sim/src/formula/damage.rs` §3.2.1 |
| Alcance Chebyshev e durabilidade | `dominio/combate` (compat. `combat`) | inline `dominio::combate` + `tests/unidade/combate.rs` | `H` — sem página de manual; `RF-CORE-004` |
| IA de mob | `dominio/ia` (compat. `ai`) | inline `dominio::ia::decisao::tests` + `tests/unidade/combate.rs::morte_zera_durabilidade_e_encerra_ia` | `H` — política mínima sem página de manual |
| Eventos internos | `porta/eventos`, `adaptador/memoria/barramento`, `sistema/saida` | `tests/unidade/portas.rs` + `tests/unidade/tick.rs::tick_liga_relogio_e_eventos_falsos_sem_gravar_persistencia` | Decisão `C0` de 2026-12-14 (contrato técnico); ligado no tick na `C4` |
| Persistência de entidades | `porta/persistencia`, `adaptador/memoria/repositorio`, `aplicacao/tick` | `tests/unidade/portas.rs` + `tests/unidade/tick.rs::{tick_liga_relogio_e_eventos_falsos_sem_gravar_persistencia, checkpoint_grava_entidades_em_ordem_deterministica, falha_de_persistencia_no_checkpoint_nao_para_as_seguintes, checkpoint_devolve_todas_as_falhas_em_ordem_deterministica}` | Decisão `C0` de 2026-12-14 (`LCORE-02`: checkpoint no release, sem checkpoint periódico); ligado no release na `C4` |
| Contrato C4 de sessão/personagem | `modelo/sessao`, `porta/core_repository`, `aplicacao/sessao` | `tests/unidade/sessao.rs` (15 testes com repositório falso) | `wyd-core-0.1.0.md` §3.2 (`LCORE-02`/`LCORE-04`, `RF-CORE-006`), implementado em 2026-12-16 |
| Relógio e instante do tick | `porta/relogio`, `adaptador/memoria/relogio`, `sistema/entrada` | `tests/unidade/portas.rs::relogio_em_memoria_avanca_sem_relogio_real` + `tests/unidade/tick.rs::tick_liga_relogio_e_eventos_falsos_sem_gravar_persistencia` | `H` — contrato técnico `RF-CORE-001` (`C4`) |

## Árvore de código e de teste

```text
crates/wyd-core/src/
├── lib.rs
├── tick/mod.rs         # fachada de compatibilidade
├── aplicacao/{mod,sessao,tick}.rs
├── sistema/{mod,entrada,movimento,combate,habilidade,ia,saida}.rs
├── adaptador/memoria/{mod,barramento,relogio,repositorio}.rs
├── porta/{mod,core_repository,eventos,persistencia,relogio}.rs
├── modelo/
│   ├── mod.rs
│   ├── id.rs
│   ├── atributos.rs
│   ├── posicao.rs
│   ├── mundo.rs
│   ├── sessao.rs
│   └── sorteio.rs
├── dominio/
│   ├── mod.rs
│   ├── personagem/{mod,classe,linhagem,progressao}.rs
│   ├── combate/{mod,ataque,defesa,morte}.rs
│   ├── habilidade/{mod,alvo,custo,efeito}.rs
│   ├── missao/{mod,estado}.rs
│   ├── cena/{mod,area}.rs
│   └── ia/{mod,percepcao,decisao}.rs
├── ai/mod.rs           # compatibilidade
├── classes/mod.rs      # compatibilidade
├── combat/mod.rs       # compatibilidade
├── entities/mod.rs     # compatibilidade
├── quests/mod.rs       # compatibilidade
├── scene/mod.rs        # compatibilidade
└── skills/mod.rs       # compatibilidade
crates/wyd-core/tests/
├── unidade.rs
└── unidade/
    ├── classes.rs
    ├── combate.rs
    ├── guardas.rs
    ├── portas.rs
    ├── sessao.rs
    ├── skills_quests.rs
    └── tick.rs
```

*Página de arquitetura. As unidades existem em `crates/wyd-core/src/` (57 `.rs`, 2715 linhas, 74 funções `pub fn`, maior `aplicacao/sessao.rs` com 242 linhas, 20 blocos `#[test]` em `src/`, 1 alvo `unidade` com 7 assuntos e 8 arquivos de teste com 2096 linhas, e 68 testes verdes no crate: 20 lib + 48 unidade; `tick.rs` 12, `portas.rs` 4, `guardas.rs` 6 e `sessao.rs` 15; números em `planejamento-0.1.0/wyd-core/docs/planos/metricas.md`); o plano de camadas está concluído, o contrato C4 `CoreRepository`/`UnitOfWork` foi implementado em 2026-12-16, `C5` está bloqueada por `LPRT-03`/captura e catálogo/curadoria do `wyd-db`, não há próximo item desbloqueado no `wyd-core`, e a prova de fio continua bloqueada por `LPRT-03`.*
