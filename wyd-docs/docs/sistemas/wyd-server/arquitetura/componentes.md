> Pergunta: "quais unidades de código o `wyd-server` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-server`
> Dono: equipe do wyd-server

**Estado:** vigente (2026-12-16); `R0` e `R1` corrigiram prontidão/controle e provaram o login nos dois canais, `R2` extraiu o domínio puro, `R3` criou casos de uso e portas, `R4` moveu os adaptadores para `src/adaptador/`, separou `src/infra/` e `src/bootstrap/` e ligou o `wyd-core` na composição, `R5` deixou `bootstrap/contas`, o healthcheck `--ready` e o Compose com os dois canais/contas/DSN de entrega, e `R6` provou na stack real o login correto/errado nos dois canais, health/ready/métricas e controle kick/broadcast 200 de dentro da rede, o monitoramento do portal sem “Não medido”; a `R7` fechou o teste de importação entre camadas e provou por nome a guarda de 300 linhas, revisando `.env.example` e páginas; em 2026-12-16, `bootstrap/composicao` ligou `Simulacao::checkpoint` ao release de sessão via `CheckpointDeSessao`/`CheckpointPostgres` (sobre o adaptador C4 real, com dublês nos testes), e o login CPSock passou a abrir/liberar sessão persistida via `RepositorioSessao`/`SessoesDoCanal`/`SessaoPostgres`; o release com personagem selecionado sem checkpoint/posição devolve `CheckpointAusente`/`CheckpointSemPosicao` (log `result=encerrada motivo=persistência de sessão`), o teste `bootstrap::servicos::testes` prova o checkpoint real no mesmo `SessaoPostgres` do CPSock, e os testes PostgreSQL reais `tests/sistema/sessao_pg.rs` (inclui `release_real_do_cpsock_persiste_posicao_pelo_checkpoint` e `release_real_sem_posicao_persistida_devolve_diagnostico_explicito`) e `tests/sistema/sessao_processo_pg.rs` (processo real + cliente CPSock via TCP) rodam sob `pg`; o e2e `tests/e2e/login_com_dsn.rs` foi exercitado num Compose descartável com PostgreSQL e DSN (sessão viva, personagem consultado pelo adaptador de produção e release `disconnect`, sem `sleep`). Em 2026-12-16 o fluxo CPSock de seleção de personagem e entrada em cena foi fechado: `CNFAccountLogin` leva a lista da conta, `CharacterLogin` (20/36 B) grava `character_id` na sessão e devolve `CNFCharacterLogin` (1832 B) + `CreateMob` (232 B), com `dominio/encodacao.rs` em `CP1252` estrito, `resposta_selecao.rs`/`selecao.rs` no CPSock e `listar_personagens` no `wyd-db`/`RepositorioSessao`; `tests/e2e/login_com_dsn.rs` provou o fluxo completo em Compose descartável com PostgreSQL real (sem `sleep`). Todos os `.rs` de `src/` têm até 300 linhas (81 arquivos, 10129 linhas, 109 funções públicas, 22 arquivos de teste, 189 testes verdes com `pg` desligado e 196 com `--features pg`, 7 de sistema; `V`, 2026-12-16). `LCLI-03`/`LPRT-03`/`LPRT-06` fecharam como decisão de escopo/registro; a captura real do `WYD.exe` segue evidência operacional pendente.

## `bootstrap` (`bootstrap::{configuracao,composicao,processo,servicos}`)

