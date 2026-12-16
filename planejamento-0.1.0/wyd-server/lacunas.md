# `wyd-server` — lacunas e decisões pendentes (registro único)

> **Estado: registro vivo (2026-11-25).** Único lugar onde uma lacuna do `wyd-server` tem dono,
> impacto e estado. `LSRV-01`–`LSRV-05` fecharam em 2026-11-23 e `LSRV-05` foi **formalizado em
> `ADR-SRV-0001` em 2026-11-25** (aprovado pelo dono). A medição do peer reprovou a condição da
> opção C: A1 passa a depender de A (ver o parágrafo final da §2).

## 0. Como ler

Estados: **fechada** (com evidência citada) e **bloqueada** (falta decisão, execução ou evidência; a
linha nomeia o desbloqueio — dono e documento). `arquitetura` propõe; o dono do
sistema aprova.

## 1. Situação em uma linha

| Grupo | Lacunas | Bloqueadas | Fechadas |
|---|---:|---:|---:|
| Topologia | 2 | 0 | 2 |
| Operação | 1 | 0 | 1 |
| Ciclo de vida | 1 | 0 | 1 |
| Captura | 1 | 0 | 1 |
| **Total** | **5** | **0** | **5** |

## 2. Lacunas

| ID | Pergunta | Por que importa | Dono | Estado |
|---|---|---|---|---|
| `LSRV-01` | Como o processo é composto (net + core + acesso a dados) e onde termina o `main`? | sem composição definida, cada crate vira um binário e a ordem de inicialização fica implícita | arquitetura | fechada (2026-11-23: um processo por canal; um binário; `net`, `core` e dados como bibliotecas; `main` só compõe) Refletida em `planejamento-0.1.0/wyd-server/docs/proposta-decisoes-server.md`. |
| `LSRV-02` | Quantos canais a `0.1.0` abre e como o jogador escolhe? | a lista de canais aparece no launcher e no login; sem número, o teste de dois canais não existe | produto + `wyd-ops` | fechada (2026-11-23: 2 canais no total; 1 na primeira fatia; escolha por lista no launcher/login) Refletida em `planejamento-0.1.0/wyd-server/docs/planos/esqueleto-de-ponta-a-ponta.md`. |
| `LSRV-03` | O que `ready` significa: socket aberto, banco alcançável ou tick rodando? | `wyd-ops` usa prontidão para liberar tráfego; prontidão errada derruba jogador em deploy | `wyd-ops` + arquitetura | fechada (2026-11-23: socket aceito + banco alcançável + tick rodando; senão 503) Refletida em `planejamento-0.1.0/wyd-server/docs/proposta-decisoes-server.md`. |
| `LSRV-04` | O que acontece no encerramento: drena conexão, salva e sai, ou mata o processo? | o save em lote é de `wyd-db` (`WYDDB-017`, `WYDDB-021`); sem ordem, há perda de estado | `wyd-db` + arquitetura | fechada (2026-11-23: execução, não desenho; verificação drena/persiste; `WYDDB-021` dona da sequência; sinal/graça/kill fora do escopo) Refletida em `planejamento-0.1.0/wyd-server/docs/proposta-decisoes-server.md`. |
| `LSRV-05` | Quem completa o handshake CPSock em A1: servidor local novo, harness mínimo, referência de `referência do jogo` ou modo de captura no `wyd-server`? | sem peer, o `ECAP` grava bytes mas A1 fica inconclusiva e `LPRT-03` e `LPRT-06` não fecham | arquitetura + `wyd-server`; `wyd-protocol` valida o peer | fechada (2026-11-23: **C, com quarentena**, condição reprovada na medição; **A1 passa a depender de A**. Formalizada em `ADR-SRV-0001` em 2026-11-25, aprovada pelo dono) Refletida em `planejamento-0.1.0/wyd-server/docs/proposta-decisoes-server.md`. |

**`LSRV-01` — decisão de 2026-11-23.** O `wyd-server` é **um processo por canal**, em **um binário**;
`net`, `core` e o acesso a dados entram como bibliotecas, e o `main` só compõe, lê configuração e
inicia o canal. Nenhum crate vira binário próprio. A `0.1.0` abre **2 canais**, com escolha por lista
no launcher/login; a primeira fatia usa **1 canal** (`LSRV-02`, fechada em 2026-11-23).

**`LSRV-02` — decisão de 2026-11-23.** São **2 canais no total da `0.1.0`**; a primeira fatia usa
**1**, e o segundo entra depois sem mudar a composição de `LSRV-01`. O jogador escolhe por lista no
launcher/login.

