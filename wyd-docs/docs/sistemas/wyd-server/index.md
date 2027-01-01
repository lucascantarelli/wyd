# wyd-server — visão geral

> Pergunta: "o que o `wyd-server` é, o que ele já deve ao `wyd-admin` e por onde começo a ler?"
> Público: Desenvolvedor novo, arquitetura e operação
> Dono: equipe do wyd-server

**Estado:** plano de camadas concluído (2026-12-15); `R0`–`R7` aplicados, com `tests/qualidade/importacao.rs`, guarda de 300 linhas reprovando pelo nome do módulo e `.env.example` revisado; em 2026-12-16, o checkpoint do release de sessão foi ligado em `bootstrap/composicao` e no release do CPSock (`CheckpointDeSessao`, `CheckpointPostgres` sobre o adaptador C4 real, com dublês nos testes), a persistência real de sessão/personagem entrou no login CPSock (`RepositorioSessao`, `SessoesDoCanal`, `SessaoPostgres`) e o **fluxo de seleção de personagem e entrada em cena pelo fio CPSock** foi implementado (`dominio/encodacao.rs` CP1252, `cpsock/resposta_selecao.rs`/`selecao.rs`, `CNFAccountLogin` com lista da conta, `CharacterLogin` → `CNFCharacterLogin` + `CreateMob`, `CharacterLoginFail`, `listar_personagens` no `wyd-db`); o e2e `tests/e2e/login_com_dsn.rs` provou login, seleção de `Caçadora` slot 3, entrada em cena, `game.session.character_id` persistido e release `disconnect` em Compose descartável com PostgreSQL real, sem `sleep` (log `result=em_cena sessao=79 conta=1 personagem=1 slot=3 client_id=79`); em 2026-12-17 voltou a passar sem skip (`1 passed`, `migrate: 39 aplicada(s)`) contra PostgreSQL 17 descartável e dois processos reais nos canais 1 e 2 (`127.0.0.1:18283` e `127.0.0.1:18284`), com `result=passo ... pos_x=0 pos_y=0 client_tick=77` (na cena 0×0 da época; superado em 2026-12-21, `lacunas.md` §39) e sem `CheckpointSemPosicao`. O crate tem 157 `.rs` em `src/` (22979 linhas), 194 funções públicas, 28 arquivos de teste, 355 testes verdes com `pg` desligado (286 lib, 21 contrato, 6 `controle_tls`, 12 e2e, 30 integração); `--features pg --no-run` compila os 14 de sistema (incluindo processo real + TCP, consumo e abertura atômicos do handoff em `OpenSessionWithHandoff` com rollback em falha e replay `TrocaJaUsada`, release com posição/diagnóstico sem posição, 100 ticks sem gravar antes do release, gravação pelo checkpoint explícito em `sessao_pg.rs`, troca de canal `/srv` 1→2→1 entre dois processos com token e relogin, replay durável inclusive após reinício do destino e recusa de canal desabilitado/incompatível); o `MotorDoCanal` drena e descarta os eventos do barramento no boot e a cada avanço, o bootstrap compartilha o checkpoint real e o relatório de posições por sessão no mesmo `SessaoPostgres` do CPSock (`bootstrap::servicos::testes`), e no release `CheckpointPostgres::limpar_sessao` descarta os vínculos/gravações da sessão liberada sem afetar as demais; na reentrada, `vincular` substitui o alvo da sessão e `PresencaDoCanal::entrar` desvincula o anterior, enquanto `sair` desvincula a entidade e limpa a sessão. Em 2026-12-17 o CPSock fechou a conversa de jogo completa de `G-05` via `_MSG_MessageChat` (`0x0333`): `dominio/conversa.rs` + `conversa/{linha,alcance,filtro,testes}.rs`, `porta/conversa.rs`, `aplicacao/sessao_persistida/{conversa,mundo}.rs`, `adaptador/entrada/cpsock/{chat,conversa}.rs` e `adaptador/saida/postgres/sessao.rs` sobre `atributos_de_chat` no `wyd-db` aplicam sete canais (local, global, party, guilda, sussurro, grito e GM), alcance por raio (local 18/grito 36, `H`), membros de party/guilda, par do sussurro, staff no GM, mute/filtro por sessão, `MessagePanel` em recusa sem entrega, sessão viva nos inválidos e texto fora do log (`testes_conversa.rs` + `testes_conversa/{repo,suporte,canais,erros}.rs`, 11 testes de fio; `dominio::conversa`, 7 testes unitários); a party em produção fica `None` até o subsistema de party e raios/termos/prefixo/limite seguem `H` até `F-chat`/C. Em 2026-12-17 o consumo de controle (`kick`/`broadcast`) entrou no CPSock (`lacunas.md` §18): o HTTP enfileira o JSON real do admin (`scope` objeto), `dominio::controle` tipa `EscopoBroadcast`, `aplicacao::consumir_controle` aplica o lote e `cpsock::{controle,servidor,conexao}` entrega `MessagePanel` CP1252/128 B às sessões do escopo e encerra só o alvo do `kick` com `ReleaseReason::Admin` (idempotente com o admin), sem logar texto/token. Em 2026-12-17 o passo 6 passou a consumir o deslocamento puro do `wyd-sim` (`LSIM-09`, `FORMULA_VERSION = 1`) com a velocidade do `Action.speed` e limite por eixo, e, desde 2026-12-21, usa a cena real 4096×4096 no core (`LADO_DO_MAPA`, `lacunas.md` §39), com passo autoritativo medido no cliente 7662; `economy/repasse` não tem fluxo definido no servidor e aguarda decisão do dono (`lacunas.md` §19). `LCLI-03`/`LPRT-03`/`LPRT-06` fecharam como decisão de escopo/registro; a captura real do `WYD.exe` segue evidência operacional pendente.