- **Responsabilidade:** ler ambiente, montar sondas/serviços e compor o processo do canal; `main` só chama `bootstrap::processo::subir()`.
- **API:** pública: `processo::subir`, `composicao::{Erro, executar_em, FilaEntrega, MotorDoCanal}` e `MotorDoCanal::{do_canal, spawn, avancar, ticks, resumo, liberar_sessao}` (também `Clone` e `CheckpointDeSessao`); interno do bootstrap: `configuracao` (ambiente, `Login`/`Credenciais`, sondas `--health`/`--ready`), `contas::preparar` (arquivo de contas de dev), `processo::controle_do_processo` e `servicos::{preparar_persistencia, subir_login, subir_game, subir_delivery, subir_metricas}`; `preparar_persistencia` monta `SessaoPostgres`/`CheckpointPostgres` quando `WYD_DB_URL_GAME` está presente, liga sessão e checkpoint ao mesmo adaptador C4 e injeta `RelatorioDePosicoes` por sessão no CPSock (sem DSN, adaptadores em memória); `bootstrap::servicos::testes::bootstrap_usa_checkpoint_real_sobre_o_mesmo_sessao_postgres` prova o compartilhamento do `Arc<SessaoPostgres>`, do checkpoint real e do relatório na montagem.
- **Invariantes:** um binário; um processo por canal; nenhum crate vira binário próprio; sem estado global entre canais; `bootstrap/composicao` é o único ponto que liga o `wyd-core` (`Simulacao` com `Cena` 0×0 até o catálogo de mapas) e avança um tick no boot e um por conexão no harness, drenando e descartando os eventos do barramento no boot e a cada avanço (`iniciar` usa `avancar`) para o barramento não crescer (o tick publica `tick` em `saida`), sem gravar entidades no tick; a gravação de entidades é somente o checkpoint explícito de `Simulacao::checkpoint` no release da sessão (`LCORE-02`); no harness, o release de cada conexão concluída e o shutdown chamam esse checkpoint via `liberar_sessao`, e `MotorDoCanal::spawn` insere entidade no mundo compartilhado; o teste de dublê `tick_nao_grava_e_release_grava_checkpoint_com_duble` prova zero chamadas a `salvar` no boot e em 100 avanços e uma única gravação no release (o `PersistenciaFalsa` faz o papel do adaptador real); `SessoesDoCanal::liberar_sessao` recebe `CheckpointDeSessao` opcional (`com_checkpoint`) e aciona o checkpoint antes de liberar o repositório (mesmo em falha do checkpoint), com `CheckpointPostgres` ligando o release ao caso de uso do core/C4; mundo vazio é no-op no core, sem chamar a porta, mas sessão com personagem selecionado e checkpoint ausente ou sem posição da própria sessão (recorte `RelatorioDePosicoes`; `com_checkpoint` sem recorte usa a contagem global em dublês) devolve `ErroSessaoPersistida::CheckpointAusente`/`CheckpointSemPosicao` (nunca sucesso silencioso), e falha vira `Erro::Persistencia`/`ErroSessaoPersistida::Checkpoint`; `executar_em` aguarda tarefas em voo e drena a fila também ao propagar falha de checkpoint; `bootstrap/contas` prepara `login:hash-argon2id` no start sem sobrescrever arquivo existente e nunca grava/loga a senha em claro; com o login ligado, falha de preparo mantém o login fora e `/ready` em 503.
- **Depende de:** `wyd-net`, `wyd-core`, `wyd-db` (adapter), `adaptador/`, `infra/` e `lifecycle/`; a configuração é lida em `bootstrap/configuracao.rs`.
- **Testes:** `bootstrap::composicao::testes` (7 testes: fila, motor determinístico, consumo de eventos sem acúmulo no boot e em 100 avanços, e 3 de checkpoint do release com dublê de `PortaDePersistencia`: zero gravações no boot e em 100 ticks com uma gravação só no release, no-op em mundo vazio e falha vira `Erro::Persistencia`; `SessoesDoCanal` com checkpoint em `aplicacao::sessao_persistida::testes`), `bootstrap::contas::testes` (6 casos de preparo de contas), `bootstrap::configuracao::testes` (parsing das sondas), `bootstrap::processo::testes`, `bootstrap::servicos::testes` (montagem real do checkpoint no mesmo `SessaoPostgres`, injeção de `RelatorioDePosicoes` e caminho sem DSN em memória), `tests/e2e/composicao.rs` (ticks e shutdown), `tests/e2e/processo.rs` (`event=start` com `core_tick=1`, restart e `/ready`); guarda de módulos/core em `tests/contrato/adaptadores.rs`, guarda de importação em `tests/contrato/importacao.rs` e contrato de Compose/Dockerfile em `tests/contrato/monitoramento.rs`.
- **Risco:** alto — é a topologia.

## `dominio`

- **Estado:** extraído na `R2` (2026-12-15); os antigos `channel/mod.rs` e `feature_flags.rs` saíram e a leitura de ambiente ficou em `bootstrap/configuracao.rs`.
- **Responsabilidade:** regras puras de canal/feature flags, sessão, login, controle, entrega e `encodacao` (nomes em `CP1252` com `\0`, caractere fora da tabela recusado, nome de conta truncado em 16 B e nome de personagem estrito).
- **Limite:** sem `tokio`, `sqlx`, `std::env`, socket, HTTP ou arquivo; a guarda `tests/contrato/dominio.rs` reprova a borda e `tests/contrato/importacao.rs` reprova import de `crate::` fora da camada.
- **Testes:** 20 testes unitários em `src/dominio/{canal,sessao,login,controle,entrega}.rs` mais os testes de `dominio/encodacao.rs` e do CPSock (`testes_resposta.rs`/`testes_selecao.rs`).
- **Risco:** médio — regra sem IO, base para `R3`/`R4`.

## `aplicacao`

- **Estado:** extraída na `R3` (2026-12-15); os adaptadores em `adaptador/` chamam estes casos de uso.
- **Responsabilidade:** autenticar conta, gerenciar sessão persistida, executar controle, drenar entrega e publicar status, orquestrando `dominio` e `porta`.
- **Limite:** não conhece listener TCP, rota HTTP, driver SQL nem adaptador concreto (`tests/contrato/dominio.rs` reprova `tokio`/`sqlx`/bordas e `tests/contrato/importacao.rs` guarda imports de `crate::` só para `dominio`/`porta`).
- **API:** `autenticar_conta::executar`; `sessao_persistida::{SessoesDoCanal, SessaoAberta, ErroSessaoPersistida}` com `abrir_para_login`, `selecionar_personagem` e `liberar_sessao`; `ExecutarControle::nova/executar`; `drenar_entrega::executar`; `PublicarStatus::nova/executar` e `corpo_status`.
- **Testes:** 20 testes unitários com dublês, sem socket nem banco, em `src/aplicacao/*.rs` (login/versão inválida, controle com fila/auditoria falsas e erros, dreno com lote/erro, status com métricas falsas e 8 de sessão persistida: abertura, seleção, leitura, liberação, erros e checkpoint no release).
- **Risco:** médio — orquestração sem IO.

## `porta`