**`LSRV-03` — decisão de 2026-11-23.** `ready` só responde 200 quando o socket aceita, o banco está alcançável e o tick está rodando; qualquer condição ausente responde 503. O `wyd-ops` só libera tráfego depois desse sinal; o startup fica condicionado aos três.

**`LSRV-04` — decisão de 2026-11-23.** `LSRV-04` não é pergunta de desenho: a verificação já exige que `SIGTERM` drene, persista, feche a fila e encerre; `WYDDB-021` é a dona da sequência. Sinal, tempo de graça e política de kill continuam fora do escopo. O que falta é execução.

**`LSRV-05` — decisão de 2026-11-23.** O peer de A1 foi decidido como **servidor de referência de
`referência do jogo`**, executado localmente e somente como harness de captura (**opção C, com quarentena**).
Entra em loopback, fora de produção, com **versão e hash** na ficha, sem cópia de código e com os bytes
do peer marcados como `H`; não se conclui comportamento do servidor novo a partir dele.

**A1 autorizada em 2026-11-23 (resposta A).** Não é nova lacuna: o dono autorizou implementar o peer da
opção A com handshake mínimo local, o `ECAP` e a CLI, e executar a captura A1. `LPRT-03` continua bloqueada
até a captura completa e a segunda leitura; `LPRT-06` continua dependente das capturas B/C e do seed
sintético. A contagem do sistema permanece **5 = 0/0/5**.

**A condição de C foi medida e reprovada em 2026-11-23** (`docs/specs/endpoint-de-captura.md` §9.1):
`referência do jogo` está no `.gitignore` e `git ls-files acervo de referência do jogo` devolve 0 arquivos, então clone limpo não
tem o peer; o boot só acontece com `MIGRATIONS_DIR` apontado manualmente para fora do default
`/migrations`; e o binário compila `PROTOCOL_VERSION = 12000` com verificação estrito, enquanto o cliente medido
declara 7640/7662 — o handshake seria recusado. **Por decisão do dono na mesma data, A1 passa a depender
da opção A** (peer do `wyd-server` no passo 0, com `ECAP` e CLI), conforme a contingência já declarada em
`Q-SRV-5`; B segue recusada. `LSRV-05` permanece fechada como decisão — a lacuna era qual peer, e a
execução de A é implementação, não nova pergunta.

**Login nos dois canais (2026-12-15).** O login CPSock do passo 0 é provado com processos reais dos canais 1 e 2 (`tests/e2e/login_dois_canais.rs`) e com recusa tipada de credenciais e estado inválidos; isso não fecha `LPRT-03`/`LPRT-06` nem substitui a captura A1 com o `WYD.exe` real (build/hash/segunda leitura), que segue bloqueada por `LCLI-03`.

## 3. O que não é lacuna deste sistema

- Forma do comando de controle e autenticação do elo: **decidido** (`LAC-ADM-03`, 2026-11-22).
- Métricas expostas e coleta: **decidido** o caminho (`LAC-POR-06`); o catálogo de métricas é de
  `wyd-ops`.

## 4. Decisões de aceite do plano (2026-12-14)

Respostas às perguntas de aceite. Nenhuma marca aceite: o plano continua `aceito com ressalva`. O
plano registra as mesmas respostas no bloco **Início do planejamento (2026-12-14)**.

| Pergunta | Resposta | Efeito |
|---|---|---|
| `Q1` leitura | **A** — por sistema | o aceite espera a leitura deste plano |
| `Q2` camadas | **A** — confirmar | camadas e dependência `server → net/protocol/db` valem |
| `Q3` fases | **A** — confirmar | `R0`–`R7` e o critério de saída valem |
| `Q4` matriz | **B** — matriz reduzida | a prova cita a revisão §2 por sistema |
| `Q9` ramo | **A** — piso pelo `lcov.info` | a meta de 80% de ramo passa a ter passo |
| `Q11` teto | **A** — 300, alvo 150, guarda | os arquivos acima do teto entraram como dívida em `R2`–`R4` e foram divididos na `R4`; guarda ativa em `tests/contrato/adaptadores.rs` e provada por nome na `R7` |
| `Q12` ambiente | **A** — 18 linhas no `.env.example` | as 11 linhas foram escritas em 2026-12-14, com `Uso`, `Formato` e `Onde` |
| `Q13` GAP | **A** — seção e item | citação mantém seção, número e data |
| `Q14` registro | **A** — `lacunas.md` + §3.2 | esta tabela é o registro da decisão |
| `Q15` fronteira | **A** — manter | `wyd-server` ≠ `wyd-admin` fica como está |
| `Q17` verificação | **A** — aceite documental | a verificação roda na fase `R0` e no primeiro PR |
| `Q18` alvo | **A** — meta de leitura | o alvo de 150 está na §3.1 deste plano, sem reprovar arquivo |
| `Q19` guarda | **A** — teste na fase de guarda | a guarda de 300 linhas foi antecipada na `R4` e provada por nome na `R7`; a `R7` fechou o teste de importação, `cargo doc` e as páginas em 2026-12-15 |

