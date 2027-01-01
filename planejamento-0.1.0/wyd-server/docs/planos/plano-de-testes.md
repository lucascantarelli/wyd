> Pergunta: "como o `wyd-server` prova composição, prontidão e encerramento sem perder estado?"
> Público: QA e desenvolvedor do `wyd-server`
> Dono: equipe do wyd-server
> Base: `AGENTS.md` §8; `wyd-server-0.1.0.md` §6; `wyd-protocol/docs/planos/plano-de-testes.md` (molde, não conteúdo)
> Revisado em: 2026-12-23

**Estado:** ativo (2026-12-23); os alvos existem e rodam no workspace.

## Pirâmide e alvos

| Nível | Alvo | O que prova | Dado |
|---|---|---|---|
| Unitário | `src/**` (`#[cfg(test)]`) | canal, token, health, feature flag, validação, recusa tipada do login, regras puras de `dominio/` (inclui escopo/JSON real do controle), casos de uso de `aplicacao/` com dublês (inclui sessão persistida, presença no mundo e `ConsumirControle`), preparo de contas/`--ready`, motor do core na composição, consumo de `wyd_sim::movement::deslocamento` no passo (terreno neutro, cap por eixo, zero, sentido negativo e saturação), passo `Action` no CPSock, visibilidade determinística (fila por sessão, `CreateMob`/`PKInfo`/`RemoveMob`, escritor lento/falho, logout e teleporte) e concorrência de seleção/passo/logout por barreira, registro/consumo de controle e checkpoint do release com dublê/isolamento de sessão liberada | memória |
| Contrato | `tests/contrato.rs` (`status`, `monitoramento`, `dominio`, `adaptadores`, `importacao`) | corpo do `serv00.htm`, sonda UDP, métricas, alvos do Compose, canais/contas/DSN/`--ready` da R5, URLs de métricas do portal e de controle dos canais da R6, fronteira pura de `src/dominio/`, camadas `aplicacao/`/`porta/`, módulos da R4, ligação do core e do `wyd-sim`, teto de 300 linhas em `src/` e grafo de importação entre camadas | arquivo e tabela versionados |
| Integração | `tests/integracao.rs` (`controle_http`, `http_status`, `ecap`, `peer_a1`) | listeners em loopback (`127.0.0.1` e `127.0.0.2` no ECAP, incluindo duas sessões simultâneas), teto de cabeçalho/corpo e timeout de conexão ociosa no HTTP de sondas (`lacunas.md` §27), prazo total do primeiro frame/timeout ocioso do peer, EOF/drenagem de 5 s do ECAP e controle local concorrente com linha limitada (`lacunas.md` §28) | socket local |
| Sistema | `tests/sistema.rs` (`delivery`, `sessao_pg`, `sessao_processo_pg`, `troca_canal_pg`) | dreno de `ops.delivery_queue`, sessão/personagem persistidos, processo real com cliente CPSock via TCP e relogin/checkpoint contra PostgreSQL 17, troca de canal `/srv` 1→2→1, replay durável (inclusive após reinício do destino), recusa de canal desabilitado/incompatível e rollback atômico do consumo em falha de abertura (feature `pg`) | banco com a série |
| E2E | `tests/e2e.rs` (`processo`, `composicao`, `login_do_binario`, `login_dois_canais`, `login_com_dsn`; apoio `suporte/login_comum`) | binário real: `/health`, restart, tick do core no início, login em instância única e nos dois canais com binds `:0` e endereços efetivamente vinculados publicados em `event=start`, login com DSN anexado a processo/Compose, seleção de personagem e entrada em cena pelo fio (`CNFAccountLogin` → `CharacterLogin` → `CNFCharacterLogin` + `CreateMob`), passo `Action` com resultado limitado à cena e `ClientTick` ecoado, sessão persistida e release `disconnect` gravando posição/versão no checkpoint real, além de `/ready`, `/metrics` e controle kick/broadcast nos dois canais | processo filho/servidor |
| Propriedade | (n/a) | — | — |

Fechado em 2026-12-11: quatro alvos. Os dez arquivos soltos viraram assuntos, e cada alvo diz o nível
que ele prova.