- **Estado:** extraída na `R3` (2026-12-15); contratos internos com os adaptadores de `adaptador/` e `infra/` injetados.
- **Responsabilidade:** `FonteContas`, `RepositorioEntrega`, `RepositorioSessao`, `FilaControle`/`AuditoriaControle`, `Relogio` e `Metricas`.
- **Limite:** não expõe `sqlx`, socket, ambiente nem token (`tests/contrato/dominio.rs`).
- **Implementações atuais:** `adaptador::saida::arquivo::Contas` (`FonteContas`), `adaptador::saida::postgres::Dreno` (`RepositorioEntrega`), `adaptador::saida::postgres::SessaoPostgres` (`RepositorioSessao`), `adaptador::saida::postgres::CheckpointPostgres` (`PortaDePersistencia` do core e `RelatorioDePosicoes`), `bootstrap::composicao::MotorDoCanal` (`CheckpointDeSessao`), `adaptador::saida::memoria::MemoriaControle` (`FilaControle`/`AuditoriaControle`), `infra::metricas::RelogioSistema` (`Relogio`) e `infra::metricas::ServiceMetrics` (`Metricas`).
- **Testes:** guarda de módulos e bordas em `tests/contrato/dominio.rs` e de importação em `tests/contrato/importacao.rs`.
- **Risco:** baixo — contrato sem IO.

## `adaptador`

- **Estado:** movido na `R4` (2026-12-15); os antigos módulos de topo `login`, `control`, `health`, `delivery`, `capture`, `peer`, `composition` e `metrics` saíram.
- **Entrada:** `adaptador::entrada::cpsock::{mod,servidor,leitura,resposta,resposta_selecao,selecao}` (login CPSock + seleção/entrada em cena), `adaptador::entrada::http::{mod,saude,controle,metricas}` (`/health`, `/ready`, `/serv00.htm`, `/internal/v1/control`, `/metrics`).
- **Saída:** `adaptador::saida::arquivo::{mod,contas}` (contas e hash argon2id), `adaptador::saida::memoria::{mod,controle}` (fila/auditoria em memória), `adaptador::saida::postgres::{mod,entrega,sessao,checkpoint}` (dreno `ops.delivery_queue`, `SessaoPostgres` e `CheckpointPostgres` sobre o contrato C4 do `wyd-db`).
- **Captura:** `adaptador::captura::ecap` (`config`, `tipos`, `escuta`, `sessao`, `relatorio`, `tempo`, `hash`, `wydcap/{mod,formato,gravador,leitura,testes}`) e `adaptador::captura::peer` (`wyd-peer-a1`).
- **Invariantes:** adaptador só traduz IO; regra em `dominio/`/`aplicacao/`; bytes do login CPSock e do ECAP preservados; após o login, `selecao::manter` tolera frame malformado/header-only sem resposta e, para `CharacterLogin` válido, grava `character_id` na sessão e responde `CNFCharacterLogin` + `CreateMob` (`CharacterLoginFail` para slot inválido); teto de 300 linhas verificado por `tests/contrato/adaptadores.rs` (reprova pelo nome do módulo) e grafo de importação em `tests/contrato/importacao.rs`.
- **Risco:** médio — bordas de rede, arquivo e banco.

## `infra`

- **Estado:** extraída na `R4` (2026-12-15); substitui o antigo `observability` e o antigo `metrics`.
- **Responsabilidade:** `infra::log::redigir_linha` (metadados sem payload/senha/PIN/token) e `infra::metricas::{ServiceMetrics, RelogioSistema}`.
- **API:** `ServiceMetrics::{new, com_relogio, render}`; `RelogioSistema`; implementa `porta::metricas::Metricas` (`registrar_status_servido`, `registrar_health_verificado`) e usa `porta::relogio::Relogio`.
- **Invariantes:** amostra com instante; uptime vem do relógio injetado; sem série no banco; sem PII/payload em log.
- **Testes:** `infra::metricas::testes` (inclui `uptime_usa_relogio_injetado`), `infra::log::testes` (redação), contrato `monitoramento`, integração `http_status::serv00_com_metricas_conta_leitura_no_adapter_real`.
- **Risco:** baixo.

## `canal` (`dominio::canal`)

- **Responsabilidade:** validar grupo/canal (`0..=9`, `1..=10`), calcular bind padrão das sondas e interpretar feature flags.
- **API:** `Canal::{novo, group_id, channel, bind_padrao}`; `FeatureFlags::{de_texto, with_tokens, is_enabled}`.
- **Invariantes:** canal 0 não é processo; um processo por canal; token `-`/`!` desliga; `with_tokens` aceita lista explícita.
- **Depende de:** nenhum crate de IO; `bootstrap/configuracao` lê `WYD_SERVER_GROUP_ID`, `WYD_SERVER_CHANNEL` e `WYD_SERVER_FEATURES`.
- **Testes:** `dominio::canal::testes`; e2e `login_dois_canais` sobe processos dos canais 1 e 2 com portas distintas e prova login/recusas, health/ready/métricas e controle isolados nos dois canais.
- **Risco:** alto.

## `health` (`adaptador::entrada::http::{mod,saude,metricas}`)