**Timeouts e limites HTTP (2026-12-18):** os listeners HTTP das sondas, das métricas e do controle TLS usam prazo de 2 s, teto de cabeçalho de 16 KiB e teto de corpo de 8 KiB nas sondas, respondendo `413` no excesso sem alocar o tamanho declarado; os testes `tests/integracao/controle_http.rs`, `metricas::testes` e `tests/controle_tls.rs` cobrem os limites e o timeout (`lacunas.md` §27).

**Captura ECAP/peer A1 e controle local (2026-12-18):** o primeiro frame do peer usa prazo total de `ocioso` e cliente ocioso encerra sem `E_IO`; o ECAP drena por até 5 s após `client_eof`, encerra em `peer_eof` e faz `join` das bombas inclusive no erro; o `--control` limita a linha a 4 KiB e atende conexões em paralelo, com `join` antes da saída (`lacunas.md` §28).

**Sonda UDP do CPSock de produção (2026-12-17):** o listener CPSock do processo de produção faz bind de `UdpSocket` na mesma porta TCP e ecoa a sonda de 4 bytes via `status::servir_sonda_udp`, antes de logar `listening`; o override do Compose publica `8281/udp` e `8282/udp`, o contrato de `monitoramento` exige as duas linhas `/udp` e `cpsock/testes_rede.rs` cobre o eco (`lacunas.md` §22; 10 testes no módulo no estado atual, incluindo recuo de aceite e liberação de vaga/cota desde a revisão da N3). Não é o `EPROD` completo; o status na porta 80 do Compose de dev entrou na §23 e o deploy/ingresso de produção segue aberto.

**Status e alias do cliente 7662 (2026-12-17):** o override do Compose publica `/serv00.htm` do canal 1 em `127.0.0.1:80` (`WYD_SERVER_STATUS_PORT`) e o canal 2 no alias `127.0.0.2:8281` TCP+UDP (`lacunas.md` §23); o contrato `override_publica_status_na_porta_80_e_alias_do_cliente_7662` e o e2e `login_dois_canais.rs` cobrem `GET /serv00.htm` 200 com corpo `0\n0\n` sem vírgula nos dois canais.