**Medido em 2026-12-23 (`V`):** 28 arquivos em `crates/wyd-server/tests/` (alvos `contrato`, `e2e`, `integracao` e `sistema`); `tests/qualidade/dominio.rs` guarda a fronteira pura de `src/dominio/` e as bordas de `aplicacao/`/`porta/` (3 testes da `R3`); `tests/contrato/adaptadores.rs` (5 testes da `R4`/`R5`/`R7` e do passo 6) confere os módulos da árvore (inclui `bootstrap/contas.rs`), `wyd-core` e `wyd-sim` na composição, a ausência dos módulos antigos e reprova qualquer `.rs` de `src/` acima de 300 linhas pelo nome do módulo; `tests/qualidade/importacao.rs` (2 testes da `R7`) guarda o grafo de importação entre camadas e reprova uma árvore sintética com import proibido; `tests/contrato/monitoramento.rs` confere os dois canais, contas, feature flags, DSN `wyd_game` e `--ready` no Compose/Dockerfile, e na `R6` a URL de métricas do portal e as URLs de controle dos dois canais; em 2026-12-17 passou a exigir também `/serv00.htm` do canal 1 na porta 80 (`WYD_SERVER_STATUS_PORT`) e o alias `127.0.0.2:8281` TCP+UDP do canal 2 no override, com `WYD_SERVER_STATUS_PORT=80` no `.env.example` (21 testes de contrato no total); `tests/e2e/login_do_binario.rs` cobre os quatro casos do login CPSock real em instância única; `tests/e2e/login_com_dsn.rs` exercita o login real contra servidor já em execução (Compose/processo) com `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN`, `WYD_E2E_CPSOCK_BIND_CANAL1` e `WYD_E2E_CPSOCK_BIND_CANAL2` (explícitos e distintos), e, quando a conta semeada tem `pin_hash` em `game.account`, envia `AccountSecure` com o PIN de `WYD_SERVER_LOGIN_PIN` antes da seleção (sem esse PIN retorna sem rodar e não zera o hash; `frame_pin` é compartilhado por `tests/suporte/login_comum.rs`), conferindo sessão viva em `game.session`, personagem consultado via `SessaoPostgres`/`carregar_personagem` (`wyd_game`), seleção de `Caçadora` slot 3 pelo fio (`CharacterLogin`), respostas `CNFCharacterLogin` (1832 B) + `CreateMob` (232 B), passo `Action` (resposta com a posição esperada calculada por `passo_esperado` a partir da posição inicial do CNF, `ID=30000` e `ClientTick` ecoado), `game.session.character_id` na mesma sessão e release `disconnect` gravando posição/versão no checkpoint real; a espera fecha a escrita do socket, lê até o EOF do servidor após o release e confere o banco, sem `sleep`; `tests/e2e/login_dois_canais.rs` sobe os canais 1 e 2 como processos distintos, com portas efêmeras e o mesmo arquivo de contas, e prova credencial certa/errada, conta inexistente, seleção tolerada, recusas de estado inválido, health/ready/métricas 200, kick/broadcast 200 e 401 com token errado nos dois canais; `tests/suporte/login_comum.rs` centraliza os helpers de login usados pelos e2e de login e pelo teste de sistema; `tests/e2e/processo.rs` prova `event=start` com `core_tick=1`; `tests/e2e/composicao.rs` prova que cada conexão avança um tick do core e que o restart drena a fila, esperando eventos na fila em vez de `sleep`; `tests/sistema/delivery_pg.rs`, `tests/sistema/sessao_pg.rs`, `tests/sistema/sessao_processo_pg.rs` e `tests/sistema/troca_canal_pg.rs` são os alvos PostgreSQL (feature `pg`). 405 testes verdes no crate (336 lib, 0 main, 21 contrato, 6 `controle_tls`, 12 e2e, 30 integração; `pg` desligado), dos quais 53 são unitários do domínio (inclui 7 de `dominio::conversa`, 5 de `dominio::controle` e 2 de `dominio::visibilidade`) e 42 são testes do módulo `aplicacao` com dublês (inclui 21 de `aplicacao::sessao_persistida` (5 em `testes/token.rs`) e 2 de `ConsumirControle`); 35 testes de visibilidade em `testes_visibilidade/` (33 de fio, incluindo 5 de concorrência por barreira, escritor lento/falho, logout e teleporte concorrente, e 2 de domínio); 4 testes de fio de controle em `testes_controle.rs`/`testes_controle/repo.rs` e 1 unitário de `cpsock::controle`; com `--features pg --no-run` compilam os 20 de sistema (1 de entrega, 4 de PIN/auditoria, 5 de sessão/personagem/checkpoint, 7 do processo real e 3 de troca de canal/replay/atomicidade do handoff). O `/ready` passou a exigir banco alcançável e tick rodando além dos listeners (`lacunas.md` §25): sonda falsa em `saude/testes.rs`, `SessaoPostgres::banco_alcancavel` sem servidor, bootstrap sem DSN em memória, e2e de processo com DSN em porta fechada (`ready_reprova_503_com_banco_configurado_inacessivel_sem_sleep`, sem `sleep`) e `GET /ready` no processo real com banco (200/503) em `tests/sistema/sessao_processo_pg.rs`. Sem `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN`, os testes `pg` retornam sem rodar (limitação registrada).