## 5. Fechamento da R4 (2026-12-15)

A `R4` moveu CPSock, HTTP, arquivo, memória, PostgreSQL, ECAP e peer para `adaptador/`, separou
`infra/` e `bootstrap/` e deixou todos os 67 `.rs` de `src/` com até 300 linhas (maior:
`adaptador/captura/peer/mod.rs`, 297). `bootstrap/composicao` liga `wyd-core` com `MotorDoCanal` (tick de
boot e um por conexão), provado por unidade, e2e de harness e `event=start` com `core_tick=1` no
processo. A revisão da `R4` removeu reexports e funções públicas sem uso, corrigiu a checagem de
registro truncado no `wydcap` (coberto por 4 testes de erro) e deixou o e2e de composição sem
`sleep`; são 144 testes verdes. Nada de captura real mudou: `LCLI-03`, `LPRT-03` e `LPRT-06` continuam abertas e os testes
usam os bytes medidos do legado; o core usa cena vazia 0×0 até o catálogo de mapas, sem inventar mundo.

## 6. Fechamento da R5 (2026-12-15)

A `R5` deixou o processo e o Compose prontos para a prova em stack: `bootstrap/contas` prepara o arquivo
`login:hash-argon2id` a partir de `WYD_SERVER_LOGIN_USER`/`WYD_SERVER_LOGIN_PASSWORD` quando ele não existe,
preserva arquivo existente, recusa arquivo vazio/credencial ausente/usuário inválido e não registra senha
nem hash; o login continua desligado e `/ready` responde 503 quando o preparo falha. O Dockerfile usa o
próprio binário como `ENTRYPOINT` e `HEALTHCHECK --ready`; o Compose liga os dois processos a `db-init`,
`WYD_DB_URL_GAME` (`wyd_game`), entrega, contas e feature flags. O `docker compose up -d` foi observado com
os cinco serviços healthy e sem restart loop; ao fim da R5, o crate tinha 68 `.rs` e 154 testes verdes. Nenhuma lacuna
nova foi aberta; `LCLI-03`, `LPRT-03` e `LPRT-06` seguem dependentes de `WYD.exe` real.

## 7. Fechamento da R6 (2026-12-15)

A `R6` provou a stack real de ponta a ponta, sem mocks no caminho observado: o login CPSock correto,
senha errada e conta inexistente passaram nos dois canais do Compose (`127.0.0.1:8281` e `127.0.0.1:8282`,
com `WYD_E2E_ANEXAR=1`); de dentro da rede, `/health`, `/ready` e `/metrics` responderam 200 nos dois
canais, `POST /internal/v1/control` de `kick` e `broadcast` respondeu 200 `{"delivered_to":1}` nos dois, e
`/admin/monitoramento/jogadores` respondeu 200 sem “Não medido” consumindo `WYD_OPS_METRICS_URL` real
(sessão temporária criada e revogada via gateway). Os testes permanentes passaram a cobrir health/ready/
métricas/controle no e2e dos dois canais e a guarda das URLs de métricas/controle no contrato de
monitoramento. Ao fim da R6, o crate tinha 68 `.rs` e 155 testes verdes (16 de contrato). A fila de captura real não mudou:
`LCLI-03`, `LPRT-03` e `LPRT-06` seguem abertas e dependem do `WYD.exe` real; o controle ainda só enfileira
o comando no processo, sem consumo pelo loop de sessão de jogo. Nenhuma lacuna nova foi aberta.

## 8. Fechamento da R7 (2026-12-15)

