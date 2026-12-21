# `wyd-server` — lacunas e decisões pendentes (registro único)

> **Estado: registro vivo (2026-11-25).** Único lugar onde uma lacuna do `wyd-server` tem dono,
> impacto e estado. `LSRV-01`–`LSRV-05` fecharam em 2026-11-23 e `LSRV-05` foi **formalizado em
> `ADR-SRV-0001` em 2026-11-25** (aprovado pelo dono). A medição do peer reprovou a condição da
> opção C: A1 passa a depender de A (ver o parágrafo final da §2).

> **Atualização 2026-12-18 (`V`):** os registros §5–§11 preservam o estado das datas; `LCLI-03`,
> `LPRT-03` e `LPRT-06` foram fechadas em 2026-12-16 como decisão de escopo/registro (§13), restando a
> captura real A1 como evidência operacional. A §17 implementou `G-05` no CPSock, a §18 fechou o
> consumo de `kick`/`broadcast` e a §19 fechou o consumo do deslocamento `LSIM-09` no passo 6; a §24
> registrou o teto de despacho, a §25 fechou a prontidão de banco e tick do `/ready`, a §27 fechou os
> timeouts/limites HTTP e a §28 revisou ECAP/peer A1 e o controle local (prazo total, EOF/drenagem,
> limpeza das bombas, linha limitada e atendimento concorrente); o estado corrente e a fila estão no
> final da página.

> **Atualização 2026-12-21 (`V`):** as capturas reais foram executadas em 2026-12-20/21 (32 sessões com
> bruto: 16 A1 antigas incompletas, 1 A1 completa nova, 10 F-login incompletas, 2 diagnósticos, 3 F
> completas — F-login 13, F-personagem 14, F-cena 15; 4 completas, 0 aceitas; A1 completa em
> `a1-7662-2026-12-21-01`, `verify` exit 0). A segunda leitura independente e o golden seguem pendentes;
> o estado corrente e a fila estão no final da página (`wyd-client/registro-do-cliente.md` §7.3).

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
opção A com handshake mínimo local, o `ECAP` e a CLI, e executar a captura A1. Na data, `LPRT-03` seguia
bloqueada até a captura completa e a segunda leitura e `LPRT-06` seguia dependente das capturas B/C e do
seed sintético. A contagem do sistema permanecia **5 = 0/0/5**.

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
`sleep`; são 144 testes verdes. Nada de captura real mudou naquele marco: `LCLI-03`, `LPRT-03` e `LPRT-06` estavam abertas
(fechadas como decisão de escopo/registro em 2026-12-16) e os testes usam os bytes medidos do legado; o core usa cena vazia 0×0 até o catálogo de mapas, sem inventar mundo.

## 6. Fechamento da R5 (2026-12-15)

A `R5` deixou o processo e o Compose prontos para a prova em stack: `bootstrap/contas` prepara o arquivo
`login:hash-argon2id` a partir de `WYD_SERVER_LOGIN_USER`/`WYD_SERVER_LOGIN_PASSWORD` quando ele não existe,
preserva arquivo existente, recusa arquivo vazio/credencial ausente/usuário inválido e não registra senha
nem hash; o login continua desligado e `/ready` responde 503 quando o preparo falha. O Dockerfile usa o
próprio binário como `ENTRYPOINT` e `HEALTHCHECK --ready`; o Compose liga os dois processos a `db-init`,
`WYD_DB_URL_GAME` (`wyd_game`), entrega, contas e feature flags. O `docker compose up -d` foi observado com
os cinco serviços healthy e sem restart loop; ao fim da R5, o crate tinha 68 `.rs` e 154 testes verdes. Nenhuma lacuna
nova foi aberta naquele marco; `LCLI-03`, `LPRT-03` e `LPRT-06` seguiam dependentes de `WYD.exe` real
(fechadas como decisão de escopo/registro em 2026-12-16).

## 7. Fechamento da R6 (2026-12-15)

A `R6` provou a stack real de ponta a ponta, sem mocks no caminho observado: o login CPSock correto,
senha errada e conta inexistente passaram nos dois canais do Compose (`127.0.0.1:8281` e `127.0.0.1:8282`,
com `WYD_E2E_ANEXAR=1`); de dentro da rede, `/health`, `/ready` e `/metrics` responderam 200 nos dois
canais, `POST /internal/v1/control` de `kick` e `broadcast` respondeu 200 `{"delivered_to":1}` nos dois, e
`/admin/monitoramento/jogadores` respondeu 200 sem “Não medido” consumindo `WYD_OPS_METRICS_URL` real
(sessão temporária criada e revogada via gateway). Os testes permanentes passaram a cobrir health/ready/
métricas/controle no e2e dos dois canais e a guarda das URLs de métricas/controle no contrato de
monitoramento. Ao fim da R6, o crate tinha 68 `.rs` e 155 testes verdes (16 de contrato). A fila de captura real não mudou:
`LCLI-03`, `LPRT-03` e `LPRT-06` estavam abertas e dependiam do `WYD.exe` real (fechadas como decisão de escopo/registro em 2026-12-16); naquele marco o controle ainda só enfileirava
o comando no processo, sem consumo pelo loop de sessão de jogo (consumo fechado na §18 em 2026-12-17). Nenhuma lacuna nova foi aberta.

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
Nenhuma lacuna de captura mudou naquele marco (`LCLI-03`, `LPRT-03` e `LPRT-06` seguiam dependentes do `WYD.exe`
real; fechadas como decisão de escopo/registro em 2026-12-16). Nenhuma lacuna nova foi aberta e nenhum CI foi alterado.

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
de captura real mudou naquele marco (`LCLI-03`, `LPRT-03` e `LPRT-06` estavam abertas; fechadas como decisão de escopo/registro em 2026-12-16); nenhum CI foi alterado.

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
(`LPRT-06`) e consumo de controle pelo loop de sessão continuavam fora naquele marco (fechado na §18); nenhuma lacuna de captura real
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
via `selecionar_personagem`, entidade criada pela presença de produção (`PresencaDoCanal`) na posição
inicial persistida, lendo `game.character.pos_x/pos_y/version` e `game.session` em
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
`WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN` e `WYD_E2E_CPSOCK_BIND_CANAL1`/`WYD_E2E_CPSOCK_BIND_CANAL2` (o primeiro ensaio usou `WYD_E2E_CPSOCK_BIND` no canal 1; hoje os dois endereços são explícitos). Ele confere `CNFAccountLogin`, a linha viva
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

- **`wyd-protocol` (28 layouts, 36 `.rs`, 91 testes):** `payload/selection.rs` traz `CNFAccountLogin`
  (2008 B, com `SelChar` 840 B, `StructScore` 48 B e `StructItem` 8 B), `CharacterLoginFail` (12 B) e
  `SelChar`/`StructScore`/`StructItem`; `payload/mob.rs` traz `StructMob` (816 B) e `CNFCharacterLogin`
  (1832 B). `CharacterLogin` aceita corpo de 20 B e 36 B (slot em @12, `force` em @16), conforme o
  cliente 7662. `tests/contrato/limites.rs` cobre os 28 layouts, inclusive payload header-only.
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
  resposta (mantém o contrato dos e2e existentes); `CharacterLoginFail` (12 B) cobre corpo inválido,
  slot fora de 0–3, slot vazio, sessão ausente e falha de persistência.
  `testes_resposta.rs` (109 linhas), `testes_selecao.rs` (274 linhas), `testes_selecao_erros.rs` (107 linhas) e
  `testes_acoes.rs` (136 linhas) cobrem montagem, CP1252 (inclusive truncamento e recusa), fluxo pelo fio
  inclusive `CharacterLoginFail` e o gate de PvP/loja pessoal por papel.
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
  `login_com_dsn` retorna sem rodar sem DSN ou sem `WYD_E2E_CPSOCK_BIND_CANAL1`/`WYD_E2E_CPSOCK_BIND_CANAL2` explícitos (uma DSN de teste sozinha não aponta para servidor externo alheio); em 2026-12-16 foi executado sem skip contra PostgreSQL 17 descartável e dois canais reais, passando (`V`). `cargo fmt --all --check`,
  `cargo clippy --all-targets --all-features -- -D warnings`, `make doc-build` e `git diff --check` verdes.
  No release, `SessoesDoCanal` chama `RelatorioDePosicoes::limpar_sessao` e `CheckpointPostgres`
  descarta os vínculos (`alvos`) e a contagem (`gravadas`) da sessão liberada, preservando as demais,
  inclusive quando o repositório falha (3 testes novos); `sessao_pg` ganhou um teste real, provando que 100 ticks com entidade vinculada não alteram `game.character` antes do release e que o checkpoint explícito grava no release. A captura real do `WYD.exe`
  (`LCLI-03`/`LPRT-03`/`LPRT-06` como golden) segue evidência operacional pendente. Nenhum CI
  foi alterado.

## 14. Vínculo de produção, Action/movimento e checkpoint de duas sessões (2026-12-16)

- **Vínculo em produção (sem depender do fio):** `porta::mundo::PresencaNoMundo` define `entrar`, `sair`, `mover` e
  `mover_com_velocidade`; `bootstrap::presenca::PresencaDoCanal` implementa a porta sobre o mesmo `MotorDoCanal` e
  `CheckpointPostgres` e é injetado em `SessoesDoCanal::com_mundo` por `bootstrap::servicos::preparar_persistencia`.
  A seleção chama `entrar` com `PersonagemResumo::posicao_inicial()` (posição salva ou recall), cria a entidade no
  mundo e chama `CheckpointPostgres::vincular`; o release chama `sair` (despawn) e `limpar_sessao` no checkpoint,
  inclusive quando o repositório falha. Na reentrada, `vincular` substitui o alvo da sessão e `PresencaDoCanal::entrar`
  desvincula o alvo anterior; `sair` desvincula a entidade e limpa a sessão.
  `bootstrap::presenca::testes` (6 testes sem banco, incluindo passo com velocidade) cobre entrada, passo com tick/limite da cena, deslocamento que
  estoura `i32` sem tick, reentrada que remove o alvo antigo, saída sem entidade órfã e saída de uma sessão que
  preserva alvo/movimento da outra; `bootstrap::servicos::testes` confere `tem_mundo()`.
- **Release seguro para duas sessões:** `CheckpointPostgres` mantém `alvos` e `gravadas` sob um único
  `Estado`/lock; `limpar_sessao` remove alvos e contagem da sessão sem guardar ids de entidades liberadas,
  preserva as demais (inclusive alvo revinculado) e é idempotente. `Estado::registrar` revalida o alvo após
  o save antes de contar, então uma gravação tardia de alvo limpo/revinculado não recria a contagem nem
  conta para a nova sessão; `PresencaDoCanal::sair` desvincula a entidade, faz o despawn e limpa a sessão, então o
  checkpoint seguinte não encontra entidade órfã. Os testes sem banco
  `limpar_sessao_nao_retem_alvos_nem_gravadas`,
  `limpar_sessao_antiga_preserva_alvo_revinculado_para_outra_sessao`,
  `gravacao_tardia_de_alvo_limpo_nao_recria_contagem` e `sair_de_uma_sessao_preserva_alvo_e_movimento_da_outra`
  provam a limpeza e a regressão entre sessões;
  `tests/sistema/sessao_pg.rs::duas_sessoes_liberadas_em_sequencia_sem_entidade_orfa_no_checkpoint` prova em
  PostgreSQL real duas sessões selecionadas, liberadas em sequência, com posição/versão gravadas e mundo vazio
  ao fim.
- **Action/movimento no CPSock:** `leitura.rs` lê `client_tick`; `selecao.rs::tratar_action` decodifica `Action`
  e chama `SessoesDoCanal::mover_personagem_com_velocidade`; `MotorDoCanal::mover_para_com_velocidade` consome o
  deslocamento puro do `wyd-sim` (`LSIM-09`, `dominio/movimento.rs::deslocamento`) com a velocidade do
  `Action.speed`, limita por eixo, avança um tick em `Simulacao::avancar` (o core limita à cena 0×0) e zera o
  deslocamento; `mover_personagem`/`mover_para` continuam como caminhos públicos legados (ver §19). A
  resposta é `Action` com `pos_x/pos_y` e `target_x/target_y` iguais ao resultado, `HEADER.ID=30000` e
  `ClientTick` ecoado; falha vira `ErroSessaoPersistida::Mundo` e log `result=movimento_recusado`. `testes_movimento.rs` (2 testes) cobre o fio e as falhas sem resposta (corpo
  inválido e movimento recusado), com a sessão ainda atendendo; `testes.rs`/`testes_selecao.rs` concentram
  os helpers compartilhados. `SessoesDoCanal` cobre os caminhos de falha do mundo (mover sem presença, seleção fora da
  listagem e saída no erro do repositório).
- **E2E real atualizado:** `tests/e2e/login_com_dsn.rs` exige `WYD_E2E_CPSOCK_BIND_CANAL1` e
  `WYD_E2E_CPSOCK_BIND_CANAL2` explícitos e distintos para os canais 1 e 2; envia `Action` (tick 77,
  destino `(7,9)`), confere resposta `(0,0)` com `ID=30000` e tick ecoado, e verifica que o release grava
  `game.character.pos_x/pos_y=(0,0)` e incrementa `version` (checkpoint real não-no-op). Executado sem skip em
  2026-12-16 contra PostgreSQL 17.12 descartável em container isolado (`persist-review-pg`, porta
  `127.0.0.1:15433`, `migrate: 38 aplicada(s)`) e dois processos reais do `wyd-server` nos canais 1 e 2
  (`127.0.0.1:18291` e `127.0.0.1:18292`): `1 passed`, logs `result=passo ... pos_x=0 pos_y=0 client_tick=77`
  nos dois canais, sem `CheckpointSemPosicao`; `tests/sistema.rs` com feature `pg` passou 10/10. Container e
  arquivos temporários foram removidos ao fim; a stack `wyd-*` original não foi tocada.
- **Relogin e recuperação do checkpoint:** `tests/sistema/sessao_processo_pg.rs::processo_real_recupera_sessao_checkpoint_e_posicao_no_relogin`
  prova no processo real login → seleção (posição persistida `321,654`) → release/checkpoint (posição e versão
  `4→5`) → relogin na mesma conta abrindo nova sessão → seleção recuperando `321,654` → segundo release/checkpoint
  (versão `5→6`), com histórico de duas sessões (uma liberada, uma viva) e sem `sleep`.
- **Contagens e checks (no marco da §14, 2026-12-16):** 89 `.rs` em `src/` (11150 linhas; maior `aplicacao/sessao_persistida/testes.rs`, 300),
  22 arquivos de teste, 202 testes verdes sem `pg` (156 lib, 0 main,
  19 contrato, 9 e2e, 18 integração) e 212 com `--features pg` (10 sistema). `cargo fmt --all --check`, `cargo clippy
  --all-targets --all-features -- -D warnings`, `make doc-build` e `git diff --check` verdes; nenhum CI foi alterado;
  sem commit/push. Mundo jogável/catálogo de mapas continuam fora; o consumo da fórmula `LSIM-09` entrou na §19 (2026-12-17); a conversa social básica entrou na §16 e a conversa de jogo completa de `G-05` foi fechada na §17 (contagens atuais lá).

## 15. Troca de canal em jogo `/srv` (2026-12-17)

- **Protocolo:** `payload/server_change.rs` adiciona `MessageWhisper` (`0x0334`, 160 B; decode do cliente
  aceita 28..=160 B) e `DBCNFServerChange` (`0x052A`, 80 B); `declared_len` e o contrato de limites passam a
  28 layouts (91 testes no `wyd-protocol`: 67 lib, 20 contrato, 4 integração).