Em 2026-12-17, `adaptador/entrada/cpsock/testes_rede.rs` passou a cobrir a sonda UDP de 4 bytes ecoada na mesma porta TCP/UDP do listener (`listener_cpsock_ecoa_sonda_udp_na_mesma_porta_do_tcp`); na revisão da N3 (2026-12-17) o módulo ganhou o recuo de aceite (50 ms–1 s, logado e com recuperação) e a prova em socket real de liberação de vaga total e cota por IP, totalizando 10 testes e `tests/contrato/monitoramento.rs` passou a exigir as publicações `8281/udp` e `8282/udp` no override do Compose (`lacunas.md` §22); o mesmo contrato ganhou `override_publica_status_na_porta_80_e_alias_do_cliente_7662` e o e2e `login_dois_canais.rs` passou a conferir `GET /serv00.htm` 200 com corpo `0\n0\n` sem vírgula nos dois canais (`lacunas.md` §23).

A `R3` cobriu os quatro casos de uso com dublês em `src/aplicacao/` (aceite e recusa de login, versão fora do gate, sessão inválida; controle com fila/auditoria falsas, corpo grande, token, papel, corpo inválido e fila indisponível; dreno com lote e erro do repositório; status com métricas falsas) e ligou `/serv00.htm` ao `PublicarStatus`, provado também em `tests/integracao/http_status.rs` com o `ServiceMetrics` real.

A `R4` moveu adaptadores e bootstrap para `adaptador/`, `infra/` e `bootstrap/` sem mudar os bytes do login nem as rotas; os caminhos `cpsock`, `http`, `arquivo`, `memoria`, `postgres`, `ecap` e `peer` foram atualizados nos testes e binários, e a guarda de `tests/contrato/adaptadores.rs` fixa o teto de 300 linhas e a ligação do `wyd-core` em `bootstrap/composicao` (`MotorDoCanal`). A revisão da `R4` removeu reexports e funções públicas sem uso, corrigiu a checagem de registro truncado no `wydcap` e adicionou 4 testes de erro do formato (versão, cabeçalho e registro truncados e CRC); desde 2026-12-21 o `Simulacao` usa a cena 4096×4096 (`LADO_DO_MAPA` em `bootstrap/composicao.rs`, `lacunas.md` §39), e catálogo de mapas/colisão e mundo jogável não são prometidos por estes testes.

A `R5` prova o processo e o Compose: 6 testes unitários em `bootstrap/contas` cobrem geração do arquivo `login:hash-argon2id`, preservação de arquivo existente, arquivo vazio, credencial ausente, usuário inválido e a flag de login (desligado não cria; ligado gera); 2 testes de parsing e 1 de `--ready` cobrem as sondas; o contrato de `monitoramento.rs` lê o Compose/Dockerfile. A prova de stack é o `docker compose up -d` observado com os cinco serviços healthy e sem restart loop, com `db-init` concluído e os dois processos usando `--ready` no healthcheck.