A `R7` fechou a guarda final sem antecipar escopo: `tests/contrato/importacao.rs` (2 testes) guarda o
grafo de importação entre camadas (o código de produção não cita `crate::` fora das camadas
permitidas; `dominio` não importa, `aplicacao` importa `dominio`/`porta`, `porta` importa `dominio`,
`infra` importa `porta`, `adaptador` importa as camadas internas/`status`, `bootstrap` compõe e os
binários usam a API pública) e reprova uma árvore sintética inválida. `tests/contrato/adaptadores.rs`
(4 testes) prova em árvore sintética que a guarda de 300 linhas reprova pelo nome do módulo acima do
teto (`dominio/grande.rs (301 linhas)`) e mantém o `src/` real dentro de 300. O `.env.example` foi
revisado (comentários de contas e feature flags alinhados ao código), e `metricas.md`, `plano-de-testes.md`,
`componentes.md`, `index.md`, `GAP_INVENTORY.md`, `proximos-passos.md` e este registro foram atualizados.
O crate tem 68 `.rs`, 19 arquivos de teste e 158 testes verdes (113 lib, 0 main, 19 contrato, 8 e2e,
18 integração; `pg` desligado). O `cargo doc --no-deps` também revelou imports antigos de
`wyd_server::capture` na CLI `wyd-captura` (`wyd-client/tools`), corrigidos para
`wyd_server::adaptador::captura::ecap` com reexportações mínimas no ECAP; os testes da CLI passaram.
Nenhuma lacuna de captura mudou (`LCLI-03`, `LPRT-03` e `LPRT-06` seguem dependentes do `WYD.exe`
real). Nenhuma lacuna nova foi aberta e nenhum CI foi alterado.

## 9. Checkpoint no release do harness (2026-12-16)

`bootstrap/composicao::MotorDoCanal::liberar_sessao` liga `Simulacao::checkpoint` ao release de cada
tarefa de conexão concluída e ao shutdown do harness; mundo vazio é no-op no `Simulacao::checkpoint`
sem chamar a porta e falha do checkpoint vira `Erro::Persistencia`. O módulo de testes foi
separado em `bootstrap/composicao/testes.rs` (7 testes; 3 com dublê de `PortaDePersistencia` sem `sleep`),
e `motor_do_canal_consome_eventos_do_tick_sem_acumular` prova que o tick de boot e 100 avanços não
deixam eventos no barramento, pois `saida` publica `tick` em todo tick; `iniciar` usa o mesmo `avancar`
do runtime, então boot e conexão drenam pelo mesmo caminho; `tick_nao_grava_e_release_grava_checkpoint_com_duble`
prova zero chamadas à porta de persistência no boot e em 100 avanços, com a única gravação no
checkpoint do release; o crate ficou com 76 `.rs`, 21 arquivos de teste, 182 testes verdes com `pg` desligado (189 com `--features pg`, 7 sistema) e todos os módulos com até 300 linhas. Nenhuma lacuna
de captura real mudou (`LCLI-03`, `LPRT-03` e `LPRT-06` seguem abertas); nenhum CI foi alterado.

## 10. Persistência real de sessão/personagem no login (2026-12-16)

O login CPSock passou a abrir e liberar sessão real quando `WYD_DB_URL_GAME` está configurada: nova porta
`porta::repositorio_sessao::RepositorioSessao`, caso de uso `aplicacao::sessao_persistida::SessoesDoCanal`
(com `abrir_para_login`, `selecionar_personagem` e `liberar_sessao`; a leitura de
sessão/personagem fica na porta `RepositorioSessao`) e adaptador de produção `adaptador::saida::postgres::sessao::SessaoPostgres` sobre o
adaptador C4 do `wyd-db` (`AdaptadorCore::conta_por_login`, novo método público para resolver a conta pelo
login normalizado). O login aceito abre `game.session` antes do `CNFAccountLogin`; ao fim da conexão a
sessão é liberada com `ReleaseReason::Disconnect` (grava `released_at` e motivo). Falha de conexão ou de
gravação impede publicar o login e vira `Erro::Persistencia` no CPSock; sem DSN o comportamento anterior
é preservado (o e2e existente não depende de banco). O pool é montado de forma preguiçosa
(`SessaoPostgres::abrir` só falha em runtime/URL inválidos): banco indisponível não derruba o bind do
login; o cliente TCP conecta e a tentativa de login encerra sem CNF, com `Erro::Persistencia` no log do
processo. Oito testes com dublê em
`aplicacao/sessao_persistida/testes.rs`, três testes sem banco em `adaptador/saida/postgres/sessao.rs` e
seis testes do CPSock em `adaptador/entrada/cpsock/testes_sessao.rs` provam abertura, seleção, leitura,
release, diagnóstico explícito e bloqueio do CNF em falha, sem `sleep`. O teste de integração `tests/sistema/sessao_pg.rs`
(feature `pg`, PostgreSQL 17 descartável: 3 verdes, com `migrate: 38 aplicada(s)`) exercita o adaptador
de produção e o caso de uso reais, incluindo consulta direta a `game.session`. O teste de processo
`tests/sistema/sessao_processo_pg.rs` (feature `pg`, 3 testes verdes em PostgreSQL 17 descartável)
sobe o binário real, conecta cliente CPSock via TCP, faz login e confere em `game.session` a sessão
viva e a liberação com `released_reason = 'disconnect'`; também prova gravação recusada (sessão viva
duplicada) e banco indisponível, ambos encerrando a conexão sem `CNFAccountLogin`. A sincronização
usa log do processo e socket, sem `sleep`, e cada teste apaga as próprias fixtures. Sem
`WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN` os testes `pg` retornam sem rodar. O crate tem 76 `.rs`, 22
arquivos de teste e 183 testes verdes com `pg` desligado (137 lib, 0 main, 19 contrato, 9 e2e, 18
integração); com `--features pg` são 190 (7 de sistema). Mundo jogável, mensagem de fio de seleção
(`LPRT-06`) e consumo de controle pelo loop de sessão continuam fora; nenhuma lacuna de captura real
mudou e nenhum CI foi alterado.