- **Domínio e aplicação:** `dominio/canal_regras.rs` concentra papel `normal`/`verde` e admissão
  (`enabled`, `maintenance`, `max_players`); `dominio/troca_canal.rs` monta/verifica token HMAC-SHA256
  (TTL 120 s, formato legado no campo `zero[52]`), interpreta `/srv <canal>` e lê o campo `zero`; `aplicacao/sessao_persistida`
  consulta `game.server_channel`, aplica `WYD_SERVER_CHANNEL_ROLE` e abre a sessão pelo caso de uso
  `abrir_sessao_com_troca`/`Operacao::OpenSessionWithHandoff` do C4: o `wyd-db` consome o digest em
  `game.channel_handoff` (`0039`) na mesma transação (`WITH` de limpeza por `ix_channel_handoff_expira`
  para `expires_at` vencido há mais de 1 dia + `INSERT ... ON CONFLICT DO NOTHING`), revalida o canal
  destino com a linha travada por `FOR UPDATE` e executa `session_open`; digest já consumido devolve
  `HandoffAlreadyConsumed`, e qualquer falha desfaz consumo e sessão juntos (§21).
  `Recusa::TrocaInvalida` (`reason=troca_invalida`) cobre o login inválido.
- **CPSock:** `/srv <canal>` valida o destino, emite `_MSG_DBCNFServerChange` e fecha a origem; o login com
  token em `AccountLogin.zero[52]` valida assinatura/expiração/conta/grupo/canal/slot, exige o mesmo slot e
  relê o personagem; o release da origem grava checkpoint (posição/versão) e libera `game.session`, e a
  nova sessão exige essa liberação; se a origem ainda estiver viva por corrida, a abertura falha com
  `AlreadyLive` e o rollback desfaz o consumo, permitindo nova tentativa com o mesmo token (§21). O mesmo `character_id`,
  nível, EXP, itens e posição são preservados. O gate `acoes.rs` lê o
  papel da `SessaoAberta` antes dos handlers: no canal `normal` libera `Attack`/`AttackOne`/`AttackTwo`/
  `PKMode`/`ReqRanking` e recusa `SendAutoTrade`/`ReqTradeList`/`ReqBuy`/`CreateMobTrade`; no canal `verde`
  recusa o PvP e libera a loja pessoal. A recusa responde `_MSG_MessagePanel` e mantém a sessão viva.
- **Configuração:** `WYD_SERVER_CROSSOVER_KEY` (mesma chave nos canais do grupo; ausente ou vazia desliga `/srv`)
  e `WYD_SERVER_CHANNEL_ROLE` (override `normal`/`verde`; valor desconhecido é ignorado); `.env.example` e
  `docker-compose.yml` atualizados.
- **Provas:** testes de domínio/aplicação, testes CPSock em memória (`testes_troca`, 3 testes) e
  `tests/sistema/sessao_processo_pg.rs::processo_real_troca_de_canal_reloga_no_canal_2_com_mesmo_personagem`
  (1→2→1 com estado persistido e de fio), `tests/sistema/troca_canal_pg.rs::processo_real_rejeita_token_reutilizado_inclusive_apos_reinicio_do_destino`,
  `tests/sistema/troca_canal_pg.rs::processo_real_recusa_troca_para_canal_desabilitado_ou_incompativel`
  e `tests/sistema/troca_canal_pg.rs::processo_real_falha_de_abertura_nao_consome_token_para_nova_tentativa`
  (atomicidade do consumo; §21; dois processos + PostgreSQL; em 2026-12-17 o alvo `sistema` passou 14/14 contra PostgreSQL 17
  descartável com `migrate: 39 aplicada(s)` e 7 seeds, incluindo a prova atômica da §21). Verificados sem PostgreSQL na árvore atual (inclui as §§18–21): `cargo test -p wyd-server --all-targets`
  228 lib, contrato 20, e2e 9, integração 19 (276 no total; 290 com `--features pg`); com `--features pg` o alvo `sistema` tem 14 testes (retornam sem
  rodar sem `WYD_SERVER_TEST_URL`). O e2e `login_com_dsn` também passou sem skip em 2026-12-17 (`1 passed`) contra PostgreSQL 17 descartável (`migrate: 39 aplicada(s)`) e dois processos reais do `wyd-server` nos canais 1 e 2 (`127.0.0.1:18283` e `127.0.0.1:18284`), com `result=em_cena` e `result=passo ... pos_x=0 pos_y=0 client_tick=77` nos dois canais e sem `CheckpointSemPosicao`; a espera fecha a escrita do socket, lê o EOF do servidor após o release e confere o banco, sem `sleep`. `cargo test -p wyd-protocol` 91. Os testes de canal do `wyd-db`
  (`canal_do_grupo_le_configuracao_e_sessoes_vivas`, `abertura_recusa_canal_desabilitado_em_manutencao_e_lotado`
  e os cenários de handoff de `tests/sistema/core_repository.rs`) passaram contra o mesmo PostgreSQL descartável.
- **Limitação:** os handlers de dano/combate e de loja pessoal ainda não existem no fio; o gate do CPSock
  bloqueia os opcodes de PvP fora do canal normal e de loja pessoal fora do canal verde com
  `MessagePanel`, mas `/srv` não valida combate/estado de jogo. O consumo durável do token e a rejeição
  de replay após reinício estão fechados. Consumo e abertura da sessão são atômicos na mesma transação
  (`Operacao::OpenSessionWithHandoff` do C4; §21): recusa de canal (`enabled`/`maintenance`/`max_players`),
  `AlreadyLive` ou erro de banco desfaz o consumo e a sessão juntos, e o token continua disponível para
  nova tentativa; `CommitUncertain` deixa o estado binário (consumo + sessão ou nenhum dos dois) e não
  reenvia a UoW. Não há compensação no servidor.

## 16. Conversa social básica via `MessageChat` (2026-12-17)

O CPSock passou a tratar `_MSG_MessageChat` (`0x0333`, 140 B, layout já portado em
`wyd-protocol` como `MessageChat` sem alterar byte nem opcode) como primeiro handler de interação
social depois do gate de canal:

- **Domínio e aplicação:** `dominio/conversa.rs` classifica a linha em social, vazia (vazia/só
espaços) ou comando (início `/`), preservando os bytes CP1252 até o primeiro `NUL`; `porta/conversa.rs`
decide a entrega fire-and-forget (`ConversaNoCanal`/`DestinoDeChat`, sem persistência);
`aplicacao/sessao_persistida/conversa.rs` injeta a conversa em `SessoesDoCanal` (`com_conversa`),
registra/remove a sessão junto da conexão e devolve `ErroSessaoPersistida::Conversa` quando a entrega
falha ou não há central.
- **CPSock:** `adaptador/entrada/cpsock/conexao.rs` separa leitura e escrita e serializa os quadros
`Escritor` com `Mutex`/`KeyWord` atualizado pelo último frame, para que respostas e chat empurrado nunca
se intercalem; `cpsock/conversa.rs` mantém a `CentralDeConversa` e o `DestinoCpsock`, que monta o
`MessageChat`; `cpsock/chat.rs` recebe o frame, exige personagem em cena, valida corpo/classificação e
publica; `selecao.rs` registra a sessão em `manter` e despacha `Opcode::MessageChat`.
- **Regras no fio:** a linha social é entregue a todas as sessões em cena do processo/canal, incluindo
o remetente, com o texto exato (sem prefixo); linha vazia ou iniciada por `/` e corpo inválido são
ignorados sem resposta e mantêm a sessão; chat antes da seleção responde `_MSG_MessagePanel` e não
entrega; sem central de conversa o chat não responde e a sessão continua; o texto da mensagem nunca
entra em log (`LPRT-10`), só sessão, tamanho em bytes e quantidade de destinatários; não há gravação em
banco (`RNF-CHT-001`).
- **Provas:** no marco da §16, `dominio::conversa::testes` tinha 2 testes unitários e
`cpsock/testes_conversa.rs` 4 testes de fio com `testes_conversa/suporte.rs` (entrega a remetente e outra
sessão em cena com CP1252, `MessagePanel` antes da seleção sem entrega, vazio/comando/corpo inválido
ignorados com sessão viva e ausência de central sem resposta). As contagens atuais e as provas de `G-05`
completo estão na §17.
- **Limitação e continuidade:** este marco entregou a conversa social básica; os canais, o alcance,
  sussurro/grito, `/gm`, mute/filtro e a conversa de jogo completa de `G-05` foram fechados na §17.

## 17. Conversa de jogo de `G-05` no CPSock (2026-12-17)

O `_MSG_MessageChat` (`0x0333`, 140 B, `text[128]` em CP1252, sem campo de canal) passou a
aplicar o contrato completo de `G-05` (`planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-05-chat.md`):

- **Canais e comandos:** o texto sem prefixo é `local`; `/l|/local`, `/g|/global`, `/p|/party`,
  `/gu|/guild|/guilda`, `/w|/whisper|/sussurro <alvo>`, `/s|/shout|/grito` e `/gm` escolhem o canal;
  `/mute <nome>`, `/unmute <nome>` e `/filtro on|off` mudam estado da sessão; `/cp` e comandos
  desconhecidos continuam ignorados sem resposta e sem entrega.
- **Alcance:** `local` atinge sessões em cena no raio de 18 pontos e `grito` no raio de 36 (distância
  euclidiana em `Ponto`; valores default `H`, aguardando a captura `F-chat`); `global` atinge todas as
  sessões em cena; `party` e `guilda` atingem membros com o mesmo vínculo; `sussurro` atinge só o par
  pelo nome CP1252; `gm` atinge só staff (`game.account.role` `moderator`/`admin`). A guilda vem de
  `game.guild_member.guild_id` via `AdaptadorCore::atributos_de_chat` (`wyd-db`); a party vem da porta
  de sessão e fica `None` em produção até existir o subsistema de party.
- **Mute, filtro e erros:** mute é por sessão e silencia só o autor no `local` para quem bloqueou, sem
  afetar os demais canais; o filtro é por sessão, ligado por padrão, substitui os termos por `*` do
  mesmo tamanho para quem filtra e entrega o original a quem fez `/filtro off` (`TERMOS_DO_FILTRO` é
  default `H` até curadoria). Canal sem vínculo/party, alvo ausente, `/gm` de jogador comum e uso
  inválido respondem `_MSG_MessagePanel` sem entregar; linha vazia, comando ignorado e corpo inválido
  mantêm a sessão. O texto da mensagem nunca entra em log (`LPRT-10`), só sessão, canal, bytes,
  destinatários e motivo; não há persistência nova (`RNF-CHT-001`).
- **Camadas:** `dominio/conversa.rs` + `conversa/{linha,alcance,filtro,testes}.rs` (domínio puro),
  `porta/conversa.rs` (`ConversaNoCanal`), `aplicacao/sessao_persistida/{conversa,mundo}.rs` (presença,
  posição e processamento), `adaptador/entrada/cpsock/{chat,conversa}.rs` (central, mute/filtro e
  entrega serializada) e `adaptador/saida/postgres/sessao.rs` + `sessao/ambiente.rs` sobre a leitura
  `atributos_de_chat` do `wyd-db`. A posição da presença é atualizada no movimento do CPSock.
- **Provas:** `dominio::conversa::testes` (7 unitários: classificação, raio, uniforme, party/guilda,
  sussurro, GM, mute, filtro e CP1252) e `cpsock/testes_conversa.rs` (11 testes de fio em
  `testes_conversa/{repo,suporte,canais,erros}.rs` com quatro sessões em cena: canais/alcance por raio,
  sussurro, `/gm` staff e recusa de comum, mute/unmute, filtro on/off, CP1252 entre sessões e comandos
  inválidos com painel, sem entrega e sessão viva). Naquele marco o crate ficava com **122 `.rs` em
  `src/` (16241 linhas; maior `aplicacao/sessao_persistida/testes.rs` e
  `adaptador/entrada/cpsock/testes_sessao.rs`, 299), 152 funções públicas, 23 arquivos de teste, 249
  testes verdes com `pg` desligado (203 lib, 0 main, 19 contrato, 9 e2e, 18 integração) e 262 com
  `--features pg` (13 de sistema)**; os números atuais estão na §18. `cargo fmt --all
  --check`, `cargo clippy -p wyd-server --all-targets --all-features -- -D warnings`, `cargo test -p
  wyd-server`, `cargo test -p wyd-server --features pg --test sistema --no-run`, `make doc-build` e
  `git diff --check` verdes; nenhum CI foi alterado; sem commit/push.
- **Limitação e próximo item:** a party em produção continua `None` até o subsistema de party existir
  (`/p` recusa `SemParty` em produção, embora o roteamento esteja implementado e testado com atributos
  injetados); raios, termos do filtro, prefixo/formato e limite do campo do cliente seguem `H` até a
  captura `F-chat`/C. Não há item desbloqueado de `G-05`; o próximo em aberto da fila do servidor é o
  catálogo de mapas/cena jogável (a fórmula `LSIM-09` foi consumida pelo passo 6 em 2026-12-17, §19) e a captura real A1 (`WYD.exe`), seguidos
  da integração do subsistema de party, todos bloqueados por fonte/curadoria/operador.

## 18. Consumo de `kick`/`broadcast` pelo CPSock (2026-12-17)

- **Contrato e domínio:** `dominio/controle.rs` passou a interpretar o JSON real do `wyd-admin` com
  `serde_json` (já usado no workspace), aceitando o `scope` objeto `{"all":true}` e
  `{"group_id":N,"channel":N}` além das formas legadas `"all"`/`"g:c"`; o escopo virou o tipo puro
  `EscopoBroadcast` (`Todos`/`Canal { grupo, canal }`), com validação de faixa (`grupo` 0–9, `canal` 1–10),
  `alcanca(grupo, canal)`, mensagem de 1–200 caracteres e erros tipados. O `kick` exige `session_id`
  positivo; `broadcast` sem `scope` assume `Todos`, como antes.
- **Porta e aplicação:** `porta/controle.rs` mantém `FilaControle`/`AuditoriaControle` e ganhou
  `FilaControle::aguardar(Duration)` e `SessoesDeControle::{expulsar, transmitir}`;
  `aplicacao/consumir_controle.rs` (`ConsumirControle::{nova, aguardar, aplicar}`, `ResumoControle`,
  `ESPERA_CONTROLE = 100 ms`) decide o alvo pelo escopo do processo e aplica `kick`/`broadcast` sem
  conhecer HTTP, socket ou banco. `MemoriaControle` usa `Condvar` para acordar o consumidor na chegada de
  comando; `http::controle::Controle` implementa `FilaControle` sobre a mesma fila auditada.
- **CPSock:** `adaptador/entrada/cpsock/controle.rs` mantém `CentralDeControle` (mapa `BTreeMap` de sessões
  abertas com `Escritor` serializado e flag de expulsão); `Escritor::encerrar` faz `shutdown(Both)` para
  acordar o leitor bloqueado. `servidor.rs` inicia o consumo quando há `SessoesDoCanal` e fila injetada,
  registra a sessão antes do `CNFAccountLogin` e remove o registro no fim da conexão; `kick` encerra só o
  socket alvo, marca a conexão e o release usa `ReleaseReason::Admin` (idempotente com o `UPDATE ...
  released_at IS NULL` do admin, que segura a linha `FOR UPDATE` antes do ack), enquanto o fechamento
  normal continua `Disconnect`. `broadcast` entrega `_MSG_MessagePanel` (`CP1252`, campo de 128 B com
  truncamento) às sessões registradas quando o escopo alcança o grupo/canal do processo; texto com
  caractere fora do CP1252 ou `kick` de sessão ausente não derruba sessões e não entra em log (só ação,
  sessão, contagem e motivo estável). O bootstrap cria o `Controle` antes do login e passa a fila para
  `bootstrap::servicos::subir_login`/`cpsock::servir_listener`; sem DSN/sessões não há consumidor e os
  comandos permanecem na fila.