A `R6` prova a stack real de ponta a ponta: login CPSock correto/errado e conta inexistente nos dois canais (`WYD_E2E_ANEXAR=1` em `127.0.0.1:8281` e `127.0.0.1:8282`); de dentro da rede (`docker exec wyd-portal-1 node`), `/health` e `/ready` dos dois canais responderam 200, `/metrics` dos dois respondeu 200 com `wyd_server_uptime_seconds` e `wyd_server_channels_published`, `POST /internal/v1/control` de kick e broadcast respondeu 200 `{"delivered_to":1}` nos dois canais, e `/admin/monitoramento/jogadores` respondeu 200 sem “Não medido” com as métricas reais (sessão temporária criada e revogada via gateway). O e2e `login_dois_canais.rs` passou a cobrir health/ready/métricas/controle nos dois canais e o contrato `monitoramento.rs` ganhou a guarda das URLs de métricas/controle. A captura real foi executada em 2026-12-20/21 (A1 completa em 2026-12-21; `wyd-client/registro-do-cliente.md` §7.3), mas segue fora desta prova até a segunda leitura independente e o aceite.

A `R7` fechou as guardas de arquitetura: `tests/qualidade/importacao.rs` (2 testes) reprova imports de
`crate::` fora das camadas permitidas e uma árvore sintética inválida; `tests/contrato/adaptadores.rs`
(4 testes) prova que a guarda de teto reprova pelo nome do módulo acima de 300 linhas em árvore
sintética e mantém todo o `src/` dentro do teto. O `.env.example` foi revisado e as páginas, métricas
e este plano foram atualizados; nenhum CI foi alterado.

