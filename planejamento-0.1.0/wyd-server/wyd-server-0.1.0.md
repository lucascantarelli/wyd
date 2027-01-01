> Pergunta: "em que estado está o `wyd-server` hoje e o que falta para fechar a fila de camadas até a `0.1.0`?"
> Público: desenvolvimento, arquitetura e QA do `wyd-server`
> Dono: equipe do `wyd-server`
> Base: [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md); [`esqueleto-de-ponta-a-ponta.md`](docs/planos/esqueleto-de-ponta-a-ponta.md); [`metricas.md`](docs/planos/metricas.md); [`lacunas.md`](lacunas.md); `crates/wyd-server/`
> Revisado em: 2026-12-18

**Estado:** execução (2026-12-16). As fatias `F1`–`F3` foram entregues em **2026-12-04**: `/health`, `/ready`,
`/serv00.htm`, sonda UDP, `POST /internal/v1/control` (kick/broadcast com token, ack e auditoria), o
ECAP e o peer de A1. O plano de reorganização em camadas foi aceito em 2026-12-15; `R0`, `R1`, `R2`,
`R3`, `R4`, `R5`, `R6` e `R7` estão aplicados (domínio puro, aplicação/portas, adaptadores em `adaptador/`, `infra/` e
`bootstrap/`, login nos dois canais, `wyd-core` ligado em `bootstrap/composicao`, contas no bootstrap,
healthcheck `--ready`, Compose com cinco serviços healthy e prova de ponta a ponta dos dois canais e do
portal). A `R7` fechou as guardas de importação e de teto por nome, revisou o `.env.example` e atualizou
as páginas do servidor. Em 2026-12-16, o checkpoint do release foi ligado em `bootstrap/composicao` e no release do CPSock
(`CheckpointDeSessao`/`CheckpointPostgres` sobre o adaptador C4 real, com dublês nos testes), a
persistência real de sessão/personagem entrou no login CPSock (`RepositorioSessao`, `SessoesDoCanal`,
`SessaoPostgres`), e o fluxo de **seleção de personagem e entrada em cena pelo fio CPSock** foi fechado
(`CNFAccountLogin` com lista da conta, `CharacterLogin` → `CNFCharacterLogin` + `CreateMob`, CP1252,
`log` em `resposta_selecao.rs`/`selecao.rs`, `listar_personagens` no `wyd-db`), com e2e real contra PostgreSQL 17
descartável e dois processos reais (`WYD_SERVER_TEST_URL`/DSN PostgreSQL 17): login, seleção de `Caçadora` slot 3, entrada em
cena e sessão persistida (`game.session.character_id` e release `disconnect`), sem `sleep`; em 2026-12-17 o e2e passou sem skip
(`1 passed`, `migrate: 39 aplicada(s)`) nos canais 1 e 2 (`127.0.0.1:18283` e `127.0.0.1:18284`). O crate tem
194 `.rs` em `src/`, 202 funções públicas, 28 arquivos de teste, 422 testes listados sem `pg` e 442 com `--features pg` (20 de sistema, executados em PostgreSQL 17 descartável em 2026-12-23). Em 2026-12-22/23 a visibilidade ganhou confirmação determinística, fila FIFO por sessão, tratamento de escritor lento/falho e 35 testes em `testes_visibilidade/` (33 de fio + 2 de domínio), incluindo concorrência de seleção, passo, logout e teleporte por barreira (`lacunas.md` §§40–42); o spawn pela última cidade foi implementado em 2026-12-23 (`D1=A, D2=A, D3=A, D4=A, D5=T1`; migration `0040`, `SCHEMA_VERSION=40`, `last_city`, `dominio/cidade.rs`, `Restart` com `Action Effect=1`; `lacunas.md` §43). Em 2026-12-18 os listeners HTTP do processo ganharam prazo de 2 s e tetos de cabeçalho/corpo, com `413` no excesso (`lacunas.md` §27), e a revisão da captura ECAP/peer A1 e do controle local (`lacunas.md` §28) deixou o primeiro frame do peer com prazo total, o ECAP com drenagem de 5 s e encerramento em `peer_eof` e o `--control` com linha de 4 KiB e atendimento concorrente. O listener CPSock do processo de produção passou a ecoar a sonda UDP de 4 bytes na mesma porta TCP/UDP em 2026-12-17 (`status::servir_sonda_udp`; `8281/udp` e `8282/udp` no override do Compose; `lacunas.md` §22), pré-requisito para o cliente 7662 habilitar `Conectar`; no Compose de dev, o override também publica `/serv00.htm` do canal 1 em `127.0.0.1:80` (`WYD_SERVER_STATUS_PORT`) e o canal 2 no alias `127.0.0.2:8281` TCP+UDP (`lacunas.md` §23). A revisão da N3 do `wyd-net` (2026-12-17) fechou o recuo exponencial de 50 ms–1 s no erro persistente de aceite do listener CPSock, logado com tentativa/espera e com recuperação testada, e provou em socket real que encerrar conexão devolve vaga total e cota por IP no limite configurado (`cpsock/testes_rede.rs`, 10 testes). O gate de canal no CPSock (`acoes.rs`) recusa PvP no papel `verde` e loja pessoal fora do `verde` com `MessagePanel`, mantendo os handlers de dano/loja fora até existirem. A conversa de jogo completa de `G-05` via `_MSG_MessageChat` (`0x0333`) foi implementada em 2026-12-17: `dominio/conversa.rs` + `conversa/{linha,alcance,filtro,testes}.rs` classificam canais/comandos e preservam bytes CP1252, `porta/conversa.rs`/`aplicacao/sessao_persistida/{conversa,mundo}.rs` registram presença/posição e processam o chat sem persistência, e `adaptador/entrada/cpsock/{chat,conversa}.rs` aplicam sete canais (local, global, party, guilda, sussurro, grito e GM), alcance por raio (local 18/grito 36, `H`), membros de party/guilda, par do sussurro, staff no GM, mute/filtro por sessão (`/mute`, `/unmute`, `/filtro on|off`), `MessagePanel` em recusa sem entrega e texto nunca em log; linha vazia, comando ignorado (`/cp`) e corpo inválido mantêm a sessão. A guilda vem de `game.guild_member` via `atributos_de_chat` no `wyd-db`; a party em produção fica `None` até existir o subsistema de party, e raios/termos/prefixo/limite seguem `H` até a captura `F-chat`/C. O vínculo de produção foi ligado sem depender do
fio: `porta::mundo::PresencaNoMundo` é implementado por `bootstrap::presenca::PresencaDoCanal` (sobre o mesmo
`MotorDoCanal`/`CheckpointPostgres`) e injetado em `SessoesDoCanal::com_mundo` por `bootstrap::servicos`; a
seleção cria a entidade em `PersonagemResumo::posicao_inicial()` e chama `CheckpointPostgres::vincular`, e o
release faz despawn e `limpar_sessao`. Na reentrada, `vincular` substitui o alvo da sessão e `PresencaDoCanal::entrar`
desvincula o alvo anterior; `sair` desvincula a entidade e limpa a sessão. `CheckpointPostgres::limpar_sessao` remove vínculos/gravações da sessão
liberada sem reter ids; como o despawn acontece antes, duas sessões liberadas em sequência não falham por
entidade órfã (`tests/sistema/sessao_pg.rs`). Em PostgreSQL real, 100
avanços de tick com entidade vinculada não alteram `game.character` antes do release e o checkpoint grava a
posição no release. O processo real + PostgreSQL + TCP também prova relogin na mesma conta recuperando a
posição/versão gravadas pelo checkpoint (`tests/sistema/sessao_processo_pg.rs`, 5 verdes). O CPSock trata `Action`: `Action.speed` e o destino atravessam `SessoesDoCanal`/`PresencaDoCanal` até
`MotorDoCanal::mover_para_com_velocidade`, que consome `wyd_sim::movement::deslocamento` em terreno neutro
(`FORMULA_VERSION = 1`), limita por eixo, avança um tick (o core limita à cena real 4096×4096, `LADO_DO_MAPA`, `lacunas.md` §39), drena eventos e responde
com posição resultante, `HEADER.ID=30000` e `ClientTick` ecoado; `mover_para` permanece como caminho legado.
erro vira `ErroSessaoPersistida::Mundo` e log `result=movimento_recusado`. Cobertura de falha:
corpo inválido e movimento recusado não respondem e mantêm a sessão, deslocamento que estoura `i32` não avança
tick, seleção fora da listagem não entra no mundo e o release sai do mundo mesmo com erro do repositório. O release com personagem
selecionado sem checkpoint/posição continua devolvendo `CheckpointAusente`/`CheckpointSemPosicao` com recorte
por sessão (`RelatorioDePosicoes`). A troca de canal em jogo (`/srv <n>`) foi implementada com token HMAC-SHA256 de uso único (TTL 120 s),
consumo durável/atômico do digest em `game.channel_handoff` (`0039`), validação de `game.server_channel`
(papel, `enabled`, `maintenance`, `max_players`), release da origem com checkpoint e relogin no canal
destino sem senha, preservando personagem, posição e sessão única. Em 2026-12-17 a opção A da
`Q-CORE-5` colocou consumo e abertura na mesma transação (`Operacao::OpenSessionWithHandoff` do C4;
`RepositorioSessao::abrir_sessao_com_troca`): falha de abertura (`AlreadyLive`, canal desabilitado/
manutenção/lotado ou erro de banco) desfaz consumo e sessão juntos, replay devolve `TrocaJaUsada` e
`CommitUncertain` não reenvia a UoW; não há compensação (`lacunas.md` §21). Os testes CPSock em memória
e os e2e reais entre dois processos/PostgreSQL cobrem 1→2→1, replay no mesmo processo e após reinício
do destino, canal desabilitado/manutenção/lotado e rollback atômico; em 2026-12-17 o alvo `sistema`
passou 14/14 contra PostgreSQL 17 descartável. `LCLI-03`, `LPRT-03` e `LPRT-06` estão fechadas como decisão de
escopo/registro; a captura real do `WYD.exe` segue evidência operacional pendente; a fórmula do deslocamento
existe no `wyd-sim` desde 2026-12-17 (`LSIM-09` fechada) e é consumida pelo passo 6 desde o mesmo dia
(`lacunas.md` §19); `economy/repasse` fica fora do servidor por decisão de 2026-12-17 (opção A,
`lacunas.md` §19). O ECAP/CLI ganharam suporte a duas sessões simultâneas em loopbacks distintos
(`127.0.0.1:8281` e `127.0.0.2:8281`) em 2026-12-17 (`lacunas.md` §20).

