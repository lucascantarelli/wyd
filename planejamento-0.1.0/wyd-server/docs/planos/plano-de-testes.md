> Pergunta: "como o `wyd-server` prova composição, prontidão e encerramento sem perder estado?"
> Público: QA e desenvolvedor do `wyd-server`
> Dono: equipe do wyd-server
> Base: `AGENTS.md` §8; `wyd-server-0.1.0.md` §6; `wyd-protocol/docs/planos/plano-de-testes.md` (molde, não conteúdo)
> Revisado em: 2026-12-16

**Estado:** ativo (2026-12-15); os alvos existem e rodam no workspace.

## Pirâmide e alvos

| Nível | Alvo | O que prova | Dado |
|---|---|---|---|
| Unitário | `src/**` (`#[cfg(test)]`) | canal, token, health, feature flag, validação, recusa tipada do login, regras puras de `dominio/`, casos de uso de `aplicacao/` com dublês (inclui sessão persistida e presença no mundo), preparo de contas/`--ready`, motor do core na composição, passo `Action` no CPSock e checkpoint do release com dublê/isolamento de sessão liberada | memória |
| Contrato | `tests/contrato.rs` (`status`, `monitoramento`, `dominio`, `adaptadores`, `importacao`) | corpo do `serv00.htm`, sonda UDP, métricas, alvos do Compose, canais/contas/DSN/`--ready` da R5, URLs de métricas do portal e de controle dos canais da R6, fronteira pura de `src/dominio/`, camadas `aplicacao/`/`porta/`, módulos da R4, ligação do core, teto de 300 linhas em `src/` e grafo de importação entre camadas | arquivo e tabela versionados |
| Integração | `tests/integracao.rs` (`controle_http`, `http_status`, `ecap`, `peer_a1`) | listeners em `127.0.0.1` | socket local |
| Sistema | `tests/sistema.rs` (`delivery`, `sessao_pg`, `sessao_processo_pg`) | dreno de `ops.delivery_queue`, sessão/personagem persistidos e processo real com cliente CPSock via TCP contra PostgreSQL 17 (feature `pg`) | banco com a série |
| E2E | `tests/e2e.rs` (`processo`, `composicao`, `login_do_binario`, `login_dois_canais`, `login_com_dsn`; apoio `suporte/login_comum`) | binário real: `/health`, restart, tick do core no início, login em instância única e nos dois canais com portas distintas, login com DSN anexado a processo/Compose, seleção de personagem e entrada em cena pelo fio (`CNFAccountLogin` → `CharacterLogin` → `CNFCharacterLogin` + `CreateMob`), passo `Action` com resultado limitado à cena e `ClientTick` ecoado, sessão persistida e release `disconnect` gravando posição/versão no checkpoint real, além de `/ready`, `/metrics` e controle kick/broadcast nos dois canais | processo filho/servidor |
| Propriedade | (n/a) | — | — |

Fechado em 2026-12-11: quatro alvos. Os dez arquivos soltos viraram assuntos, e cada alvo diz o nível
que ele prova.