Em 2026-12-16, `bootstrap/composicao` passou a chamar `Simulacao::checkpoint` no release de cada
conexão concluída e no shutdown; mundo vazio é no-op no core, sem chamar a porta, e falha do checkpoint
vira `Erro::Persistencia`, com as tarefas em voo aguardadas e a fila drenada antes de propagar. O arquivo `bootstrap/composicao/testes.rs` tem 7 testes; 3 usam dublê de `PortaDePersistencia` sem
`sleep`, e `motor_do_canal_consome_eventos_do_tick_sem_acumular` prova que o tick de boot e 100
avanços não deixam eventos no barramento (o tick publica `tick` em `saida`). O teste de dublê
`tick_nao_grava_e_release_grava_checkpoint_com_duble` prova zero chamadas a `salvar` (o ponto de commit
do adaptador real) no tick de boot e em 100 avanços, e uma única gravação no checkpoint do release. O
módulo foi separado em arquivo próprio (`composicao.rs` 291 linhas com `composicao/mundo.rs` 60, `testes.rs` 268) para manter o teto
de 300.
Na mesma data, a persistência real de sessão/personagem entrou no caminho de produção do login CPSock:
`porta::repositorio_sessao::RepositorioSessao`, `aplicacao::sessao_persistida::SessoesDoCanal` (21 testes
com dublê: abertura, seleção, leitura, liberação, erros, checkpoint no release com sucesso/falha, limpeza/release e falhas de mundo),
`porta::checkpoint::CheckpointDeSessao` (devolve `RelatorioCheckpoint { gravadas }`) e `RelatorioDePosicoes` (recorte por sessão, implementado por `CheckpointPostgres`), `adaptador::saida::postgres::sessao::SessaoPostgres` (3 testes sem
banco) e `adaptador::saida::postgres::checkpoint::CheckpointPostgres` (7 testes sem banco, sobre o adaptador
C4 real, incluindo preservação de alvo revinculado e revalidação de gravação tardia); `adaptador/entrada/cpsock/testes_sessao.rs` tem 6 testes com dublê (login aceito abre/libera, falha
ao abrir impede o CNF, release do login aciona o checkpoint e diagnóstico explícito de checkpoint ausente/sem posição). `bootstrap::servicos::testes` (1 teste, em `bootstrap/servicos/testes.rs`) prova que `preparar_persistencia` monta o checkpoint real no mesmo `Arc<SessaoPostgres>` do CPSock, injeta `RelatorioDePosicoes` e liga a presença (`tem_mundo`); `bootstrap::presenca::testes` (6 testes sem banco) cobre `PresencaDoCanal` (entrada, passo com tick/limite da cena, passo com velocidade, deslocamento que estoura `i32` sem tick,
reentrada que remove o alvo antigo, saída que zera o alvo do checkpoint e saída de uma sessão que preserva alvo/movimento da outra). `tests/sistema/sessao_pg.rs` exercita o
adaptador e o caso de uso reais contra PostgreSQL 17 descartável (5 verdes, `migrate: 39 aplicada(s)`), abre/
consulta/seleciona/libera sessão e personagem, confere `game.session` diretamente, prova o release real
de `SessoesDoCanal` com personagem selecionado pela presença de produção (`PresencaDoCanal`) na
posição inicial persistida, gravando pela cadeia `CheckpointPostgres`/`AdaptadorCore` real e lendo
`game.character.pos_x/pos_y/version` em `release_real_do_cpsock_persiste_posicao_pelo_checkpoint`, e o
diagnóstico explícito sem posição em `release_real_sem_posicao_persistida_devolve_diagnostico_explicito`, inclusive com outra sessão real no mundo gravada pelo checkpoint; `ticks_com_entidade_vinculada_nao_gravam_antes_do_release_e_checkpoint_grava_no_release` prova que 100 avanços de tick com entidade vinculada pela presença de produção (`PresencaDoCanal`) deixam intacto o estado pré-persistido de `game.character` (`(10, 20)`, versão 3) e que o checkpoint explícito grava o estado pós-tick `(0, 0)` com versão 4 no release, removendo a entidade do mundo e limpando a contagem da sessão; `duas_sessoes_liberadas_em_sequencia_sem_entidade_orfa_no_checkpoint` prova duas sessões selecionadas via `PresencaDoCanal`, liberadas em sequência, com posição/versão gravadas e mundo vazio ao fim. `tests/sistema/sessao_processo_pg.rs` (feature `pg`, 5 testes)
sobe o processo real do `wyd-server` contra PostgreSQL 17 descartável, conecta o cliente CPSock via TCP
e prova login com sessão viva em `game.session`, seleção persistida, liberação com `released_reason = 'disconnect'` ao
fechar o socket, gravação recusada sem `CNFAccountLogin`, banco indisponível sem `CNFAccountLogin` e relogin que recupera a posição/versão gravadas pelo checkpoint; a
sincronização usa log do processo e leitura do socket, sem `sleep`, e cada teste limpa as próprias
fixtures. O pool do `SessaoPostgres::abrir` é preguiçoso para o listener aceitar TCP com banco fora e
falhar o login com `Erro::Persistencia`. O e2e `tests/e2e/login_com_dsn.rs` (1 teste) exercita o login real contra servidores já em execução
(Compose/processo real) nos dois canais com `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN`,
`WYD_E2E_CPSOCK_BIND_CANAL1` e `WYD_E2E_CPSOCK_BIND_CANAL2` (endereços explícitos e distintos,
obrigatórios para os dois canais); confere a sessão viva em `game.session` com o canal correto,
consulta o personagem da conta via `SessaoPostgres`/`carregar_personagem` (`wyd_game`), envia `Action`
(tick 77, destino `(7,9)`) e confere a resposta igual a `passo_esperado(pos_x, pos_y, 7, 9)` (passo 4 por eixo, clamp 0..4095)
com `ID=30000`/tick ecoado, e, ao fechar o socket,
espera o release `released_at`/`released_reason = 'disconnect'` gravando a mesma posição esperada e versão +1
em `game.character`, fechando a escrita do socket, esperando o EOF do servidor após o release e lendo o banco, sem `sleep`. Em 2026-12-17 o teste foi executado sem skip contra PostgreSQL 17 descartável (`migrate: 39 aplicada(s)`) e dois processos reais do `wyd-server` nos canais 1 e 2 (`127.0.0.1:18283` e `127.0.0.1:18284`), com `WYD_DB_URL_GAME` no papel `wyd_game`, definindo `WYD_E2E_CPSOCK_BIND_CANAL1`/`WYD_E2E_CPSOCK_BIND_CANAL2`: passou (`1 passed`), cada canal registrou `result=em_cena` e `result=passo ... pos_x=0 pos_y=0 client_tick=77` (na cena 0×0 da época; superado em 2026-12-21, `lacunas.md` §39), sem `CheckpointSemPosicao`; sem DSN ou sem os endereços explícitos, retorna sem rodar.