## 11. Release do CPSock ligado ao checkpoint real (2026-12-16)

O release de sessão do CPSock passou a acionar `SessoesDoCanal::liberar_sessao`, que recebe checkpoint
opcional via `com_checkpoint` e chama `CheckpointDeSessao::executar` antes de liberar o repositório
(mesmo se o checkpoint falhar). A porta `porta::checkpoint::CheckpointDeSessao` devolve
`RelatorioCheckpoint { gravadas }` e é implementada por `MotorDoCanal` (harness), que chama
`Simulacao::checkpoint`; em produção, `SessoesDoCanal::com_checkpoint_e_relatorio` recebe
`RelatorioDePosicoes` de `CheckpointPostgres` (contagem de gravações por `SessionId`), então uma
entidade de outra sessão no mundo não mascara a falta de posição da sessão liberada; `com_checkpoint`
sem recorte (dublês) usa a contagem global de `RelatorioCheckpoint`. `CheckpointPostgres`
(`adaptador::saida::postgres::checkpoint`) implementa `PortaDePersistencia` sobre `SessaoPostgres` e o
`AdaptadorCore` real, com `vincular(sessão, conta, personagem)` e gravação via `SaveCharacterPosition`.
Se a sessão tem personagem selecionado e o checkpoint não foi injetado ou não gravou posição da própria
sessão, `liberar_sessao` devolve `ErroSessaoPersistida::CheckpointAusente`/`CheckpointSemPosicao` (e ainda
libera o repositório);
o CPSock transforma isso em `Erro::Persistencia` e o log existente `result=encerrada
motivo=persistência de sessão: ...` mostra o diagnóstico, sem no-op silencioso. Vínculo ausente em
entidade do mundo continua virando `ErroSessaoPersistida::Checkpoint` com a falha tipada. Em produção,
`bootstrap::servicos::preparar_persistencia` compartilha o mesmo `SessaoPostgres` entre sessão e
checkpoint quando `WYD_DB_URL_GAME` existe (sem DSN, adaptadores em memória); o teste unitário
`bootstrap::servicos::testes::bootstrap_usa_checkpoint_real_sobre_o_mesmo_sessao_postgres` prova que a
montagem usa o checkpoint real sobre o mesmo `Arc<SessaoPostgres>` do CPSock, e `MotorDoCanal::spawn`
insere entidade no mundo compartilhado. No passo 0 do CPSock ainda não há personagem selecionado no fio
nem entidades no mundo, então o checkpoint real é no-op nesse fluxo; a gravação real de posição foi
provada em PostgreSQL 17 descartável pelo release real de `SessoesDoCanal` com personagem selecionado
via `selecionar_personagem`, entidade via `MotorDoCanal::spawn` e `CheckpointPostgres::vincular`,
lendo `game.character.pos_x/pos_y/version` e `game.session` em
`tests/sistema/sessao_pg.rs::release_real_do_cpsock_persiste_posicao_pelo_checkpoint`; o cenário sem
posição persistida devolve diagnóstico explícito em
`tests/sistema/sessao_pg.rs::release_real_sem_posicao_persistida_devolve_diagnostico_explicito`, inclusive
com outra sessão real no mundo cujo personagem é gravado pelo checkpoint, e os dublês de
`cpsock/testes_sessao.rs` cobrem `CheckpointAusente`/`CheckpointSemPosicao` e a chegada do erro no
CPSock. Os testes de composição sincronizam por canal/fila sem `sleep`, e `executar_em` aguarda as
tarefas em voo e drena a fila também quando o checkpoint falha, antes de devolver `Erro::Persistencia`
(verificado no teste de falha com `fila.pendentes() == 0`). A prova ponta a ponta com seleção e entrada em cena pelo fio CPSock continua bloqueada
por `LCLI-03`, `LPRT-03` e `LPRT-06` (captura real), sem fingir que está coberta. O crate tem 76 `.rs`,
22 arquivos de teste e 183 testes verdes com `pg` desligado (137 lib, 0 main, 19 contrato, 9 e2e, 18
integração); com `--features pg` são 190 (7 de sistema). Nenhum CI foi alterado.

