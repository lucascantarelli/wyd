> Pergunta: "quanto do planejamento do `wyd-server` está escrito e o que existe do crate hoje?"
> Público: produto/gestão, arquitetura, `wyd-server` e quem acompanha o fechamento
> Dono: equipe do `wyd-server`
> Base: `docs/planos/plano-de-testes.md`; `docs/planos/esqueleto-de-ponta-a-ponta.md`; `lacunas.md`
> Revisado em: 2026-12-23; números remedidos em 2026-12-23 (cena real 4096×4096 no canal, passo autoritativo medido no cliente 7662 e revisão de visibilidade/concorrência, `lacunas.md` §39–43)

**Estado:** vigente (2026-12-23) — números remedidos após a cena real 4096×4096 no canal (`LADO_DO_MAPA` em `bootstrap/composicao.rs`), o passo autoritativo medido no cliente 7662 e a revisão de visibilidade/concorrência (`lacunas.md` §§36–43); o aceite é do dono.

# `wyd-server` — métrica do planejamento

Esta página mede o **planejamento e o esqueleto do crate**: páginas da árvore `docs/`, planos, roadmap,
módulos, rotas de saúde e testes. Não mede cobertura de linha, latência, jogadores nem carga.

## 1. O que mede e o que não mede

| Mede | Não mede |
|---|---|
| páginas de `docs/` e por pasta | fluxo de fio implementado |
| módulos `.rs`, rotas de saúde e alvos de teste | cobertura de linha |
| estado das lacunas do sistema | latência, jogadores e carga |

## 2. Painel medido em 2026-12-23 (`V`)

Comandos executados na raiz do repositório.

| Área | Número | Comando |
|---|---:|---|
| páginas autorais de `docs/` | **4** | `find wyd-docs/docs/sistemas/wyd-server -name '*.md' -not -path '*/gerado/*' \| grep -v '/proposta-' \| wc -l` |
| páginas totais em `docs/` | **4** | `find wyd-docs/docs/sistemas/wyd-server -name '*.md' \| wc -l` |
| páginas em `docs/planos/` | **4** | `find planejamento-0.1.0/wyd-server/docs/planos -name '*.md' \| wc -l` |
| páginas em `docs/roadmap/` | **0** — as 6 saíram em 2026-12-14 (`o corte documental` §8.15) | — |
| arquivos `.rs` em `crates/wyd-server/src` | **184** | `find crates/wyd-server/src -name '*.rs' \| wc -l` |
| linhas em `crates/wyd-server/src` | **28057** | `find crates/wyd-server/src -name '*.rs' -print0 \| xargs -0 wc -l \| tail -1` |
| funções públicas | **202** | `grep -rho 'pub fn ' crates/wyd-server/src \| wc -l` |
| alvos `[[test]]` no `Cargo.toml` | **0** | `grep -c '\[\[test\]\]' crates/wyd-server/Cargo.toml` |
| arquivos em `crates/wyd-server/tests/` | **28** | `find crates/wyd-server/tests -type f \| wc -l` |
| blocos `#[test]`/`#[tokio::test]` em `src/` | **336** | `grep -rn '#\[test\]\|#\[tokio::test\]' crates/wyd-server/src \| wc -l` |
| testes verdes no crate | **405** | `cargo test -p wyd-server` (336 lib, 0 main, 21 contrato, 6 `controle_tls`, 12 e2e, 30 integração; `pg` desligado); `cargo test -p wyd-server --features pg --no-run` compila os 18 testes `pg` |