- **Responsabilidade:** `GET /health` e `GET /ready` com semântica de prontidão; `/serv00.htm` publica pelo caso de uso `PublicarStatus`; `/metrics` expõe Prometheus.
- **API:** `saude::{avaliar, avaliar_com_metricas, alvo_sonda, sondar, status_ok, Prontidao, Resposta}`; `Prontidao::{nova, marcar, esta_pronta}`; `servir_com_controle_estado(endereco, prontidao, contagens, controle, metricas)` em `adaptador::entrada::http`; `saude::sondar_prontidao` (crate) consulta `/ready` para o `--ready`.
- **Invariantes:** `/health` responde 200 com o processo vivo; `/ready` responde 200 somente quando todas as partes habilitadas do bootstrap marcaram prontidão (hoje: listeners TCP de login, jogo e métricas; banco e critério de tick entram com a `C5`, embora o tick do core já rode na composição) e 503 sem detalhe interno; `/serv00.htm` mantém um número por linha e alimenta `wyd_status_requests_total` via `Metricas`; o Dockerfile usa `HEALTHCHECK --ready`, então o container reprova enquanto faltar listener habilitado.
- **Depende de:** `wyd-net` (sonda), `bootstrap`, `aplicacao::publicar_status` e `porta::metricas`.
- **Testes:** `adaptador::entrada::http::saude::testes` (inclui `sonda_ready_consulta_ready_e_reprova_503`), `metricas::testes`; `tests/integracao/http_status.rs` (inclui `serv00_com_metricas_conta_leitura_no_adapter_real`); e2e `ready_sobe_quando_listeners_habilitados_estao_abertos`, `ready_reprova_quando_listener_habilitado_falha_ao_subir` e `login_dois_canais` (health/ready/métricas 200 nos dois canais); contrato `compose_configura_dois_canais_com_contas_e_healthcheck_real` e `compose_liga_metricas_do_portal_e_controle_dos_dois_canais`.
- **Risco:** médio.

## `control` (`adaptador::entrada::http::controle` + `adaptador::saida::memoria`)

- **Estado:** implementado em `crates/wyd-server/src/adaptador/entrada/http/controle.rs` (255 linhas) e `src/adaptador/saida/memoria/controle.rs` com fila em memória (`MemoriaControle`, portas `FilaControle`/`AuditoriaControle`) e caso de uso `aplicacao::executar_controle`; o Compose já aponta para os dois canais e `/internal/v1/control` aceita `kick`/`broadcast`; o loop de sessão ainda não consome a fila.
- **Responsabilidade:** endpoint `POST /internal/v1/control` para kick/broadcast do `wyd-admin`.
- **API:** `Controle::atender(bruto) -> 200 {delivered_to} | 400 | 401 | 403 | 404 | 405 | 413 | 503`; `ExecutarControle::nova/executar`.
- **Invariantes:** segredo `WYD_SERVER_CONTROL_TOKEN`; 401 sem ele; 503 se a fila falhar; sem ack, sem escrita no admin. Com `-control` em `WYD_SERVER_FEATURES`, o bootstrap passa `Controle::desabilitado()` e nenhum comando é aceito (401 mesmo com token).
- **Depende de:** `wyd-net`; regra pura em `dominio::controle`; `aplicacao::executar_controle`; portas em `porta::controle`; token lido de `WYD_SERVER_CONTROL_TOKEN` em `Controle::do_ambiente`.
- **Testes:** `adaptador::entrada::http::controle::testes`, `dominio::controle::testes`, `aplicacao::executar_controle::testes`, `tests/integracao/controle_http.rs`, e2e `control_desligado_recusa_mesmo_com_token` e `login_dois_canais` (kick/broadcast 200 e token errado 401 nos dois canais), contrato `compose_liga_metricas_do_portal_e_controle_dos_dois_canais`; na R6, kick/broadcast também responderam 200 de dentro da rede nos dois processos da stack.
- **Risco:** alto — superfície administrativa.

> Nota R0/R1/R2/R4 (2026-12-15): as reservas de uma linha `config` e `auth` foram removidas; a
> configuração de processo mora em `bootstrap/configuracao.rs` e `dominio::canal` (`FeatureFlags`), e o
> segredo do controle em `adaptador/entrada/http/controle` + `dominio::controle`. `FEATURE_CONTROL` é
> consultada em `bootstrap::processo::controle_do_processo`.

## `login` (`adaptador::entrada::cpsock` + `adaptador::saida::arquivo` + `dominio::{login,sessao}` + `aplicacao::autenticar_conta`)