- **Provas:** `dominio::controle::testes` (5 unitários, incluindo escopo objeto/legado e recusas),
  `aplicacao::consumir_controle::testes` (2), `cpsock::controle::testes` (1) e `cpsock/testes_controle.rs`
  + `testes_controle/repo.rs` (4 testes de fio: broadcast `all` CP1252 em duas sessões; escopo de outro
  canal não entrega e o do canal entrega; 200 `ç` truncados em 128 B CP1252, texto fora da tabela e kick
  desconhecido mantêm a sessão; kick encerra só o alvo, libera como `Admin` e as demais seguem recebendo
  broadcast). Os helpers `subir_com_controle` e o `scope` objeto no e2e `login_dois_canais.rs` acompanham o
  formato real do admin; o ack HTTP continua antes da aplicação. Naquele marco (inclui as §§19–23 e a revisão da N3) o crate tinha **132 `.rs` em `src/`
  (18430 linhas; maiores `adaptador/entrada/cpsock/testes_rede.rs` 300,
  `adaptador/entrada/cpsock/testes_troca/repo.rs` e `adaptador/captura/peer/mod.rs`, 297), 162 funções públicas, 23 arquivos de teste, 281 testes
  verdes com `pg` desligado (232 lib, 0 main, 21 contrato, 9 e2e, 19 integração) e 295 com `--features
  pg` (14 de sistema que retornam sem DSN)**. O listener CPSock de produção ecoa a sonda UDP de 4
  bytes na mesma porta TCP/UDP desde 2026-12-17 (§22); no Compose de dev, `/serv00.htm` fica na
  porta 80 e o canal 2 no alias `127.0.0.2:8281` TCP+UDP (§23). `cargo fmt --all --check`, `cargo clippy -p wyd-sim -p
  wyd-server --all-targets -- -D warnings`, `cargo test -p wyd-sim --all-targets`, `cargo test -p
  wyd-server --all-targets`, `cargo test -p wyd-server --all-targets --features pg`, `cargo doc --no-deps
  -p wyd-sim -p wyd-server`, `make doc-build` e `git diff --check` verdes; nenhum CI foi alterado; sem
  commit/push.
- **Fila e bloqueios:** a sonda UDP do CPSock de produção foi fechada em 2026-12-17 (§22) e o status `/serv00.htm` na porta 80 e o alias `127.0.0.2:8281` do canal 2 no Compose de dev foram fechados em 2026-12-17 (§23); o próximo em aberto é o catálogo
  de mapas/cena jogável, bloqueado por **fonte/curadoria**: o repositório não contém o catálogo; `wyd-db`
  e o dono de arquitetura precisam fornecer o dado. A fórmula `LSIM-09` foi fechada e implementada no
  `wyd-sim` em 2026-12-17 e o passo 6 passou a consumi-la em 2026-12-17 (§19); a captura real A1 (`WYD.exe`, peer opção A) segue bloqueada por
  **operador/ambiente**: falta executar o cliente real com operador distinto e segunda leitura; a
  integração do subsistema de party também depende do dono de `wyd-core`/planejamento dessa fatia. O
  consumo de `economy/repasse` pelo servidor foi decidido em 2026-12-17 (opção A, §19/§20): fica fora
  do `wyd-server` e o passo 6 fecha com o movimento.

## 19. Consumo do deslocamento puro do `wyd-sim` no passo 6 (2026-12-17)

- **Fluxo real:** `Action.speed` (convertido com `u32::try_from(...).unwrap_or(0)`) e o destino
  `(target_x, target_y)` seguem de `selecao.rs::tratar_action` para
  `SessoesDoCanal::mover_personagem_com_velocidade`, `PresencaDoCanal::mover_com_velocidade` e
  `MotorDoCanal::mover_para_com_velocidade`. O motor (`bootstrap/composicao/mundo.rs`) chama
  `wyd_sim::movement::deslocamento(velocidade, 1, TERRENO_NEUTRO_BPS)` (`FORMULA_VERSION = 1`), limita
  cada eixo do delta pelo passo calculado em `u64` com conversão segura para `i32` (saturação do `sim`
  coberta por teste), preserva os erros `deslocamento x/y inválido` de `checked_sub` e delega ao core o
  limite da cena 0×0 e o avanço de 1 tick em `Simulacao::avancar`, drenando eventos mesmo quando a entidade
  some no tick. `mover_para` foi preservado derivando a velocidade do próprio destino; `mover_personagem`/`mover`
  continuam como caminhos públicos antigos. Na revisão de olhos frescos de 2026-12-17, `mover_para` e
  `mover_para_com_velocidade` passaram a compartilhar `mover_com_passo`, `limitar_ao_passo` perdeu a conversão
  intermediária em `i64` e `mover_personagem`/`mover_personagem_com_velocidade` compartilham `mover_com_passo`.
- **Contrato e camadas:** `wyd-sim` entrou em `crates/wyd-server/Cargo.toml` como dependência de
  produção; a chamada fica na composição (`bootstrap/composicao/mundo.rs`), sem SQL nem regra duplicada
  no adaptador/aplicação; `tests/contrato/adaptadores.rs::composicao_liga_o_wyd_sim` guarda a
  dependência e a chamada `wyd_sim::movement`/`TERRENO_NEUTRO_BPS`.
- **Provas:** `bootstrap::composicao::mundo::testes` (7 testes: passo com terreno neutro e limite por
  eixo, velocidade zero, sentido negativo, `mover_para` preservado, conversão segura de saturação,
  velocidade máxima no destino e entidade ausente sem avançar tick; o passo também drena os eventos do
  barramento), `bootstrap::presenca::testes` (6 testes, incluindo `mover_com_velocidade`),
  `testes_movimento.rs` (2 testes de fio, agora provando que a velocidade 4 do `Action` chega à presença
  no mundo) e o e2e `login_com_dsn.rs` (passo tick 77, cena 0×0). No marco da §19, `cargo test -p
  wyd-sim --all-targets` = 70 verdes; `cargo test -p wyd-server --all-targets` = 270 verdes (223 lib, 0
  main, 20 contrato, 9 e2e, 18 integração; com `--features pg`, 283 com 13 de sistema que retornam sem
  DSN); na árvore após a revisão de 2026-12-17, `cargo test -p wyd-server --all-targets` = 276 verdes
  (228 lib, 0 main, 20 contrato, 9 e2e, 19 integração) e 290 com `--features pg` (14 de sistema).
  `cargo fmt --all --check`, `cargo clippy -p wyd-sim -p wyd-server --all-targets -- -D warnings`,
  `cargo doc --no-deps -p wyd-sim -p wyd-server`, `make doc-build` e `git diff --check` verdes; sem
  alteração em `.github`, `wyd-ops` ou `planejamento-0.1.0/wyd-ops`; sem commit/push.
- **Decisão fechada — `economy/repasse` (2026-12-17, base no planejamento):** o passo 6 do
  `esqueleto-de-ponta-a-ponta.md` só especifica movimento, o plano de camadas §9 diz que “economia não é
  regra do server” e não há fluxo de imposto/loja no código nem destino definido para o repasse.
  Fica adotada a **opção A**: `economy/repasse` permanece fora do `wyd-server` (o dono é o `wyd-core` e
  só entra quando houver fluxo de imposto/loja no planejamento); o passo 6 fica fechado com o movimento
  `LSIM-09` já consumido. A opção B exigiria emendar a spec do passo 6 antes de qualquer código e não
  foi adotada. Registro também em `planejamento-0.1.0/wyd-db/docs/planos/registro-de-execucao.md` §7.
- **Fila:** não há outro item desbloqueado no servidor; o próximo em aberto segue o catálogo de
  mapas/cena jogável (bloqueado por fonte/curadoria) e a captura real A1.

## 20. Suporte a dois clientes simultâneos no ECAP/CLI (`B5`/`E13`, 2026-12-17)

- **Fluxo real:** cada sessão do ECAP continua aceitando **um** cliente; o que faltava era a segunda
  escuta de loopback com `serverlist.bin` próprio. O status HTTP do ECAP passou a fazer bind em
  `endereco_de_status(listen) = (listen.ip(), 80)` quando a porta é `8281`, em vez de `127.0.0.1`
  fixo, então duas sessões em IPs de loopback distintos publicam cada uma o seu `serv00.htm`. No
  `wyd-client/tools`, `host_do_listen` extrai e valida o IPv4 de loopback de `--listen`; `preparar`
  valida o host e grava `http://<host>/serv00.htm` na célula 0 e `<host>` nas células 1 e 2 do grupo 1;
  `preparar_dois_canais` (`--dois-canais`) grava `127.0.0.1` no canal 1 e `127.0.0.2` no canal 2,
  preservando os demais grupos e os canais 3..10 do grupo 1 no `serverlist.bin`, e os demais grupos
  no `sn.bin`. O segundo cliente usa um diretório de cliente próprio (`--client-dir`, com backup próprio) e
  `--listen 127.0.0.2:8281`; o primeiro permanece em `127.0.0.1:8281`. `--listen` continua exigindo
  IPv4 de loopback e porta fixa 8281.
- **Contrato e camadas:** a regra de endereço ficou no adaptador ECAP (`escuta.rs`) e no adaptador do
  cliente (`adapters.rs`), sem mudar o protocolo nem a fronteira de uma conexão por processo; a CLI só
  usa o host validado (`main.rs`). O roteiro/spec dono foi atualizado em `endpoint-de-captura.md`
  §2/§2.1/§3.1/§5/§6.2/§9.2 e `configuracao-do-cliente.md` §1/§2, e os guias de captura deixaram de
  dizer que dois clientes não coexistem.
- **Provas:** `adaptador::captura::ecap::escuta::testes` (4 testes, inclui
  `status_publica_no_mesmo_ip_de_loopback_da_escuta`); `tests/integracao/ecap.rs` (13 testes, inclui
  `duas_sessoes_em_loopbacks_distintos_coexistem` com duas sessões simultâneas completas em
  `127.0.0.1`/`127.0.0.2` e `validar_listen("127.0.0.2:8281")`); `wyd-client/tools` (37 testes: 36 de
  unidade/binário e 1 de integração, inclui `segundo_cliente_grava_outro_loopback_e_status_proprio`,
  `dois_canais_grava_canal_1_em_127_0_0_1_e_canal_2_em_127_0_0_2`,
  `dois_canais_do_segundo_cliente_usa_status_proprio_e_canais_mistos` e `host_do_listen`). No marco da
  §20, `cargo test -p wyd-server --all-targets` = 272 verdes (224 lib, 0 main, 20 contrato, 9 e2e, 19
  integração; com `--features pg`, 285 com 13 de sistema); no marco da §21 o estado era 276 verdes (228
  lib, 0 main, 20 contrato, 9 e2e, 19 integração) e 290 com `--features pg` (14 de sistema); no marco da
  §22 o estado era 277 verdes (229 lib, 0 main, 20 contrato, 9 e2e, 19 integração) e 291 com
  `--features pg` (14 de sistema); após a §23, o estado era 278 verdes (229 lib, 0 main, 21 contrato, 9
  e2e, 19 integração) e 292 com `--features pg` (14 de sistema); no estado de então (2026-12-18),
  `cargo test -p wyd-server --all-targets` = 288 verdes (239 lib, 0 main, 21 contrato, 9 e2e, 19
  integração) e `--features pg` = 302 (14 de sistema), com 7 testes unitários novos em
  `bootstrap/contas`/`bootstrap/configuracao` (criação de todas as contas declaradas em
  `WYD_SERVER_ACCOUNTS_SEED` em destino limpo), o recuo de aceite no listener e os testes reais de
  liberação de vaga/cota em `cpsock/testes_rede.rs` (10 testes no módulo);
  `cargo test --manifest-path wyd-client/tools/Cargo.toml --locked` = 37 verdes (36 unitários + 1 de
  integração); `cargo fmt --all --check`, `cargo clippy -p wyd-server -p wyd-captura --all-targets --
  -D warnings`, `cargo doc --no-deps -p wyd-server -p wyd-captura`, `make doc-build` e `git diff
  --check` verdes. Sem alteração em `.github` ou em scripts de `wyd-ops`; o planejamento em
  `planejamento-0.1.0/wyd-ops` foi atualizado só nos registros (`planejamento-do-projeto.md`,
  `proximos-passos.md`); sem commit/push.
- **Contas no bootstrap (2026-12-18):** `bootstrap/contas` passou a ler `WYD_SERVER_ACCOUNTS_SEED`
  (arquivo `login:hash-argon2id`, uma conta por linha) e a criar todas as contas declaradas em
  `WYD_SERVER_ACCOUNTS` quando o destino ainda não existe; se o destino já existe, ele é preservado;
  sem o seed, continua usando `WYD_SERVER_LOGIN_USER`/`WYD_SERVER_LOGIN_PASSWORD` para a conta única.
  O teste `cria_todas_as_contas_do_arquivo_de_contas_em_banco_limpo` prova duas contas a partir do
  arquivo em destino limpo e `preparar_com_seed_cria_todas_as_contas_declaradas` prova o caminho do
  start.
- **Próxima etapa operacional (2026-12-18):** o roteiro do operador para validar dois `WYD.exe` reais
  com o servidor real (canais 1 e 2, `/srv 2` e `/w`) está em
  `planejamento-0.1.0/wyd-client/docs/planos/roteiro-manual-de-captura-a1.md` §12. O adaptador ganhou
  `--dois-canais` (`preparar_dois_canais`), que grava o canal 1 em `127.0.0.1` e o canal 2 em
  `127.0.0.2` no `serverlist.bin` (status no IP de escuta de cada cliente), sem substituição manual; o
  `bootstrap/contas` cria todas as contas declaradas em `WYD_SERVER_ACCOUNTS_SEED` quando o arquivo de
  destino ainda não existe. O roteiro usa o Compose só para `db`/`db-init` e os dois `wyd-server` fora
  dele em `18281`/`18282`, porque o override de dev publica `127.0.0.1:80`, `127.0.0.1:8281` e
  `127.0.0.2:8281` e conflita com os ECAPs.
- **Limite e próximo passo:** a prova de duas sessões é sintética; o procedimento operacional de dois
  clientes reais está documentado no roteiro §12, mas a execução real e a segunda leitura seguem
  pendentes do operador. O adaptador (`--dois-canais`) e o `bootstrap/contas` já geram o
  `serverlist.bin` misto e as contas declaradas sem passo manual. O catálogo de mapas/cena jogável
  segue bloqueado por fonte/curadoria e a captura A1 por operador/ambiente.

## 21. UoW atômica do handoff na abertura da sessão (`Q-CORE-5`, opção A) (2026-12-17)

- **Corrida analisada:** `abrir_para_login_com_token` validava token, resolvia conta/canal, consumia o
  digest em `game.channel_handoff` (instrução autocommit) e só depois chamava `abrir_sessao` (UoW C4
  com transação própria). Entre as duas operações, uma recusa de abertura — sessão viva da conta ainda
  não liberada, canal que ficou desabilitado/em manutenção/lotado entre a leitura de admissão e o
  `FOR UPDATE`, ou falha antes do commit — deixava o token queimado sem sessão no destino. Como `/srv`
  já tinha fechado a origem, o jogador precisava relogar com senha. A compensação anterior cobria
  falhas normais, mas deixava residual para queda do processo e `CommitUncertain`.
- **Decisão e contrato C4:** o dono aprovou a opção A da `Q-CORE-5` em 2026-12-17. O core ganhou
  `Operacao::OpenSessionWithHandoff { account_id, group_id, channel, client_version, digest: [u8;32],
  expires_at: i64 }` e `InvariantViolation::HandoffAlreadyConsumed`; `CoreRepository` e `commit`
  mantiveram a assinatura e o caso de uso `abrir_sessao_com_troca` monta uma UoW única. `OpenSession`
  continua para login comum.
- **Adaptador PostgreSQL:** dentro da mesma transação de `commit`, `handoff::consumir(&mut PgConnection,
  digest, group_id, channel, expires_at)` executa primeiro a limpeza e o `INSERT ... ON CONFLICT DO
  NOTHING` em `game.channel_handoff`; `rows_affected == 0` devolve `HandoffAlreadyConsumed` e a
  transação faz rollback. Em seguida `admitir_canal` (linha travada por `FOR UPDATE`) e `session_open`
  rodam na mesma transação; qualquer falha desfaz consumo e sessão juntos. Nenhuma migration nova: a
  tabela e o índice de `0039` servem, e `expires_at` continua destinado à retenção/limpeza.