Existem o binário de composição, `/health` + `/ready` em `src/adaptador/entrada/http/saude.rs`,
`POST /internal/v1/control` em `src/adaptador/entrada/http/controle.rs`, `wyd-capture-endpoint`,
`wyd-peer-a1`, a sonda UDP (ecoada pelo listener CPSock de produção e pelo ECAP na mesma porta TCP/UDP), o harness de composição em `src/bootstrap/composicao.rs` e o domínio puro
`src/dominio/` (53 testes unitários, incluindo `canal`, `sessao`, `login`, `controle`, `entrega`, `conversa` e `visibilidade`), os casos de uso
`src/aplicacao/{autenticar_conta,executar_controle,drenar_entrega,publicar_status}.rs` (14 testes
unitários com dublês, `R3`) mais `src/aplicacao/sessao_persistida.rs` (`testes.rs` e `testes_limpeza.rs`, 12 testes com dublês)
e as `src/porta/{contas,repositorio_entrega,controle,relogio,metricas,repositorio_sessao,checkpoint,mundo,prontidao}.rs`
(contratos sem borda, `R3`/sessão). Em 2026-12-18 o `/ready` passou a exigir banco alcançável e tick
rodando além dos listeners (`porta::prontidao::SondaDeProntidao`,
`bootstrap::prontidao::DependenciasDoProcesso`, `SessaoPostgres::banco_alcancavel` com `SELECT 1` de
até 1 s e `Prontidao::com_sonda`; sem DSN o modo em memória não reprova; `lacunas.md` §25). O adaptador
`adaptador/saida/postgres/sessao.rs` implementa
`RepositorioSessao` sobre o contrato C4 do `wyd-db` e tem 4 testes sem banco; o CPSock tem 6 testes de
sessão em `cpsock/testes_sessao.rs` (inclui diagnóstico explícito de `CheckpointAusente`/`CheckpointSemPosicao`); `MotorDoCanal`
implementa `CheckpointDeSessao` e `CheckpointPostgres` implementa `PortaDePersistencia` sobre
`SessaoPostgres` + `AdaptadorCore` (7 testes sem banco, incluindo substituição do alvo na reentrada,
preservação de alvo revinculado, revalidação de gravação tardia e `desvincular`), com `RelatorioCheckpoint` no contrato e
`RelatorioDePosicoes` para contar gravações por sessão; no release, `SessoesDoCanal` chama
`limpar_sessao` e `CheckpointPostgres` descarta, sob o mesmo lock, os vínculos e a contagem da sessão liberada,
preservando as demais (inclusive quando o repositório falha). Em 2026-12-16 o vínculo de produção foi
ligado sem depender do fio: `bootstrap/presenca.rs` (`PresencaDoCanal`, 6 testes sem banco) implementa
`porta::mundo::PresencaNoMundo`, é montado em `bootstrap/servicos.rs` (282 linhas, 1 teste) sobre o mesmo
`MotorDoCanal`/`CheckpointPostgres` e injetado em `SessoesDoCanal::com_mundo`; a seleção cria a entidade em
`PersonagemResumo::posicao_inicial()` e chama `CheckpointPostgres::vincular`, e o release faz despawn e
`limpar_sessao`. `PresencaDoCanal::entrar` desvincula o alvo anterior na reentrada e `sair` desvincula a entidade
e limpa a sessão. `CheckpointPostgres::limpar_sessao` remove alvos e contagem sem reter ids de entidades; o
despawn no mundo acontece antes da limpeza. O CPSock
trata `Action`: `Action.speed` vira `velocidade` e o destino atravessa
`SessoesDoCanal::mover_personagem_com_velocidade`/`PresencaDoCanal::mover_com_velocidade` até
`MotorDoCanal::mover_para_com_velocidade`, que consome `wyd_sim::movement::deslocamento(velocidade, 1,
TERRENO_NEUTRO_BPS)` (`FORMULA_VERSION = 1`), limita cada eixo pelo passo, avança 1 tick (o core limita à
cena real 4096×4096 desde 2026-12-21, `LADO_DO_MAPA` em `bootstrap/composicao.rs`, e drena eventos) e
responde `Action` com posição resultante, `HEADER.ID=30000` e `ClientTick`
ecoado (`testes_movimento.rs`, 2 testes, incluindo falhas sem resposta; 7 testes unitários em
`bootstrap::composicao::mundo::testes` provam fórmula/cap, velocidade zero, sentido negativo, `mover_para`,
saturação, velocidade máxima no destino, entidade ausente sem tick e drenagem de eventos;
`bootstrap::presenca::testes` cobre a velocidade; `composicao_liga_o_wyd_sim` guarda a ligação).
A `R4` moveu CPSock, HTTP, arquivo, memória, PostgreSQL, ECAP e peer para
`src/adaptador/`, separou `src/infra/{log,metricas}.rs` e `src/bootstrap/{configuracao,composicao,processo,servicos}.rs`,
e ligou o `wyd-core` em `bootstrap/composicao` (`MotorDoCanal` cria `Simulacao` e avança tick no boot e por
conexão). A guarda `tests/qualidade/dominio.rs` cobre `dominio/`/`aplicacao/`/`porta/`; `tests/contrato/adaptadores.rs`
cobre os módulos da árvore, a ligação do core e do sim e o teto de 300 linhas (maiores arquivos: `adaptador/entrada/cpsock/testes_selecao.rs`, `testes_rede.rs` e `selecao.rs`, 300; `bootstrap/composicao.rs`, `testes_pin.rs` e `testes_personagem.rs`, 299; `testes_troca/repo.rs`, 297).
A `R5` adicionou `bootstrap/contas.rs` (6 testes unitários, 277 linhas), o `--ready` no healthcheck do
container (2 testes de parsing em `bootstrap/configuracao`, 1 em `saude`) e o contrato de Compose/Dockerfile
em `tests/contrato/monitoramento.rs`; o stack foi observado com os cinco serviços healthy. A `R6` ampliou
o e2e `tests/e2e/login_dois_canais.rs` para provar health/ready/métricas e controle kick/broadcast 200
(mais 401 com token errado) nos dois canais e adicionou 1 teste de contrato para a URL de métricas do
portal e as URLs de controle no Compose; a prova real de stack observou login correto/errado nos dois
canais, respostas 200 de health/ready/métricas/controle de dentro da rede e a página de monitoramento
do portal sem “Não medido”. A `R7` adicionou `tests/qualidade/importacao.rs` (2 testes do grafo de
imports entre camadas) e ampliou `tests/contrato/adaptadores.rs` (4 testes; a guarda de teto reprova
pelo nome do módulo em árvore sintética), além de revisar o `.env.example` e as páginas do servidor;
são 28 arquivos em `tests/`; o estado atual é 422 testes listados sem `pg` e 442 com `--features pg` (20 de sistema, executados em PostgreSQL 17 descartável em 2026-12-23), como no painel; a revisão de visibilidade/concorrência (2026-12-22/23) soma 35 testes em `testes_visibilidade/` (33 de fio + 2 de domínio), com fila FIFO por sessão, escritor lento/falho e concorrência por barreira. A revisão da N3 do `wyd-net` (2026-12-17) adicionou o recuo de aceite no listener CPSock e 3 testes em `cpsock/testes_rede.rs` (10 no módulo). Em 2026-12-16, `bootstrap/composicao` ligou
`Simulacao::checkpoint` ao release de cada conexão concluída e ao shutdown (mundo vazio é no-op no core,
sem chamar a porta), com 3 testes unitários de dublê de `PortaDePersistencia` em `bootstrap/composicao/testes.rs`
(checkpoint grava, mundo vazio não grava, falha vira `Erro::Persistencia`; `tick_nao_grava_e_release_grava_checkpoint_com_duble`
prova zero gravações no boot e em 100 ticks e uma só no release) e
`motor_do_canal_consome_eventos_do_tick_sem_acumular` (boot e 100 avanços sem eventos pendentes); `SessoesDoCanal` recebeu o
checkpoint opcional (`com_checkpoint` e `com_checkpoint_e_relatorio`) e aciona o release no caminho do
CPSock, com testes de dublê (sucesso, falha e diagnóstico), e `CheckpointDeSessao` (em `MotorDoCanal`) +
`CheckpointPostgres` (`PortaDePersistencia`) levam o release ao `AdaptadorCore` real; na mesma data o login CPSock passou a abrir/liberar sessão real
via `RepositorioSessao`/`SessoesDoCanal`/`SessaoPostgres` quando há DSN, com `tests/sistema/sessao_pg.rs`
(feature `pg`, 5 verdes, incluindo `duas_sessoes_liberadas_em_sequencia_sem_entidade_orfa_no_checkpoint`) exercitando o adaptador e o caso de uso contra PostgreSQL 17 descartável e
provando o release real de `SessoesDoCanal` com personagem selecionado pela presença de produção
(`PresencaDoCanal`) na posição inicial persistida, lendo `game.character.pos_x/pos_y/version`, e
o diagnóstico explícito `CheckpointSemPosicao` sem posição da própria sessão, inclusive com outra
sessão real no mundo; o teste `ticks_com_entidade_vinculada_nao_gravam_antes_do_release_e_checkpoint_grava_no_release`
prova que 100 avanços de tick com entidade vinculada pela presença de produção não alteram `game.character`
antes do release e que o checkpoint explícito grava o estado pós-tick e remove a entidade do mundo no release; `bootstrap::servicos::testes` (1 teste) prova que a montagem de produção usa o
checkpoint real sobre o mesmo `Arc<SessaoPostgres>` do CPSock e injeta `RelatorioDePosicoes`. O processo real do binário, cliente CPSock via TCP e PostgreSQL 17 são
provados por `tests/sistema/sessao_processo_pg.rs` (5 verdes: login/sessão viva/release `disconnect`,
gravação recusada sem CNF, banco indisponível sem CNF, relogin que recupera a sessão/posição do checkpoint e troca de canal `/srv` 1→2→1; sincronização por log e socket, sem `sleep`, com
limpeza das fixtures); o pool de `SessaoPostgres::abrir` é preguiçoso, então banco fora não derruba o
bind do login. Sem `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN`, os 20 testes `pg` retornam sem rodar. Em 2026-12-16, os 10 testes de sistema então existentes rodaram sem skip contra PostgreSQL 17.12 descartável (container isolado, série aplicada com `migrate: 38 aplicada(s)`) e passaram (`V`); em 2026-12-17, os 14 testes de sistema rodaram sem skip contra PostgreSQL 17 descartável (`migrate: 39 aplicada(s)`, 7 seeds) e passaram (`V`), incluindo `processo_real_troca_de_canal_reloga_no_canal_2_com_mesmo_personagem`, `processo_real_rejeita_token_reutilizado_inclusive_apos_reinicio_do_destino`, `processo_real_recusa_troca_para_canal_desabilitado_ou_incompativel` e `processo_real_falha_de_abertura_nao_consome_token_para_nova_tentativa` (cenário atômico da `Q-CORE-5`; `lacunas.md` §21); o e2e `login_com_dsn` também passou sem skip em 2026-12-17 (`1 passed`) contra PostgreSQL 17 descartável (`migrate: 39 aplicada(s)`) e dois processos reais do `wyd-server` nos canais 1 e 2 (`127.0.0.1:18283` e `127.0.0.1:18284`, com `WYD_DB_URL_GAME` no papel `wyd_game`), com `result=em_cena` e `result=passo ... pos_x=0 pos_y=0 client_tick=77` nos dois canais (na cena 0×0 da época; superado em 2026-12-21, `lacunas.md` §39) e sem `CheckpointSemPosicao`; a espera fecha a escrita do socket, espera o EOF do servidor após o release e lê o banco, sem `sleep`. O crate
tem **184 `.rs` em `src/` (28057 linhas; maiores `adaptador/entrada/cpsock/testes_selecao.rs`, `testes_rede.rs` e `selecao.rs` 300, `bootstrap/composicao.rs`, `testes_pin.rs` e `testes_personagem.rs` 299), 202 funções públicas, 28 arquivos em `tests/`, 422 testes listados sem `pg` e 442 com `--features pg` (20 de sistema, executados em PostgreSQL 17 descartável em 2026-12-23)**. Em 2026-12-22/23 a visibilidade/concorrência foi fechada com 35 testes em `testes_visibilidade/` (33 de fio + 2 de domínio) cobrindo fila FIFO por sessão, confirmação determinística, falha de escritor/quadro inválido, logout e passo/teleporte concorrentes por barreira (`lacunas.md` §§40–42); o spawn pela última cidade foi implementado em 2026-12-23 (`D1=A, D2=A, D3=A, D4=A, D5=T1`; `0040`, `SCHEMA_VERSION=40`, `last_city`, `Restart` com `Action Effect=1`; `lacunas.md` §43). Os listeners HTTP de sondas, métricas e controle TLS têm prazo de 2 s de leitura/escrita/atendimento e tetos de cabeçalho (16 KiB) e corpo (8 KiB nas sondas), com `413` no excesso, provados em `tests/integracao/controle_http.rs`, `metricas::testes` e `tests/controle_tls.rs` (`lacunas.md` §27). A revisão da captura ECAP/peer A1 e do controle local (`lacunas.md` §28) deixou o primeiro frame do peer com prazo total e timeout ocioso sem `E_IO`, o ECAP com drenagem de 5 s e encerramento em `peer_eof`, as bombas com `join` também no erro e o `--control` com linha de até 4 KiB e atendimento concorrente; 6 testes novos em `tests/integracao/{peer_a1,ecap}.rs` (3 unitários do peer movidos para `peer_a1.rs`). O listener CPSock do processo de produção ecoa a sonda UDP de 4 bytes na mesma porta TCP/UDP desde 2026-12-17 (`status::servir_sonda_udp`; `8281/udp`/`8282/udp` no override do Compose; teste `listener_cpsock_ecoa_sonda_udp_na_mesma_porta_do_tcp` em `cpsock/testes_rede.rs`, 10 no módulo com recuo de aceite e liberação de vaga/cota na revisão da N3; `lacunas.md` §22). No Compose de dev, o override publica `/serv00.htm` do canal 1 em `127.0.0.1:80` (`WYD_SERVER_STATUS_PORT`) e o canal 2 no alias `127.0.0.2:8281` TCP+UDP (`lacunas.md` §23; contrato `override_publica_status_na_porta_80_e_alias_do_cliente_7662` em `tests/contrato/monitoramento.rs`, com `WYD_SERVER_STATUS_PORT=80` no `.env.example`). A troca de canal em jogo (`/srv <n>`) foi implementada com token HMAC-SHA256 de uso único (TTL 120 s), consumo durável/atômico em `game.channel_handoff` (`0039`), validação de `game.server_channel` (papel, `enabled`, `maintenance`, `max_players`), release da origem com checkpoint e relogin no destino sem senha, preservando personagem/posição/sessão única; em 2026-12-17 a opção A da `Q-CORE-5` passou consumo e abertura para a mesma transação (`Operacao::OpenSessionWithHandoff` do C4 via `RepositorioSessao::abrir_sessao_com_troca`): falha de abertura desfaz os dois e o token continua disponível, replay devolve `TrocaJaUsada` e `CommitUncertain` não reenvia a UoW, sem compensação (`lacunas.md` §21); os testes CPSock em memória e os e2e reais entre dois processos/PostgreSQL cobrem 1→2→1, replay no mesmo processo e após reinício do destino, canal desabilitado/manutenção/lotado e rollback atômico. O gate de ações de jogo (`adaptador/entrada/cpsock/acoes.rs`) aplica `normal`/`verde` antes dos handlers de jogo: no `normal` libera `Attack`/`AttackOne`/`AttackTwo`/`PKMode`/`ReqRanking` e recusa `SendAutoTrade`/`ReqTradeList`/`ReqBuy`/`CreateMobTrade`; no `verde` recusa o PvP e libera a loja pessoal; a recusa responde `MessagePanel` e mantém a sessão viva; os handlers de dano e loja ainda não existem. A conversa de jogo completa de `G-05` (`_MSG_MessageChat`, `0x0333`) foi implementada em
2026-12-17 em `dominio/conversa.rs` + `conversa/{linha,alcance,filtro,testes}.rs`, `porta/conversa.rs`,
`aplicacao/sessao_persistida/{conversa,mundo}.rs`, `adaptador/entrada/cpsock/{chat,conversa}.rs` e
`adaptador/saida/postgres/sessao.rs` sobre `atributos_de_chat` do `wyd-db`: sete canais (local, global, party,
guilda, sussurro, grito e GM), alcance por raio (local 18/grito 36, `H`), membros de party/guilda, par do
sussurro, staff no GM, mute por sessão, filtro por sessão (`/filtro on|off`), erros com `MessagePanel` sem
entrega, sessão preservada e texto fora do log, sem persistência (`testes_conversa.rs`, 11 testes de fio em
`testes_conversa/{repo,suporte,canais,erros}.rs`; `dominio::conversa`, 7 testes unitários). O consumo de
controle (`kick`/`broadcast`) entrou no CPSock em 2026-12-17 (`lacunas.md` §18): JSON real do admin com
`scope` objeto, `EscopoBroadcast` tipado, `FilaControle::aguardar`, `SessoesDeControle`,
`ConsumirControle` e `CentralDeControle`; broadcast `MessagePanel` CP1252/128 B no escopo do processo e kick
só no alvo com `ReleaseReason::Admin` (idempotente com o admin), sem logar texto/token (5 testes de domínio,
2 de aplicação, 1 unitário e 4 de fio em `testes_controle.rs`/`testes_controle/repo.rs`). A party em
produção fica `None` até existir o subsistema de party; raios/termos/prefixo/limite seguem `H` até a captura
`F-chat`/C. O fluxo
pós-login de seleção/entrada em cena está implementado em `dominio/encodacao.rs`, `adaptador/entrada/cpsock/resposta_selecao.rs`,
`selecao.rs` e `resposta.rs`: `CNFAccountLogin` leva a lista de personagens (2008 B), `CharacterLogin`
(20/36 B) grava `character_id` na sessão e devolve `CNFCharacterLogin` (1832 B) + `CreateMob` (232 B),
com `CP1252` estrito e `listar_personagens` no adaptador PostgreSQL; o CPSock também trata `Action`
(destino, avanço de 1 tick, resposta com posição resultante e `ClientTick`), e `tests/e2e/login_com_dsn.rs`
(`WYD_E2E_CPSOCK_BIND_CANAL1` e `WYD_E2E_CPSOCK_BIND_CANAL2`, explícitos e distintos) foi estendido e provou seleção de `Caçadora` slot 3,
entrada em cena, passo `Action` (tick 77, destino `(7,9)`, resultado `(0,0)` na cena 0×0 da época), sessão persistida e release `disconnect`
gravando a posição/versão do checkpoint nos dois canais contra PostgreSQL 17 descartável e dois processos reais do `wyd-server`, sem `sleep` (`V`, 2026-12-16); desde 2026-12-21 o e2e calcula o passo esperado com `passo_esperado` na cena 4096×4096 (`lacunas.md` §39). O login CPSock real (`_MSG_AccountLogin` → `0x011C`/`0x010A`,
`adaptador/entrada/cpsock`, `V` 2026-12-15) é provado nos dois canais com recusa de credencial e estado
inválidos em `tests/e2e/login_dois_canais.rs` (`V` 2026-12-15). O listener de jogo trata o passo `Action` e, desde 2026-12-17, consome o deslocamento puro do `wyd-sim`
(`LSIM-09`, `FORMULA_VERSION = 1`, terreno neutro) com a velocidade do `Action.speed` e limite por eixo
(`lacunas.md` §19); desde 2026-12-21 a cena é 4096×4096 (`LADO_DO_MAPA`) e o passo autoritativo foi
medido no cliente 7662 (`lacunas.md` §39). Ainda não há catálogo de
mapas/cena jogável (nem colisão por tile), que é o próximo item em aberto da fila do servidor, bloqueado por fonte/curadoria
(`wyd-db` e dono de arquitetura precisam fornecer o catálogo), junto da captura real A1 (`WYD.exe`),
bloqueada por operador/ambiente (cliente real com operador distinto e segunda leitura). O consumo de
`economy/repasse` foi decidido em 2026-12-17 pela opção A: fica fora do `wyd-server` (§9 do plano de
camadas diz que economia não é regra do server) e o passo 6 fecha com o movimento (`lacunas.md` §19); a
integração do subsistema de party e a captura `F-chat` fecham as dependências registradas de `G-05`, já
implementada em 2026-12-17; o processo sobe com `modo=eprod-passo0`. O ECAP/CLI passaram a suportar duas
sessões simultâneas em loopbacks distintos (`127.0.0.1:8281` e `127.0.0.2:8281`), cada uma com seu
`serverlist.bin` próprio, em 2026-12-17 (`lacunas.md` §20).