- **Responsabilidade:** atender `_MSG_AccountLogin` no CPSock e decidir aceite/recusa com a regra pura do domínio e o caso de uso de autenticação.
- **API:** `cpsock::{servir, servir_listener, atender}`; `servir`/`servir_listener` recebem `Arc<dyn FonteContas>` e `Option<SessoesDoCanal>`; `adaptador::saida::arquivo::Contas` implementa `FonteContas`; `dominio::login::{validar_versao, normalizar_login, Recusa, Desfecho}`; `dominio::sessao::{Sessao, ErroSessao}`; `dominio::encodacao::{codificar_nome, preencher_nome_truncado}`; `aplicacao::autenticar_conta::{executar, PedidoLogin, ErroAutenticacao}`; `resposta_selecao::{corpo_cnf, corpo_cena, corpo_mob}` e `selecao::manter`.
- **Invariantes:** gate de versão estrito; senha errada e conta inexistente respondem o mesmo `AlreadyPlaying` header-only; sessão só abre com login não vazio; conexão de recusa fica aberta na janela de erro; bytes medidos do legado, sem handshake inventado. Com `SessoesDoCanal` injetado, o login aceito abre a sessão persistida antes do CNF (falha vira `Erro::Persistencia` e não publica CNF), lista os personagens da conta no `CNFAccountLogin` e libera com `ReleaseReason::Disconnect` ao fim da conexão; a seleção `CharacterLogin` grava `character_id` na mesma sessão, emite `CNFCharacterLogin` (`ID 30000`) + `CreateMob` (`CreateType=2`, `HEADER.ID=30000`, `client_id` determinístico) e usa `CP1252` estrito nos nomes.
- **Depende de:** `wyd-protocol`, `argon2`/`password-hash` em `adaptador/saida/arquivo/contas`; leitura de `WYD_SERVER_CPSOCK_BIND`/`WYD_SERVER_ACCOUNTS` em `bootstrap/configuracao` e `bootstrap/servicos`; `porta::contas` e `porta::repositorio_sessao`.
- **Testes:** `dominio::{login,sessao,encodacao}::testes`, `aplicacao::autenticar_conta::testes`, `adaptador::entrada::cpsock::testes` (inclui recusa tipada e caminhos de erro), `adaptador::entrada::cpsock::testes_sessao` (6 testes com dublê de sessão), `testes_resposta.rs` (85 linhas) e `testes_selecao.rs` (254 linhas; 20 testes CPSock no total, incluindo seleção/entrada em cena pelo fio e `CharacterLoginFail`), `tests/e2e/login_do_binario.rs`, `tests/e2e/login_dois_canais.rs` e `tests/e2e/login_com_dsn.rs` (fluxo completo com DSN real).
- **Risco:** alto — porta de entrada do cliente.

## `sessao` (`porta::repositorio_sessao` + `porta::checkpoint` + `aplicacao::sessao_persistida` + `adaptador::saida::postgres::{sessao,checkpoint}`)

- **Estado:** persistência real ligada ao login CPSock e checkpoint de release ligado ao adaptador C4 real, provado pelo release real de `SessoesDoCanal` em 2026-12-16.
- **Responsabilidade:** resolver conta por login normalizado, abrir/consultar/selecionar/liberar sessão e carregar personagem no contrato C4 do `wyd-db`; com DSN, o login aceito grava `game.session` e libera com `released_at`/motivo no fim da conexão; no release, `SessoesDoCanal` aciona `CheckpointDeSessao` para gravar entidades/posição via `Simulacao::checkpoint` + `SaveCharacterPosition`.
- **API:** `RepositorioSessao` (`conta_por_login`, `abrir_sessao`, `selecionar_personagem`, `liberar_sessao`, `carregar_sessao`, `carregar_personagem`); `CheckpointDeSessao::executar` devolve `RelatorioCheckpoint { gravadas }` e `RelatorioDePosicoes::{gravadas_da_sessao, limpar_sessao}` dá o recorte por sessão e a limpeza no release; `SessoesDoCanal::{nova, com_checkpoint, com_checkpoint_e_relatorio, abrir_para_login, selecionar_personagem, liberar_sessao}`; `SessaoPostgres::{conectar, abrir, de}` e `url_do_ambiente`; `CheckpointPostgres::{nova, vincular, limpar_sessao}`; `AdaptadorCore::conta_por_login` no `wyd-db`.
- **Invariantes:** ausência de DSN mantém o login sem persistência (e2e existente preservado); DSN configurada com falha de conexão/gravação impede publicar o CNF; `SessaoPostgres::abrir` usa pool preguiçoso e runtime multi-thread próprio, então banco indisponível mantém o listener de login e o cliente recebe o encerramento sem CNF (`Erro::Persistencia` no log), URL inválida devolve erro sem DSN e falha de leitura no diagnóstico propaga sem mascarar a liberação; `CheckpointPostgres` é vinculado a sessão/conta/personagem (`vincular`), liga o checkpoint ao caso de uso do core/C4 e conta em `RelatorioDePosicoes` as posições gravadas por sessão; no release, `SessoesDoCanal` chama `limpar_sessao` e `CheckpointPostgres` remove os alvos e a contagem da sessão liberada sem afetar as demais, inclusive quando o repositório falha; sessão com personagem selecionado e checkpoint ausente ou com zero posições da própria sessão vira `ErroSessaoPersistida::CheckpointAusente`/`CheckpointSemPosicao`, falha do checkpoint vira `ErroSessaoPersistida::Checkpoint` e o repositório ainda é liberado; SQL e transação ficam no contrato C4 do `wyd-db`.
- **Testes:** `aplicacao::sessao_persistida::testes` (8 com dublê, incluindo checkpoint com sucesso/falha) e `aplicacao::sessao_persistida::testes_limpeza` (2 com dublê, limpeza no release com sucesso e com erro do repositório), `adaptador::saida::postgres::sessao::testes` (3 sem banco), `adaptador::saida::postgres::checkpoint::testes` (3 sem banco, incluindo `limpar_sessao` preservando outra sessão), `tests/sistema/sessao_pg.rs` (feature `pg`, PostgreSQL 17 real: 4 verdes, abre/consulta/seleciona/libera, confere `game.session`, prova que 100 ticks com entidade vinculada não alteram `game.character` antes do release e que o checkpoint explícito grava a posição no release em `ticks_com_entidade_vinculada_nao_gravam_antes_do_release_e_checkpoint_grava_no_release`, grava `game.character.pos_x/pos_y/version` pelo release real de `SessoesDoCanal` com personagem selecionado, entidade via `MotorDoCanal::spawn` e `CheckpointPostgres`/`AdaptadorCore` reais em `release_real_do_cpsock_persiste_posicao_pelo_checkpoint`, e devolve `CheckpointSemPosicao` em `release_real_sem_posicao_persistida_devolve_diagnostico_explicito`, inclusive com outra sessão real no mundo) e `adaptador/entrada/cpsock/testes_sessao.rs` (6 testes, incluindo `CheckpointAusente`/`CheckpointSemPosicao` chegando ao CPSock) e `tests/sistema/sessao_processo_pg.rs` (feature `pg`: 3 verdes com binário real + cliente TCP + PostgreSQL 17, cobrindo sessão/release `disconnect`, gravação recusada sem CNF e banco indisponível sem CNF) e `tests/e2e/login_com_dsn.rs` (1 verde com servidor já em execução: sessão viva, personagem consultado pelo `SessaoPostgres` e release `disconnect`, sem `sleep`).
- **Risco:** médio — persistência na porta de entrada do cliente.