**Medido em 2026-12-16 (`V`):** 22 arquivos em `crates/wyd-server/tests/` (alvos `contrato`, `e2e`, `integracao` e `sistema`); `tests/contrato/dominio.rs` guarda a fronteira pura de `src/dominio/` e as bordas de `aplicacao/`/`porta/` (3 testes da `R3`); `tests/contrato/adaptadores.rs` (4 testes da `R4`/`R5`/`R7`) confere os módulos da árvore (inclui `bootstrap/contas.rs`), `wyd-core` na composição, a ausência dos módulos antigos e reprova qualquer `.rs` de `src/` acima de 300 linhas pelo nome do módulo; `tests/contrato/importacao.rs` (2 testes da `R7`) guarda o grafo de importação entre camadas e reprova uma árvore sintética com import proibido; `tests/contrato/monitoramento.rs` confere os dois canais, contas, feature flags, DSN `wyd_game` e `--ready` no Compose/Dockerfile, e na `R6` a URL de métricas do portal e as URLs de controle dos dois canais (19 testes de contrato no total); `tests/e2e/login_do_binario.rs` cobre os quatro casos do login CPSock real em instância única; `tests/e2e/login_com_dsn.rs` exercita o login real contra servidor já em execução (Compose/processo) com `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN`, `WYD_E2E_CPSOCK_BIND_CANAL1` (ou o apelido `WYD_E2E_CPSOCK_BIND`) e `WYD_E2E_CPSOCK_BIND_CANAL2`, conferindo sessão viva em `game.session`, personagem consultado via `SessaoPostgres`/`carregar_personagem` (`wyd_game`), seleção de `Caçadora` slot 3 pelo fio (`CharacterLogin`), respostas `CNFCharacterLogin` (1832 B) + `CreateMob` (232 B), passo `Action` (resposta com posição resultante, `ID=30000` e `ClientTick` ecoado), `game.session.character_id` na mesma sessão e release `disconnect` gravando posição/versão no checkpoint real, lendo banco/socket sem `sleep`; `tests/e2e/login_dois_canais.rs` sobe os canais 1 e 2 como processos distintos, com portas efêmeras e o mesmo arquivo de contas, e prova credencial certa/errada, conta inexistente, seleção tolerada, recusas de estado inválido, health/ready/métricas 200, kick/broadcast 200 e 401 com token errado nos dois canais; `tests/suporte/login_comum.rs` centraliza os helpers de login usados pelos e2e de login e pelo teste de sistema; `tests/e2e/processo.rs` prova `event=start` com `core_tick=1`; `tests/e2e/composicao.rs` prova que cada conexão avança um tick do core e que o restart drena a fila, esperando eventos na fila em vez de `sleep`; `tests/sistema/delivery_pg.rs`, `tests/sistema/sessao_pg.rs` e `tests/sistema/sessao_processo_pg.rs` são os alvos PostgreSQL (feature `pg`). 196 testes verdes no crate (150 lib, 0 main, 19 contrato, 9 e2e, 18 integração; `pg` desligado), dos quais 20 são unitários do domínio e 20 são testes de casos de uso da aplicação com dublês; com `--features pg` são 205 (9 de sistema: 1 de entrega, 5 de sessão/personagem/diagnóstico e 3 do processo real). Sem `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN`, os testes `pg` retornam sem rodar (limitação registrada).

A `R3` cobriu os quatro casos de uso com dublês em `src/aplicacao/` (aceite e recusa de login, versão fora do gate, sessão inválida; controle com fila/auditoria falsas, corpo grande, token, papel, corpo inválido e fila indisponível; dreno com lote e erro do repositório; status com métricas falsas) e ligou `/serv00.htm` ao `PublicarStatus`, provado também em `tests/integracao/http_status.rs` com o `ServiceMetrics` real.

A `R4` moveu adaptadores e bootstrap para `adaptador/`, `infra/` e `bootstrap/` sem mudar os bytes do login nem as rotas; os caminhos `cpsock`, `http`, `arquivo`, `memoria`, `postgres`, `ecap` e `peer` foram atualizados nos testes e binários, e a guarda de `tests/contrato/adaptadores.rs` fixa o teto de 300 linhas e a ligação do `wyd-core` em `bootstrap/composicao` (`MotorDoCanal`). A revisão da `R4` removeu reexports e funções públicas sem uso, corrigiu a checagem de registro truncado no `wydcap` e adicionou 4 testes de erro do formato (versão, cabeçalho e registro truncados e CRC); o `Simulacao` usa cena 0×0 até o catálogo de mapas, e mundo jogável não é prometido por estes testes.

A `R5` prova o processo e o Compose: 6 testes unitários em `bootstrap/contas` cobrem geração do arquivo `login:hash-argon2id`, preservação de arquivo existente, arquivo vazio, credencial ausente, usuário inválido e a flag de login (desligado não cria; ligado gera); 2 testes de parsing e 1 de `--ready` cobrem as sondas; o contrato de `monitoramento.rs` lê o Compose/Dockerfile. A prova de stack é o `docker compose up -d` observado com os cinco serviços healthy e sem restart loop, com `db-init` concluído e os dois processos usando `--ready` no healthcheck.