A `sonda` header-only de 12 B após o login continua tolerada sem resposta (`login_do_binario` e
`login_dois_canais`); o `CharacterLoginFail` (12 B) cobre corpo inválido, slot fora de 0–3, slot vazio,
sessão ausente e falha de persistência; a seleção válida (20/36 B) responde pelos payloads novos
(`testes_resposta.rs` 109 linhas, `testes_selecao.rs` 274 linhas, `testes_selecao_erros.rs` 107 linhas e
`testes_acoes.rs` 136 linhas, com o gate de PvP/loja pessoal por papel; `testes_conversa.rs` e `testes_conversa/{repo,suporte,canais,erros}.rs` cobrem `MessageChat`/`G-05` em quatro sessões: canais e alcance por raio, sussurro, `/gm` staff/recusa de comum, mute/unmute, filtro on/off, CP1252, painel antes da seleção, vazio/comando/corpo inválido, comandos inválidos sem entrega e ausência de central, 11 testes de fio; `testes_controle.rs` e `testes_controle/repo.rs` cobrem o consumo de `kick`/`broadcast` em 4 testes de fio (broadcast CP1252/all, escopo de canal, truncamento 128 B e texto inválido, kick só no alvo com release `Admin` e sessões restantes vivas) mais 1 unitário do registro e 2 de aplicação, além dos 35 testes de visibilidade/concorrência em `testes_visibilidade/`).