## `delivery` (`adaptador::saida::postgres` + `dominio::entrega` + `aplicacao::drenar_entrega`)

- **Responsabilidade:** drenar `ops.delivery_queue` fora do tick como papel `wyd_game`, por passagens com intervalo e lote.
- **API:** `Config::do_ambiente`; `Dreno::{conectar, uma_passagem, servir}`; `Dreno` implementa `porta::repositorio_entrega::RepositorioEntrega`; `aplicacao::drenar_entrega::executar`.
- **Invariantes:** ausência de DSN não derruba o processo; lote efetivo é sempre positivo; erro de conexão não derruba as sondas; erro de repositório é redigido sem DSN; SQL fica em `wyd-db::porta::entrega`.
- **Depende de:** `wyd-db`, `sqlx`, `tokio` no adaptador; `dominio::entrega` e `porta::repositorio_entrega` na regra/porta.
- **Testes:** `dominio::entrega::testes`, `aplicacao::drenar_entrega::testes` (dublê, sem banco), `adaptador::saida::postgres::entrega::tests::*` (config e parada) e `tests/sistema/delivery_pg.rs` (PG).
- **Risco:** médio — worker de persistência.

## `lifecycle`

- **Responsabilidade:** sinais e parada graciosa do processo (`aguardar_ctrl_c`, `parar_agora`); a composição e os serviços usam `tokio::sync::watch`.
- **API:** `aguardar_ctrl_c(parar)`, `parar_agora(&parar)`.
- **Invariantes:** `SIGTERM`/`Ctrl+C` drena e persiste, sem perda silenciosa; `WYDDB-021` dona da sequência.
- **Depende de:** `tokio` (watch/sinal); usado por `bootstrap::servicos` e `bootstrap::composicao`.
- **Testes:** `lifecycle::testes::parada_imediata_publica_no_watch`; e2e `tests/e2e/composicao.rs` e `tests/e2e/processo.rs`.
- **Risco:** alto.

## `capture` (`adaptador::captura::ecap` e `adaptador::captura::peer`)

- **Responsabilidade:** endpoint local de captura `.wydcap` em loopback, separado de `EPROD`; peer de A1 (`wyd-peer-a1`).
- **API:** `ecap::{capturar, validar_listen, validar_peer, dentro_de_repositorio, verificar, agora_utc, sha256_hex, Cabecalho, Gravador, Comando, Config, Erro, Estado, Evento, Resumo}`; `ecap::wydcap::{DIR_C2S, DIR_S2C}`; `peer::{servir, Pronto, PROCEDENCIA}`. O `wyd-captura` em `wyd-client/tools/` consome essa API depois da `R7` (os imports antigos `wyd_server::capture` foram corrigidos).
- **Invariantes:** escuta só em loopback; peer de A1; sem produção; handshake mínimo local; gravação `.wydcap` v1 verificável.
- **Depende de:** `wyd-protocol`, `wyd-net`.
- **Testes:** `adaptador::captura::ecap::*::testes` (inclui 4 casos de erro de `wydcap`: versão, cabeçalho e registro truncados e CRC), `adaptador::captura::peer::testes`, `tests/integracao/ecap.rs`, `tests/integracao/peer_a1.rs`; captura real (`LCLI-03`, `LPRT-03`, `LPRT-06`) continua bloqueada por `WYD.exe` real.
- **Risco:** médio.

## Árvore de código e de teste