A `R6` prova a stack real de ponta a ponta: login CPSock correto/errado e conta inexistente nos dois canais (`WYD_E2E_ANEXAR=1` em `127.0.0.1:8281` e `127.0.0.1:8282`); de dentro da rede (`docker exec wyd-portal-1 node`), `/health` e `/ready` dos dois canais responderam 200, `/metrics` dos dois respondeu 200 com `wyd_server_uptime_seconds` e `wyd_server_channels_published`, `POST /internal/v1/control` de kick e broadcast respondeu 200 `{"delivered_to":1}` nos dois canais, e `/admin/monitoramento/jogadores` respondeu 200 sem “Não medido” com as métricas reais (sessão temporária criada e revogada via gateway). O e2e `login_dois_canais.rs` passou a cobrir health/ready/métricas/controle nos dois canais e o contrato `monitoramento.rs` ganhou a guarda das URLs de métricas/controle. A captura real (`LCLI-03`, `LPRT-03`, `LPRT-06`) continua fora desta prova.

A `R7` fechou as guardas de arquitetura: `tests/contrato/importacao.rs` (2 testes) reprova imports de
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
módulo foi separado em arquivo próprio (`composicao.rs` 300 linhas com `composicao/mundo.rs`, `testes.rs` 283) para manter o teto
de 300.
Na mesma data, a persistência real de sessão/personagem entrou no caminho de produção do login CPSock:
`porta::repositorio_sessao::RepositorioSessao`, `aplicacao::sessao_persistida::SessoesDoCanal` (8 testes
com dublê: abertura, seleção, leitura, liberação, erros e checkpoint no release com sucesso/falha),
`porta::checkpoint::CheckpointDeSessao` (devolve `RelatorioCheckpoint { gravadas }`) e `RelatorioDePosicoes` (recorte por sessão, implementado por `CheckpointPostgres`), `adaptador::saida::postgres::sessao::SessaoPostgres` (3 testes sem
banco) e `adaptador::saida::postgres::checkpoint::CheckpointPostgres` (2 testes sem banco, sobre o adaptador
C4 real); `adaptador/entrada/cpsock/testes_sessao.rs` tem 6 testes com dublê (login aceito abre/libera, falha
ao abrir impede o CNF, release do login aciona o checkpoint e diagnóstico explícito de checkpoint ausente/sem posição). `bootstrap::servicos::testes` (1 teste, em `bootstrap/servicos/testes.rs`) prova que `preparar_persistencia` monta o checkpoint real no mesmo `Arc<SessaoPostgres>` do CPSock, injeta `RelatorioDePosicoes` e liga a presença (`tem_mundo`); `bootstrap::presenca::testes` (3 testes sem banco) cobre `PresencaDoCanal` (entrada, passo com tick/limite da cena, saída sem entidade órfã). `tests/sistema/sessao_pg.rs` exercita o
adaptador e o caso de uso reais contra PostgreSQL 17 descartável (5 verdes, `migrate: 38 aplicada(s)`), abre/
consulta/seleciona/libera sessão e personagem, confere `game.session` diretamente, prova o release real
de `SessoesDoCanal` com personagem selecionado, entidade via `MotorDoCanal::spawn` e
`CheckpointPostgres::vincular` pela cadeia `CheckpointPostgres`/`AdaptadorCore` real, lendo
`game.character.pos_x/pos_y/version` em `release_real_do_cpsock_persiste_posicao_pelo_checkpoint`, e o
diagnóstico explícito sem posição em `release_real_sem_posicao_persistida_devolve_diagnostico_explicito`, inclusive com outra sessão real no mundo gravada pelo checkpoint; `ticks_com_entidade_vinculada_nao_gravam_antes_do_release_e_checkpoint_grava_no_release` prova que 100 avanços de tick com entidade vinculada deixam intacto o estado pré-persistido de `game.character` (`(10, 20)`, versão 3) e que o checkpoint explícito grava o estado pós-tick `(0, 0)` com versão 4 no release, limpando a contagem da sessão; `duas_sessoes_liberadas_em_sequencia_sem_entidade_orfa_no_checkpoint` prova duas sessões selecionadas via `PresencaDoCanal`, liberadas em sequência, com posição/versão gravadas e mundo vazio ao fim. `tests/sistema/sessao_processo_pg.rs` (feature `pg`, 3 testes)
sobe o processo real do `wyd-server` contra PostgreSQL 17 descartável, conecta o cliente CPSock via TCP
e prova login com sessão viva em `game.session`, liberação com `released_reason = 'disconnect'` ao
fechar o socket, gravação recusada sem `CNFAccountLogin` e banco indisponível sem `CNFAccountLogin`; a
sincronização usa log do processo e leitura do socket, sem `sleep`, e cada teste limpa as próprias
fixtures. O pool do `SessaoPostgres::abrir` é preguiçoso para o listener aceitar TCP com banco fora e
falhar o login com `Erro::Persistencia`. O e2e `tests/e2e/login_com_dsn.rs` (1 teste) exercita o login real contra servidores já em execução
(Compose/processo real) nos dois canais com `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN`,
`WYD_E2E_CPSOCK_BIND_CANAL1` (com apelido `WYD_E2E_CPSOCK_BIND` para o canal 1) e
`WYD_E2E_CPSOCK_BIND_CANAL2` (canal 2); confere a sessão viva em `game.session` com o canal correto,
consulta o personagem da conta via `SessaoPostgres`/`carregar_personagem` (`wyd_game`), envia `Action`
(tick 77, destino `(7,9)`) e confere resposta `(0,0)` com `ID=30000`/tick ecoado, e, ao fechar o socket,
espera o release `released_at`/`released_reason = 'disconnect'` gravando `pos_x/pos_y=(0,0)` e versão +1
em `game.character`, lendo o banco e o socket, sem `sleep`. Em 2026-12-16 o teste foi executado sem skip em
Compose descartável com PostgreSQL 17 (`migrate: 38 aplicada(s)`) e os dois canais (`127.0.0.1:18281` e
`127.0.0.1:18282`), definindo `WYD_E2E_CPSOCK_BIND=127.0.0.1:18281`: passou (`1 passed`), cada canal
registrou `result=em_cena` e `result=passo ... pos_x=0 pos_y=0 client_tick=77`, sem `CheckpointSemPosicao`;
sem DSN ou sem os endereços explícitos, retorna sem rodar.