O crate ficou com 184 `.rs` em `src/` (28057 linhas; maiores `adaptador/entrada/cpsock/testes_selecao.rs`, `testes_rede.rs` e `selecao.rs` 300,
`bootstrap/composicao.rs`, `testes_pin.rs` e `testes_personagem.rs` 299), 202 funções públicas, 28 arquivos em `tests/`, 422 testes listados sem `pg` e 442 com `--features pg`
(20 de sistema, executados em PostgreSQL 17 descartável em 2026-12-23). A guarda `cena_do_canal_usa_o_mapa_real_e_limita_a_borda` em `bootstrap/composicao/testes.rs` cobre a cena real e a borda 4095/4095 (`lacunas.md` §39). Em 2026-12-18,
`tests/integracao/controle_http.rs` ganhou os testes de teto de cabeçalho/corpo (413) e de timeout da conexão ociosa do HTTP de sondas,
`metricas::testes` cobriu o corte da linha em 16 KiB e `tests/controle_tls.rs` ganhou o cliente lento encerrado pelo prazo de atendimento
(`lacunas.md` §27). A revisão de ECAP/peer A1 e do controle local (`lacunas.md` §28) acrescentou seis testes de integração
(`cliente_ocioso_encerra_o_peer_sem_erro`, `primeiro_frame_em_conta_gotas_respeita_o_prazo_total`,
`peer_eof_encerra_sessao_com_incompleta`, `cliente_eof_limita_drenagem_e_encerra_sessao`,
`controle_ocioso_nao_prende_outro_comando` e `linha_de_controle_sem_tamanho_nao_prende_o_canal`) e moveu os três
unitários antigos do peer para `tests/integracao/peer_a1.rs`. O
listener CPSock de produção ecoa a sonda UDP de 4 bytes na mesma porta TCP/UDP (`lacunas.md` §22) e o
override do Compose publica `/serv00.htm` do canal 1 na porta 80 e o canal 2 no alias `127.0.0.2:8281`
TCP+UDP (`lacunas.md` §23).
Os testes `aplicacao::sessao_persistida::testes::token` (5) cobrem a abertura pelo caso de uso `abrir_sessao_com_troca`
sem consumir o token em falha, a preservação do binário em `CommitUncertain` sem reenvio e o replay `TrocaJaUsada`;
`testes/canal.rs` reúne os 4 testes do dublê movidos de `extra.rs` e `adaptador/saida/postgres/sessao/testes.rs` cobre `abrir_sessao_com_troca` sem servidor. O ECAP ganhou em 2026-12-17 o teste `duas_sessoes_em_loopbacks_distintos_coexistem` e o unitário `status_publica_no_mesmo_ip_de_loopback_da_escuta` (`escuta.rs`), que sustentam duas sessões simultâneas com `serv00.htm` em IPs de loopback distintos. Em 2026-12-18 a revisão (§28) cobriu no peer o cliente ocioso sem erro de I/O e o primeiro frame em conta-gotas contra o prazo total, no ECAP o encerramento por `peer_eof` e o limite de drenagem de 5 s após `client_eof`, e no controle local a conexão ociosa que não prende outro comando e a linha sem `\n` limitada a 4 KiB. Os testes de limpeza cobrem
`CheckpointPostgres::limpar_sessao` (remove alvos/gravações da sessão liberada sob o mesmo lock, preserva as demais,
inclusive alvo revinculado, é idempotente e não retém ids de entidades), `CheckpointPostgres::vincular`/`desvincular`
(substitui o alvo da sessão na reentrada e remove o alvo da entidade), `Estado::registrar` (gravação tardia de alvo
limpo/revinculado não recria contagem), `PresencaDoCanal` (reentrada descarta entidade/alvo antigo, saída zera
alvos/gravações e preserva alvo/movimento da outra sessão), a chamada no release de `SessoesDoCanal`, inclusive em erro do repositório, a saída do
mundo nesse erro e duas sessões liberadas em sequência sem entidade órfã; os testes reais de `sessao_pg` provam em
PostgreSQL 17 que avanços de tick não alteram `game.character` antes do release e que o checkpoint explícito
grava no release. `cpsock/testes_movimento.rs` cobre o `Action` pelo fio (posição/target, `ID=30000`, tick
ecoado, velocidade do `Action.speed` chegando à presença e release com `sair`) e as falhas sem resposta (corpo inválido e movimento recusado) com a sessão ainda atendendo; `bootstrap::composicao::mundo::testes` (7 testes) prova o consumo de `wyd_sim::movement::deslocamento` com terreno neutro (`FORMULA_VERSION = 1`), limite por eixo, velocidade zero, sentido negativo, `mover_para` preservado, conversão segura de saturação `u64`, velocidade máxima no destino e entidade ausente sem avançar tick, além de drenar os eventos do passo; `bootstrap::presenca::testes` cobre o passo com velocidade e o contrato `composicao_liga_o_wyd_sim` guarda a dependência e a chamada `wyd_sim::movement`; `testes.rs` concentra os helpers de fio e `testes_selecao.rs` os de seleção/servidor. Em 2026-12-16,
`tests/sistema.rs` foi executado sem skip contra PostgreSQL 17.12 descartável (`migrate: 38 aplicada(s)`):
10 verdes (`V`), incluindo o relogin que recupera a posição persistida pelo checkpoint; em 2026-12-17, os
14 testes de sistema rodaram sem skip contra PostgreSQL 17 descartável (`migrate: 39 aplicada(s)`, 7 seeds) e passaram (`V`), incluindo
`processo_real_troca_de_canal_reloga_no_canal_2_com_mesmo_personagem`,
`processo_real_rejeita_token_reutilizado_inclusive_apos_reinicio_do_destino`,
`processo_real_recusa_troca_para_canal_desabilitado_ou_incompativel` e
`processo_real_falha_de_abertura_nao_consome_token_para_nova_tentativa` (cenário novo da `Q-CORE-5`:
falha de abertura em `AlreadyLive` desfaz o consumo por rollback da UoW e o mesmo token abre a sessão depois;
§21 de `lacunas.md`). As capturas reais do
`WYD.exe` foram executadas em 2026-12-20/21 (6 completas, 0 aceitas), mas a segunda leitura independente e
o golden seguem pendentes.