```text
src/
├── dominio/             # canal, sessao, login, controle, entrega e encodacao CP1252 (puro)
├── aplicacao/           # autenticar_conta, sessao_persistida, executar_controle, drenar_entrega, publicar_status
├── porta/               # contas, repositorio_entrega, repositorio_sessao, checkpoint, controle, relogio, metricas
├── adaptador/
│   ├── entrada/
│   │   ├── cpsock/      # servidor, leitura, resposta, resposta_selecao, selecao e testes
│   │   └── http/        # mod, saude, controle e metricas
│   ├── saida/
│   │   ├── arquivo/     # contas e hash de senha
│   │   ├── memoria/     # fila e auditoria de controle
│   │   └── postgres/    # dreno de entrega, SessaoPostgres e CheckpointPostgres
│   └── captura/
│       ├── ecap/        # config, tipos, escuta, sessao, relatorio, tempo, hash, wydcap
│       └── peer/        # peer A1
├── bootstrap/           # configuracao, contas, composicao (core), processo e servicos
├── infra/               # log redigido e metricas/relogio
├── lifecycle/           # sinais e parada
├── status.rs            # sonda UDP e fachada de status
└── bin/                 # ECAP e peer A1
tests/
├── contrato/            # status, monitoramento, dominio, adaptadores (arvore, core, teto) e importacao
├── integracao/          # controle_http, http_status, ecap, peer_a1
├── sistema/             # delivery_pg, sessao_pg, sessao_processo_pg
├── suporte/             # login_comum (cliente CPSock dos testes)
└── e2e/                 # processo, composicao, login_do_binario, login_dois_canais, login_com_dsn, login_comum
```

*Página de arquitetura. As unidades existem em `crates/wyd-server/src/` (82 `.rs`, 10339 linhas, 110 funções públicas,
22 arquivos de teste; 192 testes verdes com `pg` desligado e 200 com `--features pg`, 8 de sistema; `V`, 2026-12-16;
seleção/entrada em cena e limpeza no release incluídas); `/internal/v1/control`
aceita kick/broadcast, mas o comando ainda não é aplicado à sessão de jogo. As reservas `config` e `auth`
saíram na R0; o domínio puro foi extraído na R2; a aplicação e as portas na R3; adaptadores, `infra/`,
`bootstrap/` e a ligação do `wyd-core` na R4.*

## Rotas, sondas e flags (R0, 2026-12-15)

Listener das sondas (`WYD_SERVER_HEALTH_BIND`):

| Rota | Método | Caminho no código | Teste |
|---|---|---|---|
| `/health` | GET | `adaptador::entrada::http::saude::avaliar` → 200 fixo | `adaptador::entrada::http::saude::testes::health_responde_200` |
| `/ready` | GET | `adaptador::entrada::http::saude::avaliar` → 200/503 conforme `Prontidao` | `adaptador::entrada::http::saude::testes::ready_depende_do_estado`, `prontidao_exige_todas_as_partes`, e2e `ready_sobe_quando_listeners_habilitados_estao_abertos` / `ready_reprova_quando_listener_habilitado_falha_ao_subir`; achado R0 corrigido em 2026-12-15: prontidão real dos listeners habilitados (banco/critério de tick na `C5`; o tick do core já roda na composição) |
| `/serv00.htm` | GET | `adaptador::entrada::http::saude::avaliar_com_metricas` → `aplicacao::publicar_status::PublicarStatus` ou `avaliar` puro | `tests/integracao/http_status.rs` (inclui `serv00_com_metricas_conta_leitura_no_adapter_real`), `tests/contrato/status.rs` |
| `/internal/v1/control` | POST | `adaptador::entrada::http::controle::Controle::atender` | `adaptador::entrada::http::controle::testes::*`, `tests/integracao/controle_http.rs`, e2e `control_desligado_recusa_mesmo_com_token`; achado R0 corrigido em 2026-12-15: `bootstrap::processo::controle_do_processo` consulta `FEATURE_CONTROL` |
| outra rota ou método | qualquer | `adaptador::entrada::http::saude::avaliar` → 404/405 | `adaptador::entrada::http::saude::testes::rota_desconhecida_e_metodo_invalido` |

Listener de métricas (`WYD_SERVER_METRICS_BIND`): `GET /metrics` → `adaptador::entrada::http::metricas`;
`adaptador::entrada::http::metricas::testes` cobre a rota e o 404 de outra rota.

Serviços e binários fora das sondas:

| Serviço | Entrada | Caminho no código | Flag | Teste |
|---|---|---|---|---|
| login CPSock | TCP `WYD_SERVER_CPSOCK_BIND` | `bootstrap::servicos::subir_login` → `adaptador::saida::arquivo::Contas` como `FonteContas` → `adaptador::entrada::cpsock::servir_listener` → `aplicacao::autenticar_conta` | `login` | `dominio::{login,sessao}::testes`, `aplicacao::autenticar_conta::testes`, `adaptador::entrada::cpsock::testes::*`, `tests/e2e/login_do_binario.rs`, `tests/e2e/login_dois_canais.rs`, e2e `ready_reprova_quando_listener_habilitado_falha_ao_subir` |
| jogo | TCP `WYD_SERVER_GAME_BIND` | `bootstrap::servicos::subir_game` → bind síncrono → `bootstrap::composicao::executar_em` com `MotorDoCanal` | `game` | `bootstrap::composicao::testes::*`, `tests/e2e/composicao.rs`, `tests/e2e/processo.rs` (`core_tick=1`), e2e `ready_sobe_quando_listeners_habilitados_estao_abertos` |
| drenagem | worker `ops.delivery_queue` | `bootstrap::servicos::subir_delivery` → `adaptador::saida::postgres::Dreno` (implementa `RepositorioEntrega`) → `aplicacao::drenar_entrega` | `delivery` | `dominio::entrega::testes`, `aplicacao::drenar_entrega::testes`, `adaptador::saida::postgres::entrega::tests::*`, `tests/sistema/delivery_pg.rs` (PG) |
| métricas | TCP `WYD_SERVER_METRICS_BIND` | `bootstrap::servicos::subir_metricas` → bind síncrono → `adaptador::entrada::http::metricas::serve_listener` | `metrics` | `adaptador::entrada::http::metricas::testes::*`, e2e `ready_sobe_quando_listeners_habilitados_estao_abertos` |
| ECAP | `wyd-capture-endpoint` em loopback (TCP+UDP na mesma porta) | `adaptador::captura::ecap` | — | `tests/integracao/ecap.rs`; `/serv00.htm` na porta 80 quando a escuta é 8281 |
| peer A1 | `wyd-peer-a1` | `adaptador::captura::peer` | — | `tests/integracao/peer_a1.rs` |
| sonda do container | `--ready` (healthcheck) e `--health` | `adaptador::entrada::http::saude::sondar_prontidao`/`sondar` (via `bootstrap::processo`) | — | `adaptador::entrada::http::saude::testes::sonda_local_troca_bind_de_todas_as_interfaces`, `sonda_ready_consulta_ready_e_reprova_503`, contrato `compose_configura_dois_canais_com_contas_e_healthcheck_real` |
| hash de conta | `--hash-senha <senha>` | `adaptador::saida::arquivo::hash_de_senha` | — | `adaptador::saida::arquivo::contas::testes::*` |