A `sonda` header-only de 12 B após o login continua tolerada sem resposta (`login_do_binario` e
`login_dois_canais`); o `CharacterLoginFail` (12 B) cobre slot inválido e a seleção válida responde pelos
payloads novos (`testes_resposta.rs` 85 linhas e `testes_selecao.rs` 254 linhas, 20 testes CPSock no
total).

O crate ficou com 89 `.rs` em `src/` (10985 linhas; maior `bootstrap/composicao.rs` e `aplicacao/sessao_persistida/testes.rs`, 300),
22 arquivos de teste e 196 testes verdes com `pg` desligado (150 lib, 0 main, 19 contrato, 9 e2e, 18
integração) e 205 com `--features pg` (9 de sistema). Os testes de limpeza cobrem
`CheckpointPostgres::limpar_sessao` (remove alvos/gravações da sessão liberada, preserva as demais e registra
ids em `liberadas`, ignorados por `salvar`), a chamada no release de `SessoesDoCanal`, inclusive em erro do
repositório, e duas sessões liberadas em sequência sem entidade órfã; os testes reais de `sessao_pg` provam em
PostgreSQL 17 que avanços de tick não alteram `game.character` antes do release e que o checkpoint explícito
grava no release. `cpsock/testes_movimento.rs` cobre o `Action` pelo fio (posição/target, `ID=30000`, tick
ecoado e release com `sair`); `testes_selecao.rs` ganhou os helpers compartilhados. Em 2026-12-16,
`tests/sistema.rs` foi executado sem skip contra PostgreSQL 17.12 descartável (`migrate: 38 aplicada(s)`):
9 verdes (`V`). A captura real do
`WYD.exe` segue evidência operacional pendente.

## O que cada teste precisa provar

1. **Composição:** um binário, um processo por canal; dois canais isolados.
2. **`ready`:** 200 só com socket + banco + tick; senão 503.
3. **Controle:** 401 sem token; 503 processo caído; 200 com `delivered_to`.
4. **Shutdown:** `SIGTERM` drena e persiste, sem perda silenciosa.
5. **ECAP:** captura local em loopback; não exposto externamente.
6. **Sem PII em log:** varredura de log.

## Isolamento

- Testes Rust com `cargo test`; processo efêmero por teste.
- Fixtures por factory; nenhum id mágico.
- Proibido `sleep` como sincronização.
- Cobertura mínima de 85% por capacidade.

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