## 1. Escopo

Composição do processo e dos canais: login, controle, entrega e adaptadores HTTP/CPSock/Postgres. O
`wyd-server` compõe `wyd-net`, `wyd-core` e `wyd-db`; não decide regra de jogo, não calcula fórmula e
não fala com o navegador.

## 2. O que existe

As medições de módulo, teste e canal estão na §2 do
[`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) e na
[`metricas.md`](docs/planos/metricas.md) (`V`, 2026-12-15). Esta página não repete número.

## 3. O que falta

- **Plano de camadas**: aceito em 2026-12-15; `R0`–`R7` aplicados, com a guarda final fechada. A `R4`
  deixou os adaptadores e o bootstrap separados, todos os `.rs` com até 300 linhas e o core ligado na
  composição (`MotorDoCanal`, cena 4096×4096 com `LADO_DO_MAPA` desde 2026-12-21, `lacunas.md` §39; catálogo de mapas e colisão seguem fora); a `R5` fez o bootstrap preparar
  `contas.dev`, o healthcheck real usar `--ready` e o Compose ligar os dois canais a `db-init`,
  `WYD_DB_URL_GAME` (`wyd_game`), contas e feature flags; a `R6` provou na stack o login real nos dois
  canais, health/ready/métricas/controle 200 de dentro da rede e o monitoramento do portal sem
  “Não medido”; a `R7` adicionou o teste de importação entre camadas, provou a reprovação da guarda de
  300 linhas pelo nome do módulo e revisou o `.env.example` e as páginas.
- **Passo 0 / `EPROD`**: o login CPSock real está implementado e provado nos dois canais, com recusas de
  credencial e estado inválidos (`tests/e2e/login_dois_canais.rs`); o listener CPSock do processo de
  produção ecoa a sonda UDP de 4 bytes na mesma porta TCP/UDP desde 2026-12-17 (`status::servir_sonda_udp`;
  teste `listener_cpsock_ecoa_sonda_udp_na_mesma_porta_do_tcp` em `testes_rede.rs`; `8281/udp` e
  `8282/udp` no override do Compose; `lacunas.md` §22), o eco que o cliente 7662 espera para habilitar
  `Conectar`; no Compose de dev, o override publica `/serv00.htm` do canal 1 em `127.0.0.1:80`
  (`WYD_SERVER_STATUS_PORT`) e o canal 2 no alias `127.0.0.2:8281` TCP+UDP, fechando o caminho da
  lista do cliente 7662 (`lacunas.md` §23; contrato `override_publica_status_na_porta_80_e_alias_do_cliente_7662`
  e e2e `/serv00.htm`); o deploy/ingresso de produção do `EPROD` segue decisão fora do spec
  (`endpoint-de-captura.md` §9.2/§10); com `WYD_DB_URL_GAME`, o login abre a
  sessão persistida antes do CNF e libera com motivo no fim da conexão, e o caso de uso `SessoesDoCanal`
  seleciona personagem via `SessaoPostgres`; o CPSock também valida o PIN (`0x0FDE`) no
  `contas.dev` com `AccountSecure`/`AccountSecureFail` e recusa seleção antes do PIN (`lacunas.md`
  §29); a porta expõe `listar_personagens`, `carregar_sessao` e
  `carregar_personagem`; o release real com personagem selecionado pela presença de produção na posição
  inicial persistida grava `game.character.pos_x/pos_y/version` pelo `CheckpointPostgres`
  sobre o `AdaptadorCore` real (testes reais em `tests/sistema/sessao_pg.rs` e
  `tests/sistema/sessao_processo_pg.rs`, feature `pg`), e o release com personagem selecionado sem
  checkpoint/posição devolve `CheckpointAusente`/`CheckpointSemPosicao` (diagnóstico explícito também no
  log do CPSock), com `bootstrap::servicos::testes` provando o checkpoint real no mesmo
  `SessaoPostgres`. O fluxo de seleção/entrada em cena pelo fio CPSock está implementado: depois do login,
  o servidor envia a lista de personagens no `CNFAccountLogin`, aceita `CharacterLogin` (20/36 B), grava
  `character_id` na mesma sessão, devolve `CNFCharacterLogin` (1832 B) e `CreateMob` (232 B), e o e2e
  `tests/e2e/login_com_dsn.rs` prova login, seleção de `Caçadora` slot 3, entrada em cena e release
  `disconnect` nos dois canais contra Compose com PostgreSQL 17 real (sem `sleep`). Desde 2026-12-23 a seleção usa o resumo fresco carregado pelo mundo em `CNFCharacterLogin`, `CreateMob` e cena, atualiza o cache da conexão para `CharacterLogin` repetido e mantém o snapshot do login só como fallback sem mundo/conversa (`SessoesDoCanal::selecionar_personagem` devolve `Option<PersonagemResumo>`); o teste de fio `selecao_usa_resumo_fresco_do_mundo_em_cnf_create_mob_e_cena` cobre o fluxo com dois clientes. O vínculo de produção entre entidade e
  sessão/personagem está ligado no `CheckpointPostgres` sem depender do fio (`PresencaDoCanal` via
  `SessoesDoCanal::com_mundo`): a seleção cria a entidade na posição inicial e vincula, o release faz
  despawn e limpa a sessão sem estado residual, cobrindo duas sessões liberadas em sequência
  (`tests/sistema/sessao_pg.rs`). O CPSock trata `Action`: o passo usa o
  destino com validação/limite do core (`Simulacao::avancar`), avança um tick e responde `Action` com
  `HEADER.ID=30000`, posição resultante e `ClientTick` ecoado; o e2e `login_com_dsn` valida o passo e confirma
  que o release grava posição/versão no checkpoint real (sem `CheckpointSemPosicao`). A conversa de jogo completa de `G-05` via `_MSG_MessageChat` (`0x0333`) entrou em 2026-12-17
  (`dominio/conversa.rs` + `conversa/{linha,alcance,filtro,testes}.rs`, `porta/conversa.rs`,
  `aplicacao/sessao_persistida/{conversa,mundo}.rs`, `cpsock/{chat,conversa}.rs`,
  `saida/postgres/sessao.rs` + `sessao/ambiente.rs` e `atributos_de_chat` no `wyd-db`), com sete canais,
  alcance por raio (local 18/grito 36, `H`), party/guilda, sussurro, `/gm` staff, mute/filtro por sessão,
  recusas com `MessagePanel` sem entrega, sessão preservada nos inválidos e texto fora do log; `lacunas.md`
  §17 registra 7 testes de domínio e 11 testes de fio (`testes_conversa.rs` +
  `testes_conversa/{repo,suporte,canais,erros}.rs`). Em 2026-12-17 o consumo de controle entrou no CPSock
  (`lacunas.md` §18): `dominio/controle.rs` lê o JSON real do admin com `scope` objeto (`all` ou
  `group_id/channel`), `porta/controle.rs` expõe `FilaControle::aguardar` e `SessoesDeControle`,
  `aplicacao/consumir_controle.rs` aplica o lote e `adaptador/entrada/cpsock/{controle,servidor,conexao}.rs`
  registra sessões, consome a fila enquanto o listener está no ar, entrega `MessagePanel` em CP1252/128 B
  (truncado) no escopo do processo e encerra só a sessão alvo do `kick` com `ReleaseReason::Admin`
  (idempotente com a escrita do admin); texto, token e sessão ausente não entram em log. A party em
  produção fica `None` até o subsistema de party; raios/termos/prefixo/limite seguem `H` até `F-chat`/C.
  Continuam fora o catálogo de mapas/cena jogável, bloqueado por fonte/curadoria (`wyd-db` e dono de
  arquitetura precisam fornecer o catálogo), e a captura real A1 (`WYD.exe`), bloqueada por operador/ambiente
  para executar o cliente real com segunda leitura; a fórmula do deslocamento (`LSIM-09`) já é consumida
  pelo passo 6 desde 2026-12-17 (`lacunas.md` §19); a integração do subsistema de party depende do dono de `wyd-core`. Não há outro item
  desbloqueado da fila no repositório.
- **Troca de canal em jogo**: `/srv <canal>` (`_MSG_MessageWhisper`) valida o destino em
  `game.server_channel`, emite `_MSG_DBCNFServerChange` com token HMAC de uso único e fecha a origem; o
  destino aceita o token em `AccountLogin.zero[52]`, exige o mesmo slot, revalida as regras do canal
  destino e relê o personagem. O digest do token é consumido em `game.channel_handoff` (`0039`) e a
  sessão é aberta na mesma transação (`Operacao::OpenSessionWithHandoff` do C4 via
  `RepositorioSessao::abrir_sessao_com_troca`): qualquer falha desfaz consumo e sessão, replay devolve
  `TrocaJaUsada` e `CommitUncertain` não reenvia a UoW; não há compensação (`lacunas.md` §21). A chave é
  `WYD_SERVER_CROSSOVER_KEY` (igual nos canais do grupo); `WYD_SERVER_CHANNEL_ROLE` sobrescreve o papel do
  banco. A limitação aberta é bloquear troca em combate (não há handler de combate no fio).
- **Handshake de fio** (`LPRT-03`/`LPRT-06`): fechadas em 2026-12-16 como decisão de escopo/registro; a
  captura real do `WYD.exe` (`LCLI-03`) segue evidência operacional pendente para golden.

## 4. Páginas do sistema

| Página | O que guarda |
|---|---|
| [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) | fonte: camadas, fases `R0`–`R7` e critério de saída |
| [`esqueleto-de-ponta-a-ponta.md`](docs/planos/esqueleto-de-ponta-a-ponta.md) | qual fatia prova qual canal |
| [`metricas.md`](docs/planos/metricas.md) | medição do planejamento e do crate |
| [`plano-de-testes.md`](docs/planos/plano-de-testes.md) | alvos e o que cada teste prova |
| [`s-bot-0-limite-de-rede.md`](docs/planos/s-bot-0-limite-de-rede.md) | plano executável `S-BOT-0`: variáveis, pontos de código, testes e aceite do limite CPSock |
| [`s-bot-1-contratos-de-fio.md`](docs/planos/s-bot-1-contratos-de-fio.md) | plano executável `S-BOT-1`: contratos de fio por família, captura/golden e provas em loopback |
| [`endpoint-de-captura.md`](docs/specs/endpoint-de-captura.md) | contrato do ECAP |
| [`requisitos.md`](docs/specs/requisitos.md) | requisitos `RF-SRV` e `RNF-SRV` |
| [`lacunas.md`](lacunas.md) | registro de lacuna e decisão |
| [`proposta-decisoes-server.md`](docs/proposta-decisoes-server.md) | registro das decisões `Q-SRV-*` |

## 5. Como verificar

```bash
cargo nextest run -p wyd-server --tests
curl -s localhost:8080/health          # processo no Compose
make doc-build                          # link e âncora do site
```

O registro do que saiu desta árvore em 2026-12-14 está em
o corte documental §8.15.