Feature flags lidas de `WYD_SERVER_FEATURES`: `login`, `game`, `metrics`, `control`, `delivery` (todas ligadas por padrão); a leitura fica em `bootstrap/configuracao` e a regra pura em `dominio::canal`; `control` é consultada no `bootstrap::processo` desde 2026-12-15 (achado R0 corrigido). A `R3` ligou o contador existente `wyd_status_requests_total` ao caso de uso `PublicarStatus` em `/serv00.htm` e passou o relógio injetado para o uptime de `ServiceMetrics`; a `R4` moveu os adaptadores e ligou o `wyd-core` em `bootstrap/composicao` (`MotorDoCanal`, tick no boot e por conexão). O login e o controle mantêm os mesmos bytes e respostas.

> Login nos dois canais (R1, 2026-12-15): `tests/e2e/login_dois_canais.rs` sobe dois processos `wyd-server` (`WYD_SERVER_CHANNEL=1` e `2`) com portas efêmeras distintas e o mesmo `WYD_SERVER_ACCOUNTS`; prova `CNFAccountLogin` (2008 B), `AlreadyPlaying` header-only (12 B) para senha errada/conta inexistente, conexão mantida na recusa, sonda header-only de 12 B tolerada sem resposta e fechamento sem resposta para versão fora do gate, INITCODE errado, checksum adulterado, opcode estranho e `Size` abaixo do mínimo. A seleção válida responde `CNFCharacterLogin` + `CreateMob` e foi provada no e2e `login_com_dsn.rs`; `LCLI-03`/`LPRT-03`/`LPRT-06` fecharam como decisão de escopo/registro em 2026-12-16 e a captura real do `WYD.exe` segue evidência operacional pendente. Na R6 (2026-12-15), o mesmo e2e passou a provar `GET /health`, `GET /ready` e `GET /metrics` 200, `kick`/`broadcast` 200 com `delivered_to:1` e token errado 401 nos dois canais; na stack real, os mesmos dois canais autenticaram credencial correta/errada, responderam 200 às sondas/métricas/controle de dentro da rede e o portal respondeu a página de monitoramento 200 sem “Não medido”, com sessão temporária revogada via gateway. O comando de controle continua só enfileirado no processo, sem consumo pelo loop de sessão de jogo.

Variáveis lidas pelo binário ou pelo ECAP: `WYD_SERVER_GROUP_ID`, `WYD_SERVER_CHANNEL`, `WYD_SERVER_HEALTH_BIND`, `WYD_SERVER_CPSOCK_BIND`, `WYD_SERVER_ACCOUNTS`, `WYD_SERVER_LOGIN_USER`, `WYD_SERVER_LOGIN_PASSWORD`, `WYD_SERVER_METRICS_BIND`, `WYD_SERVER_GAME_BIND`, `WYD_SERVER_CONTROL_TOKEN`, `WYD_SERVER_FEATURES`, `WYD_DB_URL_GAME` (dreno e sessão persistida do login; ausente mantém o login sem persistência), `WYD_SERVER_DELIVERY_INTERVAL_MS`, `WYD_SERVER_DELIVERY_BATCH`, `WYD_CAPTURE_SEM_CLIENTE_SECS`, `WYD_CAPTURE_OCIOSO_SECS`, `WYD_CAPTURE_MAX_SESSAO_SECS`. Lidas por Compose ou `wyd-admin`, não pelo binário: `WYD_SERVER_CANAL1_PORT`, `WYD_SERVER_CANAL2_PORT`, `WYD_SERVER_METRICS_CANAL1_PORT`, `WYD_SERVER_METRICS_CANAL2_PORT`, `WYD_SERVER_LOGIN_CANAL1_PORT`, `WYD_SERVER_LOGIN_CANAL2_PORT`, `WYD_SERVER_CONTROL_URLS`. Todas estão em `.env.example` (`V`, 2026-12-15; revisado na `R7`).