- **`wyd-server`:** `RepositorioSessao::abrir_sessao_com_troca` substitui o consumo e a compensação
  anteriores (dublês sem troca herdam a abertura comum; `SessaoPostgres` delega ao caso de uso do core).
  `abrir_para_login_com_token` chama o caso de uso com digest e `expires_at`; `HandoffAlreadyConsumed`
  vira `TrocaJaUsada`, os erros de admissão seguem por `erro_de_abertura` e `CommitUncertain` vira
  `Persistencia(StoreError::CommitUncertain)`. A compensação e a exceção associada foram removidas;
  não existe mais compensação nem deleção compensatória no servidor.
- **Provas:** `tests/unidade/sessao.rs` ganhou 4 testes (UoW única, `HandoffAlreadyConsumed` sem retry,
  rollback de consumo/sessão em `AlreadyLive` e `CommitUncertain` sem reenvio; 15 no arquivo, 68 no
  crate); `tests/sistema/core_repository.rs` cobre sucesso+replay, `AlreadyLive`/canal desabilitado/
  manutenção/lotado, falha posterior na UoW e concorrência (13 cenários no arquivo);
  `aplicacao::sessao_persistida::testes::token` prova que falha de abertura não consome o token e
  permite nova tentativa, que `CommitUncertain` não reenvia e que replay devolve `TrocaJaUsada`;
  `tests/sistema/troca_canal_pg.rs::processo_real_falha_de_abertura_nao_consome_token_para_nova_tentativa`
  prova em dois processos + PostgreSQL que `AlreadyLive` desfaz o consumo e o mesmo token abre a sessão
  depois de liberar a origem. `cargo test -p wyd-core` = 20 lib + 48 unidade (68);
  `cargo test -p wyd-db --lib --test contrato` = 121 + 17; `cargo test -p wyd-server --all-targets` =
  276 verdes (228 lib, 0 main, 20 contrato, 9 e2e, 19 integração) e com `--features pg` = 290 (14 de
  sistema); `cargo fmt --all --check`, `cargo clippy -p wyd-core -p wyd-db -p wyd-server --all-targets
  -- -D warnings`, `make doc-build` e `git diff --check` verdes. Em PostgreSQL 17 descartável
  (série 39, 7 seeds; container removido ao fim), `cargo test -p wyd-db --test sistema` passou 73/73
  (13/13 no recorte `core_repository`) e `cargo test -p wyd-server --features pg --test sistema` passou
  14/14 (incluindo os 3 de `troca_canal_pg`). Sem commit/push; CI e `wyd-db-1` existente não foram
  alterados.
- **Docs atualizadas:** `lacunas.md` §§15/18/20/21, `wyd-server-0.1.0.md`,
  `docs/planos/{metricas,plano-de-testes,reorganizacao-em-camadas}.md`,
  `planejamento-0.1.0/wyd/canais-e-cidadania.md`,
  `planejamento-0.1.0/wyd-db/migrations/0039_channel_handoff.md`,
  `planejamento-0.1.0/wyd/sistemas/ameacas.md`, `GAP_INVENTORY.md`, `proximos-passos.md`,
  `registro-de-execucao.md` do `wyd-db` e `componentes.md`/`index.md` do `wyd-server`.

## 22. Sonda UDP de 4 bytes no listener CPSock do processo de produção (2026-12-17)

- **Problema:** o processo de produção do `wyd-server` abria só o listener TCP do CPSock; apenas o
  `ECAP` ecoava a sonda UDP de 4 bytes na mesma porta, necessária para o cliente 7662 habilitar o botão
  `Conectar` na lista de servidores (`captura-da-lista-de-servidores.md`, `H7`). O pré-requisito de
  acesso do cliente não estava fechado no processo real.
- **Implementação:** `status.rs` ganhou `servir_sonda_udp(UdpSocket)`, que mantém o loop de eco para a
  origem e é compartilhado pelo CPSock e pelo ECAP (`adaptador/captura/ecap/escuta.rs` deixou de ter
  cópia local). `adaptador/entrada/cpsock/servidor.rs::servir_listener_com_rede` depois de converter o listener TCP para o runtime, obtém o `local_addr`, faz bind de um
  `UdpSocket` no mesmo endereço/porta, sobe o eco em thread e só então loga `listening`; falha de
  conversão ou bind devolve erro sem deixar thread órfã, e `servir_sonda_udp` ignora `Interrupted`
  sem encerrar o loop de eco. O override do Compose publica `8281/udp` e
  `8282/udp` em loopback; `.env.example` documenta TCP+UDP e a sonda de 4 bytes; `tests/contrato/monitoramento.rs`
  passou a exigir as duas linhas `/udp` no override.
- **Provas:** novo teste `listener_cpsock_ecoa_sonda_udp_na_mesma_porta_do_tcp` em
  `adaptador/entrada/cpsock/testes_rede.rs` (10 testes no módulo no estado atual; 7 na §22, com recuo de
  aceite e liberação de vaga/cota adicionados na revisão da N3), com socket UDP real e timeout, sem
  `sleep`; `cargo test -p wyd-server --all-targets` = 277 verdes (229 lib, 0 main, 20 contrato, 9 e2e,
  19 integração) e `--features pg` = 291 (14 de sistema que retornam sem DSN); `cargo test -p wyd-server
  --test contrato monitoramento` = 4 verdes; `cargo fmt --all --check`, `cargo clippy -p wyd-server
  --all-targets -- -D warnings`, `make doc-build` e `git diff --check` verdes.
- **Limite e bloqueios:** a entrega fecha o eco UDP do listener CPSock de produção, não o `EPROD`
  completo nem o deploy/ingresso de produção (decisão de deploy fora de `endpoint-de-captura.md`
  §9.2/§10); a exposição no Compose de dev foi coberta na §23. O catálogo de mapas/cena jogável
  (`wyd-db`/arquitetura), a captura real A1 (`WYD.exe`, operador/segunda leitura) e a party em
  produção seguem em aberto.
- **Docs atualizadas:** `lacunas.md` §§18/20/21/22, `wyd-server-0.1.0.md`,
  `docs/planos/{metricas,plano-de-testes,reorganizacao-em-camadas,esqueleto-de-ponta-a-ponta}.md`,
  `docs/specs/endpoint-de-captura.md` (nota), `GAP_INVENTORY.md`, `proximos-passos.md` (item 52),
  `auditoria-de-organizacao.md`, `wyd-0.1.0.md`, `componentes.md`/`index.md` do `wyd-server` e
  `.env.example`.

## 23. `/serv00.htm` na porta 80 e alias do canal 2 no Compose de dev (2026-12-17)

- **Problema:** o cliente 7662 busca a URL da célula 0 (`http://<host>/serv00.htm`) na porta 80 e disca
  a porta fixa 8281 no host de cada canal (`H4`/`H6`, `captura-da-lista-de-servidores.md`). No stack
  de dev, o processo de produção do canal 1 só publicava `/serv00.htm` em `127.0.0.1:7101` e o canal 2
  só em `127.0.0.1:8282`; com a lista padrão (`127.0.0.1`/`127.0.0.2`), o cliente não obtinha status
  nem alcançava o canal 2.
- **Decisão e escopo:** para o stack local de desenvolvimento, o override do Compose publica
  `127.0.0.1:${WYD_SERVER_STATUS_PORT:-80}` para a porta de health/status do canal 1 (7101), que já
  serve `/serv00.htm` pelo listener HTTP existente, e publica o canal 2 no alias de loopback
  `127.0.0.2:8281` em TCP e UDP (mapeado para a porta CPSock do canal 2, padrão 8282);
  `127.0.0.1:8282` continua disponível para ferramentas/scripts locais. A variável
  `WYD_SERVER_STATUS_PORT` (padrão 80) fica no `.env.example` para liberar ou redirecionar a porta
  quando necessário. Isso não define a porta/ingresso de deploy do `EPROD` em produção nem substitui o
  `EPROD` completo; a decisão de deploy de produção continua fora de `endpoint-de-captura.md`
  §9.2/§10.
- **Provas:** novo contrato `override_publica_status_na_porta_80_e_alias_do_cliente_7662` em
  `tests/contrato/monitoramento.rs` (21 testes de contrato) exige as três publicações no override e
  `WYD_SERVER_STATUS_PORT=80` no `.env.example`; o e2e `login_dois_canais.rs` passou a verificar
  `GET /serv00.htm` 200 com corpo `0\n0\n` sem vírgula nos dois canais reais.
  Validação real em 2026-12-18: `docker compose up -d --build` subiu a stack de dev com `db`,
  `server-canal-1`, `server-canal-2`, `admin` e `portal` healthy e `db-init` exit 0;
  `GET http://127.0.0.1:80/serv00.htm` respondeu HTTP 200, `Content-Length: 4`, corpo `0\n0\n`
  (4 bytes, sem vírgula, primeira linha `0`) tanto no WSL quanto no host Windows; o codec
  `serverlist` do launcher (9 testes) e o adaptador `serverlist-7662` (`wyd-captura`, 51 testes no estado atual)
  confirmam a célula 0 `http://127.0.0.1/serv00.htm`; contrato e e2e de `/serv00.htm` verdes. O
  `docker-compose.yml` base permanece sem portas públicas.
  `cargo test -p wyd-server --all-targets` = 278 verdes (229 lib, 0 main, 21 contrato, 9 e2e, 19
  integração) e `--features pg` = 292 (14 de sistema); `cargo fmt --all --check`, `cargo clippy -p
  wyd-server --all-targets -- -D warnings`, `make doc-build` e `git diff --check` verdes.
- **Limite e bloqueios:** fecha o pré-requisito de status/porta do cliente no Compose de dev; a
  captura real A1 (`WYD.exe`, operador/segunda leitura), o catálogo de mapas/cena jogável, a party em
  produção e o deploy/ingresso de produção do `EPROD` seguem em aberto.
- **Docs atualizadas:** `lacunas.md` §§18/22/23, `wyd-server-0.1.0.md`,
  `docs/planos/{metricas,plano-de-testes,reorganizacao-em-camadas,esqueleto-de-ponta-a-ponta}.md`,
  `docs/specs/{requisitos,endpoint-de-captura}.md`, `GAP_INVENTORY.md`, `proximos-passos.md` (item 53),
  `auditoria-de-organizacao.md`, `wyd-0.1.0.md`, `planejamento-do-projeto.md`, `componentes.md`/`index.md`
  do `wyd-server`, `README.md` e `.env.example`.

## 24. Teto de despacho de chat e broadcast no CPSock (2026-12-18)

- **Problema:** `CentralDeConversa::publicar` e `CentralDeControle::transmitir` percorriam os
  destinos em sequência com a escrita usando o prazo ocioso do perfil (`120 s`); cada destino que não
  lia podia prender a thread do remetente ou do consumidor de controle por até 120 s, multiplicado
  pelo número de destinos.
- **Decisão:** limitar a espera total do despacho a `1 s`, dividido igualmente entre os destinos
  (`cpsock/despacho.rs`). A parte de cada destino é aplicada por
  `EscritorTokio::escrever_com_limite`, que usa o menor prazo entre o ocioso do perfil e o limite e,
  no estouro, desliga o socket do destino. O adaptador `DestinoDeChat::entregar_com_limite` mantém a
  porta existente compatível; o chat e o broadcast usam o mesmo teto. A alternativa de paralelizar
  destinos foi descartada por exigir tarefas/threads por mensagem e misturar runtimes; o teto mantém
  a escrita serializada e limita a ocupação da thread.
- **Provas:** `adaptador/entrada/cpsock/testes_despacho.rs` usa sockets TCP reais com o perfil padrão:
  dois destinos não leem e têm o buffer cheio, o destino saudável recebe o marcador e o despacho de
  chat e de broadcast termina dentro do teto de 1 s (sem `sleep` como sincronização); testes unitários
  de soma das partes em `despacho.rs`. `cargo test -p wyd-server --all-targets` e
  `cargo test -p wyd-net --all-targets` verdes; `cargo fmt --all --check`, `cargo clippy` e
  `make doc-build` verdes; sem alteração de CI e sem commit/push.

## 25. Prontidão de banco e tick no `/ready` (2026-12-18)

- **Problema:** `LSRV-03`/`RF-SRV-003`/`RNF-SRV-002` exigem `ready` 200 só com socket + banco + tick;
  o `/ready` ainda checava apenas os listeners habilitados, e o `reorganizacao-em-camadas.md` adiava
  banco/tick para a `C5`.
- **Decisão:** nova porta `porta::prontidao::SondaDeProntidao` (`banco_alcancavel`, `tick_rodando`),
  implementada em produção por `bootstrap::prontidao::DependenciasDoProcesso`, que compõe
  `SessaoPostgres::banco_alcancavel` (consulta `SELECT 1` com teto de 1 s, sem logar DSN nem erro) e
  `MotorDoCanal::ticks() > 0`; `Prontidao::com_sonda` consulta a sonda depois dos marcos dos listeners e
  `Prontidao::nova` permanece para testes e para `servir_sondas`. Sem `WYD_DB_URL_GAME` (modo em
  memória) não há banco a verificar e a condição de banco é considerada alcançável, preservando o modo
  de desenvolvimento e os e2e sem DSN; com DSN, banco inalcançável responde 503. O pool preguiçoso
  continua sem abrir TCP no boot; a checagem ocorre a cada `/ready` e o `HEALTHCHECK --ready` do
  container reprova o banco caído. Fechado no plano de camadas: a frase que adiava banco/tick para a
  `C5` foi substituída pelo critério efetivo; `LSRV-03` não muda.
- **Provas:** unitários: `saude::testes::ready_exige_banco_e_tick_verdadeiros_na_sonda` (sonda falsa),
  `bootstrap::prontidao::testes::sem_banco_configurado_o_modo_memoria_nao_reprova_prontidao` e
  `postgres::sessao::testes::banco_alcancavel_falha_rapidamente_sem_servidor`; integração em socket real
  sem `sleep` como sincronização: e2e
  `tests/e2e/processo.rs::ready_reprova_503_com_banco_configurado_inacessivel_sem_sleep` sobe o binário
  com DSN em porta fechada, sincroniza por `event=start` + conexão e exige `/ready` 503 com corpo
  `{"pronto":false}`; `tests/sistema/sessao_processo_pg.rs` ganhou `GET /ready` no processo real (200
  em banco real e 503 no cenário de banco indisponível). Contagens naquele marco (2026-12-18): 304 testes
  verdes sem `pg` (248 lib, 0 main, 21 contrato, 5 `controle_tls`, 11 e2e, 19 integração) e 318 com
  `--features pg` (+14 sistema); 140 `.rs` em `src/` (19590 linhas; maior
  `adaptador/entrada/cpsock/testes_rede.rs`, 300), 25 arquivos em `tests/`. `cargo fmt --all --check`,
  `cargo clippy -p wyd-server --all-targets [--features pg] -- -D warnings`, `cargo test -p wyd-server
  --all-targets [--features pg]`, `make doc-build` e `git diff --check` verdes; sem alteração de CI,
  sem scripts em `wyd-ops`, sem gate e sem commit/push.
- **Limite:** no modo sem DSN a condição de banco é verdadeira por definição (não há banco);
  `tick_rodando` usa o marco de boot do motor (`ticks() > 0`; o harness não tem thread periódica de
  tick, o tick avança sob demanda na composição), portanto não substitui um monitor de progresso
  contínuo. O banco real de ponta a ponta com `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN` não foi executado
  nesta passada sem PostgreSQL descartável; os testes de processo com DSN retornam sem DSN e o cenário
  503 foi exercitado sem servidor.

## 26. Portas efêmeras determinísticas nos e2e (2026-12-18)