## 12. Login CPSock com PostgreSQL no Compose (2026-12-16)

O e2e `tests/e2e/login_com_dsn.rs` (`login_real_com_dsn_abre_sessao_consulta_personagem_e_grava_release`)
exercita o login CPSock real contra servidor já em execução (Compose/processo real) com
`WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN` e `WYD_E2E_CPSOCK_BIND`. Ele confere `CNFAccountLogin`, a linha viva
de `game.session` da conta autenticada, consulta o personagem da conta pelo adaptador de produção
(`SessaoPostgres`/`carregar_personagem` com `wyd_game`) e, ao fechar o socket, espera em `game.session`
`released_at` preenchido com `released_reason = 'disconnect'` (leitura do banco e do socket, sem `sleep`);
apaga só a sessão criada pelo teste e retorna sem rodar sem DSN. Sem DSN o teste imprime a ausência e
passa; com DSN, o comando que o executa é o que prova o fluxo. A prova foi executada contra uma stack
Compose descartável (`COMPOSE_PROJECT_NAME=wyd-persist-review`, rede/volume próprios, imagens atuais
`wyd/server:persist-review` e `wyd/wyd-db:persist-review`, `migrate: 38 aplicada(s)`, `db-init` com seeds)
com o canal 1 healthy em `127.0.0.1:18281`: o login `teste01` respondeu `CNFAccountLogin`, o processo
registrou `result=aceito account=teste01`, os quatro personagens do seed estavam ativos (o primeiro foi
lido pelo adaptador de produção) e o release `disconnect` foi gravado; a stack descartável, o volume, a
rede e as imagens foram removidos ao fim. O crate ficou com 76 `.rs` em `src/`, 22 arquivos de teste e
183 testes verdes com `pg` desligado (137 lib, 0 main, 19 contrato, 9 e2e, 18 integração); com
`--features pg` são 190 (7 de sistema). A seleção/entrada em cena pelo fio CPSock foi implementada e
provada em 2026-12-16 (§13); nenhum CI foi alterado.

## 13. Seleção de personagem e entrada em cena pelo fio CPSock (2026-12-16)

O fluxo CPSock pós-login fechou `LCLI-03`, `LPRT-03` e `LPRT-06` como decisão de escopo/registro, sem
fingir golden de captura:

- **`wyd-protocol` (26 layouts, 35 `.rs`, 88 testes):** `payload/selection.rs` traz `CNFAccountLogin`
  (2008 B, com `SelChar` 840 B, `StructScore` 48 B e `StructItem` 8 B), `CharacterLoginFail` (12 B) e
  `SelChar`/`StructScore`/`StructItem`; `payload/mob.rs` traz `StructMob` (816 B) e `CNFCharacterLogin`
  (1832 B). `CharacterLogin` aceita corpo de 20 B e 36 B (slot em @12, `force` em @16), conforme o
  cliente 7662. `tests/contrato/limites.rs` cobre os 26 layouts, inclusive payload header-only.
- **`wyd-db`/`wyd-core`:** `modelo/personagem.rs` (`ItemResumo`, `ScoreResumo`, `PersonagemResumo`) e
  `adaptador/postgres/personagem/lista.rs` consultam personagens e itens da conta; `RepositorioSessao`
  ganhou `listar_personagens`, implementado em `SessaoPostgres` e nos dublês. `AdaptadorCore::listar_personagens`
  entrega os dados para o `CNFAccountLogin` e para a entrada em cena.