## O que cada teste precisa provar

1. **Composição:** um binário, um processo por canal; dois canais isolados.
2. **`ready`:** 200 só com socket + banco + tick; senão 503.
3. **Controle:** 401 sem token; 503 processo caído; 200 com `delivered_to`; `kick` encerra só o alvo e `broadcast` entrega `MessagePanel` no escopo do processo.
4. **Shutdown:** `SIGTERM` drena e persiste, sem perda silenciosa.
5. **ECAP:** captura local em loopback; não exposto externamente.
6. **Sem PII em log:** varredura de log.

## Isolamento

- Testes Rust com `cargo test`; processo efêmero por teste.
- Fixtures por factory; nenhum id mágico.
- Proibido `sleep` como sincronização.
- E2E com endereços próprios por alvo: `login_do_binario` usa `WYD_E2E_CPSOCK_BIND` (padrão `127.0.0.1:8281`); `login_com_dsn` exige `WYD_E2E_CPSOCK_BIND_CANAL1` e `WYD_E2E_CPSOCK_BIND_CANAL2` explícitos e distintos. Os dois compartilham o lock `LOGIN_COMPARTILHADO` quando podem usar a mesma conta em servidor externo (`login_com_dsn` e `login_do_binario` com `WYD_E2E_ANEXAR`).
- Processos e2e e de sistema usam binds `:0` e consomem os endereços efetivamente vinculados publicados em `event=start` (`bind=`, `metrics=`, `game=`, `login=`, `control=`), sem `porta()`/`porta_fechada()` adivinhando portas livres; o lock curto `ARRANQUE` serializa spawn→`event=start` e o intervalo kill→respawn do teste de reinício na mesma porta (`lacunas.md` §26). Falha de `local_addr()` nesses listeners é erro fatal antes de `event=start`, e os processos filhos ficam em guarda RAII com `kill`+`wait` no `Drop`.
- Cobertura mínima de 85% por capacidade.
- **PIN no e2e com DSN (V, 2026-12-23):** `login_com_dsn` passou com a conta semeada que tem PIN (`teste01`, PIN de `WYD_SERVER_LOGIN_PIN`) sem zerar `pin_hash` no banco descartável: `1 passed, 0 failed`, logs `event=pin result=ok account=teste01 mode=conferido change=0` nos dois canais; o banco terminou com `pin_hash_configurado=true` e `sessões_restantes=0`. Evidência em `C:\Users\Canta\AppData\Local\WYD\automacoes\evidencias\e2e-login-pin-20261223-200208` (`lacunas.md` §44).

## Comandos

```bash
cargo test -p wyd-server --all-targets
cargo llvm-cov -p wyd-server --fail-under-lines 85
```

## CI, cobertura e monitoramento

- **CI:** o job `esqueleto` de `.github/workflows/ci.yml` roda, para cada crate da matriz, `cargo fmt --check`, `clippy --all-targets -- -D warnings` e `cargo test --locked` (action `testes-rust`); o `cargo deny check` roda no job `audit e deny`.
- **Cobertura:** o alvo é 85% por capacidade, medido na verificação do sistema; nenhum job mede cobertura deste crate — o job `coverage-db` cobre `wyd-db` com PostgreSQL 17 e piso de 85% de linha (desde 2026-12-07) e o `cobertura` cobre `wyd-launcher` com o mesmo piso (medido em 2026-11-29). Cobertura de linha não substitui os comportamentos listados acima; `#[ignore]` exige issue dona e prazo.
- **Monitoramento:** `/health`, `/ready`, `/metrics`, resultado do shutdown e drenagem. Alerta em `ready` diferente de 200 e em perda de drenagem; log sem payload/PII.
- **Critério verificável:** o comando de teste e a verificação de documentação exit 0; nenhuma falha é mascarada por `| tail`, `--no-fail-fast` ou `SKIP` silencioso.

## Critério de saída da `0.1.0`

Todos os testes de composição, ready, controle e shutdown verdes; `LSRV-01`–`LSRV-05` implementadas; A1 com captura; nenhuma lacuna de prova aberta. `LSRV-05` (peer) segue dependente da captura.