- **Problema:** `cargo llvm-cov` em `wyd-server` falhou uma vez com `/ready` 503 no canal 2 em
  `login_dois_canais`; a repetição isolada passou. Os helpers `porta()`/`porta_fechada()` faziam
  `TcpListener::bind("127.0.0.1:0")`, liam a porta e fechavam o listener antes de o processo filho
  vincular. Nessa janela aberta, outro teste/processo podia reutilizar a porta; em `login_dois_canais`,
  a falha de bind de `game`/`metrics` deixava `/ready` 503 sem impedir o login.
- **Correção:** o bootstrap passou a vincular os listeners com `:0` e a publicar os endereços
  efetivamente vinculados (`local_addr()`) em `event=start` (`bind=`, `metrics=`, `game=`, `login=`,
  `control=`); o listener de saúde é vinculado antes de `anunciar_inicio` e servido por
  `servir_sondas_em(listener, ...)`, preservando `servir_sondas_estado` para os chamadores existentes.
  Os e2e `login_dois_canais`, `processo` e `sessao_processo_pg` consomem esses endereços em vez de
  adivinhar portas; `login_do_binario` mantém a porta padrão `8281`, espera `event=start` e confere o `login=`
  publicado. Falha de `local_addr()` em listener que deveria anunciar endereço (`saude`,
  `controle`, `login`, `game`, `metrics`) agora é fatal (`event=fatal motivo=local_addr-...`) antes de
  `anunciar_inicio`, sem publicar o bind configurado como se fosse efetivo. Os testes que sobem
  processos (`login_do_binario`, `processo`, `login_dois_canais`, `sessao_processo_pg` e os do ECAP
  em `tests/integracao/ecap.rs`) mantêm `kill`+`wait` em guarda RAII (`Drop`), inclusive quando uma
  asserção falha. O teste de reinício na mesma porta usa o lock curto `ARRANQUE` (em
  `tests/suporte/login_comum.rs`) durante spawn→`event=start` e no intervalo kill→respawn;
  `composicao` e o teste de `/ready` com porta de jogo ocupada usam o mesmo lock no bind. Sem
  `--test-threads=1` e sem sleeps novos de sincronização; o comportamento de produção do listener e da
  sonda UDP não mudou.
- **Provas:** `cargo test -p wyd-server --test e2e` verde 5 vezes seguidas em paralelo (11 testes);
  `cargo llvm-cov -p wyd-server --all-targets --ignore-filename-regex 'bin|main\.rs|bootstrap'
  --summary-only --fail-under-lines 85` verde 3 vezes seguidas, com 92,10% de linhas (10285/11788) e
  91,47% de regiões; `cargo test -p wyd-server --features pg --test sistema --no-run` verde. Contagens
  naquele marco: 140 `.rs` em `src/` (19590 linhas; maior `adaptador/entrada/cpsock/testes_rede.rs`, 300),
  25 arquivos em `tests/`, 304 testes verdes sem `pg` e 318 com `--features pg`; `pre-commit run
  --all-files`, `make doc-build` e `git diff --check` verdes; sem alteração de CI, sem scripts em
  `wyd-ops`, sem gate e sem commit/push.
- **Achado adjacente:** durante a verificação de cobertura,
  `tests/integracao/ecap.rs::duas_sessoes_em_loopbacks_distintos_coexistem` falhou uma vez com
  `sessao=b motivo=stop` porque o teste enviava `Mark`/`Stop` sem esperar o laço principal gravar os
  bytes; o teste passou a consultar `Status` até `bytes_c2s`/`bytes_s2c` > 0 antes do `Mark`, sem
  `sleep` (também em `captura_bidirecional_grava_arquivo_completo` e
  `status_relata_contagens_que_batem_com_o_arquivo`). `cargo test -p wyd-server --test integracao`
  verde 10 vezes seguidas.
- **Limite:** o lock `ARRANQUE` serializa apenas o arranque dos e2e do mesmo binário de teste; os
  testes de sistema usam `:0` e endereços publicados, sem reutilizar portas entre processos. A
  cobertura de 92,10% é a medição do comando acima no estado atual.

## 27. Timeouts e limites de entrada nos listeners HTTP do processo (2026-12-18)

- **Problema:** no HTTP das sondas (`adaptador/entrada/http/mod.rs`), a linha e os cabeçalhos eram
  lidos sem teto e `Content-Length` era usado direto em `vec![0u8; tamanho]`, sem timeout de
  leitura/escrita; um pedido não confiável na porta 80/7101 podia prender a thread do atendimento
  ou tentar alocar um corpo arbitrário (processo abortado em falha de alocação). O controle TLS já
  tinha handshake de 5 s, mas lia o pedido HTTP sem prazo depois do handshake; `/metrics` já tinha
  timeout de 10 s, mas lia a linha de requisição sem teto. O risco `controle sem timeout` do plano
  de camadas (`reorganizacao-em-camadas.md` §8) ainda não estava coberto no atendimento HTTP.
- **Decisão:** os listeners HTTP do processo usam `MAX_CABECALHO = 16 KiB` e `PRAZO_HTTP = 2 s`
  (leitura e escrita em `http/mod.rs`; prazo total de atendimento no controle TLS) e
  `MAX_CORPO_SONDAS = 8 KiB` nas sondas; cabeçalho ou corpo acima do teto recebe `413` com
  `{"erro":"cabecalho_grande"}`/`{"erro":"corpo_grande"}` sem ler o corpo nem alocar o tamanho
  declarado. A leitura usa `Read::take` nas sondas e `ler_linha_limitada` em `/metrics`, então uma
  linha sem `\n` também para no teto. O controle TLS mantém o `MAX_CORPO` (8 KiB) próprio; a sonda
  de prontidão é consultada só depois de o pedido ser lido, não antes. O prazo de handshake (5 s)
  e o timeout de 10 s de `/metrics` não mudam.
- **Provas:** `tests/integracao/controle_http.rs` ganhou
  `sondas_recusam_cabecalho_e_corpo_a_cima_do_teto_sem_alocar` (`Content-Length` absurdo e cabeçalho
  acima de 16 KiB respondem 413 e o servidor continua atendendo `/health` 200) e
  `conexao_ociosa_e_encerrada_pelo_timeout_sem_prender_thread` (conexão ociosa fecha no timeout e
  não impede `/health`); `metricas::testes::leitura_de_linha_respeita_o_teto_de_cabecalho` prova o
  corte da linha em 16 KiB; `tests/controle_tls.rs::cliente_lento_e_encerrado_pelo_timeout_de_atendimento`
  prova em TLS real que o pedido incompleto é encerrado após o prazo sem enfileirar comando.
  Contagens atuais (2026-12-18, após §28): 314 testes verdes sem `pg` (246 lib, 0 main, 21 contrato,
  6 `controle_tls`, 11 e2e, 30 integração) e 328 com `--features pg` (+14 sistema); 140 `.rs` em
  `src/` (19666 linhas; maior `bootstrap/servicos.rs` e `adaptador/entrada/cpsock/testes_rede.rs`,
  300), 168 funções públicas, 25 arquivos em `tests/`; `cargo fmt --all -- --check`, `cargo clippy -p
  wyd-server --all-targets -- -D warnings`, `cargo test -p wyd-server --all-targets`, `make doc-build`
  e `git diff --check` verdes; sem alteração de CI, sem scripts em `wyd-ops`, sem gate e sem
  commit/push.
- **Limite:** cada conexão HTTP ainda é atendida em thread própria sem teto de admissão; o timeout
  de 2 s limita a ocupação por conexão, mas não limita a taxa de aceite (o CPSock tem o perfil
  medido).   Os testes PostgreSQL reais não foram executados nesta passada sem `postgres` descartável.

## 28. Revisão de ECAP, peer A1 e controle local (2026-12-18)

- **Problema:** no peer (`adaptador/captura/peer/mod.rs`), o primeiro frame usava o timeout de leitura
  por `read` (`ler_ate`), então um cliente em conta-gotas estendia o handshake além de `ocioso` e o
  timeout de cliente ocioso virava `Erro::Io(WouldBlock/TimedOut)`; a escrita não armava timeout. No
  ECAP (`adaptador/captura/ecap/sessao.rs`), `laco_de_retransmissao` só marcava `client_eof`/`peer_eof`
  e continuava até a ociosidade (20 s) ou o máximo (120 s), sem a drenagem de 5 s da spec §2; um erro
  do laço propagava por `?` antes do `shutdown`, deixando as duas bombas presas nos sockets; e o
  bombeamento não meia-fechava o destino em erro de leitura. No controle local (`bin/ecap/{sessao,consola}.rs`),
  o atendimento era serial (uma conexão ociosa prendia `status`/`stop` por até 5 s, fazendo o CLI
  expirar em 2 s) e `read_line` não tinha teto (linha sem `\n` alocava até o timeout).
- **Decisão:** o peer usa um prazo total único (`ocioso`) para header+corpo do primeiro frame
  (`restante_ate` + `set_read_timeout` com o restante), em que timeout encerra com `Ok(false)` sem
  `E_IO`, e arma `set_write_timeout`; o ECAP drena por até 5 s após `client_eof`, encerra em
  `peer_eof` (inclusive se vier depois de `client_eof`), usa `error` no canal desconectado,
  meia-fecha o destino ao fim do bombeamento, desliga os dois sockets e faz `join` das bombas no
  sucesso e no erro do laço; `relatorio::fechar` evita marca repetida. O `--control` lê no máximo 4 KiB
  por linha (`Read::take`), arma timeout de escrita e atende cada conexão em thread própria, com
  `join` dos atendimentos antes de o processo sair para preservar o ack de `stop`/`abort`.
- **Provas:** 6 testes novos demonstrados falhando antes: `tests/integracao/peer_a1.rs::{
  cliente_ocioso_encerra_o_peer_sem_erro, primeiro_frame_em_conta_gotas_respeita_o_prazo_total}`;
  `tests/integracao/ecap.rs::{peer_eof_encerra_sessao_com_incompleta,
  cliente_eof_limita_drenagem_e_encerra_sessao, controle_ocioso_nao_prende_outro_comando,
  linha_de_controle_sem_tamanho_nao_prende_o_canal}`. Os 3 testes unitários antigos do peer foram
  movidos para `tests/integracao/peer_a1.rs` para manter `peer/mod.rs` em 285 linhas. Contagens no
  estado atual: 314 testes verdes sem `pg` (246 lib, 0 main, 21 contrato, 6 `controle_tls`, 11 e2e,
  30 integração) e 328 com `--features pg` (+14 sistema); 140 `.rs` em `src/` (19666 linhas; maiores
  `bootstrap/servicos.rs` e `adaptador/entrada/cpsock/testes_rede.rs`, 300), 168 funções públicas, 25
  arquivos em `tests/`. `cargo fmt -p wyd-server -- --check`, `cargo clippy -p wyd-server --all-targets
  -- -D warnings`, `cargo test -p wyd-server --all-targets [--features pg]` e `git diff --check`
  verdes; sem alteração de CI, sem scripts em `wyd-ops`, sem gate e sem commit/push.
- **Limite:** o `--control` continua loopback e sem teto de admissão de threads (cada atendimento é
  limitado por 5 s de leitura/escrita); o ECAP continua com uma sessão por processo; a captura real A1
  e a segunda leitura seguem pendentes. Os testes PostgreSQL reais não foram executados sem banco
  descartável (os 14 de sistema retornam sem DSN; os demais alvos rodaram com e sem `--features pg`).

## 29. PIN no CPSock (`0x0FDE`) e mudança de escopo aprovada (2026-12-20)

- **Decisão:** o dono do produto aprovou no pedido de 2026-12-20 a mudança de escopo que adapta o
  plano de [`senha-numerica.md`](../senha-numerica.md) §6 ao CPSock atual: PIN no terceiro campo de
  `contas.dev` (`login:senha_hash:pin_hash`, Argon2id), tentativas/bloqueio e troca em memória, sem
  migrar o login para o PostgreSQL nem alterar o portal nesta fatia.
- **Implementação:** `adaptador/entrada/cpsock/pin.rs` exige `_MSG_AccountSecure` depois do
  `CNFAccountLogin` quando a conta tem PIN; aceite responde `AccountSecure` header-only (12 B, ID 1)
  e recusa responde `AccountSecureFail` (13 B, motivo 1 B) e fecha a conexão. `CharacterLogin`,
  `CreateCharacter` e `DeleteCharacter` antes do PIN são recusados; conta sem PIN segue para a
  seleção e o primeiro `0x0FDE` cadastra em memória. `dominio/pin.rs` valida 4 a 6 dígitos e o
  duplicado do Alterar (`864286` → `8642`); `aplicacao/validar_pin.rs` faz a troca `change_numeric`
  1→2; `adaptador/saida/arquivo/contas/pin.rs` usa Argon2id, 5 falhas → 600 s e zera no PIN certo;
  `bootstrap/contas.rs` e `wyd-client/tools/src/contas.rs` geram/verificam o terceiro campo.
- **Provas:** testes de fio/unidade em `cpsock/testes_pin.rs`, `contas/testes.rs`,
  `aplicacao/validar_pin.rs`, `dominio/pin.rs` e `bootstrap/contas/testes.rs`; suite real do cliente
  7662 com PIN-04/05/06/07/07B em `wyd-client/automacoes/client/login/README.md` (evidências
  `testes-login-20261220-125213` e `testes-login-20261220-130450`).
- **Fora do escopo aprovado:** persistir PIN/bloqueio no PostgreSQL, `admin_audit`, mover
  `claim_session` para depois do PIN, portal e reset/autoatendimento; o cliente 7662 ainda não
  confirmou o envio da nova senha na tela `Insira Nova Senha(2)`. A persistência do PIN e a
  auditoria em `ops.audit_log` (nome histórico `admin_audit`) foram fechadas em §37.

## 30. Criação e exclusão de personagem no CPSock (2026-12-20)

- **Problema:** o cliente 7662 envia `_MSG_CreateCharacter` (`0x020F`, 36 B) e
  `_MSG_DeleteCharacter` (`0x0211`, 44 B), mas o CPSock atual só tolera os dois frames na seleção;
  nada é validado, persistido ou respondido. Os casos CRI-04/CRI-05 da suíte real ficam
  `BLOQUEADO`.
- **Decisão do dono (pedido de 2026-12-20):** implementar os dois handlers no CPSock com
  persistência no PostgreSQL, sem commit/push. A criação grava `game.character` na transação, com
  satélites 1:1 (`character_status`, `character_scores`, `character_special`,
  `character_short_skill`) e o item de rosto `Equip[0]` em `game.character_item`, para a tela de
  seleção desenhar a classe; a exclusão usa soft-delete (`deleted_at = now()`) e libera sessão viva
  com `character_deleted`, conforme `A14`/`0006`/`0007`. O inventário inicial completo e o
  `BaseMob` integral ficam fora desta fatia (lacuna de produto já registrada em
  `criacao-e-selecao-de-personagem.md`).
- **Protocolo:** `CNFNewCharacter` (`0x0110`) e `CNFDeleteCharacter` (`0x0112`) têm corpo de 844 B:
  4 B de padding após o header (alinhamento de `long long Exp[4]` em `STRUCT_SELCHAR`) mais
  `STRUCT_SELCHAR` de 840 B; header `ID = 30001` (`ESCENE_FIELD + 1`). Falhas usam
  `NewCharacterFail` (`0x011A`) e `DeleteCharacterFail` (`0x011B`) header-only (12 B).
- **Regras:** slot 0–3; nome em CP1252, sem espaços nas pontas, 1–15 bytes alfanuméricos ou `_`/`-`
  (conjunto legado exato é `H`; política conservadora documentada); classe 0–3 (TK, Foema,
  BeastMaster, Huntress); slot/nome únicos entre vivos; exclusão exige o nome do slot e a senha da
  conta conferida na mesma fonte do login (`contas.dev`), sem logar segredo; `CreateCharacter`/
  `DeleteCharacter` continuam recusados antes do PIN e quando a sessão já entrou em cena.