**Atualização `N4` (2026-12-17):** o listener CPSock passou a consumir o adaptador Tokio do `wyd-net` (`RedeCpsock` como fachada fina, `listener.rs` aceitando em `RuntimeTokio`/`ListenerTokio` e atendendo cada conexão admitida em thread própria com `ConexaoDeRede`/`EscritorTokio`); tetos, taxa e prazos continuam vindo exclusivamente de `PerfilDeRede::medido`/aplicação. Nessa árvore, `cargo test -p wyd-server --lib` passou 223 testes e `--test contrato` 20, e a verificação em loopback pós-`N4` está em `planejamento-0.1.0/wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.6.4; a `N5` do `wyd-net` fechou em 2026-12-17 (`tests/qualidade/guardas.rs` + `tests/qualidade/guardas/regras.rs`, 68 testes na `N5` e 78 no estado atual, cobertura remedida em 2026-12-19 em 91,12% linhas/91,54% regiões/91,77% funções) e o plano `N0`–`N5` está concluído, sem próximo item executável desbloqueado na fila. A revisão da `N4` do `wyd-net` (2026-12-18) corrigiu o prazo total do handshake, adicionou testes de handshake lento e de serialização de escritores concorrentes, reordenou a criação de runtime/listener no listener CPSock, trocou `key_word` para `Acquire`/`Release` e aplicou o prazo ocioso medido à escrita do `EscritorTokio`/`ConexaoDeRede::escrever` (timeout de escrita desliga o socket) e a cobertura de EOF prematuro em `ler_exato`, sem mudar o contrato do listener. A revisão da N3 do `wyd-net` (2026-12-17) fechou o recuo de aceite do listener CPSock (50 ms–1 s, logado e com recuperação testada) e a prova em socket real de liberação de vaga total/cota por IP (`cpsock/testes_rede.rs`, 10 testes), com `cargo test -p wyd-server --all-targets` em 281 verdes (232 lib, 21 contrato, 9 e2e, 19 integração) e 295 com `--features pg`.

O `wyd-server` compõe o processo do servidor e roda **um processo por canal**: abre o bind do CPSock,
monta o `wyd-net` sobre o `wyd-core`, publica saúde e prontidão e recebe comando administrativo. É
o dono da topologia e do ciclo de vida do processo; a regra de jogo é do `wyd-core`.

## O que ele não faz

| Fora | Dono |
|---|---|
| byte, opcode, encoding | `wyd-protocol` |
| socket, timeout, rate-limit | `wyd-net` |
| tick, combate, cena | `wyd-core` / `wyd-sim` |
| SQL e migrations | `wyd-db` |
| auditoria e escrita administrativa | `wyd-admin` |

## A obrigação que ele já tem

O canal de controle foi **decidido** (`LAC-ADM-03`, opção A): o `wyd-admin` chama
`POST /internal/v1/control` no processo do canal, autentica com segredo próprio e só grava
`released_at`/`audit_log` **depois** do ack `200` com `{delivered_to}`. Processo fora do ar é `503`
sem escrita.

**Implementado (`V`):** `crates/wyd-server/src/adaptador/entrada/http/controle.rs` atende
`POST /internal/v1/control` no mesmo listener das sondas, com `Authorization: Bearer`, recusa `401`
sem token, `403` para papel `member`, `405` para método errado, `413` acima de 8 KiB e corpo JSON
inválido `400`; o comando entra numa fila local e só então o `200 {"delivered_to":1}` é devolvido, com
ação e `x-trace-id` na auditoria (testes no módulo). Desde 2026-12-17 o CPSock consome a fila enquanto o
listener está no ar (`cpsock::{controle,servidor}`, `aplicacao::consumir_controle`, `porta::controle`):
`broadcast` entrega `_MSG_MessagePanel` em CP1252/128 B no escopo do processo e `kick` encerra só a sessão
alvo, liberando-a com `ReleaseReason::Admin` (idempotente com o `UPDATE ... released_at IS NULL` do admin);
`scope` objeto (`{"all":true}` ou `{"group_id":N,"channel":N}`) do admin é lido no domínio, com formas
legadas aceitas, e texto/token não entram em log. O Compose configura
`WYD_SERVER_CONTROL_URLS`/`WYD_SERVER_CONTROL_TOKEN`, e o alvo `kick_broadcast` do `wyd-admin` prova o
contrato com dublê. Na R6 (2026-12-15), o elo HTTP foi provado de ponta a ponta nos dois processos da
stack: `kick` e `broadcast` responderam 200 `{"delivered_to":1}` de dentro da rede, assim como `/health`,
`/ready` e `/metrics`; os testes de fio do CPSock provam a entrega real às sessões registradas, e o teste
`tests/e2e/login_dois_canais.rs` acompanha o `scope` objeto. O Compose sobe os dois
canais com `bootstrap/contas` preparando o arquivo de dev, `WYD_DB_URL_GAME` (`wyd_game`) para o dreno e
healthcheck real em `--ready`; `docker compose up -d` deixa os cinco serviços healthy, e a página de
monitoramento do portal respondeu 200 sem “Não medido” consumindo `WYD_OPS_METRICS_URL` real (R6).

## Como isso é provado primeiro

A primeira prova deste sistema não é uma feature: é a fatia mínima **login → entrada no mundo → um passo**,
com as mensagens, os goldens e os critérios de ponta a ponta registrados em
`planos/esqueleto-de-ponta-a-ponta.md` (`planejamento-0.1.0/wyd-server/docs/planos/esqueleto-de-ponta-a-ponta.md`). Ela
depende do handshake provado por captura; a topologia mínima já está decidida (`LSRV-01`, `LSRV-02`),
e `LPRT-03`/`LPRT-06` fecharam em 2026-12-16 como decisão de escopo/registro com seleção e entrada em
cena implementadas e provadas no e2e real; a captura real do `WYD.exe` segue pendente para golden. A captura local é o `ECAP`, não
o endpoint de produção (`EPROD`): a distinção está em
`specs/endpoint-de-captura.md` (`planejamento-0.1.0/wyd-server/docs/specs/endpoint-de-captura.md`).

## O que falta

As cinco lacunas fecharam. `Q-SRV-5` foi respondida na **opção C, com quarentena**, mas a
medição do peer **reprovou a condição**: o binário de referência sobe em loopback, porém não existe em clone
limpo, depende de `MIGRATIONS_DIR` manual e compila verificação de versão 12000 contra o cliente 7640/7662.
**A1 passa a depender da opção A**, com o peer do próprio `wyd-server`. O `ECAP` e o peer foram
implementados (`wyd-capture-endpoint`, `wyd-peer-a1`); a conversa de jogo completa de `G-05` via `MessageChat`
foi fechada em 2026-12-17 (`lacunas.md` §17) e o consumo de `kick`/`broadcast` pelo CPSock na §18, com a party
em produção pendente do subsistema de party; o passo 6 passou a consumir o deslocamento puro do `wyd-sim` (`LSIM-09`) em 2026-12-17 (`lacunas.md`
§19), a cena do canal passou a 4096×4096 e o passo autoritativo foi medido no cliente 7662 em 2026-12-21 (`lacunas.md` §39), e o próximo item em aberto da fila do servidor é o catálogo de mapas/cena jogável (sem colisão por tile), bloqueado por
fonte/curadoria (`wyd-db`/dono de arquitetura precisam fornecer o catálogo); `economy/repasse` foi decidido em
2026-12-17 pela opção A (fica fora do servidor; o passo 6 fecha com o movimento, `lacunas.md` §19); o
ECAP/CLI passaram a suportar duas sessões simultâneas em loopbacks distintos (`127.0.0.1:8281` e
`127.0.0.2:8281`) em 2026-12-17 (`lacunas.md` §20); a captura real A1 segue
bloqueada por
operador/ambiente (cliente real com operador distinto e segunda leitura); a CLI `wyd-captura` foi restaurada em
`wyd-client/tools/` em 2026-12-15; a implementação do recorte A1 está entregue e os testes passam. **A1 foi autorizada (resposta A)** — captura real e segunda leitura pendentes como evidência operacional; `LPRT-03`/`LPRT-06` fecharam como decisão de escopo/registro em 2026-12-16.

## Limite desta documentação

- Não afirma porta, capacidade, latência ou jogadores por canal; o número de canais está decidido (`LSRV-02`).

## Decisões

As cinco lacunas fecharam: `LSRV-01` e `LSRV-02` (composição e canais), `LSRV-03`
(`ready` com socket + banco + tick), `LSRV-04` (shutdown como execução; `WYDDB-021` dona da sequência) e
`LSRV-05` (peer de A1: C com quarentena, condição reprovada; A1 depende de A e foi
autorizada). O registro está em
Decisões do `wyd-server` (`planejamento-0.1.0/wyd-server/docs/proposta-decisoes-server.md`); o estado de cada lacuna continua em `lacunas.md`.

## Mapa de páginas

Este mapa garante que toda página de `docs/` seja alcançável a partir deste índice; a pasta dona continua sendo a fonte do conteúdo.

### arquitetura

- [componentes](arquitetura/componentes.md)

### arquitetura/adr

- [ADR-SRV-0001 — Captura S7 (peer de A1)](arquitetura/adr/adr-srv-0001-captura-s7.md)
- [ADRs — `wyd-server`](arquitetura/adr/index.md)

### planos

- `plano-de-testes` (`planejamento-0.1.0/wyd-server/docs/planos/plano-de-testes.md`)
- `reorganizacao-em-camadas` (`planejamento-0.1.0/wyd-server/docs/planos/reorganizacao-em-camadas.md`)
- `esqueleto-de-ponta-a-ponta` (`planejamento-0.1.0/wyd-server/docs/planos/esqueleto-de-ponta-a-ponta.md`)
- `metricas` (`planejamento-0.1.0/wyd-server/docs/planos/metricas.md`)

### specs

- `requisitos` (`planejamento-0.1.0/wyd-server/docs/specs/requisitos.md`)