- **`wyd-server`:** `dominio/encodacao.rs` codifica nomes em `CP1252` com `\0` estrito (caractere fora da
  tabela é recusado; nome de conta truncado em 16 B; nome de personagem estrito).
  `adaptador/entrada/cpsock/resposta.rs` envia/ofusca e define os corpos; `resposta_selecao.rs` monta
  `CNFAccountLogin`, `CNFCharacterLogin` e `CreateMob`; `selecao.rs` mantém o loop pós-login, trata
  `CharacterLogin`, grava `character_id` na mesma sessão via `SessoesDoCanal::selecionar_personagem` e
  devolve `CNFCharacterLogin` (ID 30000) + `CreateMob` (`CreateType=2`, `HEADER.ID=30000`, `mob_id=client_id`
  determinístico `(session_id & 0x7fff)`, 0→1). Sonda header-only de 12 B após o login é tolerada sem
  resposta (mantém o contrato dos e2e existentes); `CharacterLoginFail` (12 B) cobre slot inválido.
  `testes_resposta.rs` (85 linhas) e `testes_selecao.rs` (254 linhas) cobrem montagem, CP1252 e fluxo pelo
  fio, inclusive `CharacterLoginFail`.
- **Prova e2e real:** `tests/e2e/login_com_dsn.rs` estende o login CPSock real (Compose/processo com
  DSN) para decodificar `CNFAccountLogin`, selecionar `Caçadora` no slot 3, ler `CNFCharacterLogin` e
  `CreateMob`, conferir `game.session.character_id` na mesma linha viva e o release `disconnect` ao
  fechar o socket, sem `sleep`. Executado contra a stack Compose descartável
  (`COMPOSE_PROJECT_NAME=wyd-persist-review`, PostgreSQL 17, `migrate: 38 aplicada(s)`, canal 1 healthy
  em `127.0.0.1:18281`, imagem `wyd/server:persist-review` reconstruída com a árvore final), o teste
  passou (`1 passed`) e o log do servidor registrou `result=em_cena sessao=79 conta=1 personagem=1 slot=3
  client_id=79`; depois o release gravou `released_reason = 'disconnect'` e o diagnóstico esperado
  `CheckpointSemPosicao` (mundo/movimento fora do escopo) apareceu como aviso. Stack, volume, rede,
  imagens e arquivos temporários foram removidos ao fim; nenhuma stack `wyd-*` antiga foi tocada.
  Em 2026-12-16 o teste foi ampliado para os dois canais (`WYD_E2E_CPSOCK_BIND_CANAL1` e
  `WYD_E2E_CPSOCK_BIND_CANAL2`): em Compose descartável nos canais 1 e 2
  (`127.0.0.1:18281` e `127.0.0.1:18282`), os dois registraram `result=em_cena` e release
  `disconnect`, e o teste passou sem `sleep`.
- **Testes e checks:** sem PostgreSQL, `wyd-db --lib --test contrato` (121 + 17) e os demais crates
  passaram (servidor: 146 lib, 19 contrato, 9 e2e, 18 integração = 192; `pg` desligado); com PostgreSQL,
  `wyd-db --test sistema` (68), `wyd-server --features pg --test sistema` (8) e `--test e2e` (9) passaram.
  No marco da §13, o crate tinha 82 `.rs` em `src/` (10339 linhas; maior `aplicacao/sessao_persistida/testes.rs`, 300), 22
  arquivos de teste e 192 testes com `pg` desligado (200 com `--features pg`, 8 de sistema); a §14 atualiza o estado
  atual e substitui a ressalva de release sem vínculo. O e2e
  `login_com_dsn` retorna sem rodar sem DSN ou sem `WYD_E2E_CPSOCK_BIND_CANAL1`/`WYD_E2E_CPSOCK_BIND_CANAL2` explícitos (uma DSN de teste sozinha não aponta para servidor externo alheio); em 2026-12-16 foi executado sem skip contra Compose descartável com PostgreSQL 17 e os dois canais saudáveis, passando (`V`). `cargo fmt --all --check`,
  `cargo clippy --all-targets --all-features -- -D warnings`, `make doc-build` e `git diff --check` verdes.
  No release, `SessoesDoCanal` chama `RelatorioDePosicoes::limpar_sessao` e `CheckpointPostgres`
  descarta os vínculos (`alvos`) e a contagem (`gravadas`) da sessão liberada, preservando as demais,
  inclusive quando o repositório falha (3 testes novos); `sessao_pg` ganhou o 4º teste real, provando que 100 ticks com entidade vinculada não alteram `game.character` antes do release e que o checkpoint explícito grava no release. A captura real do `WYD.exe`
  (`LCLI-03`/`LPRT-03`/`LPRT-06` como golden) segue evidência operacional pendente. Nenhum CI
  foi alterado.

## 14. Vínculo de produção, Action/movimento e checkpoint de duas sessões (2026-12-16)