- **Plano de implementação:** tipos de resposta no `wyd-protocol` -> regra pura em
  `dominio/personagem.rs` -> métodos de porta/aplicação em `SessaoPostgres`/`SessoesDoCanal` ->
  SQL transacional no `wyd-db` (`AdaptadorCore`/`personagem`) -> handlers em
  `cpsock/personagem.rs` integrados à seleção -> testes unitários, de fio e PostgreSQL -> validação
  com o cliente real nos casos CRI-04/CRI-05 e atualização da suíte `testes-login.ps1`.

- **Implementação (2026-12-20):** tipos de resposta `CNFNewCharacter`, `CNFDeleteCharacter`,
  `NewCharacterFail` e `DeleteCharacterFail` em `crates/wyd-protocol/src/payload/criacao.rs`
  (856 B com padding de 4 B + `SelChar`; falhas header-only 12 B); regra pura em
  `crates/wyd-server/src/dominio/personagem.rs` (slot 0–3, classe 0–3, nome CP1252 1–15 bytes
  alfanumérico/`_`/`-`, face por classe 1/11/21/31, ficha de nível 1 do `wyd-core`, leitura CP1252
  em `dominio/encodacao.rs`); porta `RepositorioSessao::criar_personagem`/`excluir_personagem`
  com defaults e caso de uso em `aplicacao/sessao_persistida/personagem.rs`; SQL transacional em
  `crates/wyd-db/src/adaptador/postgres/core_repository/personagem.rs` exposto pelo
  `AdaptadorCore` e ligado em `adaptador/saida/postgres/sessao.rs`; handlers em
  `cpsock/personagem.rs` (sucesso ID 30001 em `resposta_criacao.rs`, falhas ID 1) integrados a
  `cpsock/selecao.rs`. A criação grava `game.character` na versão corrente de
  `content.content_version`, os quatro satélites 1:1 e `character_item` slot 0 com a face; a
  exclusão confere a senha em `FonteContas` (`contas.dev`), marca `deleted_at = now()` e libera
  sessão viva com `released_reason = character_deleted` na mesma transação. `CreateCharacter` e
  `DeleteCharacter` continuam recusados antes do PIN e quando a sessão já está em cena.
- **Provas:** `cargo test -p wyd-protocol` (70 lib, 34 contrato, 6 integração e 3 propriedade) e
  `cargo clippy -p wyd-server -p wyd-db -p wyd-protocol --all-targets -- -D warnings` sem falhas;
  `cargo test -p wyd-server` com 275 lib + 21 contrato + 6 TLS + 11 e2e + 30 integração;
  `cargo test -p wyd-db --lib` 121; teste PostgreSQL real
  `crates/wyd-db/tests/sistema/personagem_criacao.rs` passou (satélites, rosto, colisão de
  slot/nome, soft-delete e sessão viva com `character_deleted`). No cliente 7662 real,
  `-Conjunto criacao` terminou em 2026-12-20 14:03:43 com
  `total=6 PASS=6 FALHA=0 LIMITE=0 BLOQUEADO=0 NAO_EXECUTADO=0`, evidência
  `testes-login-20261220-140343`: CRI-04 PASS (log `result=personagem_criado`,
  `AutoTeste` vivo no banco, sem `tolerado camada=selecao size=36`) e CRI-05 PASS
  (painel `AutoTeste`/Huntress, diálogos de confirmação e `Insira Senha`, log
  `result=personagem_excluido`, 0 vivos e `deleted_at` preenchido, tela sem `AutoTeste`).
  A suíte real completa (`-Conjunto todos`, 2026-12-20 14:13:52, evidência
  `testes-login-20261220-141352`) terminou com
  `total=52 PASS=46 FALHA=0 LIMITE=4 BLOQUEADO=1 NAO_EXECUTADO=1`, `EXIT=0`, com
  CRI-04/CRI-05 PASS, `WYD.exe`/`serverlist.bin`/`sn.bin` restaurados e nenhum
  processo residual.
- **Pendências fora desta fatia:** inventário inicial completo, `BaseMob` integral e posição/mapa
  inicial (a posição nasce nula; o resumo usa 0); restauração de personagem continua não decidida;
  a `DeleteCharacter`/`CreateCharacter` continuam fora das operações de UoW do C4, usando métodos
  próprios do `AdaptadorCore` chamados por `SessaoPostgres`.

### Fatia pendente: BaseMob integral, inventário inicial e posição (2026-12-20)

- **Problema:** a criação da fatia anterior gravava só o rosto `Equip[0]`, os quatro satélites
  parciais e deixava `pos_x`/`pos_y`, `recall_x`/`recall_y` nulos; o `BaseMob` real da classe já
  está versionado no histórico (`4a53d027:crates/wyd-server/assets/basemob/{TK,FM,BM,HT}`,
  816 B cada, SHA-256 igual ao de `planejamento-0.1.0/wyd/classes.md` §1.2) mas não estava na
  árvore atual.
- **Plano registrado antes do código:** restaurar os quatro arquivos binários em
  `crates/wyd-server/assets/basemob/`; decodificar o `BaseMob` em domínio puro
  (`dominio/basemob.rs`) com os offsets do `Basedef.h` e preencher todos os campos que o schema
  suporta (`coin`, `magic`, `learned_skill_mask`, bônus, `critical`, `save_mana`, `regen`,
  `resist`, `special`, `short_skill`, scores base/current, `pos_x`/`pos_y`,
  `recall_x`/`recall_y`); copiar o inventário do template (`Equip[0..15]` para slots 0–15,
  `Carry[0..63]` para 16–79, `EF_AMOUNT` vira `qty`) e acrescentar o kill mark 547 em
  `Carry[63]`/slot 79; persistir as linhas na mesma transação; no fio, emitir `EF_AMOUNT` para
  pilhas, os três efeitos fixos do kill mark e os efeitos do rosto da classe; manter a ficha
  de nível 1 (`hp_base + hp_por_nivel`, `mp_base + mp_por_nivel`). O schema não tem coluna
  `map_id` em `game.character` (proposta de catálogo de mapas pendente); a posição e o ponto de
  retorno são persistidos no mapa inicial implícito do canal (`0`). Testes: unidade do
  `BaseMob` para as quatro classes, fio CPSock, PostgreSQL real com todas as linhas e campos;
  sem migration, sem commit/push.

- **Implementado e medido (2026-12-20):** os quatro binarios reais foram restaurados em
  `crates/wyd-server/assets/basemob/` (SHA-256 conferidos: TK `19d0d0eb…`, FM `13284d10…`,
  BM `d0e8d128…`, HT `4e7411dc…`), `dominio/basemob.rs` decodifica os 816 B sem dependencias
  de borda e `sessao/personagem.rs` mapeia todos os campos para `PersonagemNovo`; o SQL de
  criacao grava `game.character` (coin 5.000.000, `learned_skill_mask`/`magic`/bonus zero,
  `critical`/`save_mana` 255, `recall`/`pos` 2096), `character_status` (HP/MP de nivel 1:
  Huntress 77/61; resistencias -11; regen 0), `character_scores` (Ac 4, Damage 5, AttackRun 82,
  Direction 204, ChaosRate 75), `character_special`, `character_short_skill` (255 nas quatro
  vagas) e os 12 itens (slots 0–6, 16–19 com 401/406 qty 120, e kill mark 547 no slot 79) na
  mesma transacao. No fio, `resposta_selecao.rs` emite `EF_AMOUNT`, os tres efeitos fixos do
  kill mark, os efeitos do rosto da classe (incluindo `[[43,0],[99,1],[98,21]]` do BeastMaster),
  completa `ShortSkill[16]` com `0xFF` e deriva `Merchant` por classe (0 em TK/HT, 16 em FM/BM).
  Testes verdes: `cargo test -p wyd-server --lib` 279, `--test contrato` 21,
  `cargo test -p wyd-server --all-targets` 279 lib + 21 contrato + 6 TLS + 11 e2e + 30 integracao
  (347), `cargo test -p wyd-db --lib` 121, PostgreSQL real `personagem_criacao` 1 passed (sem
  skip), `cargo clippy -p wyd-server -p wyd-db -p wyd-core --all-targets -- -D warnings` e
  `--features pg` no servidor, `cargo fmt -p wyd-server -p wyd-db -p wyd-core -- --check` e
  `git diff --check`. No cliente 7662 real, `-Conjunto criacao` (2026-12-20 14:55:49, evidencia
  `testes-login-20261220-145549`) terminou `total=6 PASS=6 FALHA=0 LIMITE=0 BLOQUEADO=0
  NAO_EXECUTADO=0`, `EXIT=0`, com CRI-04/CRI-05 PASS e arquivos/processos restaurados.
- **Limite declarado:** o mapa inicial continua implicito no canal (`0`): `game.character` nao
  tem `map_id` e o catalogo de mapas segue pendente; o teste real PostgreSQL executado foi o de
  `personagem_criacao` (os demais testes de sistema nao rodaram sem DSN proprio) e nao houve
  commit/push.

## 31. Encerramento antes do PIN nao pode virar `login result=aceito` (2026-12-20)

- **Problema:** no caso real PIN-08 o cliente fecha a conexao durante a tela de PIN, sem enviar
  `_MSG_AccountSecure` (`0x0FDE`); `pin::aguardar` transforma o EOF em `Avanco::Encerrado`, o
  `atender_com_rede` engole esse encerramento como `Ok(())` e devolve `Desfecho::Aceita`, e o
  listener registra `level=info event=login result=aceito account=...` mesmo sem o PIN ter sido
  validado.
- **Decisao:** o EOF em `pin::aguardar` deixa de ser sucesso e propaga o `Erro::Io` original;
  `atender_com_rede` libera a sessao e devolve o erro, e o listener usa o caminho ja existente
  `level=warn event=login result=encerrada motivo=io: ...`. `Desfecho::Aceita` continua reservado
  para conexoes que concluem a etapa de PIN e chegam a selecao (ou que fecham depois dela).
- **Plano registrado antes do codigo:** remover `Avanco::Encerrado` de `cpsock/pin.rs` e o braco
  correspondente em `cpsock/servidor.rs`; adicionar teste de fio que abre login com conta que
  exige PIN, recebe `CNFAccountLogin`, fecha o socket sem `0x0FDE` e prova que `atender` devolve
  `Err(Erro::Io(_))` (nunca `Desfecho::Aceita`); atualizar a frase do README de login sobre o
  momento do `result=aceito`; rodar `cargo fmt --check`, `clippy -D warnings` e os testes do
  `wyd-server`; sem commit/push.
- **Implementacao e provas (2026-12-20):** `cpsock/pin.rs` removeu `Avanco::Encerrado` e agora
  propaga o `Erro::Io` do EOF; `cpsock/servidor.rs` removeu o braco que convertia o encerramento em
  `Ok(())`, libera a sessao e devolve o erro, e o listener registra
  `result=encerrada motivo=io: ...`. Novo teste em
  `crates/wyd-server/src/adaptador/entrada/cpsock/testes_pin_encerramento.rs`
  (`fechar_no_pin_sem_account_secure_nao_e_aceite`) abre login com conta que exige PIN, le
  `CNFAccountLogin`, fecha o socket sem `0x0FDE` e prova `Err(Erro::Io(_))` (nunca
  `Desfecho::Aceita`). `testes_sessao.rs` passa a enviar um `CharacterLogin` antes de fechar para
  continuar exercitando o erro de persistencia do release. `cargo test -p wyd-server --all-targets`
  passou 348 testes (280 lib, 21 contrato, 6 TLS, 11 e2e, 30 integracao), incluindo o contrato de
  300 linhas; `cargo clippy -p wyd-server --all-targets -- -D warnings`, `cargo fmt -p wyd-server
  -- --check` e `git diff --check` limpos. O README de login foi atualizado e `fluxo-login.ps1`
  passou a exigir `result=aceito` apenas na etapa `personagens` (apos o PIN validado); o cliente
  real 7662 nao foi reexecutado nesta correcao. Sem commit/push.

## 32. Revisao de CreateCharacter/DeleteCharacter (2026-12-20)

- **Achados:** `SessoesDoCanal::criar_personagem`/`excluir_personagem` faziam a escrita
  transacional e depois `listar_personagens` fora dela; se a releitura falhasse, o handler
  respondia `NewCharacterFail`/`DeleteCharacterFail` apesar de a escrita ja estar commitada.
  `resposta_criacao.rs` duplicava `ID_RESPOSTA_SIMPLES`/ID 30001 e montava as falhas header-only por
  bytes crus em vez dos payloads tipados `NewCharacterFail`/`DeleteCharacterFail`. O roundtrip de
  integracao do `wyd-protocol` nao cobria `CNFNewCharacter`/`CNFDeleteCharacter` (as falhas
  header-only ficam no unitario e no contrato, pois o helper de fio exige corpo > 0) e o teste
  PostgreSQL nao provava rollback depois do `INSERT` de `game.character`.
- **Plano registrado antes do codigo:** devolver a lista viva na mesma transacao de
  `criar_personagem`/`excluir_personagem` no `AdaptadorCore` (a leitura usa a mesma conexao antes
  do `COMMIT`; falha na leitura desfaz a escrita) e propaga-la pela porta/aplicacao; usar os
  payloads tipados e constantes compartilhadas em `resposta_criacao.rs`; incluir os dois CNFs no
  roundtrip de integracao e um caso de falha pos-`INSERT` (`character_item` duplicado) provando
  rollback. Sem mudanca de protocolo/schema; sem commit/push.
- **Implementacao e provas (2026-12-20):** `personagens_por_conta` passou a receber
  `&mut PgConnection`; `AdaptadorCore::criar_personagem`/`excluir_personagem` leem a lista viva na
  mesma transacao antes do `COMMIT` e devolvem `Vec<PersonagemResumo>` (a exclusao devolve
  `StoreError::NotFound` quando nao ha vivo); `RepositorioSessao`, `SessaoPostgres` e
  `SessoesDoCanal` propagam a lista, removendo a releitura separada. `resposta_criacao.rs` usa
  `CNFNewCharacter`/`CNFDeleteCharacter`/`NewCharacterFail`/`DeleteCharacterFail` tipados e as
  constantes `ID_SELCHAR_ALT`/`ID_RESPOSTA_SIMPLES` de `resposta.rs`. O roundtrip de integracao
  cobre os dois CNFs e o teste PostgreSQL cobre item duplicado com rollback (sem personagem nem
  satelites parciais). Passaram: `cargo test -p wyd-protocol --test integracao` (6),
  `cargo test -p wyd-server --lib personagem` (12), `--test contrato` (21), `cargo test -p wyd-db
  --lib` (121), `--test guarda` (2), `cargo test -p wyd-db --test sistema personagem_criacao` (1),
  alem de `cargo clippy -p wyd-server -p wyd-db -p wyd-protocol --all-targets -- -D warnings`,
  `cargo fmt ... -- --check` e `git diff --check` limpos. A `lower()` do PostgreSQL local usa
  `en_US.utf8` (`CAÇADORA` -> `caçadora`), sem divergencia para acentos. Sem commit/push.

## 33. Teste de captura de log do PIN no CPSock (2026-12-20)

- **Pedido e regra:** `senha-numerica.md` §4.3/§4.7 exige que o PIN nunca entre em log, resposta
  de erro ou rotulo, com teste que falhe se aparecer. O teste unitario de `testes_pin.rs` cobre
  resposta e rotulos, mas nao captura as linhas reais do CPSock.
- **Plano registrado antes do codigo:** adicionar teste e2e em
  `crates/wyd-server/tests/e2e/pin_sem_log.rs` que sobe o binario real com `contas.dev` contendo
  PIN, captura o stdout do processo, executa PIN errado (`AccountSecureFail`, motivo 2) e PIN
  correto (`AccountSecure` header-only), exige as linhas `event=pin result=refused` e
  `event=pin result=ok` e falha se os digitos do PIN configurado ou tentado aparecerem em qualquer
  linha de log, nos bytes/respostas do PIN ou nos rotulos de erro. Sem mudar producao; sem
  commit/push.