## 3. O que a métrica não mede

- **Seleção de fio, entrada em cena, movimento e conversa de jogo:** seleção, entrada em cena e passo
  `Action` estão implementados e provados no e2e com PostgreSQL real (`CNFAccountLogin`, `CNFCharacterLogin`,
  `CreateMob`, `Action` com `ClientTick`, `game.session.character_id`, posição/versão gravadas no release;
  `V`, 2026-12-16); catálogo de mapas/cena jogável continua fora e é o próximo item bloqueado da fila; o consumo da fórmula de
  deslocamento (`LSIM-09`) no passo 6 entrou em 2026-12-17 (`lacunas.md` §19); a conversa de jogo completa de `G-05` via `MessageChat` entrou
  em 2026-12-17 (`lacunas.md` §17) e o consumo de `kick`/`broadcast` pelo CPSock entrou na §18, com party em
  produção `None` até existir o subsistema de party e valores `H` pendentes da captura `F-chat`/C. O roteiro continua em [`esqueleto-de-ponta-a-ponta.md`](esqueleto-de-ponta-a-ponta.md) §7.
- **`ECAP` e peer A1:** existem como harness de captura; a CLI `wyd-captura` foi restaurada em
  `wyd-client/tools/` em 2026-12-15 e recebeu o suporte a dois clientes simultâneos em loopbacks
  distintos em 2026-12-17 (34 testes verdes na data; 51 no estado atual com o cliente TCP de controle endurecido em 2026-12-18; `lacunas.md` §20); `LCLI-03`/`LPRT-03`/`LPRT-06` fecharam
  como decisão de escopo/registro em 2026-12-16; as capturas reais do `WYD.exe` foram executadas em
  2026-12-20/21 (6 completas, 0 aceitas), mas a aceitação segue pendente de segunda leitura independente e
  anonimização (`wyd-client/registro-do-cliente.md` §7.3).
- **Cobertura:** medida no lote do PR #335 (2026-12-04, 87,52 % com `bin`/`main` ignorados); não há piso
  bloqueante próprio deste crate.

## 4. Quando atualizar

O número muda por medição: rode o comando da linha, atualize o valor e a data na mesma entrega que
mudou a árvore. Contagem de site e censo editorial não são desta página.