- **Vínculo em produção (sem depender do fio):** `porta::mundo::PresencaNoMundo` define `entrar`, `sair` e
  `mover`; `bootstrap::presenca::PresencaDoCanal` implementa a porta sobre o mesmo `MotorDoCanal` e
  `CheckpointPostgres` e é injetado em `SessoesDoCanal::com_mundo` por `bootstrap::servicos::preparar_persistencia`.
  A seleção chama `entrar` com `PersonagemResumo::posicao_inicial()` (posição salva ou recall), cria a entidade no
  mundo e chama `CheckpointPostgres::vincular`; o release chama `sair`, faz despawn e `limpar_sessao`.
  `bootstrap::presenca::testes` (3 testes sem banco) cobre entrada, passo com tick/limite da cena e saída sem
  entidade órfã; `bootstrap::servicos::testes` confere `tem_mundo()`.
- **Release seguro para duas sessões:** `CheckpointPostgres::limpar_sessao` remove alvos e contagem da sessão e
  registra os ids em `liberadas`; `salvar` ignora entidade de sessão já liberada retornando `Ok(())` sem contar
  gravação; `vincular` limpa o id de `liberadas`. Assim a entidade ainda no mundo compartilhado não faz o próximo
  checkpoint falhar com vínculo ausente. `tests/sistema/sessao_pg.rs::duas_sessoes_liberadas_em_sequencia_sem_entidade_orfa_no_checkpoint`
  prova em PostgreSQL real duas sessões selecionadas, liberadas em sequência, com posição/versão gravadas e mundo
  vazio ao fim.
- **Action/movimento no CPSock:** `leitura.rs` lê `client_tick`; `selecao.rs::tratar_action` decodifica `Action`
  e chama `SessoesDoCanal::mover_personagem`; `MotorDoCanal::mover_para` calcula o deslocamento até o destino,
  avança um tick em `Simulacao::avancar` (o core limita à cena 0×0 e drena eventos) e zera o deslocamento. A
  resposta é `Action` com `pos_x/pos_y` e `target_x/target_y` iguais ao resultado, `HEADER.ID=30000` e
  `ClientTick` ecoado; falha vira `ErroSessaoPersistida::Mundo` e log `result=movimento_recusado`. A fórmula do
  deslocamento (`LSIM-09`) continua bloqueada por fonte (`H`): o passo usa o destino do `Action` com validação e
  limite do core, sem inventar fórmula. `testes_movimento.rs` cobre o fio; `testes_selecao.rs` ganhou os helpers
  compartilhados.
- **E2E real atualizado:** `tests/e2e/login_com_dsn.rs` aceita `WYD_E2E_CPSOCK_BIND_CANAL1` ou o apelido
  `WYD_E2E_CPSOCK_BIND` para o canal 1 e `WYD_E2E_CPSOCK_BIND_CANAL2` para o canal 2; envia `Action` (tick 77,
  destino `(7,9)`), confere resposta `(0,0)` com `ID=30000` e tick ecoado, e verifica que o release grava
  `game.character.pos_x/pos_y=(0,0)` e incrementa `version` (checkpoint real não-no-op). Executado sem skip em
  2026-12-16 contra Compose descartável (`COMPOSE_PROJECT_NAME=wyd-movement`, PostgreSQL 17, `migrate: 38
  aplicada(s)`, canal 1 em `127.0.0.1:18281`, canal 2 em `127.0.0.1:18282`, `WYD_E2E_CPSOCK_BIND=127.0.0.1:18281`):
  `1 passed`, logs `result=passo sessao=1/2 ... pos_x=0 pos_y=0 client_tick=77` nos dois canais, sem
  `CheckpointSemPosicao`; `tests/sistema.rs` com feature `pg` passou 9/9. Stack, volume, rede, imagens e override
  temporário foram removidos ao fim; a stack `wyd-*` original não foi tocada.
- **Contagens e checks:** 89 `.rs` em `src/` (10985 linhas; maior `bootstrap/composicao.rs` e
  `aplicacao/sessao_persistida/testes.rs`, 300), 22 arquivos de teste, 196 testes verdes sem `pg` (150 lib, 0 main,
  19 contrato, 9 e2e, 18 integração) e 205 com `--features pg` (9 sistema). `cargo fmt --all --check`, `cargo clippy
  --all-targets --all-features -- -D warnings`, `make doc-build` e `git diff --check` verdes; nenhum CI foi alterado;
  sem commit/push. Mundo jogável/catálogo de mapas, fórmula `LSIM-09` e loop completo de conversa continuam fora.