- **Implementacao e prova (2026-12-20):** novo teste e2e
  `pin_sem_log::pin_nao_aparece_em_log_resposta_nem_rotulo` em
  `crates/wyd-server/tests/e2e/pin_sem_log.rs`, registrado em `tests/e2e.rs`. Ele sobe o binario
  com `contas.dev` contendo PIN, captura o stdout do processo, envia PIN errado e correto, exige
  as linhas `event=pin result=refused` e `event=pin result=ok` e falha se `PIN_CERTO`/`PIN_ERRADO`
  aparecerem em qualquer linha de log, nos bytes ou representacao das respostas do PIN ou nos
  rotulos de `ErroPin`, `ResultadoPin` e `Recusa`. Passou
  `cargo test -p wyd-server --test e2e pin_nao_aparece_em_log_resposta_nem_rotulo` (1), alem de
  `cargo clippy -p wyd-server --all-targets -- -D warnings`, `cargo fmt -p wyd-server -- --check`
  e `git diff --check` limpos. Nenhuma mudanca em producao; sem commit/push.

## 34. Colisoes de personagem com erros tipados no wyd-db (2026-12-20)

- **Pedido:** `ux_character_nome` e `ux_character_vaga` deixavam de cair em
  `InvariantViolation::Other` no `map_codigo` do `wyd-db`; o handler nao distinguia nome repetido de
  vaga ocupada.
- **Plano registrado antes do codigo:** adicionar `CharacterNameTaken` e `CharacterSlotTaken` a
  `InvariantViolation` no `wyd-core`, mapear os dois indices unicos `23505` no
  `core_repository/erros.rs`, atualizar o teste unitario do mapa e o teste PostgreSQL de criacao
  para provocar cada colisao separadamente (vaga com outro nome e nome com outra vaga). Atualizar
  a spec de criacao/selecao; sem mudar schema/protocolo; sem commit/push.
- **Implementacao e provas (2026-12-20):** `InvariantViolation::{CharacterNameTaken,
  CharacterSlotTaken}` em `crates/wyd-core/src/porta/core_repository.rs`; `map_codigo` no
  `crates/wyd-db/src/adaptador/postgres/core_repository/erros.rs` mapeia `23505` de
  `ux_character_nome` para `CharacterNameTaken` e de `ux_character_vaga` para `CharacterSlotTaken`,
  mantendo `Other` para os demais `23505`. Novo teste unitario
  `colisoes_de_personagem_tem_erro_especifico`; o teste PostgreSQL
  `personagem_criacao::criar_grava_basemob_inventario_e_excluir_libera_sessao_viva` agora provoca
  vaga ocupada com outro nome (`CharacterSlotTaken`) e nome ocupado em outra vaga
  (`CharacterNameTaken`), alem do rollback de item duplicado. A spec de criacao/selecao registra o
  mapeamento. Passaram `cargo test -p wyd-db --lib` (122), `--test guarda` (2) e `--test sistema
  personagem_criacao` (1); `cargo clippy -p wyd-core -p wyd-db -p wyd-server --all-targets -- -D
  warnings`, `cargo fmt ... -- --check` e `git diff --check` limpos. Sem mudar schema/protocolo; sem
  commit/push.

## 35. Troca real de PIN do cliente 7662 (2026-12-20)

- **Pedido:** investigar por que, na tela `Insira Nova Senha(2)`, digitar uma nova senha e clicar
  `Confirmar` nao enviava frame e implementar/documentar o fluxo real de troca de PIN sem inventar
  comportamento.
- **Medido no cliente real (sessao `pin-novo6-164733`):** a troca usa o botao `Alterar` em todas as
  etapas: `Insira Senha(2)` + PIN atual + `Alterar` envia `AccountSecure` (`0x0FDE`, 32 B) com
  `change_numeric=0` e o PIN atual (4 bytes uteis + NUL); a tela seguinte `Insira Nova Senha(2)`
  mascara os digitos no titulo e, ao clicar `Alterar`, abre `Repita Nova Senha(2)` sem enviar frame;
  ao repetir a nova senha e clicar `Alterar`, envia `AccountSecure` com `change_numeric=1` e o PIN
  novo nos 6 bytes do `numeric_token`, tambem com NUL. O `Confirmar` na tela de nova senha nao
  avancou nem enviou frame nos testes. O fluxo completo produziu 196 B C->S (login 116 + ping 12 +
  dois `AccountSecure` de 32 B); a captura real nao mostrou duplicacao do PIN no `numeric_token`.
  A referencia oficial do WYD Global descreve a mesma sequencia (informar a atual, clicar Alterar;
  nova senha, clicar Alterar; repetir, clicar Alterar) e o handler `Basedef.h`/`CFileDB.cpp` da
  referencia da comunidade usa `ChangeNumeric=1` depois da verificacao na mesma sessao.
- **Problema no CPSock atual:** `pin::aguardar` tratava o primeiro `change_numeric=0` como aceite
  final e saia para `selecao`; o segundo frame real (`change_numeric=1` com a nova senha) caia no
  laco de selecao e era apenas tolerado como `tolerado camada=selecao size=32`, sem gravar o PIN
  novo. O caso de uso tambem tratava `change_numeric=1/2` como duas etapas nossas (1 arma com PIN
  atual, 2 grava), sem correspondencia com o cliente 7662 medido.
- **Plano registrado antes do codigo:** em `aplicacao/validar_pin.rs`, modelar o estado como
  `verificado` na conexao: `change_numeric=0` confere/cadastra o PIN e marca `verificado`;
  `change_numeric=1` so e aceito com `verificado=true` e chama `alterar_pin` com o token recebido;
  qualquer outro valor/sem verificacao continua recusado (`TrocaNaoArmada`). Em
  `cpsock/pin.rs`, apos aceite de `change_numeric=0` ou `1`, responder `AccountSecure` e continuar
  no laco de PIN: o proximo `AccountSecure` e tratado como troca se for o caso, e qualquer outro
  frame e devolvido a selecao; EOF apos verificado segue o caminho normal de aceite da conexao.
  Atualizar testes unitarios e de fio para a sequencia real (`change=0` PIN atual -> `change=1`
  PIN novo -> `CharacterLogin` na selecao; troca sem verificacao recusada; PIN antigo recusado e
  novo aceito), mantendo os testes de PIN/log existentes. Atualizar os donos
  (`senha-numerica.md`, README de login e `planejamento-0.1.0/wyd-server/lacunas.md`) e rodar
  `fmt`, `clippy`, testes do `wyd-server` e a captura real de verificacao; sem mudar protocolo,
  schema ou portal; sem commit/push.
- **Implementacao e provas (2026-12-20):** `crates/wyd-server/src/aplicacao/validar_pin.rs` trocou
  o estado `troca_armada` por `verificado`: `change_numeric=0` confere/cadastra e marca a conexao;
  `change_numeric=1` so chama `alterar_pin` com `verificado=true`; outros valores ou sem
  verificacao recebem `Recusado(TrocaNaoArmada)`. `crates/wyd-server/src/adaptador/entrada/cpsock/pin.rs`
  passou a responder `AccountSecure` e continuar no laco de PIN apos o aceite, processa o segundo
  `0x0FDE` (`change_numeric=1`, log `mode=alterado change=1`) e devolve o proximo frame nao-PIN ou o
  EOF apos verificado para a selecao. `dominio/pin.rs` documenta a medicao real sem duplicacao;
  `cpsock/testes_pin.rs` prova a sequencia real `change=0` PIN atual -> `change=1` PIN novo ->
  `CharacterLogin` na selecao, PIN antigo recusado e novo aceito, e recusa `change=1` sem
  verificacao; `aplicacao/validar_pin.rs` cobre o estado verificado. Passaram `cargo test -p
  wyd-server --lib pin` (25), `cargo test -p wyd-server --all-targets` (exit 0, incluindo o e2e
  `pin_sem_log` e o contrato de 300 linhas), `cargo clippy -p wyd-server --all-targets -- -D
  warnings`, `cargo fmt -p wyd-server -- --check` e `git diff --check`. No cliente 7662 real, as
  sessoes `pin-novo6-165821` e `pin-volta-165942` repetiram a troca completa com 196 B C->S,
  registraram `event=pin result=ok account=teste01 mode=conferido change=0` seguido de
  `mode=alterado change=1`, restauraram o PIN original pelo mesmo fluxo e a sessao seguinte de
  login normal com o PIN original abriu a selecao com `mode=conferido change=0`. Os donos
  `planejamento-0.1.0/wyd/senha-numerica.md`, `wyd-client/automacoes/client/login/README.md`,
  `wyd-client/automacoes/client/README.md` e o texto do PIN-06 foram atualizados. Sem mudar
  protocolo, schema ou portal; sem commit/push.
- **Revisao com olhos frescos (2026-12-20) — plano registrado antes do codigo:** achados: o
  comentario de modulo de `cpsock/pin.rs` contradiz o ramo de EOF apos `verificado` (que retorna
  `Avanco::Selecao`); `DesfechoPin::Aceito` repete `troca: i32` que a borda ja tem em
  `pacote.change_numeric`; `motivo_de`/`recusa_de` duplicam o mapeamento de `ErroPin`; faltam
  testes de fio para `change_numeric` fora de 0/1, PIN novo invalido apos verificacao (PIN atual
  preservado) e EOF apos aceite; `contas/testes.rs` nao cobre `alterar_pin` invalido nem conta
  ausente; `e2e/pin_sem_log` nao cobre o log da troca (`mode=alterado change=1`). Plano: corrigir
  o comentario, remover o campo redundante e unificar o mapeamento sem mudar o contrato do fio;
  adicionar esses casos em `testes_pin.rs`, `testes_pin_encerramento.rs` e `contas/testes.rs`;
  estender o e2e para trocar o PIN e checar log/respostas sem PIN; atualizar este registro e
  `senha-numerica.md`; rodar `fmt`, `clippy`, `cargo test -p wyd-server --all-targets`, `make
  doc-build` e `git diff --check`; sem commit/push.
- **Revisao com olhos frescos — resultado (2026-12-20):** corrigido o comentario de
  `cpsock/pin.rs` (EOF antes de verificar sobe `Erro::Io`; depois de verificado encerra como aceite);
  removido `troca` redundante de `DesfechoPin::Aceito` (a borda usa `pacote.change_numeric`) e
  unificado o mapeamento `ErroPin -> (CodigoRecusa, Recusa)`; sem mudar o contrato do fio. Testes
  adicionados/ajustados: `change_numeric` 2 e -1 recusados, PIN novo invalido apos verificacao
  recusa e preserva o PIN atual, EOF antes do PIN nao aceita e depois do aceite vira `Aceita`,
  `alterar_pin` invalido nao troca e conta ausente recusa, e o e2e do binario cobre a troca com
  log `mode=alterado change=1` e varredura dos tres PINs em log/resposta/rotulos. Provas:
  `cargo fmt -p wyd-server`, `cargo clippy -p wyd-server --all-targets -- -D warnings` limpo,
  `cargo test -p wyd-server --all-targets` passou (exit 0, 281 testes de unidade e todos os alvos de
  e2e/integracao/contrato, incluindo `pin_sem_log` e o teto de 300 linhas; `testes_pin.rs` com 299
  linhas), `make doc-build` sem problemas e `git diff --check` limpo. Sem commit/push.

## 36. Personagem legado sem posicao carrega `Field0000.trn` e bloqueia o mundo (2026-12-20)

- **Problema:** no cliente 7662 real, apos `em_cena slot=0` o `WYD.log` registra
  `Fail to Load TileMap : env\Field0000.trn` e o mundo nao abre; `MUNDO-01` fica `BLOQUEADO`.
  `teste01`/`Aprendiz` (slot 0) tem `pos_x=0,pos_y=0` e `recall_x/recall_y` nulos; a listagem
  (`personagem/lista.rs`) converte nulo em `0`, `PersonagemResumo::posicao_inicial()` devolve
  `(0,0)` e `CNFCharacterLogin.PosX/PosY` sai `0/0`. O cliente calcula `HomeTown >> 7`, ou seja,
  `Field0000.trn`; `D:\wyd-client\client\Env` nao tem `Field0000` e tem `Field1616.trn`
  (`2096 >> 7 = 16`). A criacao CPSock ja grava `pos`/`recall` 2096/2096 do `BaseMob` real das
  quatro classes (`classes.md` §1.2), mas os personagens seed/antigos ficaram sem posicao.
- **Decisao:** manter a precedencia posicao salva valida -> ponto de retorno valido -> posicao
  inicial do mapa implicito do canal (`2096/2096`, igual ao `BaseMob.SPX/SPY`); `posicao_inicial()`
  passa a devolver `2096/2096` quando ambos sao zero/nulos, e `CNFCharacterLogin`, `CreateMob` e a
  entrada no mundo usam o mesmo ponto. Nao criar mapa ficticio, coluna `map_id` nem alterar schema;
  os dados antigos seguem nulos e passam a resolver a coordenada inicial.
- **Plano registrado antes do codigo:** adicionar o fallback em
  `crates/wyd-core/src/modelo/personagem.rs` com teste de fio em
  `testes_resposta.rs` para personagem legado `0/0` (CNF e CreateMob em `2096/2096`, campo `16`);
  ajustar `MUNDO-01` em `wyd-client/automacoes/client/login/testes-login.ps1` para esperar a cena
  visual, exigir `em_cena`, ausencia de `Fail to Load TileMap` e evidencia PNG real com o mapa, sem
  status fixo; atualizar `wyd-client/automacoes/client/login/README.md` e
  `wyd-client/automacoes/client/README.md`; rodar `fmt`, `clippy`, testes focados do `wyd-server`,
  build/restart do servidor, suite real do PIN e `git diff --check`; sem commit/push.
- **Implementado e medido (2026-12-20):** `wyd-core::modelo::personagem` ganhou
  `POSICAO_INICIAL = 2096/2096` (`2096 >> 7 = 16`, `Field1616.trn`), `posicao_inicial()`
  passou a preferir posicao salva -> recall -> `POSICAO_INICIAL`, e `ponto_retorno()` usa recall
  valido ou a posicao inicial; `resposta_selecao.rs` usa os dois pontos em `SelChar.spx/spy`,
  `StructMob.spx/spy`, `CNFCharacterLogin.PosX/PosY` e `CreateMob.pos_x/pos_y`. O teste
  `testes_resposta.rs::personagem_legado_sem_posicao_usa_ponto_inicial_do_mapa` prova 2096/2096
  no legado 0/0, campo 16, precedencia de recall e de posicao salva, `SelChar` e `StructMob`; os
  fixtures de alcance de `testes_conversa/repo.rs` foram deslocados para coordenadas reais de
  `Field1616` (2050/2060/2080/2150, y 2096), preservando as distancias de 10/30/100. `MUNDO-01`
  agora espera 5 s, compara a cena do cliente antes/depois de Conectar, salva `mundo-cliente.png`,
  exige `em_cena slot=0`, ausencia de `Fail to Load TileMap` e cena visual (dif >= 0.25, brilho e
  cores minimos), sem status fixo. No cliente 7662 real, `-Conjunto pin` em 2026-12-20 17:43:24
  (evidencia `testes-login-20261220-174324`) terminou
  `total=19 PASS=19 FALHA=0 LIMITE=0 BLOQUEADO=0 NAO_EXECUTADO=0`, `EXIT=0`, com `MUNDO-01`
  `em_cena=True slot=0 tilemap_falha=False visual=True dif=0.78 mean=245.3 cores=74 escuro=0.028`;
  o PNG `conectar-em-cena.png` mostra o mapa, o personagem e o HUD, o `WYD.log` nao tem
  `Fail to Load TileMap`, o release gravou `pos_x=2096, pos_y=2096` para `Aprendiz` e arquivos e
  processos foram restaurados. A primeira tentativa (17:38:39) perdeu duas sessoes na abertura do
  cliente (`processo nao apareceu: WYD`) antes do mundo e foi descartada. Provas de codigo:
  `cargo fmt -p wyd-core -p wyd-server -- --check`, `cargo clippy -p wyd-core -p wyd-db -p
  wyd-server --all-targets -- -D warnings`, `cargo test -p wyd-core` (20 lib + 48 unidade) e
  `cargo test -p wyd-server --all-targets` (exit 0, incluindo `testes_conversa` e o teto de 300
  linhas), `make doc-build` sem problemas e `git diff --check` limpo; `login/README.md` e o README
  de automacoes atualizados. Sem mudar schema/protocolo; sem commit/push.

## 37. PIN persistido no PostgreSQL com bloqueio e auditoria (2026-12-20)

- **Problema:** a fatia do PIN no CPSock (`senha-numerica.md` §6) manteve o hash e as tentativas em
  memoria/arquivo (`contas.dev`); com `WYD_DB_URL_GAME` configurada, `game.account.pin_hash`,
  `pin_failure_count` e `pin_locked_until` nao eram usados pelo login e nao havia auditoria em
  `ops.audit_log` (a trilha chamada de `admin_audit` no plano antigo).
- **Pedido e regra:** implementar a persistencia do hash do PIN e o bloqueio por tentativas no
  PostgreSQL, com auditoria, fechando a pendencia de `senha-numerica.md`; sem commit/push. O login
  por arquivo continua como fallback quando nao ha DSN; `claim_session` antes do PIN, portal e
  reset/autoatendimento ficam fora.
- **Plano registrado antes do codigo:** SQL e transacao em `crates/wyd-db/src/adaptador/postgres/pin.rs`
  expostos por `AdaptadorCore` (`pin_configurado`, `conferir_pin`, `alterar_pin`), com
  `SELECT ... FOR UPDATE` na conta, Argon2id, 5 falhas -> 600 s, reset no PIN certo/expiracao e
  auditoria `account.pin.register`/`account.pin.change`/`account.pin.lockout` em `ops.audit_log`
  na mesma transacao (ator `account`, alvo `account:<id>`, detalhe sem PIN/hash); adaptador
  `ContasComPin` no `wyd-server` usando o banco quando ha DSN e o arquivo sem DSN; testes
  PostgreSQL reais de persistencia entre instancias, bloqueio, reset, troca, auditoria e conta
  ausente; atualizar `senha-numerica.md` §7 e este §37; rodar `fmt`, `clippy`, testes focados e
  `git diff --check`; sem commit/push.
- **Implementado e medido (2026-12-20):** `crates/wyd-db/src/adaptador/postgres/pin.rs` grava
  `game.account.pin_hash`/`pin_failure_count`/`pin_locked_until` em transacao com
  `SELECT ... FOR UPDATE`, usa Argon2id, bloqueia na 5a falha por 600 s, zera no PIN certo ou na
  expiracao e audita cadastro/troca/bloqueio em `ops.audit_log` na mesma transacao (ator `account`,
  alvo `account:<id>`, detalhe sem PIN nem hash; acoes `account.pin.register`,
  `account.pin.change`, `account.pin.lockout`). `AdaptadorCore` expoe `pin_configurado`,
  `conferir_pin` e `alterar_pin`; `ContasComPin` em
  `crates/wyd-server/src/adaptador/saida/postgres/contas.rs` usa o banco quando ha DSN e o
  adaptador em arquivo quando nao ha, com falha de leitura/conta ausente fechando a entrada. Nao
  houve migration nova (colunas e trilha ja existiam em `0005_game_account.sql` e
  `0002_ops_audit.sql`). Testes reais:
  `cargo test -p wyd-server --features pg --test sistema pin_pg` (1/1) e
  `... pin_processo_pg` (1/1, processo real com cadastro pelo fio, 5 falhas, bloqueio, auditoria e
  reinicio do processo ainda recusando o PIN correto); `cargo test -p wyd-server --all-targets`,
  `cargo test -p wyd-db --test guarda` (2/2, teto de 300 linhas), `cargo fmt -p wyd-db -p
  wyd-server -- --check` e `cargo clippy -p wyd-db -p wyd-server --all-targets -- -D warnings` (com
  e sem `--features pg`) verdes. A suite PostgreSQL completa `--test sistema` teve 10/16 verdes e 6
  falhas preexistentes fora do PIN: 4 assercoes antigas de `equip[0].effect` (o response agora
  preenche `[qty, refine]` como `[61, 3]`/`[43, 2]`) e 2 testes que esperam `result=aceito` ao fechar
  sem PIN, contrariando a decisao do §31. `senha-numerica.md` §6/§7 atualizados; sem commit/push.

## 38. Conferir PIN nao gera hash Argon2id quando a conta ja tem PIN (2026-12-20)

- **Problema:** `ContasComPin::conferir_pin`
  (`crates/wyd-server/src/adaptador/saida/postgres/contas.rs`) gera o hash Argon2id do PIN novo em
  toda tentativa, antes de consultar `game.account.pin_hash`; quando a conta ja tem PIN cadastrado,
  esse hash e descartado e a conferencia paga o custo extra do Argon2id.
- **Regra e pedido:** gerar o hash Argon2id so no cadastro da primeira entrada (quando `pin_hash` e
  nulo) ou deixar o banco fazer isso ao gravar; manter a conferencia atual do hash existente,
  falhas, bloqueio, reset e auditoria; sem commit/push.
- **Plano registrado antes do codigo:** transferir a geracao do hash para o ramo
  `pin_hash IS NULL` dentro da transacao de `crates/wyd-db/src/adaptador/postgres/pin.rs`
  (`Argon2::default()`), ajustando `AdaptadorCore::conferir_pin` e `pin_sql::conferir` para receber
  o PIN novo em vez do hash pronto; `ContasComPin::conferir_pin` apenas normaliza os candidatos e
  delega, sem gerar hash; manter `alterar_pin` como esta; ampliar `pin_pg` para confirmar que o hash
  cadastrado permanece o mesmo depois de tentativas erradas e corretas e que nao surge nova
  auditoria de cadastro; atualizar `senha-numerica.md` §7 e este §38; rodar os testes focados de PIN
  em PostgreSQL 17 descartavel, `fmt`, `clippy` e `git diff --check`; sem commit/push.
- **Implementado e medido (2026-12-20):** o hash Argon2id do PIN novo passou a ser gerado somente no
  ramo `pin_hash IS NULL` de `crates/wyd-db/src/adaptador/postgres/pin.rs`, dentro da transacao com
  `SELECT ... FOR UPDATE` na conta: o primeiro cadastro fica serializado, apenas uma transacao gera
  o hash e registra `account.pin.register`, e as concorrentes esperam a trava e conferem o hash
  gravado; falha de hash vira `Incorreto` sem escrita. `AdaptadorCore::conferir_pin` e
  `pin_sql::conferir` recebem so os candidatos normalizados (o ultimo e o PIN novo do primeiro
  cadastro; o parametro redundante `novo` e o erro sintetico `sqlx::Error::Protocol` foram
  removidos), e `ContasComPin::conferir_pin` apenas normaliza os candidatos e delega, sem chamar
  `hash_de_pin`; contas com PIN cadastrado mantem a conferencia do hash existente, falhas, bloqueio
  e reset, e `alterar_pin` continua gerando o hash no servidor uma vez por troca. O teste real
  `pin_pg` ganhou tres casos: o `pin_hash` permanece identico depois de tentativa errada e correta
  sem nova auditoria de cadastro; cadastro concorrente do mesmo login/PIN devolve um `Cadastrado` e
  um `Conferido`, com um unico hash e uma unica auditoria; e `pin_hash` com prefixo argon2id mas
  invalido e recusado sem sobrescrita. Resultados em PostgreSQL 17 descartavel: `cargo test -p
  wyd-server --features pg --test sistema pin_pg` (3/3) e `... pin_processo_pg` (1/1); `cargo test
  -p wyd-server --lib pin` (26/26), `cargo test -p wyd-db --test guarda` (2/2), `cargo fmt -p wyd-db
  -p wyd-server -- --check`, `cargo clippy -p wyd-db -p wyd-server --all-targets -- -D warnings` (com
  e sem `--features pg`) e `git diff --check` verdes. `senha-numerica.md` §7 atualizado; sem
  commit/push.

## 38. Personagens iniciais: PK/nome, nível no fio, kit do seed e lojas NPC (2026-12-21)

- **Problema:** personagens iniciais aparecem com nível 2, nome vermelho/PK ativo e itens
  faltando ou em slots errados (inclusive o kit final da `admin1`); os seeds usam velocidade
  `attack_run = 10`, `direction = 0` e `chaos_rate = 0` em vez do template.
- **Causas raiz (V):**
  - o cliente soma 1 no nível em `TMSelectCharScene.cpp:1009-1011` e `TMFieldScene.cpp:13422-13427`
    (`CurrentScore.Level + 1`); o servidor enviava o nível cru (1 virava 2) em `SelChar`,
    `CNFCharacterLogin` e `CreateMob`;
  - `MobName[16]` de jogador é nome até 12 B + `[12]=PKPoint` + `[13]=CurKill` + `[14..15]=TotKill`
    LE (`TMSrv/GetFunc.cpp:1073-1102` e `2172-2284`; cliente lê em `TMFieldScene.cpp:1469-1475` e
    `18124-18134`); o código preenchia os 16 B crus e deixava `[12]=0`, que o cliente interpreta
    como PK ativo/nome vermelho, apesar do kill mark 547 (efeito 75 = neutro) em `Carry[63]`/slot 79;
  - a validação de nome aceitava 15 B, mas o cliente rejeita `strlen > 12` e o pacote reserva 12 B
    para o nome;
  - `seeds/personagens.sql` deslocava o kit em um slot (sem rosto em 0, armaduras em 0..4, arma em
    5, capa/brinco em 7/10), não gravava mochila (`Carry[0..3]`) nem kill mark (7 itens nos mortais,
    9 nos GMs), usava `refine_pity` no slot 5, e o Aprendiz tinha stats/EXP/velocidade inventados.
  - **Lojas NPC (V):** `content.npc_shop_item` tem 6.704 linhas em 549 NPCs; 6.529 apontam para item
    do catálogo e 175 (53 NPCs) para 21 índices vazios do item-list (`5339` x134), preservados de
    propósito para manter a posição dos slots (`conteudo.sql:18243+`); 86 linhas de catálogo têm
    `base_price = 0` (itens de evento/quest, ex.: `Bolsa_da_Sorte` 4104 x574) e 3.663 têm
    `kind_slug` nulo; sem FK órfã e sem handler de loja no Rust (`acoes.rs` só bloqueia loja
    pessoal/PvP). Nada a remover nos dados atuais.
- **Decisão:** manter nível 1-based no banco e enviar `level - 1` nos três pacotes; empacotar nome
  de jogador em até 12 B CP1252 + `[12]=75`/`[13..15]=0` em `CNFCharacterLogin` e `CreateMob`
  (`SELCHAR` mantém nome cru); limitar `NOME_MAX_BYTES` a 12; corrigir o kit/status/velocidade do
  seed (Aprendiz espelha a criação CPSock; manter `ScoreBonus`/`SkillBonus` zero como no template
  e `coin` do plano) e reparar os 10 personagens seed vivos sem tocar nos personagens de teste.
  Movimento/cena continuam como em `LCORE-01`/`S5` (cena 0x0 limita o passo no core); não alterar
  a arquitetura de `Action` nesta correção.
- **Plano registrado antes do código:** testes de fio em `testes_resposta.rs`/`testes_selecao.rs`
  para PK `[12]=75`, nome 12 B e nível `level-1` (1→0, 250→249); teste de domínio para 12 B e as
  quatro classes; ajustar asserts de `testes_personagem.rs`, `sessao_processo_pg.rs` e
  `login_com_dsn.rs`; reescrever o kit e os scores do Aprendiz em `seeds/personagens.sql`;
  atualizar `classes.md`, `plano-seeds-dev.md`, `criacao-e-selecao-de-personagem.md` e este §38;
  rodar `cargo test -p wyd-server`, `cargo test -p wyd-db` (focados) e validar o SQL no PostgreSQL;
  sem commit/push e sem alterar CI.
- **Implementado e medido (2026-12-21):** `basemob::PK_NEUTRAL = 75` (reaproveitado pelo
  `KILL_MARK_EFFECTS[0][0]` e pelo `CP_NEUTRO`); `resposta_selecao.rs` ganhou
  `nome_em_mob_name_jogador` (12 B CP1252 + `[12]=75` + `[13..15]=0`, usado em `CNFCharacterLogin`
  e `CreateMob`; `SELCHAR` fica com nome cru NUL-preenchido em 16 B) e `nivel_para_wire`
  (`saturating_sub(1)`, aplicado em `score_para_wire`/`score_corrente`, cobrindo `SelChar`,
  `base_score`, `current_score`, `CreateMob`). `dominio/personagem.rs` passou `NOME_MAX_BYTES` para
  12 e aceita 12/rejeita 13; o teste das quatro classes ficou em `dominio/personagem_kit_testes.rs`
  para manter o módulo dentro do teto de 300 linhas. Testes novos/atualizados: PK `[12]=75`, nome
  de 12 B, nível `1→0` e `250→249` em `testes_resposta.rs`/`testes_selecao.rs`/`testes_personagem.rs`,
  e fixtures/e2e com rosto 31 no slot 0 e armadura 1553 no slot 1. Provas: `cargo fmt -p wyd-server`,
  `cargo test -p wyd-server` (285 lib + 21 contrato + 6 + 12 + 30 integração, exit 0) e
  `cargo test -p wyd-db --lib` (122, exit 0).
- **Seed e banco vivo:** `crates/wyd-db/seeds/personagens.sql` agora grava 130 linhas de item
  (12 por mortal, 14 por GM), Aprendiz com `exp=0`/HP 83/46/attrs 8-4-7-6/AC 4/Damage 5/`resist -11`/
  posição e recall 2096, `attack_run=82`/`direction=204`/`chaos_rate=75` nos 10, e `refine_pity` no
  slot 6. O arquivo foi executado no PostgreSQL de desenvolvimento dentro de `BEGIN … ROLLBACK`
  (`ON_ERROR_STOP=1`, exit 0; `portal.banner` atualizou 2 linhas e foi revertido). Os 10 personagens
  seed vivos foram reparados em transação: `UPDATE 10` scores, Aprendiz (`UPDATE 1` character,
  `UPDATE 1` status, `UPDATE 1` scores), `DELETE 81` itens antigos, `INSERT 130` itens novos,
  `INSERT 10` `refine_pity` no slot 6. Conferência pós-commit: 130 itens seed, 0 índice fora de
  `content.item_catalog`, 169 itens de personagens não-seed preservados (total 299), kits completos
  nas quatro classes (`TK 1/1103..1151/861`, `FM 11/1251..1301/816`, `BM 21/1403..1415/861`,
  `HT 31/1553..1565/816`), GMs 1225..1229 + arma de grau 8 + brinco 591/capa 572, mochila
  401/406(`qty=120`)/4130/4144 e kill mark 79:547 em todos; Aprendiz com 83/46, `exp=0`,
  `critical`/`save_mana` 255, `recall`/`pos` 2096, `attack_run` 82/`direction` 204/`chaos_rate` 75 e
  `refine_pity` slot 6; `character_chaos.cp` do Aprendiz também foi zerado no seed e no banco
  vivo (`UPDATE 1`; os GMs já eram 0). Documentos donos atualizados: `wyd/classes.md` (§1.1/§1.2: nome 12 B,
  `MobName[12]`/kill mark, nível 0-based no fio, bônus zero), `plano-seeds-dev.md` (linhas reais do
  kit/130 itens) e `criacao-e-selecao-de-personagem.md` (1-12 B e atualização de 2026-12-21).
  **Não verificado:** aparição visual no cliente real (nome/cor/itens/andar no mundo) — a cena 0x0
  e o `Action` seguem como `LCORE-01`/`S5`; sem commit/push e sem mudar CI.
