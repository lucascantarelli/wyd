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

> **Atualização 2026-12-21 (`V`):** as capturas reais foram executadas em 2026-12-20/21 (34 sessões com
> bruto: 16 A1 antigas incompletas, 1 A1 completa nova, 10 F-login incompletas, 2 diagnósticos, 5 F
> completas — F-login 13, F-personagem 14, F-cena 15, F-personagem 16, F-cena 17; 6 completas, 0 aceitas;
> A1 completa em `a1-7662-2026-12-21-01`, `verify` exit 0). A segunda leitura independente e o golden
> seguem pendentes; o estado corrente e a fila estão no final da página
> (`wyd-client/registro-do-cliente.md` §7.3).
>
> **§40 (2026-12-21, `V`/`P`):** registra a causa do `ChangeCity` (`0x0291`) em
> `result=tolerado camada=selecao` e a proposta mínima de `ReqTeleport`/`Action Effect=1` para
> capturar `mapa-trocado`; nenhum código foi escrito. Decisão do dono (2026-12-21): **sem ponte
> dev-only**; o catálogo de mapas e as rotas entram primeiro em conteúdo; `ReqTeleport` e o
> teleporte no servidor ficam para depois. Em **2026-12-22** o dono aprovou a fatia A com ponte
> dev-only (`teleporte-dev`, default desligada, rotas `(2116,2100) ↔ (1044,1724)`): `ReqTeleport`
> 16 B, teleporte imediato e `Action Effect=1` foram implementados; a captura real
> `teleporte-012615` (`F-cena`) confirmou o C2S `ReqTeleport` `0x0290` 16 B, o S2C `Action`
> `0x036c` 52 B com `HEADER.ID` do mob (297) e `ClientTick` do relógio do servidor, e a troca
> visual Noatun→Armia; a captura real `teleporte-085843` confirmou a rota direta Armia→Noatun
> (C2S `ChangeCity` `0x0291` 16 B e `ReqTeleport` `0x0290` 16 B; S2C `Action` `0x036c` 52 B com
> `id=301`, `tick=2644444395`, `pos=(2116,2100)`, `target=(1044,1724)`; banco em `(1044,1724)`,
> `version=57`). A primeira captura (`teleporte-011347`, `ID=30000`/tick ecoado) não mudou
> a cena e não vale como aceite. `content.map_definition` e `content.teleport_route` seguem vazios;
> `G-09`/`LCORE-14` e `C5` não fecharam.
>
> **§41 (2026-12-21, `V`/`P`):** compara `Action.speed` fixo no servidor com a velocidade derivada de
> `attack_run` para corrida por padrão. **Decidido e implementado em 2026-12-24: opção B** (`dominio/velocidade.rs`,
> `SessoesDoCanal::attack_run_da_sessao`, log de divergência, resposta com speed efetivo; `cargo test -p wyd-server --lib`
> 356/356). Restam a medição §41.4 no cliente real e a execução dos testes com `--features pg`.
> **§43 (2026-12-23, `V`):** decisão do dono aprovada (`D1=A, D2=A, D3=A, D4=A, D5=T1`) e
> implementada para spawn pela última cidade (`last_city`, cidades fixas, sem jitter, `Restart` e
> gatilho em passo/teleporte aceito; migration `0040`, `SCHEMA_VERSION=40`, ledger 40); capturas reais do `Restart` nas sessões `restart-d4-140110` e `restart-d4-152824` (pós-handler), com `Action Effect=1` e 20/20 testes de sistema em PG17 descartável em 2026-12-23.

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
| Bots | 2 | 1 | 1 |
| **Total** | **7** | **1** | **6** |

**Pendências posteriores (2026-12-23):** o spawn pela última cidade (`§43`, `wyd-db/lacunas.md` §11) foi aprovado e implementado com as capturas reais do `Restart` (`restart-d4-140110` e `restart-d4-152824`, pós-handler, resposta `Action Effect=1`); a proposta de corrida por `attack_run` (`§41`) foi decidida e implementada em 2026-12-24 (opção B: `dominio/velocidade.rs`, `SessoesDoCanal::attack_run_da_sessao`, log de divergência, resposta com speed efetivo; `cargo test -p wyd-server --lib` 356/356), restando a medição §41.4 no cliente real e a execução dos testes com `--features pg`; a captura A1/golden e a prova com dois clientes reais seguem pendentes de operador/ambiente. O estado de implementação e os 35 testes de visibilidade estão em `## 42`.

## 2. Lacunas

| ID | Pergunta | Por que importa | Dono | Estado |
|---|---|---|---|---|
| `LSRV-01` | Como o processo é composto (net + core + acesso a dados) e onde termina o `main`? | sem composição definida, cada crate vira um binário e a ordem de inicialização fica implícita | arquitetura | fechada (2026-11-23: um processo por canal; um binário; `net`, `core` e dados como bibliotecas; `main` só compõe) Refletida em `planejamento-0.1.0/wyd-server/docs/proposta-decisoes-server.md`. |
| `LSRV-02` | Quantos canais a `0.1.0` abre e como o jogador escolhe? | a lista de canais aparece no launcher e no login; sem número, o teste de dois canais não existe | produto + `wyd-ops` | fechada (2026-11-23: 2 canais no total; 1 na primeira fatia; escolha por lista no launcher/login) Refletida em `planejamento-0.1.0/wyd-server/docs/planos/esqueleto-de-ponta-a-ponta.md`. |
| `LSRV-03` | O que `ready` significa: socket aberto, banco alcançável ou tick rodando? | `wyd-ops` usa prontidão para liberar tráfego; prontidão errada derruba jogador em deploy | `wyd-ops` + arquitetura | fechada (2026-11-23: socket aceito + banco alcançável + tick rodando; senão 503) Refletida em `planejamento-0.1.0/wyd-server/docs/proposta-decisoes-server.md`. |
| `LSRV-04` | O que acontece no encerramento: drena conexão, salva e sai, ou mata o processo? | o save em lote é de `wyd-db` (`WYDDB-017`, `WYDDB-021`); sem ordem, há perda de estado | `wyd-db` + arquitetura | fechada (2026-11-23: execução, não desenho; verificação drena/persiste; `WYDDB-021` dona da sequência; sinal/graça/kill fora do escopo) Refletida em `planejamento-0.1.0/wyd-server/docs/proposta-decisoes-server.md`. |
| `LSRV-05` | Quem completa o handshake CPSock em A1: servidor local novo, harness mínimo, referência de `referência do jogo` ou modo de captura no `wyd-server`? | sem peer, o `ECAP` grava bytes mas A1 fica inconclusiva e `LPRT-03` e `LPRT-06` não fecham | arquitetura + `wyd-server`; `wyd-protocol` valida o peer | fechada (2026-11-23: **C, com quarentena**, condição reprovada na medição; **A1 passa a depender de A**. Formalizada em `ADR-SRV-0001` em 2026-11-25, aprovada pelo dono) Refletida em `planejamento-0.1.0/wyd-server/docs/proposta-decisoes-server.md`. |
| `LSRV-06` | Como o processo aceita 29 conexões CPSock em dev/teste sem alterar o limite medido de 10 por IP/shard? | sem override, a população de 29 bots é recusada na 11ª conexão; mudar o padrão quebraria a política medida em `LNET-01` | `wyd-server` + `wyd-net`; QA do `wyd-bots` | **fechada em 2027-01-01 (`V`)**: override por `WYD_SERVER_CPSOCK_MAX_CONEXOES_POR_IP`/`..._POR_SHARD` lido em `bootstrap/configuracao.rs` e aplicado em `subir_login`; padrão 10 preservado; testes de configuração e de listener em loopback (10 e 29 conexões) verdes; `.env.example` e Compose atualizados; plano em [`s-bot-0-limite-de-rede.md`](docs/planos/s-bot-0-limite-de-rede.md) |
| `LSRV-07` | Quais contratos de fio de convivência (party, trade, guilda, loja pessoal, crafting, guerras) o CPSock precisa ganhar e como prová-los? | party/trade/guilda/loja/crafting/guerras não têm payload/handler completo; cenário no `wyd-bots` seria teste falso | `wyd-server` + `wyd-protocol`; QA do `wyd-bots`; `wyd-db` quando houver DDL | bloqueada (2027-01-01: decisão do operador = implementar os contratos neste trabalho; desbloqueio: fase `S-BOT-1` em [`s-bot-1-contratos-de-fio.md`](docs/planos/s-bot-1-contratos-de-fio.md), ordem party → trade → guilda → loja pessoal → crafting/guerras; cada família só vira cenário no `wyd-bots` depois de payload + handler + prova feliz/recusa/concorrência em loopback e de captura/golden quando houver fio novo; `§48` registra party/trade no core/server) |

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

A `R7` fechou a guarda final sem antecipar escopo: `tests/qualidade/importacao.rs` (2 testes) guarda o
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
  `AlreadyLive` e o rollback desfaz o consumo, permitindo nova tentativa com o mesmo token (§21). No login
  com token o servidor pula PIN e `CharacterLogin`: seleciona sozinho o slot do token e envia
  `CNFCharacterLogin` + `CreateMob` + `PKInfo`, logando `result=em_cena` (o cliente 7662 não envia
  `CharacterLogin` nesse caminho; um `CharacterLogin` posterior vale como repetido; `testes_troca`). O mesmo `character_id`,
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
- **Contas no deploy local (2026-12-30):** o `make docker-deploy-local` passou a gerar
  `crates/wyd-server/contas.seed` com `wyd-captura contas --env .env` antes do `docker compose`; o
  override monta o arquivo em `/run/wyd/contas.seed` e define `WYD_SERVER_ACCOUNTS_SEED` nos dois
  canais, para o bootstrap criar a conta dev e `admin1`..`admin5` em `/tmp/wyd/contas.dev`. Antes, o
  Compose criava o arquivo só com `teste01` e o login de `admin1` caía em `conta_inexistente` (o
  cliente mostra "Usuário ou senha incorretos." para conta inexistente e senha errada). `admin1`
  continua vindo do PostgreSQL só para personagens; o CPSock ainda autentica pelo arquivo.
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
  sem `sleep` como sincronização: `tests/sistema/sessao_processo_pg.rs` exige `GET /ready` 200 no
  processo real contra banco real; e2e
  `tests/e2e/processo.rs::boot_falha_fechado_com_banco_configurado_inacessivel_sem_sleep` sobe o
  binário com DSN em porta fechada e exige saída com falha, `event=fatal motivo=persistencia_canal` e
  `conteúdo de NPCs`, sem `event=start` (o boot com DSN é fail-closed desde a carga de conteúdo de NPCs,
  também provada em `tests/sistema/npc_loja_pg.rs`). Contagens naquele marco (2026-12-18): 304 testes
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
- **Complemento (2026-12-22):** conta sem PIN que fecha depois do `CNFAccountLogin` volta a encerrar
  como `Desfecho::Aceita`; em `cpsock/pin.rs`, o EOF em `pin::aguardar` com `!exigir` segue para a
  seleção, que trata o fim normal da conexão, enquanto o EOF antes de verificar um PIN exigido
  continua devolvendo `Erro::Io`. Coberto por `fechar_em_conta_sem_pin_depois_do_cnf_e_aceite` em
  `testes_pin_encerramento.rs` e pelos alvos `cpsock`/`jogo` do `wyd-bots`
  (`login_cpsock_aceita_e_recusa_contra_servidor_real_em_loopback` e
  `login_feliz_recusa_e_isolamento_contra_servidor_real`).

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
- **Decisao:** o EOF em `pin::aguardar` **antes de verificar um PIN exigido** deixa de ser sucesso
  e propaga o `Erro::Io` original; `atender_com_rede` libera a sessao e devolve o erro, e o
  listener usa o caminho ja existente `level=warn event=login result=encerrada motivo=io: ...`.
  `Desfecho::Aceita` continua reservado para conexoes que concluem a etapa de PIN e chegam a
  selecao (ou que fecham depois dela); o complemento de 2026-12-22 em §29 restabeleceu o aceite
  do EOF em conta sem PIN.
- **Plano registrado antes do codigo:** remover `Avanco::Encerrado` de `cpsock/pin.rs` e o braco
  correspondente em `cpsock/servidor.rs`; adicionar teste de fio que abre login com conta que
  exige PIN, recebe `CNFAccountLogin`, fecha o socket sem `0x0FDE` e prova que `atender` devolve
  `Err(Erro::Io(_))` (nunca `Desfecho::Aceita`); atualizar a frase do README de login sobre o
  momento do `result=aceito`; rodar `cargo fmt --check`, `clippy -D warnings` e os testes do
  `wyd-server`; sem commit/push.
- **Implementacao e provas (2026-12-20):** `cpsock/pin.rs` removeu `Avanco::Encerrado` e agora
  propaga o `Erro::Io` do EOF antes de verificar um PIN exigido; `cpsock/servidor.rs` removeu o
  braco que convertia o encerramento em `Ok(())`, libera a sessao e devolve o erro, e o listener
  registra `result=encerrada motivo=io: ...`. O EOF em conta sem PIN ou depois de verificado segue
  para a selecao e encerra como aceite (§29, complemento de 2026-12-22). Novo teste em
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
  --lib` (121), `--test qualidade` (2), `cargo test -p wyd-db --test sistema personagem_criacao` (1),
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
  mapeamento. Passaram `cargo test -p wyd-db --lib` (122), `--test qualidade` (2) e `--test sistema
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
  `cargo test -p wyd-db --test qualidade` (2/2, teto de 300 linhas), `cargo fmt -p wyd-db -p
  wyd-server -- --check` e `cargo clippy -p wyd-db -p wyd-server --all-targets -- -D warnings` (com
  e sem `--features pg`) verdes. A suite PostgreSQL completa `--test sistema` teve 10/16 verdes e 6
  falhas preexistentes fora do PIN: 4 assercoes antigas de `equip[0].effect` (o response agora
  preenche `[qty, refine]` como `[61, 3]`/`[43, 2]`) e 2 testes antigos que esperam `result=aceito`
  ao fechar sem PIN (comportamento restabelecido para conta sem PIN em §29, complemento de
  2026-12-22). `senha-numerica.md` §6/§7 atualizados; sem commit/push.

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
  -p wyd-server --lib pin` (26/26), `cargo test -p wyd-db --test qualidade` (2/2), `cargo fmt -p wyd-db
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
  - **Lojas NPC (V):** `content.npc_shop_item` tem 6.608 linhas em 545 NPCs; 6.433 apontam para item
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
  `KILL_MARK_EFFECTS[0][0]` e pelo `ChaosRate` neutro); `resposta_selecao.rs` ganhou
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
  **Não verificado naquela entrega:** aparição visual no cliente real (nome/cor/itens/andar no
  mundo) — a cena 0x0 e o `Action` seguem como `LCORE-01`/`S5`; medido depois no bullet de
  validação visual abaixo, com o andar autoritativo ainda bloqueado; **superado em 2026-12-21
  (`lacunas.md` §39):** cena 4096×4096 e passo autoritativo medido no cliente 7662; sem
  commit/push e sem mudar CI.
- **Curva de EXP e status do seed (2026-12-21):** a curva Mortal/Arch veio de
  `08584c4f:Source/Code/Basedef.cpp:625` (`g_pNextLevel`, limiar `g_pNextLevel[level - 1]`;
  nível 400 = `4000000000`, teto `4100000000`) e HP/MP de `BASE_GetHpMp` (`Basedef.cpp:1214`),
  aplicados nos 9 personagens seed de nível alto: Cavaleiro `568215`/270/127, Feiticeira
  `14764995`/230/549, Caçadora `164046770`/749/412, Guardião `1068035`/170/207 e GMs
  `4000000000` com 1554/617, 602/1669, 680/1023, 1149/622 e 602/1669. O seed foi revalidado em
  `BEGIN … ROLLBACK` (`ON_ERROR_STOP=1`, exit 0) e o banco vivo reparado em transação
  (`UPDATE 9` character, `UPDATE 9` status), sem tocar nos personagens de teste.
- **Validação visual local no cliente 7662 (2026-12-21, V):** sessões reais com o Aprendiz da
  conta `teste01` (personagem 4, slot 0) em `127.0.0.1:18281`; evidências fora do repo em
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\validacao-mundo-20261221-083322` (sessão 267) e
  `validacao-mundo4-20261221-084440` (sessão 268), ambas com ficha completa (`verify=0`,
  `restore=0`, `cliente_restaurado=True`, `arquivos_originais=True`). Medido: painel `Level 1`,
  `Experiência 0`, atributos `8/4/7/6`, `Ouro 10.000`, modelo com o kit inicial completo visível
  (capacete/rosto, armadura, manoplas, calças, botas e arma); HUD `Nv 1 Aprendiz`, HP `83/83`,
  MP `46/46`; rótulo do nome no mundo em 95 pixels RGB `(255,255,76)` = `0xFFFFFF4C` (amarelo-claro
  neutro, sem vermelho/rosa de PK; não é branco puro); cliques no chão enviaram `Action` e o log
  registrou
  `result=passo sessao=268 pos_x=0 pos_y=0 client_tick=13845` e `... client_tick=19866` (sessão
  267: `client_tick=11036`), com deslocamento progressivo do sprite/cenário no cliente após cada
  clique; teclas `RIGHT`/`D` não geraram `result=passo` e o `D` após parado não alterou a imagem
  (diferença média 0,42/765 por pixel). O limite é o mesmo `LCORE-01`/`S5`: `MotorDoCanal` usa
  `Cena::nova(nome, 0, 0)`, o core limita o passo a `(0,0)` e o checkpoint de release gravou
  `pos_x=0, pos_y=0` no Aprendiz (id 4; `recall` 2096 preservado). **Restauração medida em
  2026-12-21T14:59Z (`V`):** no banco de desenvolvimento `wyd` (container `db`, usuário `wyd`), o
  Aprendiz (id 4) já estava em `pos_x=2096, pos_y=2096`, `recall_x=2096, recall_y=2096`,
  `version=31`, `updated_at=2026-12-21 13:04:29.751578+00`; nenhum `UPDATE` foi necessário.
  Portanto a aparição visual foi medida, mas o andar autoritativo no servidor continua não
  validado; **superado em 2026-12-21 (`lacunas.md` §39):** cena 4096×4096 e passo autoritativo
  medido no cliente 7662, com gravação no banco; sem commit/push e sem mudar CI.
- **Validação das demais classes e de personagem criado pelo CPSock (2026-12-21, V):** sessões
  reais no cliente 7662 em `127.0.0.1:18281` com `teste01`/`admin1`; evidências fora do repo em
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\validacao-classes-20261221-*` e detalhe em
  `registro-do-cliente.md` §7.3.6. Medido: Foema (`Feiticeira`, id 2, slot 2) painel `Level 120`,
  EXP `14.764.995`, ouro `250.000`, atributos `30/70/34/30`, HUD `Nv 120 Feiticeira`, HP `230/230`,
  MP `549/549`; Huntress (`Caçadora`, id 1, slot 3) `Level 250`, `164.046.770`, `500.000`,
  `72/60/135/93`, HUD `Nv 250 Caçadora`, HP `749/749`, MP `412/412`; BeastMaster (`Guardião`,
  id 5, slot 1) `Level 60`, `1.068.035`, `75.000`, `30/22/25/25`, HUD `Nv 60 Guardião`, HP `170/170`,
  MP `207/207`; o personagem `CriadoCPS` criado por `CreateCharacter`
  (`result=personagem_criado conta=2 slot=2 classe=3`, id 194, Huntress nível 1, `exp=0`,
  `coin=5000000`, HP 77/77, MP 61/61, atributos 8/9/13/6 e 12 itens do `BaseMob` HT) entrou em cena
  na sessão 278 (`result=em_cena sessao=278 conta=2 personagem=194 slot=2 client_id=278`) e foi
  excluído pela UI depois (`result=personagem_excluido conta=2 slot=2 personagem=CriadoCPS`,
  soft-delete `2026-12-21 16:40:45.204094+00`). Todas as sessões de validação fecharam com
  `motivo=stop`, `verify=0`, `restore=0`, `cliente_restaurado=True`, `arquivos_originais=True`,
  `processos_limpos=True`; sem commit/push.

## 39. Cena real do mapa no motor do canal e passo autoritativo no cliente 7662 (2026-12-21)

- **Problema:** `MotorDoCanal` montava a cena com `Cena::nova(nome, 0, 0)` (`LCORE-01`/`S5`), então
  `Simulacao` limitava todo passo a `(0,0)`, mesmo com o personagem em 2096/2096.
- **Decisão (`V` — medido no cliente 7662):** o mapa real tem 4096×4096 unidades: 32 campos de
  128×128 (`Field1616.trn` em 2096/2096, `2096 >> 7 = 16`); `Field1616.trn` tem 49.160 B = header
  8 B + 49.152 = 128×128×3 e `AttributeMap.dat` tem 1.048.576 B = 1024×1024 (×4 = 4096). A cena do
  canal passa a usar `LADO_DO_MAPA = 4096` nos dois eixos (coordenadas válidas 0..4095) em
  `bootstrap/composicao.rs`; catálogo `content.map_definition` e colisão por tile continuam fora,
  sem mudança de schema/seed/migration.
- **Implementação:** `bootstrap/composicao.rs` define `const LADO_DO_MAPA: i32 = 4096` e usa
  `Cena::nova(nome, LADO_DO_MAPA, LADO_DO_MAPA)` em `MotorDoCanal::do_canal` e
  `MotorDoCanal::com_persistencia`; `bootstrap/composicao/testes.rs` cobre
  `cena_do_canal_usa_o_mapa_real_e_limita_a_borda` (passo em 2096/2096 e borda em 4095/4095);
  expectativas de movimento em `bootstrap/presenca/testes.rs` passaram para `(9,9)`;
  `tests/sistema/sessao_pg.rs` preserva posição `(10,20)` no tick e no release;
  `tests/e2e/login_com_dsn.rs` calcula o passo esperado a partir da posição inicial do CNF
  (`passo_esperado`, passo 4 por eixo, clamp 0..4095) e confere resposta e posição gravada no
  release. `wyd-core` não mudou. `cargo fmt -p wyd-server`, `cargo build -p wyd-server` e
  `cargo test -p wyd-server` passaram: 355 verdes com `pg` desligado (286 lib, 21 contrato, 6
  `controle_tls`, 12 e2e, 30 integração); `cargo test -p wyd-server --features pg --no-run`
  compila os testes `pg`.
- **Prova no cliente real 7662 (sessão 272, `teste01`, Aprendiz id 4, slot 0):** servidor local
  `127.0.0.1:18281` (canal 1; `health`/`ready` em `17101`) com o binário final; probe
  `%LOCALAPPDATA%\WYD\automacoes\bin\probe-mundo5.ps1`; evidência fora do repo em
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\validacao-mundo5-20261221-123644` e sessão
  `mundo5-123644`. Banco antes: Aprendiz em `pos_x=2098, pos_y=2092`, `recall=2096/2096`,
  `version=32`, `updated_at=2026-12-21 15:28:59.155781+00` (posição do passeio anterior, sem
  `UPDATE` manual). Log do servidor: `result=em_cena sessao=272 conta=1 personagem=4 slot=0
  client_id=272`,   `result=passo sessao=272 pos_x=2098 pos_y=2090 client_tick=13651` e
  `result=passo sessao=272 pos_x=2100 pos_y=2088 client_tick=20476`; `LOG_SETA=` vazio (seta não
  gerou passo no log; investigado no bullet de teclado abaixo). Banco após o release:
  `pos_x=2100, pos_y=2088`, `recall=2096/2096`,
  `version=33`, `updated_at=2026-12-21 15:37:59.372696+00`, sem `UPDATE` manual. Ficha: início UTC
  `2026-12-21T15:36:49Z`, SHA-256 do cliente `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8`
  antes/depois, `client_changed=false`, 24 registros, 352 B cliente→servidor/4.188 B
  servidor→cliente, `motivo=stop`, `verify=0`, `restore=0`, `cliente_restaurado=True`,
  `arquivos_originais=True`, certificado
  `6a71a64ecb715ed31a72511a94f1f766a65e520a76011ad2550dd92e46a95aeb`. Imagens: rótulo amarelo
  estável em `(377, 211, 415, 220, 95)`; diferença média amostrada (0–765):
  `03-antes-a→03-antes-b` 0,24; `03-antes-b→04a-clique-035` 44,33; `04a→04b` 44,93;
  `04b→04c` 0,36; `04c→04d` 0,32; `04d→05-clique2` 49,86; `05-clique2→06-seta` 0,38 (sem passo
  da seta no log). A sessão 271 anterior (evidência
  `validacao-mundo5-20261221-122720`) mediu passos em `(2096,2094)` e `(2098,2092)`, deixando o
  banco em `2098/2092` (`version=32`); a tentativa de sessão `mundo5-122617` falhou na abertura do
  cliente (`processo nao apareceu: WYD`) antes do login, sem tráfego.
- **Teclas RIGHT/D sem `Action`/`passo` (complemento medido em 2026-12-21):** em sessões novas
  do cliente 7662 no servidor local (`teclas-141731`/283, evidência
  `teclas-20261221-141731`, 43 registros, 284 B c2s/4.136 B s2c, certificado
  `46ae8c8f8683816c734512470c5db8be8f62ec0d7a77f220e79729c6b92e2976`; `teclas-142406`/284,
  evidência `teclas-20261221-142406`, 39 registros, 320 B c2s/4.136 B s2c, certificado
  `66fd922f661edcc6f64d91f8375cd2d460f3a76975939ec544573cf5c7037761`; ambas completas com
  `motivo=stop`, `verify=0`, `restore=0`, `arquivos_originais=True`), o clique no chão gerou
  `Action` `0x036c` e `result=passo` (sessão 283: `pos_x=2100, pos_y=2080,
  client_tick=7151`; sessão 284: `pos_x=2100, pos_y=2078, client_tick=6985`), enquanto nove
  testes de `RIGHT` e `D` (keybd_event, `SendInput` VK/scan e `PostMessage` WM_KEYDOWN/UP) não
  geraram nenhum quadro C2S (último C2S em 50,314 s; `capture_stop` em 89,062 s), linha de log
  nem `result=passo`, com imagens estáveis (1,03–1,75/765 contra 55,52/765 do clique). O mesmo
  `SendInput` abriu o chat com Enter e digitou `dd` com `D` na interface (`Esc` fechou, sem
  `MessageChat`), provando foco e injeção. Na sessão 284, `W` gerou `UseItem` `0x0373` (36 B,
  log `result=tolerado camada=selecao size=36`), não `Action`/`passo`, e `S` abriu o painel
  `Técnicas` localmente sem C2S; nenhuma tecla testada produziu `Action`/`passo`. Na sessão 285
  (`teclas-143927`, 37 registros, 420 B c2s/4.240 B s2c, certificado
  `4034b17939164a2c06c214d48734c60efe0791d086e344c9456b0f922181e956`), `R` (`0x52`) não gerou
  C2S nem mudou o `Action.speed=2` dos cliques; os três cliques moveram 2 unidades cada
  (`(2100,2076)`, `(2100,2074)`, `(2100,2072)`). Análise estática do `WYD.exe` (`04c9d2a1…`)
  confirma `DirectInput8` só com `GUID_SysMouse` (sem
  `GUID_SysKeyboard`) e teclado tratado por `WM_KEYDOWN/WM_KEYUP/WM_CHAR` no `WndProc`,
  encaminhado à UI. Tabela e limites em `registro-do-cliente.md` §7.3.7; sem commit/push.
- **Restauração da posição no banco de desenvolvimento após a validação da cena (2026-12-21,
  `V`):** depois da sessão 285, o Aprendiz (id 4) estava em `pos_x=2100, pos_y=2072`,
  `recall_x=2096, recall_y=2096`, `version=39`, `updated_at=2026-12-21 17:40:28.238291+00`. Em
  `2026-12-21T18:59:24Z`, em transação no banco `wyd` (container `wyd-db-1`, usuário `wyd`), foi
  executado `UPDATE game.character SET pos_x=2096, pos_y=2096, version=version+1 WHERE id=4 AND
  name='Aprendiz' AND deleted_at IS NULL AND recall_x=2096 AND recall_y=2096` (`UPDATE 1`, `COMMIT`);
  o `recall` permaneceu `2096/2096` e a linha ficou em `pos_x=2096, pos_y=2096`, `version=40`,
  `updated_at=2026-12-21 18:59:24.340825+00`. No momento do `UPDATE` o servidor local
  (`target/debug/wyd-server`, PID 24243) estava de pé, sem conexão TCP de cliente nas portas
  18281/17101 e com o log encerrado após `result=aceito account=teste01`; nenhum release posterior
  gravou a posição. Sem commit/push.
- **Restauração após a sessão 286 (2026-12-21, `V`):** depois da medição de animação, o Aprendiz
  (id 4) estava em `pos_x=2096, pos_y=2090`, `recall_x=2096, recall_y=2096`, `version=41`,
  `updated_at=2026-12-21 19:35:16.010163+00`. Em `2026-12-21T19:43:32Z`, no mesmo banco/transação,
  foi executado o mesmo `UPDATE game.character SET pos_x=2096, pos_y=2096, version=version+1
  WHERE id=4 AND name='Aprendiz' AND deleted_at IS NULL AND recall_x=2096 AND recall_y=2096`
  (`UPDATE 1`, `COMMIT`); a linha ficou em `pos_x=2096, pos_y=2096`, `recall=2096/2096`,
  `version=42`, `updated_at=2026-12-21 19:43:32.494384+00`. Nenhum cliente ou ECAP estava ativo
  no momento (servidor local de pé, PID 24243). Sem commit/push.
- **Controle positivo de `R` e animação antes/depois (sessão 287, 2026-12-21, `V`):** sessão
  `controle-r-191747` do cliente 7662 no servidor local (evidência fora do repo
  `...\evidencias\controle-r-20261221-191747`, 41 registros, 420 B c2s/4.240 B s2c, início UTC
  `2026-12-21T22:17:49Z`, certificado
  `4ae1ccca15d177a99e55ff81bbe9c78fc66c283be59276e469d338a2153d80f1`, `motivo=stop`, `verify=0`,
  `restore=0`, `cliente_restaurado=True`, `arquivos_originais=True`, `client_changed=false`). No
  mesmo cliente/sessão, o controle positivo no chat mostrou `rr` com `SendInput` de `R` (`0x52`);
  nos intervalos do controle (`controle-chat-*`) e das duas injeções de `R` parado
  (`r1-idle-*`/`r2-idle-*`) houve 0 B C2S/S2C e nenhuma linha no log. Os três cliques em
  `(520,340)` (antes de `R`, depois de `R` e depois de `R` de novo) mantiveram `Action` `0x036c`
  52 B com `speed=2`/`effect=0` e o log registrou `result=passo sessao=287` em `(2096,2094)`,
  `(2096,2092)` e `(2096,2090)`; a mudança quadro a quadro do sprite teve o mesmo perfil nos três
  cliques (correlação 0,868–0,895) e o mesmo ciclo de passada antes e depois de `R`, sem animação
  de corrida distinta. Detalhe e números em `registro-do-cliente.md` §7.3.7. Sem commit/push.
- **Restauração após a sessão 287 (2026-12-21, `V`):** depois do teste, o Aprendiz (id 4) estava
  em `pos_x=2096, pos_y=2090`, `recall_x=2096, recall_y=2096`, `version=43`,
  `updated_at=2026-12-21 22:19:04.770749+00`. Em `2026-12-21T22:23:13Z`, no mesmo banco/transação
  (`wyd-db-1`, usuário `wyd`), foi executado o mesmo `UPDATE game.character SET pos_x=2096,
  pos_y=2096, version=version+1 WHERE id=4 AND name='Aprendiz' AND deleted_at IS NULL AND
  recall_x=2096 AND recall_y=2096` (`BEGIN`, `UPDATE 1`, `COMMIT`); a linha ficou em
  `pos_x=2096, pos_y=2096`, `recall=2096/2096`, `version=44`,
  `updated_at=2026-12-21 22:23:14.781687+00`. No momento não havia cliente, launcher ou ECAP ativo
  (0 processos; servidor local de pé, log encerrado em `result=aceito account=teste01`). Sem
  commit/push.
- **Limites:** C5 segue parcial: o passo é autoritativo e gravado no banco na cena 4096×4096, mas
  sem catálogo (`content.map_definition`), sem colisão por tile e sem validar que o destino é o
  mapa esperado; `map_id` sem resolução no runtime e `game.character` sem coluna de mapa (medição de
  2026-12-21 em `planejamento-0.1.0/wyd-db/lacunas.md` §10). C1/C2 dependem do golden/captura aceita.
  O teclado não foi medido além dos métodos/teclas de §7.3.7 (sem combinações ou outra versão do
  cliente). Sem commit/push e sem mudar CI.

## 40. `ChangeCity` (`0x0291`) tolerado na seleção e proposta mínima para `mapa-trocado` (2026-12-21)

- **Pergunta:** por que o `ChangeCity` `0x0291` aparece como `result=tolerado camada=selecao` e qual
  é o caminho mínimo para o servidor responder à troca de mapa e permitir capturar `mapa-trocado`?
- **Estado:** investigação medida (`V`), proposta (`P`) e decisão parcial do dono (2026-12-21):
  sem ponte dev-only; catálogo e rotas em conteúdo antes de `ReqTeleport`/teleporte no servidor.
  **Nenhum código, payload, seed, migration ou teste foi escrito** nesta rodada, e nada foi
  commitado/enviado. Nesta seção, hipóteses sobre o cliente 7662 (`H`) fecham com a captura
  `F-cena`/golden `cena-e-mundo` (`LCLI-03`).

### 40.1 Por que é tolerado (`V`)

- O loop pós-login é `selecao::manter` → `selecionar` em
  `crates/wyd-server/src/adaptador/entrada/cpsock/selecao.rs`. Depois de `CharacterLogin`, o slot é
  marcado (`*slot_em_cena = Some(slot)`, linha 224), mas o loop continua na mesma função/módulo.
  `selecionar` só despacha `CreateCharacter`/`DeleteCharacter`, `MessageChat`, `Action`,
  `MessageWhisper` e `CharacterLogin`; qualquer outro opcode cai no fallback
  `result=tolerado camada=selecao size={tamanho}` (linhas 155–172). O nome `camada=selecao` é só a
  etiqueta de log desse módulo; a cena já está aberta.
- `acoes::bloquear` não inclui `ChangeCity` (só ações de PvP/loja/ranking, `acoes.rs:47`).
- `ChangeCity` existe apenas como opcode gerado (`= 0x0291`, `gerado/opcodes.rs:134-135,
  695-696,1108-1109`): não há tipo de payload, `payload::declared_len` não o cobre
  (`payload/mod.rs:81+`) e não há handler no `wyd-server`. Por isso o fallback o consome sem
  inventar resposta.
- A captura confirma o quadro: `ChangeCity` de 16 B (12 B de header + 4 B de corpo zero) em
  `F-personagem` 16 e `F-cena` 17, com log `result=tolerado camada=selecao size=16`
  (`wyd-client/registro-do-cliente.md` §7.3.4). `slot_em_cena` já está preenchido quando ele chega.

### 40.2 O que o `ChangeCity` é — e por que não se responde a ele (`V` referência; `H` no 7662)

- Na referência OpenWYD (commit `7404db3`, `Source/Code/TMSrv`), `_MSG_ChangeCity.cpp` calcula a
  cidade a partir da posição atual (`BASE_GetVillage(TargetX, TargetY)`), grava o valor 0..4 nos bits
  6–7 de `MOB.Merchant` (`(Merchant & 0x3F) | (city << 6)`) e loga; **não envia resposta**. O
  OpenWYD Go (`tmserver/internal/handler/movement.go:204-218`) replica isso, com `villageAt` ainda
  placeholder que retorna `-1`. O body é `MSG_STANDARDPARM` (`_MSG` 12 B + `int Parm` 4 B = 16 B,
  `Basedef.h:1254`), e `Basedef.cpp:7204-7205` exige `sizeof(MSG_STANDARDPARM)` para `0x0290` e
  `0x0291`.
- `docs/migration/investigacao-freeze-cliente.md` registra `0x0334×2 + 0x0291` cerca de 1 s depois
  de todo login de personagem: é sequência automática do cliente. Logo, `0x0291` é um aviso
  automático de cidade/posição, **não** a troca de mapa, e o cliente não espera resposta. Responder
  ao `ChangeCity` não é caminho mínimo para `mapa-trocado`.
- Se for desejado apenas eliminar o ruído `tolerado` no log (`P`, separável do objetivo): decodificar
  os 16 B, registrar `result=change_city` e **não** responder; não escrever nos bits de `Merchant`
  agora, para não colidir com os bits de classe/loja usados pelo `CreateMob`. Isso não muda a cena.

### 40.3 O caminho real de troca de cena na referência (`V` referência; `H` no 7662)

- `ReqTeleport` `0x0290` é C2S de 16 B (`Basedef.cpp:7204-7205`). Em `_MSG_ReqTeleport.cpp`, o
  servidor lê a posição atual, resolve destino/custo em `GetTeleportPosition`
  (`GetFunc.cpp:782+`; rotas fixas por coordenada, ex.: Armia `(2116,2100)` → Noatum
  `(1044,1724)`) e chama `DoTeleport` (`Server.cpp:9151+`).
- `DoTeleport` move a posição no mesmo grid global 4096×4096 e envia ao próprio jogador um
  `MSG_Action` `0x036c` de 52 B montado por `GetAction` (`GetFunc.cpp:1365-1381`): `ID=mob`,
  `ClientTick=CurrentTime`, `TargetX/TargetY` = destino, `Route[0]=0`, `Speed=2`, `Effect=1`,
  `PosX/PosY` = posição atual; depois faz `GridMulticast`. Não existe opcode s2c próprio de
  teleporte. O OpenWYD Go (`doTeleport`, `movement.go:348+`) confirma `Action` com `Effect=1` e
  deltas de visibilidade (`RemoveMob`/`CreateMob` das redondezas), sem reenviar `CreateMob` do
  próprio jogador.
- No `wyd-server` atual (`V`): não há handler de `ReqTeleport` nem envio de `Action` iniciado pelo
  servidor; `tratar_action` só responde a um `Action` do cliente e limita o passo ao tick
  (`selecao.rs:46-115`, `bootstrap/composicao/mundo.rs:96-145`). O payload `Action` já tem 52 B e
  `effect` no offset 16 (`payload/movimento.rs:12`); `responder_action` reusa o `key_word` e o
  `client_tick` do pedido (`resposta.rs:118-125`), e há `escritor.key_word()` para envio não
  solicitado (`conversa.rs:247`). Para responder ao `ReqTeleport`, o `key_word` do próprio pedido
  basta, sem mecanismo novo de envio.
- `mapa-trocado` é marca manual de nome livre: `wyd-captura mark <nome>` aceita qualquer nome
  (`wyd-client/tools/src/main.rs:826-833`), o ECAP grava a marca (`sessao.rs:88`) e `verify` não
  valida o texto da marca. **Não é necessária mudança na CLI** para marcar `mapa-trocado` (`V`).
  O que falta é o servidor produzir a troca observável; o cliente 7662 nunca exibiu `ReqTeleport`
  nem `Action Effect=1` de teleporte em captura (`H`, fecha em `F-cena`/`LCLI-03`).

### 40.4 O que existe de dados e de posição hoje (`V`)

- `content.map_definition` = 0 linhas, `content.teleport_route` = 0 linhas, `game.character` sem
  coluna `map_id`; `Cena` só tem nome e limites 4096×4096 (`wyd-db/lacunas.md` §10; §39 acima).
- A posição do personagem já é persistida no release pelo checkpoint (`game.character.pos_x/pos_y`,
  sem mapa), e a presença tem `entrar`, `sair`, `mover` e `mover_com_velocidade`
  (`porta/mundo.rs`, `bootstrap/presenca.rs`). Não há operação de **teleporte imediato** (sem clamp
  de passo) em `PresencaNoMundo`/`PresencaDoCanal`.
- Consequência (`P`): para a captura mínima em um grid global 4096×4096, o teleporte é um salto de
  posição dentro da mesma cena; não precisa de catálogo de mapas, `map_id` nem mudança de schema
  para produzir o bruto. Isso **não** fecha `G-09`/`LCORE-14` nem `C5`.
- **Decisão do dono (2026-12-21, `V`):** esse atalho (ponte dev-only) foi **recusado**; o catálogo de
  mapas e as rotas entram primeiro em conteúdo, e só depois `ReqTeleport`/teleporte no servidor.
- **Revisão do dono (2026-12-22, `V`):** para validar `mapa-trocado` no cliente real, foi aprovada
  a fatia A da §40.5 com ponte dev-only `teleporte-dev` (default desligada, duas rotas
  `(2116,2100) ↔ (1044,1724)`, máscara `x & 0xFFFC`/`y & 0xFFFC`). A ponte fica fora de
  `content`, não substitui o catálogo e não fecha `G-09`/`LCORE-14`/`C5`.

### 40.5 Fatia A: proposta, decisão do dono e implementação (2026-12-21; implementada em 2026-12-22)

**Fatia A — obrigatória para capturar `mapa-trocado`:**

1. **Protocolo:** portar `MSG_STANDARDPARM` (16 B: header de 12 + `Parm` de 4) para `ChangeCity` e
   `ReqTeleport`; declarar em `payload::declared_len` e testar 16 B aceito / 15 e 17 recusados. O
   corpo de `ReqTeleport` é ignorado como no legado; para `ChangeCity`, o zero medido é aceito.
   (`V` layout de referência; `ReqTeleport` 16 B no 7662 é `H` até a captura.)
2. **`ReqTeleport` no CPSock:** ramo antes do fallback no mesmo loop pós-login (`selecao.rs`),
   decodificando os 16 B e exigindo cena/sessão (`slot_em_cena` e `SessoesDoCanal`). Resolver o
   destino, mover a entidade **imediatamente** (nova operação de presença/motor que grava a posição
   sem clamp de passo de um tick, por exemplo `teleportar_personagem`/`PresencaNoMundo::teleportar`,
   atualizando a posição da conversa como `mover_com_passo` faz) e responder com `Action` 52 B
   `Effect=1`, `Speed=2`, `Route=0`, `PosX/PosY` = origem e `TargetX/TargetY` = destino, usando o
   `key_word` do pedido. Logar `result=teleporte sessao=... pos_x=... pos_y=... destino_x=...
   destino_y=...`. O checkpoint de release grava a nova posição sem mudança de schema.
3. **Rota mínima — decisão do dono (2026-12-21, `V`; revista em 2026-12-22):** a ponte **dev-only**
   de duas rotas da referência (Armia `(2116,2100)` ↔ Noatun `(1044,1724)`) foi **recusada** em
   2026-12-21; em 2026-12-22 foi aprovada como ponte dev-only `teleporte-dev` (default desligada,
   máscara `x & 0xFFFC`/`y & 0xFFFC`), fora de `content`, para a captura. O catálogo e as rotas
   continuam pendentes em conteúdo: ver `planejamento-0.1.0/wyd-db/docs/proposta-decisoes-mapas.md`
   §6 (`map_definition` com `map_id = 0` e o destino medido; `teleport_route` com o par recíproco
   Armia↔Noatun medido no cliente 7662; seed em `conteudo.sql`; `content_version` 7→8). Nenhum
   valor OpenWYD/`H` entra em `content`.
4. **Detalhes de fio a conferir na captura (`H`):** o `ID` do `Action` de teleporte no legado é o id
   do mob (`GetAction`), enquanto as respostas de passo atuais usam `ID_CENA` (30000); o
   `ClientTick` no legado é `CurrentTime` do servidor, enquanto `tratar_action` ecoa o tick do
   cliente. O primeiro bruto deve conferir qual `ID`/`ClientTick` o cliente 7662 aceita para o
   próprio jogador; não fixar um byte sem essa medição. O `GridMulticast`/`RemoveMob`/`CreateMob` de
   visibilidade das redondezas fica fora da captura de uma sessão só (não há outras entidades); se
   houver segundo cliente, esses deltas entram como fatia própria.
5. **Passos de captura propostos (`P`, depois da implementação):** `start --scenario F-cena`,
   login, marcar `cena-carregada`; a partir de Armia `(2100,2088)`, clicar até a coordenada do
   portal `(2116,2100)` (o passo atual é 2 unidades por clique; cerca de 14 cliques, sem colisão por
   tile no servidor — se o cliente/modelo local bloquear, registrar e não forçar). Conferir no bruto
   o C2S `ReqTeleport` `0x0290` de 16 B (**ainda não observado no 7662**), a resposta S2C `Action`
   `0x036c` de 52 B com `Effect=1` e origem/destino; confirmar visualmente a cena de destino
   (`Localização` literal e coordenada) e rodar `wyd-captura mark mapa-trocado`; opcionalmente voltar
   pela rota inversa e marcar de novo; `stop`, `verify`, `restore`. Nenhuma mudança na CLI é
   necessária. Se o cliente 7662 não emitir `ReqTeleport` ao pisar no portal, a captura falha sem
   caminho de cliente e a alternativa seria um gatilho dev-only de servidor/controle — decisão
   separada, não incluída nesta proposta mínima.

#### 40.5.1 Implementação e evidência da captura (`V`, 2026-12-22)

- **Protocolo:** `ReqTeleport` e `ChangeCity` são `MSG_STANDARDPARM` de 16 B (header 12 B + `Parm`
  de 4 B) em `crates/wyd-protocol/src/payload/teleporte.rs`, declarados no limite de payload e
  cobertos por testes de 16 B aceito / 15 e 17 recusados.
- **Ponte dev-only:** `dominio::teleporte::PonteDeTeleporte` tem a variante `DevOnly` ligada pela
  flag `teleporte-dev` (default desligada) e as duas rotas recíprocas com a máscara dos dois eixos.
- **Teleporte imediato:** `PresencaNoMundo::teleportar` / `PresencaDoCanal::teleportar` /
  `MotorDoCanal::teleportar_para` movem a entidade sem clamp de passo de tick, validam que o
  destino pertence à cena, atualizam a posição da conversa e o checkpoint de release grava a nova
  posição; `content.teleport_route` continua com 0 linhas.
- **CPSock:** `cpsock::teleporte::tratar` decodifica `ReqTeleport`, exige sessão/personagem em cena
  e chama `SessoesDoCanal::teleportar_personagem_dev`; a resposta é `Action` de 52 B com
  `Effect=1`, `Speed=2`, `Route=0`, `PosX/PosY` = origem, `TargetX/TargetY` = destino, `key_word`
  do pedido, `HEADER.ID = client_id` do mob da sessão e `ClientTick` do relógio do servidor
  (`agora_ms`, Unix ms truncado em `u32`, como `CurrentTime`/`GetAction`). O log registra
  `result=teleporte sessao=... pos_x=... pos_y=... destino_x=... destino_y=...`.
- **Evidência bruta (`teleporte-012615`, `F-cena`, 2026-12-22):** C2S `ReqTeleport` `0x0290` de
  16 B (`id=297`, `tick=6492`); S2C `Action` `0x036c` de 52 B (`id=297`, `tick=2617297217`,
  `pos=(1044,1724)`, `target=(2116,2100)`, `effect=1`, `speed=2`, `route0=0`); cliente aceitou e
  a tela mudou de Noatun (diálogo “Ir para 'Armia'?”) para a cena de Armia; banco do Aprendiz
  ficou em `(2116,2100)`, `version=54`. Ficha completa, `verify=0`, `restore=0`,
  `client_changed=false`, SHA-256 bruto
  `29357ad7ea255a30911e1da9972899fc428b54d2836e1bbe119e9abb87a78f7a`. A captura
  `teleporte-011347` anterior marcou `mapa-trocado` com `ID=30000`/tick ecoado, mas a tela não
  mudou e o `Action` não foi aceito; ela não vale como evidência de aceite.
- **Evidência bruta direta (`teleporte-085843`, `F-cena`, 2026-12-22):** C2S `ChangeCity` `0x0291`
  de 16 B (`id=301`, `parm=0`) e C2S `ReqTeleport` `0x0290` de 16 B (`id=301`, `parm=0`); S2C
  `Action` `0x036c` de 52 B (`id=301`, `tick=2644444395`, `pos=(2116,2100)`, `effect=1`,
  `speed=2`, `route0=0`, `target=(1044,1724)`). O cliente abriu o diálogo em Armia “Ir para
  'Reino de Noatun'?” e a tela mudou para a cena de Noatun; banco do Aprendiz ficou em
  `(1044,1724)`, `version=57`. Ficha completa, marcas incluindo `mapa-trocado`, `verify=0`,
  `restore=0`, `client_changed=false`, SHA-256 bruto
  `0c074f9544fc81bca0666541c340be4f28db1f00df761cbb699807d2b2752347`. O log registrou
  `result=change_city sessao=301 parm=0` e
  `result=teleporte sessao=301 pos_x=2116 pos_y=2100 destino_x=1044 destino_y=1724`.
- **Testes:** `cargo test -p wyd-server --lib teleporte` passou (10 testes); o módulo CPSock ficou
  dentro do teto de 300 linhas. `content.map_definition`, `content.teleport_route`,
  `content_version=7` e `game.character` sem `map_id` continuam como estavam.

**Fatia B — limpeza do `ChangeCity` (implementada em 2026-12-22):** `cpsock::cidade::tratar`
decodifica o `ChangeCity` de 16 B, registra `result=change_city` (com `sessao` e `parm`) e **não
responde**; não escreve em `Merchant` nem muda a cena. Corpo inválido registra
`result=change_city_recusado` sem resposta. O teste de fio em `cpsock::testes_cidade` confirma que o
`ChangeCity` não emite resposta e mantém `Merchant` e posição; `cargo test -p wyd-server --lib
cidade` cobre o caso. Retira `result=tolerado camada=selecao` do log para esse opcode.

- **Validação real no cliente 7662 (2026-12-22, `V`):** sessão `teleporte-092514` (`F-cena`,
  `verify=0`, `restore=0`, `client_changed=false`, SHA-256 bruto
  `7055442352de53bffb6835d6a449a6e6124ffb7c4492bb040197344694d32d01`) registrou C2S `ChangeCity`
  `0x0291` de 16 B (`id=302`, `parm=0`, corpo `00000000`, checksum ok) no registro 18; depois dele
  o bruto só tem as marcas `mapa-trocado`/`capture_stop` e o fim, sem nenhum quadro S2C de resposta
  (o último S2C é o `Action` do `ReqTeleport` anterior). O log do servidor registrou
  `result=change_city sessao=302 parm=0`, sem `change_city_recusado`. O `CreateMob` de entrada
  (`mob_id=302`, `merchant=0`) e o `CNFCharacterLogin` da classe 0 permaneceram com `Merchant=0`;
  não houve novo `CreateMob` nem outra resposta ao `ChangeCity`. `cargo test -p wyd-server --lib
  cidade` passou (6 testes).

**Fatia C — deltas de visibilidade de terceiros (implementada em 2026-12-22):** quando uma sessão
seleciona, dá passo válido, teleporta ou termina a conexão, `cpsock::visibilidade::CentralDeCena`
encaminha aos demais clientes em cena do mesmo processo os deltas do mesmo personagem. O passo
válido (`Action` de movimento aceito em `tratar_action`) e o teleporte compartilham a reconciliação
`visibilidade::multicast::mover` (`GridMulticast`/`moveMulticast` de `movement.go`/`view.go`): o
`Action` autoritativo devolvido ao mover (posição/target resultantes; `speed`/`route`/`effect`
preservados) é encaminhado com `HEADER.ID` do mob e `ClientTick` do relógio do servidor aos
observadores na vista antiga ou nova, sem duplicar a `Action` no socket do mover; quem perdeu a
vista recebe `RemoveMob` (`OUT_OF_VIEW`) depois da ação e quem ganhou recebe `CreateMob`
(`CreateType=0`, `HEADER.ID=30000`, posição de destino) antes. O mover também
recebe `RemoveMob` (`OUT_OF_VIEW`, `HEADER.ID` do mob alheio) de quem saiu da vista dele e, de cada
personagem que entrou na vista dele, `CreateMob` (`CREATE_NORMAL`, `HEADER.ID=30000`, posição atual
do alheio) seguido de `PKInfo` (`0x0166`, `MSG_STANDARDPARM` de 16 B, `HEADER.ID` do mob alheio,
`Parm=0` sem estado PK), como `GridMulticast`/`SendPKInfo` da referência. **Decisão:** o `Action`
do passo é o autoritativo calculado por `mover_personagem_com_velocidade`, não o quadro bruto do
cliente, porque o servidor limita o deslocamento; o teleporte difunde o `Action Effect=1` com
origem e destino da rota. O `ClientTick` da resposta própria continua o do pedido, enquanto o
`Action` multicast leva o relógio do servidor como no `movement.go`. Na seleção,
o cliente entrante recebe `CreateMob` próprio (`CREATE_JUST_ENTERED`, `HEADER.ID=30000`) seguido
de `PKInfo` próprio (`HEADER.ID` do mob próprio), recebe `CreateMob` (`CREATE_NORMAL`,
`HEADER.ID=30000`) seguido de `PKInfo` (`HEADER.ID` do mob alheio) de cada personagem já presente
na vista, e os observadores na vista recebem o `CreateMob` (`CREATE_NORMAL`, `HEADER.ID=30000`)
seguido do `PKInfo` do personagem que entrou; no fim da conexão/logout, recebem `RemoveMob`
(`LOGOUT`) do personagem que saiu. A referência OpenWYD confirma esse `PKInfo` após o `CreateMob`.
`PKInfo` usa sempre `Parm=0` (`PKInfo::NORMAL`) e o `HEADER.ID` do mob alvo. Evidência (`V`,
2026-12-22): `character.go::enterWorldView` de
`https://raw.githubusercontent.com/Jean1dev/w2pp-OpenWYD/main/tmserver/internal/handler/character.go`
(commit `7404db393a6983c204e471a240e387e6caaa9712`), que envia `CreateMob`+`PKInfo` próprios ao
entrante e, para cada jogador na vista, `CreateMob`+`PKInfo` ao entrante e ao observador; no C++
da referência, `SendFunc.cpp::SendGridMob` chama `SendCreateMob` e `SendPKInfo`. O `PKInfo` próprio
é enviado em `CentralDeCena::registrar` para manter `selecao.rs` no teto de 300 linhas. A sessão só é registrada em `CentralDeCena` depois de o cliente
receber `CNFCharacterLogin` e o `CreateMob` próprio; `CharacterLogin` repetido na cena (inclusive com
outro slot) não reentra no mundo, não reanuncia `CreateMob` aos observadores, não reenvia o
`CreateMob` próprio e preserva o personagem e a posição atual (inclusive no `CNFCharacterLogin` da
resposta). A janela
usa Chebyshev de raio 16 (`dominio::visibilidade`), como `GridMulticast`/`ViewRange` da referência;
a posição de cada sessão acompanha seleção, passo e teleporte, e a entrega é enfileirada sob o
lock global em uma fila FIFO por sessão (`visibilidade::fila`), com a escrita no socket fora do lock
em thread própria de cada destino; cada quadro tem teto `PRAZO_DESPACHO`, e só os destinos afetados
pelo delta são enfileirados (sessões fora das duas janelas não são clonadas nem entram no limite). A posição lógica é mutada por `multicast::mover` sob o lock, na mesma seção que
reconcilia `visiveis`; a visibilidade efetiva de cada sessão é o conjunto `visiveis`: ele nasce na
seleção, só muda pelos deltas entregues em passo/teleporte e é a fonte do `RemoveMob` no logout,
então passo sem delta não gera remoção indevida nem deixa fantasma. Em passo e teleporte,
`CentralDeCena::mover` chama `multicast::mover`, que classifica cada observador por
`delta_de_visibilidade` no domínio, reconcilia sob o lock a posição e `visiveis` dos dois lados,
enfileira os quadros por sessão, e só depois executa a escrita da resposta ao movente como closure
fora do lock e espera a confirmação dos quadros próprios; falha na resposta é propagada depois da
reconciliação, sem pular os deltas. Os testes de fio `cpsock::testes_visibilidade` provam os deltas
de passo e teleporte em um segundo cliente (no teleporte, nas duas pontas da ponte dev-only e no
socket do mover: `RemoveMob` na ida e `CreateMob`/`PKInfo` na volta), o passo válido na vista
(`Action` no observador e sem duplicação no mover), a travessia de vista no passo
(`RemoveMob`/`CreateMob` bilaterais, com `PKInfo` na vista do movente), o passo com
quatro observadores nas quatro janelas (incluindo `Acao` pura e um observador fora das duas janelas
sem quadro extra), a falha de escrita de um observador sem impedir a entrega aos demais e a falha
de escrita da resposta ao próprio movente no passo e no teleporte (o observador ainda recebe
`Action` e `RemoveMob` `OUT_OF_VIEW`, e o logout não manda `RemoveMob` a quem saiu da vista), além de
`CreateMob` bilateral na seleção (o entrante vê os presentes na posição atual, inclusive depois de
passo, e os existentes recebem o entrante), `RemoveMob` no logout e os dois fluxos após passo sem
delta (logout notifica quem está na vista da posição atual; teleporte usa essa posição como origem do
`Action` e dos deltas); `cargo test -p wyd-server --lib
visibilidade` e o contrato de módulos passam. A captura real
de 2026-12-22 cobre o teleporte; seleção, logout e passo têm prova de fio. Sem mudança de
cliente/CLI/CI/seed/migration; `G-09`/`LCORE-14`/`C5` seguem fora.

- **Validação real com segundo cliente (2026-12-22, `V`):** duas execuções no cliente 7662 com
  Aprendiz (`personagem=4`, sessão A) e Guardião (`personagem=5`, sessão B) no mesmo canal
  normal, com B em `(2100,2092)` e A em `(2116,2100)` ↔ `(1044,1724)`. Na ida
  (`visib-ida-b-100824`, `verify=0`, `restore=0`, `client_changed=false`, SHA-256 bruto
  `3ea7e61d2c7a44ebd0b599b14ba47103b9eb1e863e7e1d248aa5a95bb734df5c`), o bruto completo de B
  trouxe S2C `Action` `0x036c` de 52 B (`id=306`, `tick=2648664936`, `pos=(2116,2100)`,
  `target=(1044,1724)`, `effect=1`, `speed=2`) seguido de `RemoveMob` `0x0165` de 16 B (`id=306`,
  `remove_type=0`); o log registrou `result=visibilidade sessao=306 acoes=1 remocoes=1
  criacoes=0 falhas_construcao=0` e `result=teleporte sessao=306 pos_x=2116 pos_y=2100 destino_x=1044
  destino_y=1724`. O bruto de A dessa ida (`visib-ida-a-100824`) fechou com `peer_eof` no
  encerramento conjunto e não é a fonte da prova. Na volta (`visib-volta-b-101200`, capturas A
  e B completas com `stop`, `verify=0`, `restore=0`, `client_changed=false`; SHA-256 de B
  `335fe1f6a050d7bfd05f5ed7457762e1be07337cc6ecec7dc59bbf05d9b97dae`), o bruto de B trouxe S2C
  `CreateMob` `0x0364` de 232 B (`HEADER.ID=30000`, `mob_id=308`, `pos=(2116,2100)`,
  `nome=Aprendiz`, `create_type=0`) antes de `Action` `0x036c` de 52 B (`id=308`,
  `tick=2648880292`, `pos=(1044,1724)`, `target=(2116,2100)`, `effect=1`, `speed=2`); o log
  registrou `result=visibilidade sessao=308 acoes=1 remocoes=0 criacoes=1 falhas_construcao=0` e
  `result=teleporte sessao=308 pos_x=1044 pos_y=1724 destino_x=2116 destino_y=2100`. O banco
  terminou com Aprendiz em `(2116,2100)` (`version=64`) e Guardião em `(2100,2092)` (`version=5`),
  sessões 306/307/308/309 liberadas com `disconnect`, e os clientes A/B restaurados com os hashes
  originais (`A=True B=True`).

### 40.6 Riscos, limites e decisão do dono

- **Risco principal (`V` em 2026-12-22):** as capturas reais `teleporte-012615` (Noatun→Armia)
  e `teleporte-085843` (Armia→Noatun) confirmaram que o cliente 7662 emite `ReqTeleport` `0x0290`
  de 16 B no portal e carrega a cena de destino com o `Action Effect=1` de 52 B quando
  `HEADER.ID` é o id do mob e `ClientTick` é o relógio do servidor. Os deltas de visibilidade para
  um segundo cliente (`GridMulticast`/`RemoveMob`/`CreateMob`) foram implementados e provados por
  teste de fio em 2026-12-22 (Fatia C) e confirmados em captura real com segundo cliente em
  2026-12-22 (`Action`/`RemoveMob` na ida e `CreateMob`/`Action` na volta, ver §40.5.1); o
  recorte mínimo de `content.map_definition`/`content.teleport_route` foi medido e escrito em
  `seeds/conteudo.sql` em 2026-12-22 (1 mapa `Armia`, 2 rotas `0→0`, `content_version = 8`;
  `wyd-db/lacunas.md` §10.6).
- **Fora do escopo:** `G-09`/`LCORE-14` completo (custo, `/tp`, GM, destino em conteúdo), colisão
  `G-10`/`LCORE-15`, catálogo `content.map_definition`/`teleport_route`, `map_id` em
  `game.character`, segunda leitura/golden, qualquer mudança de cliente/CLI/CI/seed/migration.
  `ChangeCity` não vira troca de mapa e não recebe resposta.
- **Decisão do dono (2026-12-21, `V`):** (1) **sem ponte dev-only:** primeiro o catálogo de mapas
  e as rotas em conteúdo (`planejamento-0.1.0/wyd-db/docs/proposta-decisoes-mapas.md` §6), depois
  `ReqTeleport` e o teleporte no servidor; (2) `ReqTeleport` + `Action Effect=1` + teleporte
  imediato na presença ficam condicionados a esse conteúdo existir e a nova aprovação; (3) a fatia
  B (`ChangeCity` sem resposta) segue pendente. Nenhum código, seed, SQL ou teste foi escrito; sem
  commit/push.
- **Revisão do dono (2026-12-22, `V`):** (1) aprovada a ponte dev-only `teleporte-dev` (default
  desligada) e implementada a fatia A (`ReqTeleport` 16 B + teleporte imediato + `Action` 52 B);
  (2) a captura real `teleporte-012615` validou a aceitação do `Action` com `HEADER.ID` do mob e
  `ClientTick` do servidor e a troca visual Noatun→Armia, sem fechar `G-09`/`LCORE-14`/`C5` nem
  escrever em `content`; (3) a fatia B (`ChangeCity` de 16 B: log, sem resposta e sem `Merchant`) foi
  implementada em 2026-12-22; a fatia C (deltas de visibilidade de terceiros) foi implementada,
  provada por teste de fio e confirmada em captura real com segundo cliente em 2026-12-22 (ver
  §40.5.1); sem commit/push.
- **Entrega de visibilidade simplificada (2026-12-22, `V`):** a fatia C concentra os envios de
  visibilidade em `visibilidade::entrega` sobre a fila ordenada por sessão
  (`visibilidade::fila::FilaDeSaida`); `create_mob` do entrante só é calculado quando há
  observador na vista, e a falha de construção do `CreateMob` é registrada uma vez por lote em
  `FalhasDeCreateMob`, sem repetir o mesmo aviso por destino. Os helpers de teste de conversa e
  controle não descartam mais `CreateMob`/`RemoveMob` silenciosamente: os testes consomem e
  conferem esses quadros explicitamente, incluindo o `RemoveMob` de logout na conversa e o
  `RemoveMob` de kick no controle. `cargo test -p wyd-server --lib` passou com 315 testes. Sem
  commit/push.
- **PKInfo na revelação da seleção (2026-12-22, `V`):** a revelação da seleção envia `PKInfo`
  (`0x0166`, `MSG_STANDARDPARM` de 16 B, `HEADER.ID` do mob alvo, `Parm=0`) após o `CreateMob`
  próprio do entrante, após cada `CreateMob` de personagem presente ao entrante e após o `CreateMob`
  do entrante aos observadores da vista. A referência OpenWYD Go `character.go::enterWorldView`
  (commit `7404db393a6983c204e471a240e387e6caaa9712`) e o C++ `SendFunc.cpp::SendGridMob`
  confirmam o par `CreateMob`+`PKInfo`; os logs de entrega ganharam o campo `pk_infos`. Os testes
  de fio e de concorrência consomem e conferem esses `PKInfo` (próprio, presentes e observadores),
  sem alterar a visibilidade de movimento. `cargo fmt --all`, `cargo test -p wyd-server --lib`
  (324 testes), `cargo test -p wyd-server --test contrato` (21 testes, incluindo o teto de 300
  linhas) e `cargo clippy -p wyd-server --all-targets -- -D warnings` passaram em 2026-12-22;
  sem commit/push.
- **Revisão da seleção repetida (2026-12-22, `V`):** na seleção, `slot_permitido` só é cobrado
  na primeira entrada; `CharacterLogin` repetido com outro slot, inclusive em sessão vinda de
  token, devolve o `CNFCharacterLogin` do personagem já em cena e preserva a posição, sem
  reentrar no mundo nem reanunciar `CreateMob`. A ordem permanece: persistir a seleção, enviar
  `CNFCharacterLogin` e o `CreateMob` próprio, registrar em `CentralDeCena` (que envia o `PKInfo`
  próprio) e marcar o slot em cena; os testes de fio cobrem o repetido com outro slot na
  visibilidade e na troca de canal.
- **Revisão da visibilidade efetiva (2026-12-22, `V`):** passo e teleporte usam a mesma difusão
  (`CentralDeCena::mover`), que reconcilia posição e `visiveis` sob o lock e enfileira os quadros;
  a resposta ao movente é escrita fora do lock, com os quadros próprios atrás do portão,
  removendo a assimetria de `passo`/`teleportou`. O logout usa o
  `visiveis` de quem observa para remover a sessão que sai e anunciar `RemoveMob` (corrigido em
  §42 para não depender da simetria); o teste direto de posição trocada sem delta cobre esse contrato. A preparação dos dois testes de passo sem delta
  foi compartilhada; a confirmação por `CharacterLogin` repetido foi mantida como barreira de
  sincronização, não como redundância. `cargo test -p wyd-server --lib` passou com 315 testes.
- **Revisão de `multicast::mover` e teleporte (2026-12-22, `V`):** `multicast::mover` passou a calcular
  o `CreateMob` do mover dentro do bloqueio, só quando algum observador entra na vista, e só clona
  a `FilaDeSaida` do mover quando a vista do próprio mover muda; saíram o clone duplicado do
  personagem e o retorno antecipado de `alvos` vazio. `teleporte.rs` usa a mesma via
  (`CentralDeCena::mover` → `multicast::mover`), que reconcilia posição e `visiveis` sob o lock,
  escreve a resposta fora dele e libera os quadros próprios depois; não tem clone ou alocação
  desnecessária. `cargo test -p wyd-server --lib` passou com 315 testes.
- **Falha na resposta ao próprio movente (2026-12-22, `V`):** em `selecao::tratar_action` e
  `teleporte::tratar` o erro de escrita da resposta ao próprio movente era propagado por `?`
  antes de `CentralDeCena::mover`; o antigo `trocar_posicao` deixava a posição já trocada com
  `visiveis` antigo (o helper foi removido). Agora o `Result` da resposta é guardado, `mover`
  reconcilia posição e `visiveis` sob o lock, escreve a resposta fora dele e propaga o erro
  depois. Os testes de fio em `testes_visibilidade/falha.rs` fecham o escritor do
  movente e usam observador TCP real, com `Pedido` do passo/teleporte montado diretamente (sem
  socket de fio intermediário): em passo e teleporte, o handler devolve erro, o observador
  recebe `Action` e `RemoveMob`
  `OUT_OF_VIEW`, e o `Drop` da guarda não envia `RemoveMob` `LOGOUT` ao observador que saiu da
  vista. Os dois testes falharam com o retorno antecipado antigo (timeout de leitura do `Action`)
  e passaram com a correção. `cargo fmt --all -- --check`, `cargo test -p wyd-server --lib` (319
  testes), `cargo test -p wyd-server --test contrato` (21 testes) e `cargo clippy -p wyd-server
  --all-targets -- -D warnings` passaram. Sem commit/push.
- **Classificação única do delta de visibilidade (2026-12-22, `V`):**
  `dominio::visibilidade::delta_de_visibilidade` passou a receber os dois estados de
  visibilidade (`visivel_antes`, `visivel_depois`) e é a única tabela de decisão do delta;
  `visibilidade::multicast::mover` calcula `mover.visiveis.contains(id)` e
  `na_vista(destino, item.posicao)` e chama essa função, sem repetir o `match`. O comportamento
  é o mesmo: `Nenhum` continua ignorado, `Acao` só difunde, `AcaoERemover` remove dos dois
  lados e manda `RemoveMob`, e `CriarEAcao` cria dos dois lados e manda
  `CreateMob`/`PKInfo`/`Action`. `cargo test -p wyd-server --lib visibilidade` passou com 20
  testes, o contrato com 21; `cargo fmt --all -- --check` e `cargo clippy -p wyd-server
  --all-targets -- -D warnings` passaram. Sem commit/push.
- **Teste concorrente de entrega de visibilidade (2026-12-22, `V`):** o enfileiramento passou a
  ocorrer sob o lock do mapa em `CentralDeCena::registrar`, em `visibilidade::multicast::mover` e
  no `Drop` de `GuardaDeCena`, para que um passo ou logout concorrente não enfileire `Action` ou
  `RemoveMob` no observador antes do `CreateMob` ainda pendente da seleção. O teste de fio em
  `testes_visibilidade/concorrencia.rs` mantém o movido dando passos enquanto a seleção do
  entrante acontece e o movido termina a conexão; o observador confere `CreateMob` antes de
  todo `Action` e do `RemoveMob` (`LOGOUT`). O segundo teste de fio usa três sessões distintas
  ao mesmo tempo: o observador seleciona, outra sessão dá passos e uma terceira encerra a
  conexão após ver o observador em cena; o observador confere `CreateMob` do passo antes do
  `Action` e `CreateMob` da saída antes do `RemoveMob` (`LOGOUT`). `cargo fmt --all --
  --check`, `cargo test -p wyd-server --lib` (317 testes), `cargo clippy -p wyd-server
  --all-targets -- -D warnings`, o contrato (21 testes) e `make doc-build` passaram. Sem
  commit/push.
- **Concorrência com dois movimentos e duas seleções (2026-12-22, `V`):** novos testes de fio em
  `testes_visibilidade/concorrencia_movimentos.rs` e `concorrencia_selecoes.rs`, com helpers em
  `concorrencia_comum.rs`. No de movimentos, dois moventes alternam entre posições visíveis só
  para o observador C ou só para o D, sincronizados por barreira; dois leitores TCP conferem,
  por observador e por movente, `CreateMob`, `Action` e `RemoveMob` em ordem (contagens exatas
  4/6/3 para quem começa visível e 3/6/3 para quem entra depois em cada observador) e nenhum
  quadro extra. No de seleções, dois observadores são posicionados no centro e dois entrantes
  selecionam ao mesmo tempo sob barreira; cada observador recebe `CreateMob` dos dois
  entrantes, depois `Action` de cada um quando eles se movem e `RemoveMob` `LOGOUT` de cada um
  ao sair, na ordem; os entrantes conferem os `CreateMob` dos observadores e do par. `cargo fmt
  --all -- --check`, `cargo test -p wyd-server --lib` (321 testes), `cargo test -p wyd-server
  --test contrato` (21 testes) e `cargo clippy -p wyd-server --all-targets -- -D warnings`
  passaram. Sem commit/push.
- **Atualização de conteúdo (2026-12-22, `V`):** o recorte mínimo de mapas/rotas foi medido no
  cliente 7662 e entrou em `crates/wyd-db/seeds/conteudo.sql` (1 mapa `Armia`, 2 rotas recíprocas
  `0→0`, `content_source` 14, `content_version = 8`; `wyd-db/lacunas.md` §10.6); o restante do
  catálogo, a colisão `G-10`/`LCORE-15` e a leitura das rotas de `content` pelo runtime continuam
  fora desta fatia e exigem nova aprovação. Sem commit/push.
- **Posição e visibilidade atômicas no passo e no teleporte (2026-12-22, `V`):**
  `visibilidade::multicast::mover` passou a gravar `item.posicao = destino` sob o mesmo lock que
  reconcilia `visiveis`, inclusive quando não há observador afetado; `selecao::tratar_action` e
  `teleporte::tratar` deixaram de chamar `CentralDeCena::trocar_posicao` e chamam só
  `CentralDeCena::mover`, que reconcilia posição e `visiveis` sob o lock, enfileira os quadros e
  escreve a resposta ao movente fora dele, antes de propagar o erro e sem pular a reconciliação
  quando a escrita falha; a resposta ao movente usa o teto `PRAZO_DESPACHO`. O
  `destino` deixou de ser parâmetro duplicado em `CentralDeCena::mover`/`multicast::mover` e é
  derivado do alvo do `Action` autoritativo. Na primeira versão, o método
  `trocar_posicao_sem_difusao` ficou restrito a `#[cfg(test)]` para o teste de logout com posição
  trocada sem delta; ele foi removido depois (ver bullet de remoção do helper de troca de posição).
  `cargo fmt --all -- --check`, `cargo test -p wyd-server --lib`
  (321 testes), `cargo test -p wyd-server --test contrato` (21 testes), `cargo clippy -p
  wyd-server --all-targets -- -D warnings` e `git diff --check` passaram. Sem commit/push.
- **Observador sem leitura no despacho de visibilidade (2026-12-22, `V`):** novo teste de fio
  em `testes_visibilidade/despacho_lento.rs` usa `atender_com_rede` com `CentralDeCena`,
  contas e sessões compartilhadas; após a seleção, o socket do observador lento recebe um
  preenchimento não bloqueante até `WouldBlock`. O movente `teste01` teleporta de
  `(2116,2100)` para `(1044,1724)`, saindo da vista do observador saudável `teste02` e
  entrando na do lento `teste05`; o saudável confere `Action` e `RemoveMob OUT_OF_VIEW`, e o
  lento esgota o teto por destino (500 ms para dois alvos). Uma sessão concorrente mede o
  bloqueio do lock global via `ajustar_posicao`; naquela entrega, o teste exigia bloqueio
  observado >= `PRAZO_DESPACHO / 4` e tanto ele quanto a entrega <= `PRAZO_DESPACHO + 500 ms`
  (substituído pela fila por sessão, ver o bullet de escrita fora do lock global). Passou em
  3 execuções isoladas e na suíte. `cargo fmt --all -- --check`, `cargo test -p wyd-server
  --lib` (322 testes), `cargo test -p wyd-server --test contrato` (21 testes), `cargo clippy
  -p wyd-server --all-targets -- -D warnings` e `git diff --check` passaram. Sem commit/push.
- **Escrita de visibilidade fora do lock global (2026-12-22, `V`):**
  `visibilidade::multicast::mover` passou a classificar cada observador, reconciliar sob o lock a
  posição e `visiveis` e enfileirar os quadros em `visibilidade::fila::FilaDeSaida`, uma fila FIFO
  com thread própria por sessão; o lock global cobre só estado e enfileiramento, e a escrita no
  socket e o `log` ocorrem fora dele (os avisos de `entrega` são emitidos depois de soltar o
  mutex), com o mesmo teto `PRAZO_DESPACHO` por quadro e falha logada pela fila. A ordem FIFO preserva
  `CreateMob` → `Action` → `RemoveMob` por observador, inclusive com seleções, passos, teleportes e
  logouts concorrentes; o movente espera a própria resposta (portão antes dos seus quadros) e a
  confirmação dos quadros próprios fora do lock, e `registrar` espera os quadros próprios fora do
  lock. A resposta ao próprio movente é escrita fora do lock global e os deltas são enfileirados
  sob ele e escritos fora; destinos lentos ficam presos só na própria fila.
  Em `testes_visibilidade/despacho_lento.rs`, o observador sem leitura não bloqueia mais
  `ajustar_posicao` nem a entrega ao observador saudável: o teste exige bloqueio do lock global
  <= `PRAZO_DESPACHO / 4` e entrega/saudável <= `PRAZO_DESPACHO / 2`. `cargo fmt --all --
  --check`, `cargo test -p wyd-server --lib` (324 testes), `cargo test -p wyd-server --test
  contrato` (21 testes), `cargo clippy -p wyd-server --all-targets -- -D warnings` e
  `git diff --check` passaram. Sem commit/push.
- **Falha de escrita e observador sem leitura em seleção/logout (2026-12-22, `V`):** em
  `testes_visibilidade/falha.rs`, o helper `escritor_falho` (TCP encerrado, compartilhado em
  `testes_visibilidade/repo.rs`) cobre a seleção em
  `selecao_com_escritor_falho_entrega_ao_observador_saudavel` (o entrante 11 continua em cena e
  `CreateMob`/`PKInfo` chegam ao observador saudável 12) e o logout em
  `logout_com_escritor_falho_avisa_observador_saudavel` (`RemoveMob LOGOUT` da sessão 1 chega ao
  observador saudável 3, com a sessão 2 de escritor falho também em cena); a falha na resposta ao
  próprio mover em passo e teleporte permanece coberta por
  `passo_reconcilia_cena_quando_resposta_ao_proprio_mover_falha` e
  `teleporte_reconcilia_cena_quando_resposta_ao_proprio_mover_falha`. Em
  `testes_visibilidade/despacho_lento.rs`,
  `selecao_e_logout_com_observador_sem_leitura_entregam_ao_entrante` usa TCP real com o buffer do
  observador lento preenchido e exige seleção e logout <= `PRAZO_DESPACHO / 2`, conferindo
  `PKInfo` próprio, `CreateMob` e `PKInfo` do presente no entrante; o teste principal de
  teleporte com observador sem leitura continua. `cargo fmt --all -- --check`, `cargo test -p
  wyd-server --lib` (327 testes), `cargo test -p wyd-server --test contrato` (21 testes),
  `cargo clippy -p wyd-server --all-targets -- -D warnings` e `git diff --check` passaram. Sem
  commit/push.
- **Barreira e drenagem nos testes concorrentes de visibilidade (2026-12-22, `V`):**
  `testes_visibilidade/concorrencia.rs` removeu os laços de até 10.000 passos e passou a usar
  duas barreiras: `inicio` dispara os clientes juntos e `entrega` só é liberada depois de o
  movente receber `CreateMob`+`PKInfo` do observador (`EntregaDoRegistrar`) e o observador
  receber `CreateMob`+`PKInfo` do movente, provando que o `mover` só segue após a entrega de
  `registrar` e de `anunciar_entrada`. O primeiro teste mantém o logout depois da resposta final
  do movente; no segundo, o passo envia dois `Action` após a barreira e termina antes de a saída
  fechar a conexão, e o observador lê até o `RemoveMob LOGOUT` da saída, drenando todos os
  `Action` provocados pelo passo; os dois testes conferem `sem_quadro` depois do logout para
  provar que não sobrou quadro extra. O leitor/observador comum foi extraído para
  `concorrencia_comum.rs` (`Observador` com `selecionar`, `ler_quadro` e `ler_ate_logout`).
  `cargo fmt --all -- --check`, `cargo test -p wyd-server --lib` (327 testes),
  `cargo test -p wyd-server --test contrato` (21 testes), `cargo clippy -p wyd-server
  --all-targets -- -D warnings` e `git diff --check`
  passaram. Sem commit/push.
- **Passos simultâneos e passo concorrente com teleporte (2026-12-22, `V`):** novo teste de fio
  em `testes_visibilidade/concorrencia_passos_teleporte.rs`, com máquina de estados de
  visibilidade em `concorrencia_comum.rs` (`Estado` e `conferir_sequencia`), que rejeita
  `CreateMob` duplicado, `Action` antes de `CreateMob` e `RemoveMob` antes de `Action`. No teste
  de dois passos, os moventes `teste01` e `teste03` entram juntos na vista de `teste04` e saem
  juntos em duas ondas sincronizadas por barreira; o observador recebe `CreateMob` -> `Action`
  -> `Action` -> `RemoveMob` para cada um. No teste de passo com teleporte, `teste01` teleporta
  de `(2116,2100)` para `(1044,1724)` enquanto `teste02` anda de `(2120,2100)` para
  `(2100,2100)` sob barreira; o observador da origem em `(2118,2100)` recebe `Action` ->
  `RemoveMob` dos dois, e o observador do destino em `(1044,1724)` recebe `CreateMob` ->
  `Action` do teleporte, sem quadro extra. Passaram em 3 execuções isoladas e na suíte. `cargo
  fmt --all -- --check`, `cargo test -p wyd-server --lib` (324 testes), `cargo test -p
  wyd-server --test contrato` (21 testes), `cargo clippy -p wyd-server --all-targets -- -D
  warnings` e `git diff --check` passaram. Sem commit/push.
- **Fatia C alinhada e falha de `CreateMob`/despacho unificados (2026-12-22, `V`):** em
  `visibilidade/entrega.rs`, `FalhasDeCreateMob` registra a falha de `CreateMob` uma vez por lote e
  conta cada ocorrência; `tratar_criacao`/`enfileirar_criacao` atendem seleção, revelação de
  presentes e atualização da vista do mover, e `despachar_movimento` centraliza o laço por delta
  (`CreateMob`/`Action`/`RemoveMob`, contagem e envio à `FilaDeSaida`) usado por
  `multicast::mover`, sem duplicar o tratamento de falha; a ordem e os quadros de fio
  (`PKInfo` próprio/mover, sem `PKInfo` extra ao observador que entra na vista) permanecem iguais.
  Os docs de módulo de `dominio/visibilidade.rs`, `cpsock/visibilidade.rs`, `visibilidade/entrega.rs`
  e `visibilidade/multicast.rs` e a Fatia C de `lacunas.md` deixaram de dizer que `multicast::mover`
  só entrega ou fala só do teleporte, e registram a posição/`visiveis` sob o lock, a resposta ao
  movente fora do lock e a propagação de erro sem pular deltas. `cargo fmt --all -- --check`,
  `cargo test -p wyd-server --lib` (327 testes), `cargo test -p wyd-server --test contrato` (21
  testes), `cargo clippy -p wyd-server --all-targets -- -D warnings` e `git diff --check`
  passaram. Sem commit/push.
- **Helper de troca de posição removido dos testes (2026-12-22, `V`):** `CentralDeCena` não tem
  mais `trocar_posicao_sem_difusao`; `multicast::mover` continua atualizando posição e `visiveis`
  sob o mesmo lock no passo e no teleporte. O teste
  `logout_apos_mover_remove_apenas_visiveis_atuais` usa `mover_sem_resposta`: A em `(100,100)` vê
  B em `(84,100)` e não vê C em `(132,100)`; ao mover para `(116,100)`, B recebe `Action` e
  `RemoveMob OUT_OF_VIEW`, C recebe `CreateMob` e `Action`, e no logout de A só C recebe `RemoveMob
  LOGOUT`. `cargo fmt --all -- --check`, `cargo test -p wyd-server --lib` (327 testes),
  `cargo test -p wyd-server --test contrato` (21 testes), `cargo clippy -p wyd-server
  --all-targets -- -D warnings` e `git diff --check` passaram. Sem commit/push.
- **Teste de kick determinístico (2026-12-22, `V`):**
  `testes_controle::kick_encerra_so_a_sessao_alvo_e_libera_como_admin` deixou de assumir
  ordem/IDs fixos de sessão (`[11,12,13]`, `sessoes[0]`) e passou a localizar a sessão alvo e os
  IDs de `CreateMob` por `account_id` a partir do repositório de teste, comparando os `CreateMob`
  ordenados por ID nos três clientes. O helper de teste `subir_com_controle` passou a entregar o
  listener já vinculado a `servir_listener`, sem `drop`/rebind da porta efêmera. A falha
  original não foi reproduzida antes da correção; depois dela, o teste isolado passou 50 vezes,
  a suíte `testes_controle` 25 vezes e `cargo test -p wyd-server --lib` 5 vezes (327 testes em
  cada). `cargo fmt --all -- --check`, `cargo clippy -p wyd-server --all-targets -- -D warnings`,
  `cargo test -p wyd-server --test contrato` (21 testes) e `git diff --check` passaram. Sem
  commit/push.
- **Revisão dos testes e simplificações de visibilidade (2026-12-23, `V`):** helpers de escritor
  (`escritor`, `escritor_falho`) e `sem_quadro` foram centralizados em
  `testes_visibilidade/repo.rs`, eliminando duplicatas em `falha.rs`, `falha_brancos.rs`,
  `logout.rs`, `despacho_lento.rs`, `concorrencia_comum.rs` e no teste inline de
  `testes_visibilidade.rs` (286 linhas). Em `falha.rs`, os testes de resposta falha montam `Pedido`
  direto em claro, sem TCP/Runtime só para decodificar frame. Em `concorrencia.rs`, a barreira
  `entrega` exige `CreateMob`+`PKInfo` do observador no movente (`EntregaDoRegistrar`) e
  `CreateMob`+`PKInfo` do movente no observador, e os dois testes conferem `sem_quadro` depois do
  logout. Em `visibilidade/entrega.rs`, `FalhasDeCreateMob` perdeu o campo redundante `registrada`
  e `enfileirar_criacoes` deduplica os laços de `revelar_presentes` e `atualizar_vista_do_mover`;
  `anunciar_entrada` passou a usar `falhas.total()` no log `falhas_construcao` (não o número de
  observadores) e `multicast::mover` só clona a `FilaDeSaida` do movente quando a vista dele muda.
  Os docs de `visibilidade.rs`, `dominio/visibilidade.rs`, `multicast.rs`, `fila.rs`,
  `selecao.rs` e a Fatia C/§42 de `lacunas.md` foram corrigidos (incluindo coordenadas dos testes
  de `falha_brancos.rs`); `multicast::mover` mantém posição e `visiveis` sob o lock, portão dos
  quadros próprios, resposta fora do lock e confirmação; a fila drena em erro após o teto derrubar
  o socket lento. `cargo fmt --all -- --check`, `cargo clippy -p wyd-server --all-targets -- -D
  warnings`, `cargo test -p wyd-server --lib` (336), `--test contrato` (21),
  `testes_visibilidade::` 3× (33 cada), os três testes de fio 3× isolados (9/9), `controle_tls`
  (6), `e2e` (12) e `integracao` (30) sem `pg` — total 405 no inventário —, `make doc-build` e
  `pre-commit run --all-files` passaram em 2026-12-23. Sem commit/push.
- **Revisão final da Fatia C, dos testes de CPSock e do spawn (2026-12-23, `V`):**
  `multicast::mover` passou a atualizar `visiveis` do observador e do movente pelo helper único
  `atualizar_visiveis` (um só `match` de `DeltaDeVisibilidade`, com `CriarEAcao` só inserindo
  quando o `CreateMob` foi construído); `despachar_movimento` agora falha alto com `expect` se
  `CriarEAcao` chegar sem `criar_mob`, em vez de devolver contagem zero. A revisão de
  `testes.rs`/`testes_controle.rs` confirmou que `subir_com_controle` mantém o listener já
  vinculado (o TCP conecta na fila antes do accept, sem drop/rebind), que o teste de kick cobre
  o mesmo comportamento (alvo por conta, EOF, release `Admin`, `RemoveMob` nos demais e broadcast
  posterior) e que não há simplificação segura nos helpers locais de leitura de
  `CreateMob`/`PKInfo`/`RemoveMob`. `CentralDeCena::registrar` mantém posição/`visiveis` e
  enfileiramento sob o lock, resposta fora dele e espera da própria fila fora do lock;
  `GuardaDeCena` remove a sessão e só avisa quem a tem em `visiveis`. As decisões do spawn pela
  última cidade foram registradas em §43, `wyd-db/lacunas.md` §11,
  `carregamento-e-save.md`, `criacao-e-selecao-de-personagem.md`, `mundo.md` e `ameacas.md`
  e, na mesma data, implementadas (`0040_character_last_city.sql`, `last_city`,
  `dominio/cidade.rs`, `Restart` com `Action Effect=1`, `SCHEMA_VERSION=40`; prova em §43).
  `cargo fmt --all -- --check`, `cargo clippy -p wyd-server
  --all-targets -- -D warnings`, `cargo test -p wyd-server --lib` (336) e `--test contrato` (21)
  passaram; `controle_tls` (6), `e2e` (12) e `integracao` (30) sem `pg` foram reexecutados após a
  simplificação (48/48; total 405 no inventário); `git diff --check` limpo. Sem commit/push.
- **Revisão fresca da Fatia C, da fila e dos testes (2026-12-23, `V`):** o helper `passo::acao` em
  `testes_visibilidade/passo.rs` centraliza a montagem de `Action` com `ROTA` e passou a ser usado
  por `frame_action`, `falha_brancos.rs`, `logout.rs` e `testes_visibilidade.rs`; os literais
  duplicados de `Action` saíram. Os docs de `visibilidade.rs` e `visibilidade/fila.rs` e a frase da
  travessia de vista em §40 foram corrigidos: observer que entra na vista por movimento recebe
  `CreateMob`+`Action` sem `PKInfo`; o `PKInfo` após `CreateMob` vale na revelação da seleção e na
  vista do próprio movente. A revisão de `multicast.rs`/`fila.rs` não exigiu ajuste de código: a
  posição e `visiveis` continuam sob o lock, o `Portao` abre por `Drop`, o timeout desliga o socket
  e a thread da fila continua drenando inclusive `Confirmar`; um destino lento prende só a própria
  fila. As barreiras de `concorrencia.rs` provam a entrega mútua antes do segundo passo e a
  drenagem até o logout confere `sem_quadro`; `falha.rs` e `despacho_lento.rs` ficaram sem helper
  duplicado. Os três testes de fio isolados
  (`selecao_com_escritor_falho_entrega_ao_observador_saudavel`,
  `logout_com_escritor_falho_avisa_observador_saudavel` e
  `selecao_e_logout_com_observador_sem_leitura_entregam_ao_entrante`) passaram 3× (9/9). `cargo
  fmt --all -- --check`, `cargo clippy -p wyd-server --all-targets -- -D warnings` e `cargo test
  -p wyd-server` (336 lib + 21 contrato + 6 `controle_tls` + 12 `e2e` + 30 `integracao` = 405)
  passaram; `git diff --check` limpo. Sem commit/push.

## 41. Corrida por padrão: `Action.speed` fixo × derivado de `attack_run` (2026-12-21)

- **Pergunta:** vale deixar o personagem correndo por padrão, e o servidor deve usar um
  `Action.speed` fixo ou derivar a velocidade de `attack_run`?
- **Estado:** avaliação medida (`V`) e proposta (`P`); **nenhum código, teste, seed ou migration foi
  escrito** nesta rodada, e nada foi commitado/enviado. A decisão é do dono. A proposta de
  medição de `Action.speed` 4/6 no cliente real está em §41.4 (não executada).

### 41.1 O que existe hoje (`V`)

- **Fluxo atual:** `tratar_action` (`crates/wyd-server/src/adaptador/entrada/cpsock/selecao.rs:72`)
  converte `action.speed` do cliente em `velocidade` (`u32::try_from(...).unwrap_or(0)`) e a envia a
  `SessoesDoCanal::mover_personagem_com_velocidade` → `PresencaDoCanal::mover_com_velocidade` →
  `MotorDoCanal::mover_para_com_velocidade` (`porta/mundo.rs:41`, `aplicacao/sessao_persistida/mundo.rs:40`,
  `bootstrap/composicao/mundo.rs:122`), que chama
  `wyd_sim::movement::deslocamento(velocidade, 1, TERRENO_NEUTRO_BPS)`
  (`crates/wyd-sim/src/dominio/movimento.rs:30`; terreno neutro 10.000 bps → passo = `velocidade`
  por eixo). A resposta `Action` reusa `..action` (`selecao.rs:90-95`), então devolve o mesmo `speed`
  que veio do cliente. Não há teto nem validação contra `attack_run`: um cliente que envie `speed`
  maior anda mais no mesmo tick.
- **Cliente 7662 medido:** cliques no chão enviaram `Action` `0x036c` com `speed=2` e `effect=0` e
  moveram 2 unidades por clique; `R` (andar/correr) não gerou C2S nem mudou o `speed` em três
  cliques (`registro-do-cliente.md` §7.3.7, sessões 285, 286 e 287, 2026-12-21). Na sessão 286, a
  captura visual do sprite mostrou o mesmo ciclo de passada (~1,5 s) antes e depois de `R`, sem
  animação de corrida distinta; na sessão 287, o controle positivo no chat mostrou `rr` com
  `SendInput` de `R` (`0x52`), provando que a tecla chega à UI, e os três cliques mantiveram
  `speed=2`/`effect=0`, com o mesmo ciclo de passada antes e depois de `R`. Não há captura de
  `speed != 2`; `F-movimento` registra que
  `correr` não aparece como ação separada na referência (`guias-de-captura.md` §11).
- **Template e banco:** `AttackRun` é o byte de velocidade do `STRUCT_SCORE`; os 10 personagens seed
  vivos (inclusive `Aprendiz` id 4) têm `base_attack_run = current_attack_run = 82` (`0x52`, nibble
  baixo 2) em `game.character_scores`; 5 personagens de teste vivos têm 1 e 5 não têm linha de
  score (medido em 2026-12-21). `crates/wyd-db/seeds/personagens.sql:45-70` fixa 82 para os 10
  seeds; `personagens_kit_testes.rs:60` e `basemob/testes.rs:50` esperam 82.
- **Referência (OpenWYD, commit `7404db3`):** `BASE_GetSpeed` faz `AttackRun & 0x0F` e clampa 1..6
  (`Source/Code/Basedef.cpp:1250-1262`; em `3197-3204` soma `EF_RUNSPEED` e clampa 6).
  `_MSG_Action.cpp:147-155` clampa o `Speed` do cliente para `CurrentScore.AttackRun & 0x0F`
  quando maior (logo, 82 → teto 2) e registra `AddCrackError(5, 4)`; **não** força o valor quando o
  cliente envia menos. `GetAction` usa `Speed=2` em teleporte/`Effect=1` (`GetFunc.cpp:1375-1381`) e
  `Speed=6` só aparece em correção de salto/`Action3` (`_MSG_Action.cpp:162-170`) e em summon
  (`Server.cpp:3015-3017`). O Go (`tmserver/internal/handler/movement.go:28`) declara o clamp contra
  `AttackRun & 0x0F` como não reproduzido; `movement.go:171` compara `Speed` com
  `attackRunOf(e)&0x0F` só para detectar auto-walk.
- **Caminho do dado:** `PersonagemResumo.current_score.attack_run` já vem do banco no login
  (`crates/wyd-db/src/adaptador/postgres/personagem/lista.rs:31,143`;
  `crates/wyd-core/src/modelo/personagem.rs:50`) e é enviado em `CNFCharacterLogin`/`CreateMob`
  (`resposta_selecao.rs:111`), mas não é guardado em `SessaoAberta`
  (`aplicacao/sessao_persistida/erros.rs:12-26`) nem em `PresencaNoMundo::entrar`
  (`porta/mundo.rs:16` recebe só a posição). `tratar_action` só recebe `aberta`/`sessoes`.

### 41.2 Comparação das opções (`P`)

| Critério | A — `Action.speed` fixo no servidor | B — derivar de `attack_run` |
|---|---|---|
| Fórmula | `velocidade = VELOCIDADE_FIXA` (ex.: 4 ou 6) | `velocidade = clamp(current_score.attack_run & 0x0F, 1, 6)` (fiel a `BASE_GetSpeed`) |
| Efeito com os dados atuais | passo passa de 2 para o valor fixo | 82 → 2 (igual ao medido hoje); `attack_run=1` → 1; sem score (0) → 1 |
| "Correr por padrão" | sim, se o valor fixo for >2; exige escolher um número sem fonte de corrida normal | não sozinho: com 82 o resultado é 2; para correr mais rápido é preciso mudar `attack_run` no template/seed (todos 82) ou combinar buff/`EF_RUNSPEED` futuro |
| Fidelidade à referência | diverge do normal legado (2 no `GetAction`, teto 2 para 82); 6 só existe em correção/summon | segue `AttackRun & 0x0F` e o clamp 1..6 de `BASE_GetSpeed`; também cobre o teto de `_MSG_Action` |
| Cliente 7662 | S2C `Action.speed` passa a valor nunca observado (>2); aceitação/animação é `H` e exige captura `F-movimento` | hoje com 82 o S2C continua `speed=2` igual ao medido; com `attack_run` diferente (ex.: 1 nos testes) o S2C acompanha (`H` para valores não medidos) |
| Custo no código | baixo: constante em `selecao.rs` (passo e resposta) + testes; sem banco | médio: levar `attack_run` até o passo (guardar em `PresencaDoCanal`/`SessaoAberta` ou usar `PersonagemResumo` no `tratar_action`), função pura de clamp e testes de fio/presença; sem migration/seed |
| Dados/seed | não depende de `character_scores`; ignora variação por personagem/buff | requer `attack_run` correto em todo personagem (os 5 sem score virariam 1); mexer no seed se quiser >2 |

### 41.3 Recomendação e decisão pedida

- **Recomendação (`P`):** opção B (derivar de `attack_run` com o clamp 1..6) para autoridade e
  fidelidade à referência. Ela elimina a confiança no `Action.speed` do cliente e prepara
  `EF_RUNSPEED`/buff, mas **com os dados atuais (82) não deixa o personagem mais rápido**: o passo
  continua 2. "Correr por padrão" com passo maior exige decisão separada: (1) subir `attack_run`
  no template/seed (muda o score enviado em `CNFCharacterLogin`/`CreateMob` e o valor esperado nos
  testes de kit) ou (2) aprovar uma constante fixa explícita (por exemplo 4 ou 6) como desvio
  dev-only/regra própria, com captura para confirmar que o 7662 aceita `Action.speed` diferente de 2.
- **Decisão pedida ao dono:** (1) opção A ou B; (2) se B, manter o teto do `attack_run` (2 hoje) ou
  autorizar mudar `attack_run` no seed/template; (3) se A, qual valor fixo e se ele entra só como
  dev-only ou como regra; (4) se a resposta `Action.speed` deve ser o `speed` efetivo ou ecoar o do
  cliente. Sem implementação nesta rodada; sem commit/push.

### 41.4 Proposta de medição de `Action.speed` 4 ou 6 no cliente real (2026-12-21; não executada)

- **Objetivo (`P`):** medir no cliente 7662 o que muda quando ele recebe `Action` com `speed=4`
  e `speed=6` (passo, cadência e animação), comparando com o `speed=2` já medido nas sessões
  285–287. Hoje o cliente só enviou `speed=2` e o servidor apenas usa e ecoa esse valor
  (`selecao.rs:72,90-95`); não há como o cliente receber 4/6 sem mudar o valor que ele envia
  ou sem código novo no servidor.
- **Pista na referência do cliente (`V` referência, `H` no 7662):** na referência OpenWYD
  (`Projects/TMProject`, commit `754ffe18457d2fb7c9531be0d18cb01741ef390a`, 2026-12-21),
  `BASE_GetSpeed` faz `AttackRun & 0x0F` com clamp 1..7 (`Basedef.cpp:1102-1113`);
  `TMHuman::SetSpeed` guarda `g_nMyHumanSpeed = BASE_GetSpeed(&m_stScore)`
  (`TMHuman.cpp:14509-14514`); os `MSG_Action` C2S usam `g_nMyHumanSpeed`
  (`TMHuman.cpp:11931-11933, 13035-13037`; `TMFieldScene.cpp:7372, 7408, 24048`); e
  `m_stScore` recebe `pMobData->CurrentScore` (`TMFieldScene.cpp:1774`), que o servidor envia
  em `CNFCharacterLogin`/`CreateMob` a partir de `current_score.attack_run`
  (`resposta_selecao.rs:111,219,276`). O commit `7404db3` citado em §41.1 clampa 1..6; 4 e 6
  são válidos nas duas referências. **Hipótese:** mudar o nibble baixo de `attack_run` no banco
  de desenvolvimento faz o próprio cliente 7662 enviar `Action.speed` 4/6 e o servidor atual
  já move e ecoa esse valor, sem código novo.
- **Caminho recomendado — dado temporário no banco, sem código/seed/migration (`P`):**
  1. **Valores:** manter o nibble alto em 5 (ele também alimenta `BASE_GetDoubleCritical`,
     `Basedef.cpp:3064`) e usar `0x54` = 84 (speed 4) e `0x56` = 86 (speed 6), contra o controle
     `0x52` = 82 (speed 2) das sessões 286/287. Atualizar temporariamente
     `base_attack_run` e `current_attack_run` do Aprendiz (id 4) em `game.character_scores` no
     banco de desenvolvimento (`wyd-db-1`, usuário `wyd`), em transação, conferindo com
     `SELECT`; anotar o valor anterior (`V` medido hoje: 82/82, personagem em `2096/2096`,
     `version=44`).
  2. **Sessão nova por valor:** reusar o procedimento externo das sessões 286/287 (servidor
     local canal 1, probe externo fora do repo, sem alterar código do repositório). Entrar com
     `teste01`/Aprendiz e conferir no bruto S2C que `CNFCharacterLogin`/`CreateMob` levaram
     `attack_run` 84 ou 86; marcar o início da captura (`speed4-antes`/`speed6-antes`). O
     relogin é obrigatório porque o score é lido no login.
  3. **Cliques e medição:** a partir de `(2096,2096)`, dar 3 cliques no chão em `(520,340)`
     com intervalo suficiente para terminar cada animação (≥2,5 s), capturando ~64+ quadros de
     120×130 px (origem 340,195) a cada ~30–60 ms por ~2,4 s e o bruto C2S/S2C. Critério de
     aceite no bruto: C2S `Action` `0x036c` 52 B com `speed=4/6`, `effect=0`; log
     `result=passo` com deslocamento igual ao `speed` por clique; S2C `Action` 52 B com o mesmo
     `speed`.
  4. **Comparação:** usar a mesma métrica da sessão 286/287 (diferença média absoluta por
     canal entre quadros consecutivos, `>5`/`<1`, folhas de contato de 0–1500 ms) contra o
     controle `speed=2`; registrar também o tempo total, cadência e a pose/ciclo observados.
     `H` é aceita se o cliente enviar/receber 4/6 e o passo/posição e a animação mudarem de
     forma observável e reproduzível; `GetRoute` da referência usa intervalo de reenvio de
     500 ms para speed 4/5 e 100 ms para 6/7 (`TMHuman.cpp:12859-12864`), o que pode
     aparecer na cadência.
  5. **Restauração:** ao fim de cada valor (ou dos dois), voltar `base_attack_run` e
     `current_attack_run` para 82 em transação + `SELECT`; restaurar a posição do Aprendiz para
     `2096/2096` com o mesmo `UPDATE` + `version=version+1` de §39; parar a captura (`stop`,
     `verify`, `restore`) e confirmar `cliente_restaurado=True`, `arquivos_originais=True`,
     `client_changed=false`. Nada de seed, migration, servidor ou CI; bruto fora do repo; sem
     commit/push.
- **Se a hipótese falhar (`P`):** se o bruto continuar mostrando C2S `speed=2` apesar de
  `attack_run=84/86` nos pacotes de login, este caminho sem código está refutado para o 7662.
  Aí a alternativa exige nova aprovação e código: implementar a opção B de §41.2 (derivar de
  `attack_run`, clamp 1..6, e responder com o `speed` efetivo) ou um override experimental
  dev-only no servidor; nenhum dos dois entra nesta proposta.
- **Limites:** só mede o `attack_run` temporário de um personagem no banco de
  desenvolvimento; não cobre `attack_run` 1/5/7, `EF_RUNSPEED`/buff, outros personagens nem
  produção. A referência OpenWYD não prova que o binário 7662 usa o mesmo caminho até a
  medição. **Nenhum dado, código, seed, migration ou captura foi alterado nesta rodada; só a
  proposta foi registrada.**

### 41.5 Análise solicitada em 2026-12-24: referências e melhor forma (`V` referência; `H` impacto)

O dono pediu, em 2026-12-23, para analisar como as referências tratam a velocidade e se o código
atual segue o padrão do jogo original. A leitura direta da árvore C++/Go disponível em
`/tmp/w2pp_openwyd` (commit `7404db393a6983c204e471a240e387e6caaa9712`, 2026-12-18) confirma e
complementa §41.1:

- **`Source/Code/Basedef.cpp:1250-1262`** (`BASE_GetSpeed`): `Run = score->AttackRun; Run &= 15;
  if (Run < 1) Run = 1; if (Run > 6) Run = 6;` — a velocidade normal do jogador é o nibble baixo,
  limitada a 1..6.
- **`Source/Code/Basedef.cpp:3197-3206`** (cálculo de status): soma `EF_RUNSPEED` ao nibble baixo e
  limita a 6; `ProcessSecMinTimer.cpp:1945,1996,2437,2457,2478` e `CMob.cpp:902,966,1205` usam
  `BASE_GetSpeed` nas transmissões de velocidade do servidor.
- **`Source/Code/TMSrv/_MSG_Action.cpp:147-155`**: quando `m->Speed > (CurrentScore.AttackRun &
  0xF)`, aplica `AddCrackError(conn, 5, 4)`, registra `etc,diffrent movement` e rebaixa `m->Speed`
  para `AttackRun & 0xF`; não eleva quando o cliente envia valor menor. Depois disso o legado usa
  `m->TargetX/TargetY` como destino e retransmite o pacote com `GridMulticast`; não existe, ali, a
  fórmula de deslocamento por tick do nosso `wyd-sim`.
- **`Source/Code/TMSrv/GetFunc.cpp:1365-1381`**: `GetAction` monta `_MSG_Action` com `Speed = 2` e
  `Effect = 1` (teleporte/correção); **`_MSG_Action.cpp:164-171`** usa `_MSG_Action3` com `Speed = 6`
  apenas na correção de salto para longe (`> VIEWGRID`), e `Server.cpp:3015-3017` usa `Speed = 6`
  em summon. Não há `Speed = 4/6` para corrida normal do jogador no caminho lido.
- **Go (`/tmp/w2pp_openwyd/tmserver/internal/handler/`)**: `item.go:2560-2586` (`attackRunOf`)
  mantém nibble de ataque, e para jogador usa os degraus `baseAttackRun=82` (2), botas 4 e montaria
  6, clamp 1..6; `movement.go:28-43` declara o clamp de `Speed` contra `AttackRun & 0xF` como não
  reproduzido; `movement.go:171` usa `attackRunOf(e)&0x0F` apenas para detectar o auto-walk de
  botas e envia correção `Speed=6` (`movement.go:189-190`). `character.go:568` e `item.go:2531`
  publicam `AttackRun` no `CreateMob`/score.

**Código atual (`V`):** `crates/wyd-server/src/adaptador/entrada/cpsock/selecao/movimento.rs:41`
usa `action.speed` convertido diretamente (`u32::try_from(...).unwrap_or(0)`) como passo de
`wyd_sim::movement::deslocamento`, sem consultar `attack_run`, teto, piso ou crack; a resposta reusa
`..action` e ecoa o `speed` recebido. O `attack_run` já chega em
`PersonagemResumo.current_score` (`crates/wyd-core/src/modelo/personagem.rs:50`) e é enviado ao
cliente em `CNFCharacterLogin`/`CreateMob`, mas não é guardado em `SessaoAberta`/`PresencaNoMundo`.
Assim, hoje um cliente modificado consegue aumentar o passo no mesmo tick; não é a melhor forma nem
segue o teto do jogo original.

**Recomendação (`P`):** implementar a **opção B** de §41.2, em duas camadas:

1. Guardar o `attack_run` na sessão/presença e derivar a autoridade pelo mesmo cálculo de
   `BASE_GetSpeed` (`clamp(attack_run & 0x0F, 1, 6)`); com os seeds atuais `82` → 2 (não muda o
   passo medido do cliente 7662); sem score (0) → 1.
2. No `tratar_action`, clamar o `speed` recebido ao teto autoritativo (registrando/logando a
   divergência com o mesmo espírito de `AddCrackError(5,4)`), usar o speed efetivo no cálculo de
   `deslocamento` e responder com o speed efetivo em vez de `..action`. Para o padrão do legado,
   o cliente não pode elevar o valor; se o dono quiser fidelidade exata ao `_MSG_Action.cpp`, o
   valor menor enviado pelo cliente pode ser aceito (`min`), mas a recomendação é usar a autoridade
   do servidor no passo e na resposta, pois a fórmula por tick é nossa e não pode confiar no
   cliente.

**Implementação (`V` unidade, 2026-12-24):** aprovada pelo dono (PY-12) e aplicada no `wyd-server`:
novo domínio puro `dominio/velocidade.rs` (`velocidade_base` = clamp do nibble baixo em 1..6;
`velocidade_efetiva` devolve `(efetiva, divergente)`), `SessoesDoCanal` guarda o `attack_run` do
resumo ao entrar no mundo e o expõe em `attack_run_da_sessao`, `selecao/movimento.rs` registra
`resultado=movimento_speed_ajustado` quando o `speed` recebido diverge, usa a velocidade
autoritativa no `deslocamento` e responde com o speed efetivo. Testes: `dominio::velocidade` (2),
`testes_movimento` (3, incluindo speed 4→2 com 82 e speed 4→6 com `attack_run=6`), visibilidade
ajustada para speed 2, `login_com_dsn` com passo 2 e `sessao_processo_pg` com `attack_run=4`;
`cargo test -p wyd-server --lib` passou 356/356. **Pendente:** a medição §41.4 no cliente real
(`H` sobre animação/aceite do 7662) e a execução dos testes `--features pg` (e2e/sistema) contra
PostgreSQL descartável nesta rodada; a regra de menor speed do cliente não é aceita (o servidor
usa sempre a autoridade do `attack_run`). Na revisão de olhos frescos de 2026-12-24,
`velocidade_base`/`velocidade_efetiva` passaram a devolver `u8` (1..6), removendo a conversão
inalcançável com fallback na resposta, e os comentários de `PresencaNoMundo` e
`mover_personagem_com_velocidade` passaram a dizer velocidade autoritativa; `cargo fmt --all
--check`, clippy `--all-targets --all-features -D warnings` e `cargo test -p wyd-server --lib`
(356/356) verdes.

## 42. Personagens iniciais sem skills na barra e revisão de visibilidade (2026-12-22)

**Pergunta.** Por que o personagem inicial começa com skills na barra se não tem nenhuma skill? A
resposta tem três causas somadas na seleção e no seed; todas foram corrigidas e medidas no cliente
7662.

### 42.1 Barra de skills e seed Aprendiz (`V`, 2026-12-22)

- **`CNFCharacterLogin` duplicava os atalhos:** `resposta_selecao.rs` preenchia
  `cnf.short_skill[..4]` com `personagem.short_skill`; o cliente monta a barra com
  `CNFCharacterLogin.short_skill[4..16]` e `MOB.SkillBar[0..4]`. O resultado era cada atalho
  desenhado duas vezes (o Aprendiz antigo aparecia com 8 ícones em vez de 4). Correção: o cabeçalho
  fica só com `cnf.short_skill = [0xFF; 16]`; teste `cnf_nao_duplica_atalhos_no_cabecalho` em
  `testes_resposta.rs`.
- **Atalho ausente virava skill 0:** `wyd-db/.../personagem/lista.rs` usava `COALESCE(ss.slot_*, 0)`;
  personagem sem linha em `character_short_skill` enviava `0` nas quatro vagas e o cliente desenha
  qualquer byte <248 sem consultar a máscara de aprendizado. Correção: `COALESCE(..., 255)` nas
  quatro vagas; teste PostgreSQL `listar_sem_linha_de_atalhos_usa_slot_vazio_255` em
  `crates/wyd-db/tests/sistema/personagem_criacao.rs`.
- **Seed Aprendiz incoerente (achado de review):** `personagens.sql` gravava
  `learned_skill_mask=3` (dois bits, duas skills na janela `Confiança`), atalhos `[1,5,8,12]` na
  barra e 19 linhas em `character_skill`, mas não tinha skills aprendidas suficientes para os quatro
  atalhos. Com aprovação do dono, o Aprendiz passou a espelhar a criação CPSock:
  `learned_skill_mask=0`, `character_short_skill` com `255` nos quatro slots e nenhuma linha em
  `character_skill`/`character_learned_skill` (os demais personagens de teste mantêm suas skills).
  `plano-seeds-dev.md` foi atualizado (164 linhas em `character_skill`, 36 em
  `character_learned_skill`); o banco dev recebeu a mesma alteração na linha do Aprendiz (id 4), sem
  migration, e em 2026-12-23 `personagens.sql` passou a convergir banco antigo (atualiza
  `learned_skill_mask`/atalhos e apaga as linhas de skill do Aprendiz; em banco novo não muda
  valores). Todas as seções de personagem de `personagens.sql` usam a tabela temporária
  `seed_personagem` (conta, vaga e nome da linha semeada ativa), não o nome sozinho: scores,
  status, especiais/atalhos, skills, linhagem, efeitos, caos, itens, piedade de refino, guildas e
  banner também não atingem homônimo de jogador; provado em clone temporário do dev ao reaplicar
  `personagens.sql` completo com o índice único de nome removido só na cópia, dois homônimos de
  jogador (`Aprendiz` com `mask=7`, atalhos `1,2,3,4`, 3 skills e 4 linhas aprendidas; `Caçadora`
  com `mask=7`), a linha semeada do Aprendiz restaurada e a segunda aplicação idempotente
  (`40,33,33,28,29,172,40,10,15,10,323,10,8`).
  `classes.md` §1.1 e `skills.md` §6 registram o personagem novo sem skills e a barra vazia.
- **Teste de fio:** `cnf_nao_duplica_atalhos_no_cabecalho` e
  `listar_sem_linha_de_atalhos_usa_slot_vazio_255` passaram; os testes de resposta
  (`testes_resposta`) e a suíte `wyd-db/.../personagem_criacao` passaram.

### 42.2 As cinco correções de visibilidade (`V`, 2026-12-22)

1. **Checagem determinística de logout:** `CentralDeCena::aguardar_fila` (test-only) espera
   `fila.confirmar().recv()`; `testes_visibilidade/falha.rs` e `logout.rs` não usam sleep para
   provar ausência de `RemoveMob` `LOGOUT`.
2. **`Abertura` antes de `entrega::emitir`:** em `visibilidade/multicast.rs`, a abertura do
   `Portao` é criada imediatamente após `fila_mover.portao(...)` e antes do log/emissão, para a fila
   não ficar presa se o log entrar em pânico.
3. **`visiveis` só após entrega construída:** `multicast::mover` separa os deltas dos dois lados
   (`item.visiveis` para o observador e `mover.visiveis` para o movente), só marca o observador
   quando o `CreateMob` foi construído com sucesso (`contagem.criacoes == 1`) e só atualiza
   `mover.visiveis` depois de enfileirar os quadros válidos. `testes_visibilidade/falha_brancos.rs`
   cobre `CreateMob` inválido do observador e do movente.
4. **Posição após falha de resposta:** os testes `falha_de_resposta_sem_delta_atualiza_posicao`,
   `falha_de_resposta_so_acao_atualiza_posicao` e `falha_de_resposta_criar_e_acao_atualiza_posicao`
   conferem com `ajustar_posicao` que o movente ficou em `(105,100)`, `(110,100)` ou
   `(116,100)` conforme o ramo (base `(100,100)` em `falha_brancos.rs`).
5. **Logs de construção × entrega:** `aviso_de_falha` virou `result=visibilidade_construcao_falhou`;
   os resumos usam `falhas_construcao=`; `FilaDeSaida::nova(sessao, escritor)` registra falha de
   escrita assíncrona como `result=visibilidade_entrega_falhou sessao=... falhas_entrega=... erro=...`.
   Os `falhas=0` falsos de `visibilidade_pk_proprio` e `visibilidade_saida` saíram; as citações
   antigas deste documento foram atualizadas para o campo atual.

**Correção de review aprovada pelo dono:** `registrar` só insere a sessão no `visiveis` dos
presentes depois de construir o `CreateMob` do entrante com sucesso (e só inclui no `visiveis` do
entrante os presentes cujo `CreateMob` foi construído); `GuardaDeCena` agora notifica as sessões cujo
`visiveis` contém a sessão que sai, em vez de percorrer `saida.visiveis`. Os testes
`registro_com_create_invalido_nao_marca_visibilidade_nem_avisa_logout` e
`logout_nao_avisa_quem_nao_recebeu_create_do_que_sai` em `testes_visibilidade/logout.rs` cobrem
registro e logout assimétricos.

### 42.3 Testes, cliente e limites (`V`, 2026-12-22)

- **Testes:** `cargo test -p wyd-server --lib visibilidade` passou com 35 testes;
  `cargo test -p wyd-server --lib` passou com 336; `cargo test -p wyd-server --test contrato` passou
  com 21; `cargo test -p wyd-db --lib` passou com 122; com
  `WYD_DB_TEST_URL=postgres://wyd:troque-aqui-dev@127.0.0.1:5432/wyd`, o alvo `sistema` filtrado em
  `personagem_criacao` passou com 2; `cargo test -p wyd-db --test contrato` passou com 17;
  `cargo clippy -p wyd-server -p wyd-db --all-targets -- -D warnings` e `cargo fmt --all -- --check`
  passaram. `pre-commit run --all-files` passou em todos os hooks; para o `rust-lint`/`rust-build` do
  workspace, o dublê `PresencaFalsa` de `crates/wyd-bots/tests/jogo/suporte.rs` passou a implementar
  `posicao`/`teleportar` (métodos já exigidos por `PresencaNoMundo`, sem supressão de lint).
- **Cliente 7662 antes do seed:** na sessão `skill-20261222-215106` (evidência
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\skill-20261222-215106`), o Aprendiz ainda mostrou 4
  ícones (não mais 8 duplicados) e a janela de skills mostrou 2 skills aprendidas (`Confiança`).
- **Cliente 7662 depois do seed:** sessão `skill-20261222-220559`, evidência
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\skill-20261222-220559`; ficha `completa=True`,
  `motivo=stop`, `verify=0`, `restore=0`, `cliente_restaurado=True`, `arquivos_originais=True`,
  certificado do bruto `ffe0c10ffca625935d23b20bb8b2e6bff59a4fd0efb58b8e7f328ab045884029`.
  `05-mundo.png` mostra a barra inferior sem nenhum ícone; `06-skill.png` mostra a janela
  `Técnicas` com as grades vazias (o diálogo `Informação` do NPC na frente não contém skill). O
  banco dev confirmou Aprendiz id 4 com `learned_skill_mask=0`, atalhos `255/255/255/255`, 0 linhas
  em `character_skill` e 0 em `character_learned_skill`.
- **Limites:** o probe do cliente é externo ao repositório (script temporário em
  `%LOCALAPPDATA%\Temp\probe-skill3.ps1`), fora de `wyd-ops`; as sessões não são capturas aceitas e
  seguem sem segunda leitura independente/golden. Não houve alteração de CI, gate, migrations,
  `wyd-ops`, commit ou push.

## 43. Spawn pela última cidade: decisão aprovada e implementada (2026-12-23)

**Pergunta.** A entrada em cena deve usar o spawn da última cidade visitada em vez da posição
salva? **Estado:** aprovado pelo dono (`D1=A, D2=A, D3=A, D4=A, D5=T1`) e implementado em
`wyd-server`/`wyd-db`/`wyd-protocol`; sem commit/push. Medição e alternativas em
`planejamento-0.1.0/wyd/sistemas/ameacas.md` (`B6`) e
`planejamento-0.1.0/wyd-db/docs/specs/fluxos/carregamento-e-save.md`. Pacote:
[`docs/decisoes-spawn-ultima-cidade.md`](docs/decisoes-spawn-ultima-cidade.md).

| Decisão aprovada | Escolha | Alternativa recusada | Dono |
|---|---|---|---|
| Persistência de `last_city` (D1) | **A:** coluna `last_city SMALLINT NULL CHECK (last_city BETWEEN 0 AND 4)` em `game.character`, migration `0040_character_last_city.sql`, `SCHEMA_VERSION=40`, porta C4 e `PersonagemResumo` | derivar de `pos_x/pos_y` no login; perde a última cidade quando o personagem sai para campo/dungeon | `wyd-db` + produto |
| Fonte dos dados das cidades (D2) | **A:** tabela pura em `dominio/cidade.rs` com as 5 zonas fixas (`0 Armia` a `3 Nippleheim` e `4 Noatum` como castelo/zona de teleporte), `CityLimit` de todas e spawn de nascimento só `0..=3` (revisão 2026-12-25) | `content`/`game.city`, que não tem coordenadas nem a 5ª cidade | `wyd-server` + arquitetura |
| Jitter do spawn (D3) | **A:** ponto-base `CitySpawnX/Y` sem aleatoriedade nesta fatia | jitter imediato com RNG injetável | `wyd-server` + produto |
| Escopo do `Restart` (D4) | **A:** reposicionar no spawn da última cidade de nascimento (fallback posição → Armia) e responder `Action Effect=1`; HP/score/`SendEtc` e clã/capital ficam fora | copiar o legado completo, que depende de morte/HP que o servidor atual não tem | `wyd-server` + produto |
| Gatilho de `last_city` (D5) | **T1:** passo (`Action`) ou teleporte aceito dentro de um `CityLimit` atualiza a última cidade; persiste no release via C4/checkpoint | `ChangeCity`/`T2` ou somente release/`T3` | `wyd-server` + produto |

**Revisão (2026-12-25):** o dono excluiu Noatum (`4`) do spawn/retorno de personagem. As 5 zonas (`CityLimit`) e o `CHECK 0..4` da `0040` continuam para detecção/teleporte e dados legados; só `0..=3` nascem e recebem `Restart`, e o passo/teleporte dentro de Noatum não grava `last_city=4`. Regra e testes unitários ajustados (`V`); testes PostgreSQL foram atualizados para a regra (`P` de execução nesta rodada).

**Revisão (2026-12-26):** o spawn base de Armia (`0`) foi confirmado no cliente real 7662 em `(2096, 2096)` (em frente à casinha), substituindo `(2086, 2093)` da referência OpenWYD (`H`). Em `(2096, 2096)` o Aprendiz aparece na praça e o primeiro passo saiu de `2096,2096` para `2096,2094`; em `(2086, 2093)` fica junto ao monumento luminoso e o clique não gerou passo. O `BaseMob` do cliente 7662 também usa `SPX/SPY=2096/2096`. Evidências reais (`V`): `C:\Users\Canta\AppData\Local\WYD\automacoes\evidencias\spawn-armia-2096-20261225-2052` (capturas `cliente-a/05-mundo.png`, `06-passo.png`) e `...\spawn-armia-20261225-2046`. Código e testes de Armia ajustados; os demais spawns e `CityLimit` seguem da referência (`H` para o cliente 7662).

**Captura real de D4 (`V`, 2026-12-23):** sessão `restart-d4-140110`, ficha
`completa=True motivo=stop verify=0 restore=0 cliente_restaurado=True arquivos_originais=True`,
SHA bruto `9d677884042da4913e962fd446169866741935cf96ec3e207942925e6c128b0a`; evidências em
`C:\Users\Canta\AppData\Local\WYD\automacoes\evidencias\restart-d4-20261223-140110` e bruto em
`C:\Users\Canta\AppData\Local\WYD\automacoes\sessoes\restart-d4-140110\capture.wydcap` (fora do
repositório). O único C2S relevante é `C2S[7] 12 B type=0x0289 id=329 kw=0x83 ck=ok tick=28583`:
`MSG_STANDARD` header-only, `Size=12`, `Type=0x0289`, `ID=client_id`, `ClientTick` do cliente,
plain `0c0083cc89024901a76f0000`. O cliente envia o frame ~5 s depois de "Confirmar" no diálogo
"Retornar para a cidade?" (msgbox id 11) e fica aguardando a ação do servidor; o S2C da captura
terminou em `0x0165` sem resposta ao `Restart`.

**Repetição pós-handler/seed (`V`, 2026-12-23):** sessão `restart-d4-152824`, ficha
`completa=True motivo=stop verify=0 restore=0 cliente_restaurado=True arquivos_originais=True processos_limpos=True`,
SHA bruto `f41c733b60da165fce8374a1bba302d649f8c386fc13e306c3b2a1bb9235a277`; evidências em
`C:\Users\Canta\AppData\Local\WYD\automacoes\evidencias\restart-d4-20261223-152824` e captura em
`...\sessoes\restart-d4-152824\capture.wydcap` (fora do repositório). Banco temporário `wyd_captura`
(clone do dev + `0040`) com `last_city=4` (Noatum) e posição salva anterior `2104,2080` (Armia):
entrada em `1050,1706` (spawn de Noatum pela regra anterior à revisão de 2026-12-25); C2S `Restart` de 12 B `type=0x0289 id=324 kw=0xe3
tick=27917`; S2C `Action` de 52 B decodificado como `pos_x=1050 pos_y=1706 effect=1 speed=2
target_x=1050 target_y=1706 route=0`, com log `result=restart`. O ambiente temporário foi removido
e o dev `wyd` recebeu depois a `0040` pelo runner (ledger 40). Detalhes em
[`docs/decisoes-spawn-ultima-cidade.md`](docs/decisoes-spawn-ultima-cidade.md) §9.

**Implementado:**

- `wyd-protocol`: payload `Restart` header-only de 12 B (`payload/restart.rs`), exportado em
  `payload/mod.rs`/`lib.rs` e `declared_len(Opcode::Restart) = Some(12)`.
- `wyd-server`: `dominio/cidade.rs::cidade_de_retorno/spawn_de_retorno` (última cidade de
  nascimento → cidade de nascimento da posição atual → Armia),
  `PresencaNoMundo::ultima_cidade`/`registrar_ultima_cidade`,
  `CheckpointPostgres::ultima_cidade`, semeação da `last_city` persistida em
  `SessoesDoCanal::entrar_no_mundo`, `SessoesDoCanal::reiniciar_personagem`, handler
  `cpsock/restart.rs` chamado em `selecao.rs`.
- `wyd-db`: migration `0040`, C4 `SaveCharacterPosition` aceita `last_city` opcional, leitura em
  `PersonagemResumo`, `CHECK` 0–4/NULL; `SCHEMA_VERSION=40` (ledger 40).
- Testes: payload/decode/`declared_len`; `spawn_de_retorno` e fallbacks; `reiniciar_personagem`;
  handler com sessão/personagem, corpo inválido e posição final; visibilidade com segundo cliente
  (`Action Effect=1` + `RemoveMob`); D1/D5 em C4/checkpoint/migration. A matriz PostgreSQL 17
descartável de 2026-12-23 passou `wyd-server --features pg --test sistema` 20/20 e
  `login_com_dsn` 1/1, `wyd-db` sistema 77/77, `runner` 8/8, `reversibilidade` 3/3, `provision` 2/2
  e `wyd-admin --features pg --test sistema` 97/97.

**Limites:** o `Restart` automático de 180 s é regra de produto de 2026-12-28 (`V` no servidor)
e o gatilho real no cliente 7662 segue `H`; o handler atende o frame do diálogo manual pós-morte. `ChangeCity` (`0x0291`) continua apenas log e não é fonte de
cidade. Armia (`0`) tem spawn `(2096, 2096)` validado no cliente 7662 em 2026-12-26 (`V`); os demais
valores de `CityLimit`/spawn das 5 cidades seguem a referência OpenWYD (`H` para o cliente 7662
fora o frame de `Restart`). A posição atual (`pos_x`/`pos_y`) e a Gema Estelar
(`recall_x`/`recall_y`) continuam separadas de `last_city`.

**Dados da referência (`V` referência; `H` cliente 7662):** a referência OpenWYD usa 5 cidades
fixas, com `CitySpawnX/Y` e `CityLimitX1/Y1/X2/Y2` em `g_pGuildZone`:

| ID | Cidade | Limites `CityLimit` (inclusivos) | Spawn base |
|---:|---|---|---|
| 0 | Armia | `2052..2171 × 2052..2163` | `(2096, 2096)` (`V`, cliente 7662) |
| 1 | Azran | `2432..2675 × 1672..1767` | `(2494, 1707)` |
| 2 | Erion | `2448..2476 × 1966..2024` | `(2453, 2000)` |
| 3 | Nippleheim | `3605..3690 × 3090..3260` | `(3652, 3122)` |
| 4 | Noatum | `1036..1072 × 1700..1760` | `(1050, 1706)` (referência; não usado como spawn/retorno desde 2026-12-25) |

- `ChangeCity` (`0x0291`) continua apenas log; o `parm` não é fonte de cidade.
- O `Restart` (`0x0289`) agora tem payload, handler, teste e resposta `Action Effect=1`; a
  implementação não substitui `pos_x`/`pos_y` nem `recall_x`/`recall_y`.

## 44. Revisão de 2026-12-23: e2e com PIN, recuperação sob interrupção e automação (2026-12-23)

**Estado:** revisão executada em 2026-12-23; sem alteração de CI e sem commit/push nesta rodada.
Achados registrados em [`testes-analise.md`](../../../testes-analise.md) §5 (automação) e §7/§14.

- **`login_com_dsn` com a conta semeada que tem PIN (`V`):** o e2e passou a ler o PIN de
  `WYD_SERVER_LOGIN_PIN` somente quando `game.account.pin_hash IS NOT NULL` e envia
  `AccountSecure` antes da seleção; sem o PIN, retorna sem rodar e não altera o banco. O
  `frame_pin` ficou compartilhado em `tests/suporte/login_comum.rs` (também usado por
  `pin_processo_pg.rs` e `pin_sem_log.rs`) e `ler_resposta` passou a ter timeout de leitura de
  10 s. Execução: `cargo test -p wyd-server --features pg --test e2e login_com_dsn` contra
  PostgreSQL 17 descartável e dois servidores reais, conta `teste01` com PIN semeado; resultado
  `1 passed, 0 failed`, logs `event=pin result=ok account=teste01 mode=conferido change=0` nos
  dois canais, banco depois com `pin_hash_configurado=true` e `sessões_restantes=0` (o hash não
  foi zerado). Evidência: `C:\Users\Canta\AppData\Local\WYD\automacoes\evidencias\e2e-login-pin-20261223-200208`.
- **Recuperação sob interrupção real (`V`):** o exercício (orquestrador temporário fora do repo,
  removido ao fim) subiu PostgreSQL 17 descartável com 40 migrations e 7 seeds e o canal 2 em
  `127.0.0.1:18282`/health `127.0.0.1:17102`, executando pelo `executar.sh`. O `Restart` foi
  interrompido com `SIGINT` no meio da execução, com estado ativo e `WYD`/`WYDLauncher`/ECAP/CLI
  vivos (`wrapper_rc=130`, `pronto=True`); a recuperação automática encerrou os processos,
  restaurou os três arquivos originais do cliente A, removeu `restart-ativa.json`, parou o relay,
  fechou a captura (`ficha` com `Completa=false`, `Motivo=stop`) e o ambiente temporário foi
  removido. A visibilidade foi interrompida com `SIGTERM` no meio do login/PIN do cliente A, com
  as duas sessões de captura ativas (`wrapper_rc=143`, `pronto=True`); os dois clientes A/B
  voltaram aos hashes originais, sem processos, estado, relay ou pidfile, sessões fechadas e
  container/temporários removidos. Evidência final:
  `C:\Users\Canta\AppData\Local\WYD\automacoes\evidencias\recuperacao-interrupcao-20261223-204124`
  (`restart-antes.txt`, `restart-verificacao.txt`, `visibilidade-antes.txt`,
  `visibilidade-verificacao.txt`, logs/rc dos wrappers e `servidor-ao-fim.log`).
- **Defeitos corrigidos pela revisão:** o `recuperar()` do `executar.sh` testava um caminho
  Windows com `[[ -f ]]` dentro do WSL (sempre falso), então a recuperação automática não rodava;
  passou a testar o caminho WSL e a chamar o PowerShell com o caminho Windows. Em
  `Invoke-WydRecuperacaoEstado`, o comando de parada do relay usava dupla interpretação de `$` e
  redirecionamento do PowerShell, e não parava o relay; foi corrigido para string literal e
  `sh -c`, e a falha de parada agora marca `Ok=false` (preserva o estado). Prova isolada com relay
  ativo: `RECUPERACAO_RESTART ok=True processos_restantes=0 relay_parado=True`, pidfile removido,
  relay morto e estado removido; os três hashes de A permaneceram originais.
- **Automação consolidada:** `visibilidade/validar-dois-clientes.ps1` passou a reutilizar
  `comum/wyd-dois-clientes.ps1` (remoção de ~1.080 linhas duplicadas), os wrappers de recuperação
  viraram camada fina sobre `comum/wyd-comum.ps1::Invoke-WydRecuperacaoEstado`, prints de
  depuração e função morta saíram, e a navegação do teleporte ficou simplificada. A análise de
  PS1 × Python e os achados residuais estão em `testes-analise.md` §5; o raio-x de testes está em
  `testes-analise.md` §2 e §14. O `executar.sh` e os `.ps1` seguem com sintaxe validada (`bash -n`, parser
  PowerShell 5.1 `PS_CHECK erros=0`).

## 45. Retomada das implementações: cidade viva (NPCs e lojas) e mapa do loop (2026-12-27)

**Estado:** decisão do dono registrada em 2026-12-27 (`GAP_INVENTORY.md` §Revisão de 2026-12-27); frente 1
(“cidade viva”) em andamento, com os itens 1–2 entregues em 2026-12-27 (leitura de `content.npc_definition`/`npc_template`
no mapa 0, validação de SHA-256 pelo asset embutido e `CreateMob` de NPC em Armia) e os itens 3–4 entregues
em 2026-12-27 (`REQShopList`/`ShopList` de `content.npc_shop_item`, diálogo mínimo e `Buy`/`Sell` com
preço-base/override e transação atômica; `merchant=2` abre o baú da conta com `UpdateCargoCoin` +
`SendItem`; movimentação do baú com `TradingItem`/`Deposit`/`Withdraw`/`CloseCargo`); testes verdes;
`H` até a captura 7662. A frente 5 (diálogo/quest dos treinadores `merchant` 36/40/41 e do chefe
`merchant` 100 do Campo de Treinamento) foi entregue em 2026-12-27; testes verdes; `H` até a captura
7662. Sem commit/push e sem alteração de CI.

### 45.1 Decisões do dono

| Decisão | Escolha |
|---|---|
| Escopo do marco | loop jogável completo na `0.1.0` (`G-01`–`G-17` no loop) |
| Primeira frente | cidade viva: NPCs + lojas |
| Sem captura 7662 (`H`) | portar semântica/layout do OpenWYD (`/tmp/w2pp_openwyd`, commit `7404db3`) e do `Basedef.h`, marcar `H` e validar no cliente quando houver sessão |
| "Todas as raças" | 4 classes + 12 linhagens + transformações (Arch/Celestial/Subcelestial/God2) |
| Fonte de NPCs/lojas | `content` como fonte única, conferida contra o OpenWYD/7662; divergência entra por migração/seed |
| Aceite da 1ª etapa | cliente 7662 completa o Campo de Treinamento do início ao fim |
| Working tree | sem commit (a revisão anterior continua sem commit) |

### 45.2 Frente 1 — cidade viva (NPCs e lojas)

**Dados e assets (o bloqueio principal foi resolvido):**

- Os blobs de 816 B (`STRUCT_MOB`) dos NPCs não estavam no repositório: `content.npc_template` guarda só
  `file_name`/`source_size`/`sha256` (“nenhum consumidor da 0.1.0 lê o binário”). Foram recuperados de
  `4a53d027:internal/migrations/seed_npc_template.up.sql` (objeto `764c01a5`, 1.991 linhas) e gravados em
  `crates/wyd-server/assets/npc/templates.bin` + `templates.tsv` (`template_name`, `file_name`, `offset`,
  `length`, `sha256`): 1.983 blobs, um por linha atual de `content.npc_template`, SHA-256 conferido em
  1.983/1.983; os 8 aliases fora da tabela ficam de fora. Fica como asset do servidor (mesmo padrão de
  `crates/wyd-server/assets/basemob/`, recuperado de `4a53d027` para as 4 classes) e o `sha256` é validado
  contra `content.npc_template` ao carregar. O schema não muda nesta rodada.
- `content.npc_definition`: 6.109 linhas após a limpeza de 2026-12-31 (6.100 do insumo − 4 Skillmasters duplicados fora de Armia + 11 `custom` 6301–6311 do Campo de Treinamento + 2 `custom` do Arch 6312–6313 pela `0043`),
  6.095 com `generator_index`; 545 NPCs com loja (`merchant` 1: 89 NPCs/1.090 linhas; `merchant` 19: 4/96).
  Os treinadores do Campo de Treinamento são `merchant` 36/40/41 (NPCs 6301–6303) e o chefe 6304 é `merchant`
  100: não são loja, e o diálogo/quest deles entra na frente 5. Os demais códigos de `merchant` sem handler
  ficam sem interação até a frente correspondente. O spawn filtra `enabled` e `map_id`; `generator_index`
  fica no DTO/modelo para o gerador/respawn posterior (filtrar por ele excluiria as lojas da cidade e os 12 NPCs
  `custom` do Campo de Treinamento, incluindo os treinadores 6301–6311).
- `content.npc_shop_item`: 6.608 linhas; 1.186 em 93 NPCs com `merchant IN (1, 19)`; 175 linhas sem item no
  catálogo e 1.987 apontam item com `base_price = 0` (preservar a posição dos slots; item fora do catálogo
  não é comprável).
- `content.map_definition` só tem `map_id = 0` (`Armia`, spawn `(2096, 2096)`); o Campo de Treinamento
  (NPCs 6301–6311) e os treinadores estão nesse mapa — a frente 1 não depende do catálogo completo.

**Caminhos de trabalho (ordem sugerida):**

1. **Leitura de conteúdo no servidor:** porta/adaptador PostgreSQL para `content.npc_definition` + `content.npc_template`
   (mapa 0, `enabled`, posição, `route_type`, `merchant`, `generator_index`, `display_name`), com `npc_template`
   carregado de `assets/npc/` e `sha256` conferido contra o banco; erro tipado e fail-closed no boot (padrão
   de `bootstrap/composicao` e `bootstrap/presenca`).
2. **Spawn e cena:** criar NPC como entidade de cena com ID fora do espaço de jogador (`>= MAX_USER`, como
   `world/npc.rs` do histórico), `CreateMob` para os presentes na vista e `RemoveMob`/`NoViewMob` ao sair;
   NPC parado por padrão (rota/patrulha pode vir depois, sem bloquear loja). Campos do `CreateMob` de NPC
   (nome, `Merchant`, score, `Carry`) conferidos contra o `GetCreateMob`/OpenWYD e o 7662 (`H` onde faltar
   captura).

   **Entrega dos itens 1–2 (2026-12-27):** `wyd-db::core_repository` lê `content.npc_definition` habilitado do
   mapa 0 e todos os hashes de `content.npc_template`; `porta::npc::FonteDeNpcs` + `saida::postgres::NpcsPostgres`
   ligam o banco ao caso de uso `aplicacao::conteudo_npc::carregar_mapa`. `dominio::npc` embute
   `assets/npc/templates.{tsv,bin}` por `include_bytes!`, confere o cabeçalho/faixas/tamanho 816 e valida o
   SHA-256 de todas as 1.983 linhas do banco contra o manifesto e o blob; template ausente, hash divergente,
   blob inválido, posição fora de `0..=4095`, `merchant` fora de `0..=255`, nome fora do CP1252 ou falta de ID em
   `MAX_USER..MAX_MOB` (1000..24999) são `ErroNpc` tipado (nome e `merchant` validados no preparo do domínio). O boot com DSN é fail-closed (`montar_completa`/`preparar_persistencia`); sem DSN o
   servidor segue sem NPCs. Os NPCs ficam em `CentralDeCena` (não no `Mundo` do `wyd-core`): a seleção envia
   `CreateMob` dos NPCs na vista após revelar os jogadores presentes, e passo/teleporte envia `RemoveMob`
   (`OUT_OF_VIEW`) de quem saiu e `CreateMob` de quem entrou, na ordem de `id` (`mob_id` determinístico a partir
   de 1000). `CreateMob` de NPC: `mob_name` CP1252 truncado/NUL sem PK, `merchant` de `npc_definition` (autoridade
   de `content`; divergência em 7 linhas contra o `CurrentScore.Merchant` do template — 6301–6304, 6305, 6309,
   6311 — fica `H`), demais campos do `CurrentScore@92`, `equip[16]` = `Equip[i].sIndex` cru, `chaos_rate` = 75
   (CP neutro, como o `world/scene.rs` antigo; `H`), `create_type` = `CREATE_NORMAL` e `Ac` do template (o C++
   `GetCreateMob` força `Ac=1`; OpenWYD e o Rust antigo mantêm o do template — `H`). `Carry[64]` é decodificada no
   template para teste/futuro, mas a loja usará `content.npc_shop_item`. `NoViewMob` é C→S e fica para a loja.
   Testes: domínio (manifesto 1.983, parse de Acessorios/FirstTrainer/Ferreiro, hash/template/posição/ID),
   aplicação com `FonteDeNpcs` falsa, boot fail-closed com DSN inalcançável e CPSock em loopback (seleção, passo
   e teleporte com NPCs na vista/fora dela); `cargo test -p wyd-server --lib` (370), `--test contrato` (21),
   `cargo test -p wyd-db --lib` (122) e `--test qualidade` (3) verdes.
3. **Loja (`G-08`):** handler `_MSG_REQShopList` (0x027B) → `_MSG_ShopList` (0x017C) montado de
   `content.npc_shop_item` (27 slots; `merchant=1` → `ShopType=1`; `merchant=19` → `ShopType=3`;
   `merchant=2` → baú; `merchant=100` → quest). Os treinadores do Campo de Treinamento usam `merchant`
   36/40/41 e o chefe usa 100: eles não abrem loja e o diálogo/quest deles entra na frente 5; os demais
   códigos de `merchant` sem handler ficam sem interação até a frente correspondente. **Divergência a corrigir:** o
   comentário de `wyd-protocol/src/payload/comercio.rs` diz que o legado grava `ShopType=0` para loja de
   NPC, mas `_MSG_REQShopList.cpp:51-55` (referência, `V`) envia `1` para `Merchant==1` e `3` para `19`;
   confirmar no 7662 e marcar `H` no que não tiver captura.
   `_MSG_Buy` (0x0379) e `_MSG_Sell` (0x037A): só `merchant=1` e NPC na vista (Chebyshev `<= NoViewRange`;
   fora da vista fecha a loja); compra valida saldo e slot livre, repõe slot ocupado com `SendItem` (resync),
   debita e entrega na mesma transação, responde `Buy` (novo `Coin`) + `UpdateEtc` + `SendItem` nessa ordem;
   venda valida `myType` (equip 1..15, carry, cargo; `Equip[0]` nunca vendido), recusa `EF_VOLATILE`,
   credita e limpa o slot (`Sell` + `UpdateEtc` + `SendItem` vazio), reenvia equipamento se vender peça
   vestida. Preço: `content.item_catalog.base_price` ou override global de `game.item_price` (tabela vazia;
   PK composta até a migração `0041` planejada em `wyd-db/lacunas.md` §9.1); venda `price/4`, `/2` se
   `>10000`, `2/3` se `>5000` (`H` até captura 7662). Persistência de moeda/item no mesmo commit da UoW
   (C4), com teste de concorrência.
4. **Diálogo:** `MSG_Dialog*`/`MessagePanel`/`_MSG_Quest` conforme OpenWYD (`_MSG_Quest.cpp` e
   `newbiequest.go`). Para NPCs de loja, o diálogo mínimo entra na frente 1; o diálogo/quest dos
   treinadores (`merchant` 36/40/41) e do chefe (`merchant` 100) do Campo de Treinamento entra na
   frente 5.    **gap:** o texto de diálogo não está em `content` nem no repositório — extrair a fonte do
   OpenWYD/7662 e registrar `H` até a captura.

   **Entrega dos itens 3–4 (2026-12-27):** `wyd-db::core_repository::npcs_do_mapa` também lê
   `content.npc_shop_item` dos NPCs habilitados do mapa (`ItemLojaBanco`); `dominio::npc::loja` valida
   `slot` 0..26, `item_index` em `1..=32767`, `quantity` 1..=255, efeitos em `u8` e slot duplicado
   (`ErroNpc::LojaInvalida`) e monta o item de 8 B (`sIndex` i16 + 3 pares; `quantity > 1` vira
   `EF_AMOUNT` 61 no primeiro par livre, `H` até captura 7662); `slot` é o índice posicional de
   `MSG_ShopList` (sem remapear para `Carry[0..8]/[27..35]/[54..62]`, `H`). O CPSock trata
   `_MSG_REQShopList` (`0x027B`) em `selecao::loja`: exige personagem em cena, decodifica
   `ReqShopList` (16 B), exige alvo em `MAX_USER..MAX_MOB` e usa o `merchant` de `npc_definition`:
   `merchant=0` (ou alvo em faixa sem NPC, como o `pMob` zerado do C++) recebe `MessagePanel`
   "Este NPC não é um mercante."; `merchant=1` abre `ShopList` `ShopType=1`; `merchant=19` abre
   `ShopType=3`; os demais códigos (treinadores 36/40/41, chefe 100 etc.) ficam sem resposta até a
   frente 5. Para `merchant` 1/19 na vista (Chebyshev ≤16; fora da vista ou sem posição não responde),
   o servidor envia `MessageChat` com `HEADER.ID` do NPC (forma de `SendSay`) com a fala mínima do asset
   versionado `assets/npc/loja_dialogo.tsv` (CP1252, ≤128 B) e depois `ShopList` (`HEADER.ID = 30000`,
   `Tax = 0`; `H` — o C++ só envia `ShopList`, sem fala). O comentário de `comercio.rs` foi corrigido
   para `ShopType` 1/3. `Buy`/`Sell` e `merchant=2` (baú) continuam pendentes do item 3. Testes:
   domínio (ordenação por slot, `ShopList` por merchant, `EF_AMOUNT`, recusas de faixa/duplicado, asset
   de diálogo), aplicação (loja no `NpcPronto`) e CPSock em loopback (loja comum/especial, painel de
   não mercante mesmo fora da vista, alvo fora da faixa/fora da vista/merchant sem loja ignorados,
   pedido antes da seleção); `cargo test -p wyd-server --lib` (378) verde. Bordas de `ShopList` em
   `testes_visibilidade/loja_bordas.rs` (3 testes em loopback): loja sem itens envia os 27 slots
   zerados; `quantity > 1` com os três pares de efeito ocupados preserva os efeitos e não acrescenta
   `EF_AMOUNT`; `item_index=256` serializa `sIndex` em dois bytes (`00 01`).

   **Entrega de `Buy`/`Sell` (2026-12-27):** o CPSock trata `_MSG_Buy` (`0x0379`) e `_MSG_Sell` (`0x037A`)
   em `selecao::{comercio,compra,venda}`. `Buy`: `target_inven_pos` é o slot posicional `0..26` da loja e
   `my_inven_pos` é o carry `0..63` (`H`); preço de compra = override `buy_price` ou
   `content.item_catalog.base_price`; saldo insuficiente responde painel "Não possui gold suficiente.";
   slot ocupado reenvia o item (`SendItem`) sem debitar; item fora do catálogo/slot vazio é silêncio;
   alvo fora de `MAX_USER..MAX_MOB` e bounds inválidos são silêncio; `merchant != 1` responde painel
   "Pode comprar itens apenas do mercador."; fora da vista envia `CloseShop`. Respostas: eco `Buy` com
   novo `Coin` (`ID 30000`), `UpdateEtc` (48 B, `ID` do cliente) e `SendItem` do carry (`ID` do cliente).
   `Sell`: `my_type` 0/equip `1..15`, 1/carry `0..59`, 2 (cargo) e demais são silêncio (`cargo` fica `H`);
   itens 3193/3194/747, vazio, fora do catálogo e alvo inválido são silêncio; volátil (`EF_VOLATILE`,
   detectado pelo slug `ef_volatile` em `effect_names`) responde painel "Poções não podem ser vendidas.";
   `merchant != 1` responde painel "Possível vender somente para comerciantes."; fora da vista envia
   `CloseShop`; crédito satura em `2_000_000_000`; preço de venda = override `sell_price` ou fórmula
   `price/4` (`/2` se `>10000`, `2/3` se `>5000`, `H`). Respostas: eco `Sell` com o payload original
   (`ID 30000`), `SendItem` do slot limpo (`inv_type` 0/1, `ID` do cliente) e `UpdateEtc`; `UpdateEquip`
   para equipar peça `< 8` e a exceção Huntress ficam `H`.

   **Transação e `UpdateEtc`:** `UpdateEtc` é o payload novo de 48 B (`payload/estado_etc.rs`; `H` o layout
   até a captura 7662) com `Hold@12=0`, `Exp@16`, `Learn@24`, bônus, `Magic@38` e `Coin@40`. A gravação
   usa `Operacao::SaveCharacterTrade`/`CharacterTradeSave` no `wyd-core`
   (`aplicacao::comercio::salvar_comercio_personagem`) e, no `wyd-db`, a UoW do `AdaptadorCore` trava a
   sessão, o `game.character` e o slot de `game.character_item`, aplica CAS de moeda e item, incrementa
   `version`, insere/apaga o item e faz rollback em qualquer erro (`VersionConflict` para divergência).
   A falha de persistência não muda `CentralDeCena`; commit incerto encerra a conexão como `Persistencia`.
   Os preços globais leem `game.item_price` por `item_index` (linha mais recente por `updated_at DESC,
   npc_id`; provisório até a migração `0041`). Testes: domínio (18 de loja, incluindo preço/override,
   `Buy`/`Sell` e recusas), core (`salvar_comercio_valida_troca_e_grava_uow`), CPSock em loopback (compra,
   venda, saldo, slot ocupado, voláteis, fora da vista e merchant 19) e teste PostgreSQL de UoW adicionado
   em `wyd-db/tests/sistema/core_repository.rs` (compilado; não executado neste ambiente sem PostgreSQL).
   `cargo test -p wyd-server --lib` (398), `--test contrato` (21), `wyd-protocol --lib` (75), `wyd-db --lib`
   (122) e `--test qualidade` (3) verdes.

   **Entrega do baú (`merchant=2`, 2026-12-27):** `dominio::npc::loja::atender(2, _)` devolve
   `AcaoDeLoja::AbrirBau`; o CPSock (`selecao::loja`) exige personagem em cena, NPC em
   `MAX_USER..MAX_MOB` e na vista (fora da vista/sem posição é silêncio, como `merchant` 1/19) e lê o
   baú da conta por `RepositorioSessao::carregar_bau`/`SessoesDoCanal::carregar_bau` →
   `AdaptadorCore::bau_da_conta`, que lê `game.account_wallet.coin` (0 quando falta carteira) e
   `game.vault_item` (`slot 0..127`, `qty`, `refine`, `ancient`, `gem_effect`, `gem_value`, `flags`, em
   ordem de slot) numa única consulta SQL com `LEFT JOIN` (mesmo snapshot, sem duas leituras).
   Respostas na ordem do OpenWYD `openCargo`: `UpdateCargoCoin` (`0x0339`, 57 B, `Coin@12`,
   `HEADER.ID` = cliente/conexão, resto do corpo zerado) e `SendItem` (`inv_type=2`,
   `ITEM_PLACE_CARGO`, `HEADER.ID` = cliente) para cada slot ocupado; o item do baú não aplica o
   rosto de classe do slot 0 de equipamento. Baú vazio envia só `UpdateCargoCoin`; falha de
   persistência registra `result=bau_recusado motivo=persistencia` sem resposta; sucesso registra
   `result=bau_aberto`. `buy`/`sell` com `merchant=2` continuam recusados pelo caminho de `merchant != 1`.
   Layout/offsets/`HEADER.ID`/`inv_type` e ordem das respostas ficam `H` até a captura 7662; o C++
   `_MSG_REQShopList.cpp` não trata `merchant=2` (segue OpenWYD `tmserver/internal/handler/shop.go:25` e
   `cargo.go`). Movimentação do baú entregue no mesmo dia (abaixo); `CNFAccountLogin` com `cargo/coin`
   continua com `G-07`. O payload `UpdateCargoCoin` entrou no `wyd-protocol` (`payload/bau.rs`, 38 layouts
   portados; `Deposit`/`Withdraw` completam 40). Testes: domínio (`merchant=2` → `AbrirBau`),
   CPSock em loopback em `testes_visibilidade/loja_bordas.rs` (3 testes de abertura do baú: moeda e slots 0/37 em
   ordem com `inv_type=2`, baú vazio, fora da vista e falha de leitura silenciosos) e sistema PostgreSQL em
   `tests/sistema/npc_bau_pg.rs` (adaptador real como `wyd_game` contra `game.account_wallet` e
   `game.vault_item`, consulta direta e baú vazio/carteira ausente).

   **Entrega da movimentação do baú (2026-12-27):** `payload/bau.rs` ganhou `Deposit` (`0x0388`) e
   `Withdraw` (`0x0387`), 16 B no fio (`MSG_STANDARDPARM`/`StandardParm`, `coin i32@12`, C→S; `H` até captura
   7662), e `dominio::bau` concentra as regras de moeda e de item: moeda em `0..=2_000_000_000`, `coin=0`
   silencioso, depósito inválido (`<0`, `>2e9` ou `> moeda do personagem`) e saque inválido (`> moeda do
   baú`) respondem painel com texto Go/`H` do asset (9 chaves novas em `assets/npc/loja_dialogo.tsv`),
   overflow no destino pega `LimiteDeDoisBilhoes`. `TradingItem` (`0x0376`): `place` 0 equip (0..15), 1
   carry (0..59), 2 cargo (0..127); troca (swap) entre slots, mesmo slot/vazio/fora da faixa silenciam,
   sem fusão de pilhas, requisitos de equipamento `H`; cargo exige `class==3 && learned_skill_mask &
   0x2000` ou NPC `merchant=2` na vista; recusa envia `CloseCargo` (`0x019C`, `MSG_STANDARD` 12 B,
   `HEADER.ID=30000`, wire cru sem alterar o enum/TSV congelado, `H`). A mesma regra vale para
   `Deposit`/`Withdraw`: sem HT nem NPC `merchant=2` na vista, respondem `CloseCargo` sem ler nem
   persistir (revisão de 2026-12-27). Respostas de moeda: eco
   `Deposit`/`Withdraw` (`ID 30000`), `UpdateCargoCoin` (`ID` do cliente) e `UpdateEtc` (`ID` do cliente),
   nessa ordem; de item: eco `TradingItem` (`ID` do cliente), `SendItem` da origem e `SendItem` do destino.
   Persistência atômica com CAS via `Operacao::SaveCargoCoin`/`SaveCargoItem` (`aplicacao::bau`), SQL
   transacional no `wyd-db` (`commit/bau.rs`/`personagem/bau.rs`), porta
   `RepositorioSessao::aplicar_moeda_do_bau`/`aplicar_item_do_bau` e `SessaoPostgres`; depósito cria
   `game.account_wallet` ausente, divergência é `VersionConflict` sem gravar e falha de persistência
   silencia preservando cena. `SaveCargoCoin` e `SaveCargoItem` incrementam `character.version` via
   `character_touch_version` (moeda e troca de item; conflito não grava nem incrementa); o teste de item
   cobre versão 0→1→2 e conflito em 2. `ItemResumo` ganhou `flags: i32` (metadado de persistência, fora do fio):
   `game.character_item.flags` e `game.vault_item.flags` são lidos em `personagem/lista.rs`,
   `character_item_lock`, `vault_item_lock`, `item_do_bau` e `bau_da_conta`, entram no CAS e são gravados
   nos inserts de `character_item`/`vault_item` (antes o insert fixava zero), preservando o valor em
   qualquer troca. O contrato de `wyd-core` (`modelo/bau.rs`, `aplicacao/bau.rs`) e `porta/bau.rs` declara
   o incremento de `game.character.version` e `ItemResumo.flags` no CAS/persistência, fora do fio.
   Depósito/saque validam direção, quantia e saldo do personagem (`validar_moeda`) antes de consultar o
   baú e usam `RepositorioSessao::carregar_moeda_do_bau` (SELECT só em `game.account_wallet`, sem
   `game.vault_item`); `TradingItem` valida lugares/slots distintos (`validar_movimento`) e a recusa de
   acesso ao cargo antes de `carregar_item_do_bau(conta, slot)` (SELECT só em `game.vault_item` para o
   slot de origem e/ou destino com `LugarDoItem::Bau`, sem moeda nem outros slots), então pedido
   inválido ou troca equip/mochila não lê o baú. A abertura do baú `carregar_bau` chama
   `AdaptadorCore::bau_da_conta` uma vez (moeda e todos os itens no mesmo snapshot); `bau_da_conta` não
   reutiliza mais `moeda_do_bau` nem existe `itens_do_bau`. O loopback guarda `leituras_bau_completas`,
   `leituras_do_bau` (`(itens por slot, moeda)`) e `slots_do_bau_lidos`: abertura faz uma leitura
   combinada, depósito/saque leem só moeda, `TradingItem` lê só os slots do baú envolvidos e pedido
   inválido não lê nada. Testes: domínio (`dominio/bau/testes.rs`, 5), CPSock em loopback em
   `testes_visibilidade/{bau_suporte,bau,bau_item}.rs` (4 de moeda + 7 de item/CloseCargo/HT/falhas/
   equip-mochila/bau-bau) e sistema PostgreSQL em `tests/sistema/bau_movimento_pg.rs`
   (3: moeda com depósito/saque/CAS do personagem e do baú/carteira ausente/rollback; item com troca
   mochila-baú, baú-mochila e conflitos de CAS na origem, no destino do personagem com origem válida,
   no baú com `flags` divergente e no destino do baú, sempre sem alterar itens nem `version`; todos os
   campos do item movido — `qty`, `refine`, `ancient`, `gem_effect`, `gem_value` e `flags` 7/9 — são
   conferidos na ida, no retorno e em cada conflito; linha ausente de carteira/slot espera o lock da
   conta (`FOR NO KEY UPDATE`) e conclui após rollback).
   Suíte verde: `wyd-server` lib 435 + contrato 21, `wyd-protocol` lib 77 + contrato 34, `wyd-core` unidade
   50, `wyd-db` lib 122 + guarda 3; PostgreSQL 17 descartável (40 migrations como `wyd_migrator`) para o
   filtro `bau`: 4/4 (`npc_bau_pg` + 3 de `bau_movimento_pg`), com `npc_bau_pg` cobrindo `carregar_bau`
   combinado (carteira sem itens, itens sem carteira e vazio) e `carregar_item_do_bau` presente/ausente.

   **Entrega da frente 5 — quest do Campo de Treinamento (2026-12-27):** `dominio::quest` (fachada,
   decisão e asset `assets/npc/quest_dialogo.tsv`, 16 chaves CP1252 ≤ 128 B) roteia `merchant` 36/40/41
   para as etapas 1–3 e `merchant` 100 com `grade=16` (`EF_GRADE0` em `Equip[0]` decodificado no template)
   para a etapa 4, com fallback `template_name == "TrainerChief"` (`H`: o chefe custom 6304 da seed não
   tem grade); os demais `merchant=100` silenciam. Regras: personagem `mortal`, `level < 35` (`FREEEXP`),
   estágio anterior concluído, chave em `Carry[0..59]` (`451`/`452`/`453`/`524`), `confirm` ignorado;
   etapas 1–3 preservam a chave e a 4 consome o emblema `524` e sorteia `682` qty 20 (`EF_AMOUNT=61`),
   `481` ou `652`; etapa 1 entrega a caixa no primeiro slot livre (mochila cheia: painel `noSpaceToTrade`
   e item perdido), etapa 2 deixa o bônus de equipamento `H`, etapa 3 grava refino `+3` em `Equip[1..7]`
   quando há arma em `Equip[6]` (bônus `SetItemBonus` `H`). Novo `Opcode::Quest` no CPSock
   (`selecao/quest.rs` + `apoio.rs`): exige personagem em cena, alvo em `MAX_USER..MAX_MOB` e na vista;
   resposta `MessageChat` com `ID = mob_id`, `MessagePanel` com `ID = 0` (recompensa e `noSpaceToTrade`)
   e `SendItem` dos slots alterados; `SendScore`/`SendAffect`/`UpdateCarry` ficam sem envio (`H`).
   Persistência atômica `SaveCharacterQuest` (`wyd-core` `aplicacao::quest`/`modelo::quest`; `wyd-db`
   `commit/quest.rs`/`personagem/quest.rs`, `AdaptadorCore::estado_da_quest`) em `game.character_quest`
   (sem linha = estágio 0; `step` = etapas concluídas, `progress = 1`, `completed_at` só na etapa 4;
   `SessaoPostgres::estado_da_quest` exige essa forma na leitura e devolve `InvariantViolation::Other`
   quando `progress`/`completed_at` divergem do `step`) e
   `game.character_item` (CAS por slot inclui `flags`; atualização grava o `flags` do item, versão do personagem incrementada),
   porta `RepositorioSessao::estado_da_quest`/`aplicar_quest` e `SessaoPostgres`; conflito de etapa ou item
   desfaz tudo. Testes: domínio 9, CPSock em loopback em
   `testes_visibilidade/comercio_suporte/quest.rs` (5: etapa 1 com `confirm` ignorado, ciclo 1–4, recusas
   por não mortal/nível/estágio/chave, falha de persistência, fora da vista e chefe sem grade) e sistema
   PostgreSQL em `tests/sistema/quest_pg.rs` (2: etapas 1–4 com itens, refino, consumo do emblema e
   conflito atômico; linha existente, forma inválida e conflito de etapa). Suíte verde: `wyd-server` lib
   435 + contrato 21, `wyd-core` 21 lib + 50 unidade, `wyd-db` lib 122 + guarda 3; PostgreSQL 17
   descartável (40 migrations como `wyd_migrator` e os sete seeds) para `quest_pg`: 2/2. Layout/ordem/textos/bônus de equipamento e `SendCarry`/score/affect
   permanecem `H` até a captura 7662.

   **Revisão da frente 5 (2026-12-27):** a etapa 4 conclui sempre com `sem_espaco = false`, porque o
   emblema consumido libera o próprio slot e a recompensa sempre cabe (o teste de domínio cobre mochila
   cheia com o emblema no primeiro slot). `sem_espaco` saiu de `quest_dialogo.tsv` (16 chaves) para
   `loja_dialogo.tsv` (10 chaves) como `Aviso::SemEspaco`; `quest::texto_sem_espaco` foi removido e o
   handler usa `npc::texto_de_aviso`. O carregador TSV/CP1252/128 B/`OnceLock` foi centralizado em
   `dominio/dialogo.rs` e reutilizado por `quest/dialogo.rs` e `npc/dialogo.rs`, mantendo o comportamento.
   Testes verdes: `wyd-server` lib `quest` 14 e `npc` 22, suíte lib 435 + contrato 21; `quest_pg` 2/2
   mantido. Sem migração nova e sem commit/push.

   **Teste de `Buy`/`Sell` com `merchant=2` (2026-12-27):**
   `testes_visibilidade/loja_bordas.rs::buy_e_sell_com_merchant_2_recusam_com_painel_sem_persistir`
   cobre `Buy` e `Sell` apontando para NPC `merchant=2`: compra responde painel "Pode comprar itens
   apenas do mercador." e venda responde painel "Possível vender somente para comerciantes.", sem
   chamar a persistência (`comercio.registros()` vazio) e sem quadros extras; `loja_bordas.rs` passa a
   7 testes (3 bordas de `ShopList`, 3 de abertura do baú e 1 de `Buy`/`Sell` com `merchant=2`). Suíte
   verde atual: `wyd-server` lib 434 + contrato 21, `wyd-protocol` lib 77 + contrato 34, `wyd-core` 20
   lib + 50 unidade, `wyd-db` lib 122 + guarda 3.

   **Corrida de linha ausente no baú (2026-12-27):** `commit/bau.rs::travar_sessao_e_personagem` passou
   a travar a conta com `SELECT id FROM game.account WHERE id = $1 FOR NO KEY UPDATE` antes do lock do
   personagem, serializando Depósito/Saque/TradingItem pela conta sem bloquear o `FOR KEY SHARE` das
   FKs de `game.account_wallet` e `game.vault_item`; conflito ou erro mantém o rollback da transação.
   O novo teste PostgreSQL
   `bau_movimento_pg::operacoes_do_bau_com_linha_ausente_esperam_o_lock_da_conta` mantém a conta
   bloqueada em transação separada com `lock_timeout=200ms`, prova `StoreError::Unavailable { retryable:
   true }` sem criar carteira/slot nem alterar itens ou `character.version` para moeda e item, libera e
   repete com sucesso. Filtro `bau` em PostgreSQL 17 descartável (40 migrations como `wyd_migrator`):
   4/4 (`npc_bau_pg` + 3 de `bau_movimento_pg`), sem divergência; sem migração nova.

   **Leitura consistente e por slot do baú (2026-12-27):** `AdaptadorCore::bau_da_conta` passou a
   ler `game.account_wallet.coin` e `game.vault_item` numa única consulta SQL com `LEFT JOIN` (mesmo
   snapshot; carteira ausente vira `0`, itens continuam visíveis sem carteira e baú vazio funciona), e
   `SessoesDoCanal::carregar_bau` chama `RepositorioSessao::carregar_bau` diretamente. Foi removido o
   método separado `carregar_itens_do_bau`/`itens_do_bau`; `TradingItem` lê só os slots
   `LugarDoItem::Bau` de origem/destino por `carregar_item_do_bau` → `AdaptadorCore::item_do_bau`
   (consulta por slot, sem moeda nem outros slots). Protocolo (`TradingItem`, `UpdateCargoCoin`,
   `SendItem`, `CloseCargo`) inalterado. Testes: loopback `bau_item` (7, incluindo bau↔bau com leitura
   `[7, 9]`), `loja_bordas` (abertura com uma leitura combinada e zero leituras separadas) e PostgreSQL
   `npc_bau_pg` (leitura combinada, por slot presente/ausente, carteira sem itens, itens sem carteira e
   vazio); `cargo test -p wyd-server --lib` 435 + contrato 21, `wyd-db` lib 122 + guarda 3, filtro `bau`
   em PostgreSQL 17 descartável (40 migrations) 4/4. Sem migração nova e sem commit/push.

   **Revisão de `flags` e `ItemResumo` (2026-12-27):** o mapeamento de linha, os inserts de
   `game.character_item`/`game.vault_item` e o update de `game.character_item` foram centralizados em
   `personagem/item.rs` (`item_de_linha`, `inserir_item_personagem`, `inserir_item_bau`,
   `atualizar_item_personagem`), todos gravando/lendo `flags`; os mapeadores e inserts/update duplicados
   em `personagem/{bau,comercio,quest,lista}.rs` e `core_repository/{bau,commit/bau,commit/comercio,commit/quest}.rs`
   foram removidos. O teste de domínio `movimento_troca_slots_entre_mochila_e_bau` passou a conferir
   `flags` 7/9 na origem e no destino. Verdes: `wyd-db` lib 122, `wyd-server` lib `bau` 18 e `quest` 14,
   contrato 21, guarda 3; PostgreSQL 17 descartável (40 migrations) `bau` 4/4 e `quest_pg` 2/2. Sem
   migração nova, mudança de protocolo, commit ou push.

   **Baú e comércio: repetição e concorrência (2026-12-27):** para não deixar a cena obsoleta depois de
   `StoreError::VersionConflict` ou `StoreError::Unavailable { retryable: true }`, o CPSock chama
   `selecao/resync.rs::recarregar_apos_conflito` em `bau/item.rs`, `bau/moeda.rs`, `comercio/compra.rs` e
   `comercio/venda.rs`; ele relê o personagem por `SessoesDoCanal::recarregar_personagem`
   (`listar_personagens`), e `CentralDeCena::sincronizar_inventario` troca `coin`, `equip` e `carry` em
   cena só depois de leitura bem-sucedida; falha de recarga gera log `warn` e o erro original continua
   silencioso/`CommitUncertain`. Testes de loopback: `Buy` repetido no mesmo slot reenvia o item sem
   novo débito, `Sell` repetido e `TradingItem` para slot vazio silenciam sem segundo efeito, e conflito
   ressincronizado permite a tentativa seguinte com o estado relido (moeda, item, compra e venda);
   `testes_visibilidade/bau_replay.rs` cobre o item. **Decisão (2026-12-27, `V`):** manter o CAS como
   única proteção, sem deduplicação no CPSock. `Deposit`/`Withdraw` levam só `coin: i32` (16 B) e
   `TradingItem` só os dois slots e `warp_id` (20 B); `Header.id`/`key_word` são conexão/ofuscação, não
   sequência. O TCP não duplica bytes: pacote repetido foi reenviado pelo cliente, sem ACK das respostas.
   Ignorar o último comando quebraria repetição legítima (depósitos iguais seguidos, ou swap de ida e
   volta entre slots ocupados); janela de tempo é arbitrária. Segurança exige request id do cliente, que
   mudaria o protocolo; o CAS garante só consistência (um vencedor, conflito sem efeito, cena
   ressincronizada), não execução única. Análise detalhada em `g-08-loja-de-npc.md` §6. Concorrência PostgreSQL: duas compras
   no mesmo slot, duas compras em slots diferentes, compra contra venda, dois depósitos, saque contra
   depósito, dois movimentos iguais e a troca
   mochila/baú contra o movimento inverso nos mesmos slots deixam um vencedor e um `VersionConflict`,
   sem saldo negativo, efeito duplicado ou `version` extra; nos pares de sentidos opostos o estado final
   é exatamente o de uma das duas operações e cada item fica uma única vez no slot correto. Cada conexão
   CPSock processa um frame por vez na própria thread de `selecao::manter`; não há trava extra por
   `SessionId` (a revisão de 2026-12-27 removeu `ComandosDaSessao` por ser redundante). Leitura,
   validação, persistência e cena do mesmo jogador ficam em ordem; sessões diferentes seguem em paralelo.
   Verdes: `wyd-server` lib 449, contrato 21, `wyd-db` lib 122 +
   unidade 34; PostgreSQL 17 descartável
   (40 migrations como `wyd_migrator`) `bau_movimento_pg` 7/7 e filtro `concorrentes` do alvo `sistema`
   do `wyd-db` 4/4 (`compras_concorrentes`, `compras_em_slots_diferentes_concorrentes`,
   `compra_contra_venda` e `save_duas_versoes_concorrentes_nao_se_sobrescrevem`). Contadores e logs de
   CAS (2026-12-27): `MetricasDeOperacoes` (`infra/metricas_operacoes.rs`), compartilhada entre
   `RedeCpsock` e `ServiceMetrics`, publica `wyd_server_cas_conflicts_total`,
   `wyd_server_cas_resync_failures_total` e `wyd_server_cas_retries_total{operacao=...}`; logs
   `result=operacao_version_conflict` e `result=operacao_retentativa` com `sessao`, `personagem` e
   `operacao`. A retentativa é marcada por sessão e operação; a próxima tentativa da mesma operação
   conta, e logs de resync levam `motivo`, `personagem` e `operacao`. O painel Grafana provisionado
   `wyd-cas-operacoes` (`wyd-ops/scripts/monitoring/grafana/provisioning/dashboards/wyd-cas-operacoes.json`)
   mostra as taxas por `operacao` dos três contadores em janela de 5 min; o contrato `monitoramento`
   confere as consultas contra as métricas publicadas. Alertas de CAS (2026-12-27): `alerts.yml` define
   `WydCasResyncFalhasSustentadas`
   (`sum by (operacao) (rate(wyd_server_cas_resync_failures_total[5m])) > 0`, `for: 15m`) e
   `WydCasPicoDeConflitos`
   (`sum by (operacao) (rate(wyd_server_cas_conflicts_total[5m])) > 0.1`, `for: 5m`), com
   `severity: warning`; o contrato `monitoramento` confere as expressões.
   Testes de propriedade (2026-12-27): `tests/sistema/bau_propriedade_pg.rs` gera 3 sementes × 30
   passos aleatórios de moeda do baú, movimento de item e compra/venda (`TrocaDePersonagem`), com
   expectativas obsoletas em parte dos passos; confere moeda total, itens sem perda/duplicata e
   `character.version` (incrementa uma vez por operação aceita e não muda em `VersionConflict`).
   Verdes: `wyd-server` lib 449, contrato 21, `bau_propriedade_pg` 2/2 em PostgreSQL 17 descartável
   (40 migrations). Queda depois de persistir (2026-12-27): `testes_visibilidade/falha_bau_comercio.rs`
   e filhos (`repo.rs`, `bau.rs`, `comercio.rs`) usam `escritor_falho()` para falhar a resposta depois da
   persistência e da cena; `RepoDeFalha` aplica CAS real em memória com `version`/operações. 4 testes
   cobrem depósito, `TradingItem`, `Buy` e `Sell`: a ordem seguinte com escritor saudável recupera o
   estado persistido, e depósito/`Buy` reconectam por novo login/sessão em loopback (novo `client_id`)
   lendo a moeda persistida e continuando sem duplicar efeito; moeda total e itens ficam consistentes.
   Verdes: `wyd-server` lib 449, contrato 21; protocolo e migrações inalterados. Sem commit/push.
5. **Testes:** unidade para preço/merchant/seleção de slots e montagem de `ShopList`/`CreateMob` de NPC;
   integração CPSock em loopback para `REQShopList`, `Buy`, `Sell`, saldo insuficiente, slot ocupado, fora
   da vista, `merchant` 19 recusando compra/venda; sistema `--features pg` para leitura de `content` e
   persistência transacional de compra/venda; e2e no cliente 7662 como aceite da etapa (Campo de
   Treinamento). Sem `sleep` e com dado factory.
6. **Documentação e `H`:** atualizar `g-08-loja-de-npc.md`, `wyd-db/lacunas.md` §9, `planejamento-do-projeto.md`
   e este §45 a cada entrega; `H` de layout/regra do 7662 nomeado no `lacunas.md` do dono.

**Fora da frente 1:** combate/IA/morte de mob (frente 2), inventário/equipamento/skills (frente 3),
classes/linhagens/transformações (frente 4), diálogo/quest dos treinadores (`merchant` 36/40/41) e do chefe
(`merchant` 100) e conclusão da quest (frente 5), mapas além de Armia e colisão (`LCORE-15`).

### 45.3 Frentes seguintes (mapa de referência)

| Frente | Referência primária (OpenWYD) | Observação |
|---|---|---|
| 2 — combate e progressão | `handler/combat.go`, `mobkilled.go`, `death_exp.go`, `exp_bonus.go`, `level/mobexp.go`, `protocol/createmob.go`; C++ `_MSG_Attack.cpp`, `MobKilled.cpp` | usar as fórmulas já reexportadas de `wyd-sim` no `wyd-core`; `Attack`/`AttackOne`/`AttackTwo` já têm payload; `MobKilled`/EXP/level/ouro/drops e `G-03` juntos |
| 3 — personagem completo | `handler/item.go`, `carry.go`, `skill.go`, `affect_score.go`, `affect_tick.go`; C++ de `UseItem`/equip | inventário/equipar/atributos derivados, velocidade de ataque, skills/maestria/atalhos, `ApplyBonus`, `level_item` idempotente |
| 4 — classes, linhagens e transformações | `arch_progression.go`, `celestial_test.go`, `classe.go`; docs de skills | 4 classes + 12 linhagens + Arch/Celestial/Subcelestial/God2; validar todas as classes |
| 5 — quest Campo de Treinamento | `handler/newbiequest.go` e `_MSG_Quest.cpp:1895-2100`; `content.quest`/`quest_step`/`quest_reward` | 4 treinadores (`6301`–`6304`; `merchant` 36/40/41 e chefe 100), 3 chaves (`451`–`453`), emblema (`524`), recompensas (`481`, `652`, `682`); diálogo/quest/persistência entregues em 2026-12-27; aceite no cliente 7662 pendente (`H`) |

**Verificação desta rodada:** asset conferido por SHA-256 (1.983/1.983); `git diff --check` e `make doc-build`
verdes; itens 1–2, itens 3–4 (loja `REQShopList`/`ShopList`, diálogo mínimo, `Buy`/`Sell` com preço e transação
atômica e `merchant=2`/baú com `UpdateCargoCoin` + `SendItem`) entregues com os testes acima; sem commit/push e
sem alteração de CI. O módulo `tests/sistema/npc_loja_pg.rs` (`--features pg`, 2 testes) foi executado em
2026-12-27 contra PostgreSQL 17.12 descartável (40 migrations como `wyd_migrator` e os sete seeds): 2/2
verdes — leitura real de `content.npc_shop_item` como `wyd_game` (6.704 linhas, igual à consulta direta) e
boot fail-closed com banco inexistente —, sem divergência; antes disso o módulo só tinha compilação/caminho
de skip sem DSN. Na mesma data, o filtro `bau` de `tests/sistema` rodou contra PostgreSQL 17 descartável (40 migrations como
`wyd_migrator`): `npc_bau_pg` (1) e `bau_movimento_pg` (3) passaram 4/4, sem divergência. O teste
PostgreSQL da UoW de comércio (`wyd-db/tests/sistema/core_repository.rs`) passou 1/1 no mesmo
PostgreSQL 17 descartável. A frente 5 foi entregue em 2026-12-27 (acima); o próximo passo são as
frentes 2–4 (combate, personagem completo e classes/linhagens) até o aceite do cliente 7662; `H` até a
captura 7662.

**Frente 2 (2026-12-27):** `wyd-sim::dominio::combate` concentra as fórmulas legadas verificadas no
histórico (`Basedef.cpp`/`_MSG_Attack.cpp` e `docs/migration/handlers/_MSG_Attack.md`): RNG MSVC e
`DoubleCritical` (tabela `HitRate` 1024, crítico parcial 13/15 e total ×2), `BASE_GetDamage`/
`BASE_GetSkillDamage` (pisos, AC ×3 no jogador corpo a corpo, ×2 em skill, Foema ×3/2),
`SkillBaseDamage` por classe/efeito/clima, resistência elemental, `ManaSpent`, `GetParryRate` (30%
para 22/79, códigos -3/-4), maestria TK (bit 14), crítico bônus TK bit 7/HT bit 18, proc Lâmina
Aérea (classe 3, bit 21, `AttackTwo`), Perfuração PvP (`>>2`, com proc), `ForceDamage`, `PvPDamage`
e reflexo. `wyd-core::dominio::combate::resolucao` decide alcance, dano limitado à vida e morte;
`contexto.rs` converte `PersonagemResumo` (já aceitando `WeaponDamage`, `Parry`, `Rsv`, `refletir`,
forçar e PvP, hoje zerados por falta de catálogo de efeitos/affects — `H`) e `habilidades.rs` valida o
catálogo fail-closed. O boot carrega `content.skill_catalog` (`SkillCatalogoBanco`/`CatalogoDeHabilidades`)
e o entrega via `SessoesDoCanal::definir_habilidades`; `Attack`/`AttackOne`/`AttackTwo` usam
`dam[0].Damage == -1` e `skill_index`, com gates de passiva/classe (bloco `<=3`; Sephira 96+ usa bit
`indice % 24`), aprendida, MP e dano direto. Skills especiais: 22 (Exterminar: AC ×3, sem resistência,
+MP+Int/2, zera MP), 30 (Julgamento: soma HP e reduz a HP/6+1), 79 (dano corrente×180/100, AC ×3, /2,
6 slots copiando o alvo 0) e 97 (15×nível+base; item 746 no chão não modelado, `H`). Cura/buff/
revive/evocação retornam `skill_sem_dano` (`H` até a frente 3). A resposta devolve `Progress`,
`DoubleCritical` e `ReqMp` (restante do rastreador legado); recusa não consome cooldown nem MP.
Cena: alcance melee 2 e skill `range_tiles`, cooldown 800 ms (`_MSG_Attack.md`; `H` na captura),
alvo fora da vista/alcance recusado sem resposta, dano limitado à vida, morte com
`RemoveMob::DEATH` ao atacante e aos observadores com o alvo na vista. O HP alterado do alvo é
persistido por `SaveCharacterHp` (`salvar_hp_personagem`/`RepositorioSessao::salvar_hp`), e a morte
remove o alvo da cena (`mapa`/`visiveis`); respawn fica `H` com `G-03`/captura.
Mobs em cena e recompensa (2026-12-28): a fonte é `NpcPronto::eh_mob_combatente` (`merchant == 0`
e template com `Exp > 0` ou `Coin > 0`); o template decodifica `Coin@28`, `Exp@32` e `Carry[64]`
(`dominio/npc/template.rs`), e os NPCs de serviço sem recompensa continuam só na vista. O estado de
cena (`visibilidade/mobs.rs`) guarda HP/score/posição/`Carry` e exclui o morto de `CreateMob`/delta;
`Attack` aceita alvo mob `>= 1000`, aplica dano com `e_jogador = false`, emite `RemoveMob::DEATH` ao
atacante e aos observadores e recusa novo ataque ao alvo morto. Fórmulas puras em
`wyd-sim::dominio::recompensa` (`GetExpApply`, solo Mortal, ouro com portão `UNKGOLD`) e
`drop::divisor_base` (grupo 8..=11, slot 11 garantido); a curva `g_pNextLevel[0..=400]` do legado
está em `crates/wyd-server/assets/exp/g_pnextlevel.tsv` (401 valores, nível 1..=400, teto
4.100.000.000) e `progressao::aplicar_ganho_de_exp` aplica o level-up. O abate gera
`CharacterRewardSave` (EXP/nível/ouro e mudanças de slots `16 + slot`), persistido atomicamente por
`SaveCharacterReward`/`salvar_recompensa_personagem` (`character_reward_lock`, CAS de
EXP/nível/ouro/item); o handler responde `Attack.current_exp`, `RemoveMob::DEATH`, `UpdateScore`
no level-up (`resposta_score`, 152 B, `HEADER.ID=client_id`, novo nível 0-based no fio antes do
`UpdateEtc`, reutilizando `score_corrente`/`nivel_para_wire` da seleção para nível, merchant da
classe e HP/MP correntes), `UpdateEtc` e `SendItem` dos drops com os payloads existentes; sem
level-up não há `UpdateScore`. O MP do conjurador alterado
por skill é persistido por `SaveCharacterMp`/`salvar_mp_personagem` (`RepositorioSessao::salvar_mp`,
`game.character_status.mp` + `version`), e o ouro já persistia por `SaveCharacterReward` (abate),
`SaveCharacterTrade` (compra/venda) e `SaveCargoCoin` (baú). 24 testes de loopback
(`testes_visibilidade::combate` 7, `combate_skill` 7 e `combate_morte` 10 com `levelup`, incluindo
abate de mob com EXP/level-up/drop/persistência e remoção, ausência de `UpdateScore` sem level-up e
o ciclo skill→MP/ouro→relogin em
`skill_que_abate_mob_persiste_mp_e_ouro_e_o_relogin_le_os_dois`), 4 diretos de cena
(`combate_cena`), 10 testes puros no `wyd-sim::dominio::combate`, 6 novos em
`recompensa`/`drop`/`progressao`, 2 da curva e 1 do template; `wyd-core` unidade 52, `wyd-server`
lib 506, contrato 21. `H` restantes: itens/gemas/refino (`content.item_catalog` só tem
`effect_names` sem valores), `WeaponDamage`/`Parry`/`Rsv`/affects, gate do item 746 no chão, clima,
ordem de `Resist` persistido, PK/guilda/mapa e captura 7662; na recompensa ficam `H` a paridade
`float`/ordem de rolls, `SetItemBonus`, a origem dos eventos (`KefraLive`, `NewbieEventServer`,
`DOUBLEMODE`) no servidor, overflow `int` e captura 7662 (`UpdateScore`, `Motion(14,3)` e `CreateMob` do
level-up entregues pela referência/loopback, e o multicast do `CreateMob` aos observadores na vista
entregue em `multicast_create_mob_level_up`, coberto por
`level_up_multicast_create_mob_aos_observadores_na_vista`). `MobKilled` completo, eventos da recompensa e o restante de `G-03` (SameClan/Guilty/guerra/capa/captura 7662) seguem
pendentes; o item de morte 753/1726 (`Equip[13]`, v. abaixo), o respawn e o respawn automático de 180 s estão entregues.

**Bônus de EXP do abate (2026-12-28, `V` referência; `H` 7662):** `wyd-sim::dominio::recompensa`
passou a aplicar, na ordem de `MobKilled.cpp:1363-1381`, `ExpBonus` + fada (somente `1..=499`), RvR
(+5%), evento novato (+25% para nível legado <100), `DOUBLEMODE` (×2), `KefraLive` (÷2 quando zero)
e o ajuste final de novato (+15%/-15%). A cobertura pura
`bonus_de_evento_segue_a_ordem_da_referencia` trava a ordem e os limites. Em produção,
`mobs.rs::exp_base` preenche `ContextoDeAbate::exp_bonus` com o bônus de EXP da fada em
`Equip[13]` (`fadas::bonus(...).exp`), mais `+2` por item de grau 7 (`content.item_catalog.grade`
carregado no catálogo do servidor) e `+2` por item com gema Coral (`gem_effect == 3`;
`itemGem == 2` em `CMob.cpp:824-873`), antes do rateio da equipe; os eventos globais
(`KefraLive`, `NewbieEventServer`, `DOUBLEMODE`), o RvR e `g_pFairyContent[0]` seguem zerados
até existir fonte no resumo.

**Motion e CreateMob do level-up (2026-12-28, `V`):** `payload/motion.rs` porta `_MSG_Motion`
(`0x036a`, 20 B: `Motion@12` u16, `Parm@14` u16, `NotUsed@16` i32; referência OpenWYD
`EncodeMotion`, `H` no cliente 7662). Na recompensa, o handler envia `UpdateScore`,
`Motion{ motion: 14, parm: 3, not_used: 0 }`, `CreateMob` normal do próprio personagem
(`CreateType=0`, `HEADER.ID=30000`, posição atual da cena, novo nível 0-based) e só então `UpdateEtc`
quando o `SaveCharacterReward` sobe o nível; sem level-up não há `UpdateScore`, `Motion` nem
`CreateMob`. O loopback determinístico
`combate_morte::levelup::level_up_envia_motion_14_3_entre_update_score_e_update_etc` cobre a ordem,
os campos e `HEADER.ID`; os loopbacks de abate por arma/skill e de alvo repetido também conferem
`Motion(14,3)` e o `CreateMob`, e `abate_sem_level_up_nao_envia_update_score` prova a ausência sem
level-up. O multicast do `CreateMob` do level-up aos observadores na vista é feito por
`visibilidade::consultas::multicast_create_mob_level_up`, com loopback
`combate_morte::levelup::level_up_multicast_create_mob_aos_observadores_na_vista`. `wyd-protocol`
fica com 43 layouts portados (lib 80, contrato 34, integração 6, propriedade 3) e `wyd-server` lib
501. `MobKilled` completo, eventos da recompensa e o restante de `G-03` seguem fora desta fatia; o
layout/efeito no cliente 7662 segue `H` até a captura.

**Respawn (2026-12-28):** `_MSG_Restart` (`0x0289`) de personagem morto fecha a fatia de respawn
de `G-03` no que hoje era `H`: a morte em cena agora também envia `RemoveMob::DEATH` com o
`client_id` ao próprio morto (ack de morte do cliente, como o `/kill` do relay), além de
atacante e observadores; o corpo (resumo com HP 0) fica em `CentralDeCena::mortos` até o
`Restart` ou o release. O `Restart` de sessão morta restaura o HP para 2 (`dominio::renascimento`,
referência OpenWYD `_MSG_Restart`), persiste por `SaveCharacterHp` (`persistir_hp`; `CommitUncertain`
fecha a conexão), reposiciona no spawn da última cidade (D4=A/D5=T1), reinsere na cena por
`registrar` (mesma visibilidade da seleção: `CreateMob`/`PKInfo` aos presentes e revelação dos
presentes/NPCs) e responde, nesta ordem, `UpdateScore` (`0x0336`, 152 B, `HEADER.ID=client_id`,
HP restaurado em `Hp`/`CurrHp`), `SetHpMp` (`0x0181`, 28 B), `Action Effect=1` e `UpdateEtc`;
personagem vivo mantém só o `Action` anterior. `wyd-protocol` ganha `payload/estado_score.rs`
(`UpdateScore`, layout da referência `score.go`, `H` até a captura 7662), `payload/estado_hpmp.rs`
(`SetHpMp`, 28 B: `Hp@12`/`Mp@16`/`ReqHp@20`/`ReqMp@24`, `V` na referência OpenWYD
`Basedef.h:2024-2034`/`SendFunc.cpp:1722-1752` e Go `protocol/score.go:103-116`; `H` no cliente
7662) e `WireField` para `[i16; N]`; 43 layouts portados. O `Restart` usa `ReqHp`/`ReqMp` no piso
do HP/MP atual (como `SetReqHp`/`SetReqMp` e `s.ReqHp = e.HP` do porte Go); o alvo de poção
pendente continua `H` por não ser modelado. A validação da captura 7662 está preparada em
`crates/wyd-server/tests/integracao/captura_restart.rs`: com `WYD_CAPTURE_RESTART=<capture.wydcap
fora do repositório>` exige captura completa, `C2S Restart`, `UpdateScore` 152 B com
`Hp`/`CurrHp=2` seguido imediatamente de `SetHpMp` 28 B (`Hp=2`, `Mp` igual a `Mp`/`CurrMp` do
score e pisos de `ReqHp`/`ReqMp`), `PKInfo` próprio logo depois, `Action Effect=1/Speed=2` com
rota zero e `UpdateEtc` 48 B imediatamente depois, todos com o mesmo `HEADER.ID` e `KeyWord` do
`C2S Restart`; sem a variável, não roda e não inventa bytes. O loopback novo em
`testes_visibilidade::restart` cobre a morte de B (HP 0 persistido, `RemoveMob::DEATH` ao
atacante/observador e ao próprio B), o `Restart` (`UpdateScore` HP=2, `SetHpMp` 28 B com HP=2 e
`PKInfo` próprio, `Action` até o spawn de Armia, `UpdateEtc`), a posição no mundo
(`PresencaNoMundo`) e o relogin lendo HP=2 (`CNFAccountLogin`), sem frames extras ao
atacante/observador fora da vista. `H` restantes: valor 2 do HP, layout/ordem de
`UpdateScore`/`SetHpMp`/`UpdateEtc` pós-morte no cliente 7662 (a captura real com o handler novo
ainda não foi executada; `restart-d4-*` é anterior ao handler), perda de EXP/item, chaos e ordem
de `Resist`/`Affect`; o restante de `G-03` e `MobKilled`
  seguem pendentes. **Caminho SQL real (2026-12-28, `V`):** `tests/sistema/restart_pg.rs` (feature
  `pg`, 3 testes em `--test sistema restart_pg`) sobe processo real e dois clientes TCP contra
  PostgreSQL descartável (18.7 local com `initdb`/`pg_ctl`, migrations como `wyd_migrator`, sem
  `.env`), usando `SessaoPostgres`/`AdaptadorCore` e o papel `wyd_game`: o ataque persiste HP 0 e
  versão 1 em `game.character_status`/`game.character` antes do ack, e o `Restart` grava HP 2 e
  versão 2 via `SaveCharacterHp` antes de `UpdateScore`/`SetHpMp`/`PKInfo`/`Action`/`UpdateEtc`.
  No caso `restart_com_commit_incerto_fecha_conexao_sem_reenviar_hp_2`, um gatilho diferido com
  sequência faz o `COMMIT` falhar depois de enviado; o log emite `result=restart_hp_recusado ...
  erro=CommitUncertain` e `result=encerrada motivo=persistência de sessão: restart incerto`, a
  conexão fecha sem responder quadros, o HP permanece 0 (rollback) e a sequência de tentativas
  fica em 1 (sem reenvio); a versão pode avançar pelo checkpoint do release. `--test sistema` tem
  36 casos com `--features pg` (com DB migrado e seeds; `semear`/`delivery_pg` toleram as fixtures de
  seed e o `restart_pg` drena os NPCs revelados no spawn).

**Alvo repetido sem skill (2026-12-28):** paridade legada confirmada (`V`): o laço de
`Exec_MSG_Attack` em `Source/Code/TMSrv/_MSG_Attack.cpp:297-331` percorre todos os slots de
`m->Dam[]`, lê `m->Dam[i].TargetID` e só pula alvo vazio/morto (`Hp <= 0`); cada slot aplica dano e
desconta `pMob[idx].MOB.CurrentScore.Hp` (`:1535-1624`), sem conjunto de alvos visitados. O porte
Go (`tmserver/internal/handler/combat.go`, laço `for i := range body.Dam`) também não deduplica.
Assim, no corpo a corpo sem skill o mesmo alvo em `AttackTwo`/`Attack` recebe um golpe por slot no
mesmo pacote/cooldown (dois rolls, dano limitado ao HP restante; se o primeiro mata, o segundo slot
recebe zero e uma única morte é registrada). A cena já segue esse fluxo (`visibilidade/combate.rs`)
e persiste um único HP final por sessão (`registrar_atingido`); o loopback novo
`alvo_repetido_sem_skill_em_dois_slots_leva_dois_golpes_no_mesmo_cooldown` e o direto
`alvo_repetido_no_mesmo_pacote_persiste_apenas_o_hp_final` travam a regra; protocolo inalterado.

### 45.4 Revisão de olhos frescos (2026-12-27)

- **Ataque e cena (revisão 2026-12-28, `V`):** `selecao::ataque::tratar_corpo` separa erro de
decode de erro de resposta/persistência: `CommitUncertain` da recompensa fecha a conexão sem
responder o ataque (antes caía em `corpo_invalido`), provado por
`recompensa_incerta_fecha_a_conexao_sem_resposta_de_ataque`; a cena empresta o mob sem clonar
`Carry[64]` (`alvo_mob_valido`), retira a posição duplicada de `AbateDeMob` e centraliza
`dano_zero`/`registrar_atingido`. Alvo repetido no mesmo pacote grava um único HP final, e mob
repetido após morrer recebe zero, uma única recompensa e um único `RemoveMob::DEATH`.
`testes_visibilidade::combate_cena` cobre cooldown (recusa em 799 ms, aceita em 800 ms e recusa
não desloca a janela), alvo repetido/morto de jogador e de mob; `combate_morte` cobre o abate
repetido e a falha incerta. **MP e ouro (revisão 2026-12-28, `V`):** skill que altera MP persiste
por `SaveCharacterMp` (`SaveCharacterMp`/`salvar_mp_personagem`/`salvar_mp`) antes da resposta de
ataque; o HP do próprio conjurador alterado (skill 30) entra em `atingidos` e persiste por
`SaveCharacterHp`; o ouro do abate continua em `SaveCharacterReward`. O loopback
`skill_que_abate_mob_persiste_mp_e_ouro_e_o_relogin_le_os_dois` cobre o ciclo (skill 72, MP 100→90,
abate do mob, ouro e EXP/nível gravados, relogin lendo MP e moeda persistidos). 20 testes de
  loopback, 4 diretos de cena, `wyd-server` lib 476, `wyd-core` unidade 52 e contrato 21; `H` de
  paridade/captura 7662 mantido.
- **Respawn (revisão 2026-12-28, `V`):** `CentralDeCena::mortos` guarda o resumo do jogador
  removido da cena ao morrer (e `GuardaDeCena::drop` o descarta no release); o próprio morto
  recebe `RemoveMob::DEATH` do seu `client_id` em `anunciar_mortes_de_jogadores`, junto com
  atacante e observadores. `restart::renascer` restaura HP=2 (`dominio::renascimento`), persiste
  por `SaveCharacterHp` (falha incerta fecha a conexão), move pelo spawn da última cidade, escreve
  `UpdateScore` (`estado_score.rs`, 152 B), `SetHpMp` (`estado_hpmp.rs`, 28 B), reinsere via
  `registrar`, responde `Action Effect=1` e `UpdateEtc`. O loopback
  `morte_e_restart_renasce_no_spawn_com_hp_restaurado_e_pacotes_do_cliente` cobre o ciclo
  morte→`Restart`→HP/posição/relogin e a ausência de quadros ao atacante/observador fora da vista;
  personagem vivo e os testes anteriores de `Restart` seguem iguais. **`SetHpMp` e validação da
  captura (`P` para a execução):** layout portado de `Basedef.h:2024-2034`/`SendFunc.cpp:1722-1752`
  e Go `protocol/score.go:103-116`; `tests/integracao/captura_restart.rs` valida
  `WYD_CAPTURE_RESTART` (captura completa, ordem/layout de `UpdateScore`/`SetHpMp`/`Action`/
  `UpdateEtc` e HP=2) e retorna sem rodar sem a variável. **Revisão de olhos frescos
  (2026-12-28, `V`):** o ack `RemoveMob::DEATH` ao próprio morto saiu de dentro do lock e passou a
  ser enviado só depois de `SaveCharacterHp(0)` (a fila antiga fica em `CentralDeCena::mortos` e o
  handler a aciona), fechando a corrida com um `Restart` imediato; `registrar` limpa corpo antigo
  da sessão e `registrar_descarta_corpo_antigo_e_restart_posterior_nao_o_revive` prova que um
  `Restart` posterior não revive o corpo descartado (só `Action`, sem
  `UpdateScore`/`SetHpMp`/`UpdateEtc` nem gravação de HP 2); personagem carregado com HP <= 0 na
  seleção (morto que desconectou sem `Restart`) é
  revivido por `hp_de_renascimento` (HP=2, `H` no 7662) e persistido por `SaveCharacterHp`, como
  `ProcessDBMessage.cpp:765-766`. Loopback novo
  `morto_que_desconecta_sem_restart_volta_com_hp_restaurado_no_proximo_login` cobre o relogin; o
  loopback de `Restart` lê o ack do morto antes da resposta do atacante e confere o HP 0 já
  gravado. Ordem mantida: `UpdateScore` → `SetHpMp` → `PKInfo` próprio (de `registrar`) → `Action`
  → `UpdateEtc`; `H` de layout/valor/ordem no 7662 mantidos. O caminho SQL real de
  `SaveCharacterHp` no respawn e o `CommitUncertain` do `Restart` foram cobertos em PostgreSQL
  descartável pelos dois testes de `tests/sistema/restart_pg.rs` (HP 0→2 persistido, conexão
  fechada sem reenvio na falha de `COMMIT`).   **Corrida HP 0/HP 2 do respawn (2026-12-28, `V`):**
  `CentralDeCena::retirar_morto` espera a pendência de HP 0 do ataque terminar antes de devolver o
  corpo ao respawn; `enviar_ack_de_morte` confirma o ack na fila antes de liberar a espera,
  preservando a ordem do cliente. Não há trava por personagem no canal: a ordem HP 0→HP 2 vem da
  espera, e o `SaveCharacterHp` do PostgreSQL serializa pela linha de `game.session`
  (`FOR UPDATE`). O loopback
  determinístico `restart::concorrencia::respawn_espera_hp_zero_do_ataque_e_grava_hp_dois_depois`
  bloqueia o HP 0 no repositório de teste, verifica que o respawn espera e que o HP 2 só grava
  depois, terminando com HP persistido 2 e log `[(12,34,0),(12,34,2)]`. `wyd-server` lib 483,
  `--test sistema` 36 com `--features pg`, `--test integracao` 31 (1 de captura retorna sem
  `WYD_CAPTURE_RESTART`), contrato 21, `wyd-protocol` 43 layouts portados (lib 80, contrato 34,
  integração 6, propriedade 3).
- **Respawn (revisão de olhos frescos, 2026-12-28, `V`):** o corpo do morto é guardado em
  `CentralDeCena::mortos` sob o lock da cena antes de qualquer `RemoveMob::DEATH` (ordem de locks
  `sessoes`→`mortos`; `GuardaDeCena::drop` e `Restart` não seguram o outro lock), então um
  `Restart` imediato sempre vê o morto; removidos `personagem_morto`, `renascer` e `guardar_corpos`
  (uma leitura só no `Restart`, `registrar` chamado direto). Falha de `SaveCharacterHp` no
  respawn: `CommitUncertain` fecha a conexão; erro sem commit devolve o corpo a `mortos` e não
  responde, permitindo repetir o `Restart`. No handler de ataque, HP/MP/recompensa mantêm a
  política existente (`CommitUncertain` fecha sem resposta; demais erros só logam), e o HP do alvo
  morto é persistido antes da resposta ao atacante. O loopback de MP/ouro passou a aceitar o
  portão `UNKGOLD` fechado (`etc.coin >= 1_000`, sempre conferindo persistência e relogin), sem
  depender do relógio. `wyd-server` lib 480, contrato 21, `wyd-protocol` 43 layouts portados; sem
  mudança de protocolo.
- **Acesso ao baú na moeda (`V`):** `Deposit`/`Withdraw` passaram a exigir `class == 3 &&
  learned_skill_mask & 0x2000` (HT) ou NPC `merchant=2` na vista, como `TradingItem`; sem acesso
  respondem `CloseCargo` sem ler nem persistir (`selecao/bau/moeda.rs`,
  `visibilidade::guarda_do_cargo_na_vista`). Teste novo
  `deposito_e_saque_exigem_guarda_na_vista_ou_skill_ht` cobre recusa, `CloseCargo` e HT; os testes
  de moeda passaram a abrir a cena com guarda. `H` de layout/ordem de captura 7662 permanece.
- **Makefile e configurações (`V`):** `rust-test-*` usam `cargo test` e `rust-cov*` usam
  `cargo llvm-cov` (sem `nextest`); comentários de skills no `Makefile`, `.vscode/settings.json`,
  `.vscode/launch.json`, `.vscode/tasks.json`, `.pre-commit-config.yaml` e skills comuns foram
  alinhados ao estado real (sem referência morta a task `nextest`/Python sem suíte).
- **Verificação:** `cargo test -p wyd-server --lib bau` 26/26; `cargo test -p wyd-server --lib` 449
  e `--test contrato` 21; `pre-commit run --all-files` 12/12; `make help` e `make doc-build` verdes;
  sem commit/push e sem alteração de CI. O `Makefile` não foi testado em alvos que exigem
  PostgreSQL (`rust-test-integration`/`rust-test-e2e`).

**Morte, EXP, item e chaos do G-03 pela referência (2026-12-28, `V` referência; `H` 7662):**
a investigação do OpenWYD (`MobKilled.cpp`/`death_exp.go`/`pvpkilled.go`/`player_death.go`,
`Basedef.h:89`, `_MSG_Restart.cpp`) mostrou que o build de referência mantém `PKDrop` desligado
(não há drop de item da mochila na morte), usa fórmula de EXP por nível (`alpha` = intervalo
`g_pNextLevel`, divisores 20/22/25/30/35/40/45/50/55/70/85/100 por faixa, teto 150.000, ×3 para
`10 < PKPoint <= 25` e ×5 nos demais, teto 30.000), protege Mortal abaixo de `FREEEXP=35` no nível
legado 0-based (`level <= 35` no banco 1-based), aplica `/6` no PvP de campo (`+ curKill*perda/4`
no ramo `SameClan`), não perde EXP no PvP de cidade/arena (inclusive bloco `(1,31)`) e usa `PKPoint` em
`1..=150` (`0` = nunca persistido vira 75; `game.character_chaos.cp + 75`). O port substituiu a
tabela inventada (`RegrasDeRespawn`, três faixas, percentual, chance de drop, `SendItem` vazio e
`respawn_segundos`/180 s) por `dominio::renascimento::{pk_point_de_cp,
perda_de_exp_pve, perda_de_exp_pvp, penalidade_de_morte, save_de_penalidade, TipoDeMorte}` e
`dominio::progressao::curva_de_morte` (limiar 401 incluído para o nível 400). `PersonagemResumo`
ganha `cp`, lido por `LEFT JOIN game.character_chaos` em `personagem/lista.rs`, e o `PKPoint`
convertido aparece em `MobName[12]` de `CNFCharacterLogin`/`CreateMob`. No ataque, o corpo morto
guarda `TipoDeMorte` pela posição da vítima; `restart::renascer` aplica a fórmula depois do
`SaveCharacterHp(2)`, persiste a EXP pelo mesmo `SaveCharacterReward` (sem item), atualiza o
resumo e envia `UpdateScore`/`SetHpMp`/`PKInfo`/`Action`/`UpdateEtc`, sem `SendItem`. O loopback
`restart_aplica_penalidade_de_exp_da_referencia_sem_dropar_item_e_volta_com_hp_dois` cobre
nível 36, PKPoint 20, EXP 200.000 → 199.603, item preservado, persistência e relogin; os 8 testes
puros de `dominio::renascimento::testes` cobrem CP/PKPoint, `FREEEXP` 35/36, PvE/PvP, `×3/×5`,
`/6`, tetos, arena, save sem item e respawn. Verificação: `cargo clippy -p wyd-server --all-targets
-- -D warnings`, `cargo test -p wyd-server --lib` 492, `--test contrato` 21,
`--test integracao captura_do_restart`, `cargo test -p wyd-core --test unidade` e
`cargo test -p wyd-db --lib` 122 verdes (`--features pg` não executado nesta rodada). A corrida
HP 0/HP 2 continua provada por
`restart::concorrencia::respawn_espera_hp_zero_do_ataque_e_grava_hp_dois_depois` (`V`).

**Prova PostgreSQL real do `cp` no G-03 (2026-12-28, `V`):** o teste
`restart_carrega_cp_do_character_chaos_no_postgres_real_e_aplica_penalidade` em
`tests/sistema/restart_pg.rs` insere `cp = -55` para o alvo e deixa o atacante sem linha em
`game.character_chaos`; no processo real, `CNFCharacterLogin.mob.mob_name[12]` do atacante vale 75
(o `LEFT JOIN` devolve `cp` 0 e `PKPoint` neutro) e o do alvo vale 20; após a morte e o `Restart`
no campo (nível 36, EXP 200.000), `UpdateEtc.exp` e `game.character.exp` valem 199.603; a vítima
fica com `cp = -54`, `CurKill = 0`, `TotKill = 9` (recuperou 1 de CP, zerou `CurKill` e manteve
`TotKill`) e o assassino sem linha ganha `cp = -2`, `CurKill = 1`, `TotKill = 1`. Executado em
`postgres:17` descartável (41 migrations como `wyd_migrator`): 1 passed.

**Persistência de EXP sem item e autorespawn de 180 s como regra de produto (2026-12-28, `V` unidade/loopback):**
a morte persiste a EXP por `save_de_penalidade` no `SaveCharacterReward`, preservando nível e moeda;
`PKDrop` está desligado, nenhum item de `Carry` muda na morte e o item 753/1726 (`Equip[13]`, carga
de `EF_SANC` em `refine`, `MobKilled.cpp:3483-3499`), que não é `Carry`, foi modelado em
`dominio::renascimento::item_de_morte` (ver abaixo). A revisão de olhos frescos cortou o caminho especulativo de itens de
`Carry` da penalidade (`itens_da_penalidade` e mudanças de item em `save_de_penalidade`), sem perda
de garantia porque a produção não tem decisão de item. O **respawn automático** é regra de produto do dono (2026-12-28),
não valor da referência nem do cliente 7662: o build de referência só tem `Restart` C2S
(`_MSG_Restart`), então a regra explícita é 180 s após a morte, igual para todos os personagens,
sem prazo por faixa. `dominio::renascimento::{RESPAWN_AUTOMATICO_SEGUNDOS,
respawn_automatico_vencido}` concentra o prazo (`180`); `Morto` guarda `morto_em`, `CentralDeCena`
recebe `RelogioDeParede` injetável (padrão `RelogioDeParedeSistema`) e a varredura de 100 ms no
CPSock chama `processar_respawn_automatico` → `restart::renascer_automatico` para cada morto
vencido, reutilizando persistência, spawn da última cidade e pacotes do `Restart` manual. A varredura
de fundo não é ligada em teste de unidade; o loopback
`morto_renasce_sozinho_aos_180_segundos_do_relogio_injetado` usa relógio fixo e chama
`processar_respawn_automatico` manualmente: aos 179 s não há quadro (socket não bloqueante) e aos
180 s saem `UpdateScore`/`SetHpMp`/`PKInfo`/`Action`/`UpdateEtc`, HP 2, EXP 200.000 → 199.603, item
591 preservado e relogin; os testes puros de `dominio::renascimento::testes` cobrem a constante 180,
o limite 179/180 s e relógio voltando no tempo. O timeout ocioso do CPSock não desconecta mais o
morto: quando `ler_frame` devolve `TimeoutIdle` e `CentralDeCena::esta_morto` é verdadeiro,
`selecao::manter` chama `ConexaoDeRede::renovar_ociosidade` e continua o loop; sessões vivas mantêm
o prazo normal. O loopback determinístico `restart::timeout`
(`morto_nao_e_desconectado_pelo_timeout_ocioso_e_renasce_depois`) usa perfil curto (300 ms), prova
que o morto renova o prazo e não recebe EOF, que `Restart` ainda o faz renascer e que a sessão viva
fecha pelo timeout depois do respawn. O loopback
`restart::automatico::morto_sobrevive_ao_timeout_ocioso_e_renasce_sozinho_aos_180_segundos` combina
esse perfil curto com o relógio fixo e prova a renovação, a ausência de EOF, 179 s sem quadro e o
respawn automático aos 180 s sem `Restart` manual. A corrida entre o watchdog e o `Restart` manual foi
serializada por `CentralDeCena::retirar_morto` (marcador `renascendo`): só o vencedor renasce e o
perdedor não envia `Action`; coberto por
`restart::concorrencia::watchdog_e_restart_manual_disputam_o_morto_e_so_um_renasce`. A corrida de
HP entre dois ataques foi serializada por `CentralDeCena::persistir_hp_do_alvo` (trava
`persistencia_hp` + releitura do HP corrente da cena) e coberta por
`combate_concorrencia::gravacao_atrasada_de_hp_nao_sobrescreve_o_valor_mais_novo`. O loopback
`restart::commit_incerto::commit_incerto_no_primeiro_alvo_ainda_entrega_ack_e_respawn_do_segundo`
prova que, com `CommitUncertain` na persistência do primeiro alvo de `AttackTwo`, o segundo recebe
o ack de morte e renasce com HP 2. Verificação: `cargo fmt -p wyd-server`, `cargo clippy -p
wyd-server --all-targets -- -D warnings`, `cargo test -p wyd-server --lib` 506 verdes,
`cargo test -p wyd-net --lib` 29 verdes e `git diff --check` limpos. A suíte do servidor com
`--features pg` rodou em PostgreSQL 17 descartável recriado com as 41 migrations e os sete seeds:
506 na lib, contrato 21, `sistema` 36 com os três casos de `restart_pg`, e2e e integração verdes.
A revisão de olhos frescos manteve as travas de respawn (`renascendo` + espera do HP 0) e de HP
(`persistencia_hp` + releitura) porque não há trava por personagem no canal e o custo é um mutex
curto por cena; cortou o caminho especulativo de itens de `Carry` da penalidade, sem uso em
produção.

**Chaos da morte PvP (2026-12-28, `V` referência; `H` 7662):** `dominio::renascimento::chaos`
porta `pvpkilled.go` no ramo padrão disponível no resumo (`SameClan=false`, `Guilty=false`,
`atWar=false`, sem capa). No campo o assassino perde `clamp(3*PKPoint/ -25, -9, 0)` de CP e a
vítima recupera `+1` de `PKPoint` se `PKPoint < 75`; em cidade/arena o assassino perde
`clamp(3*PKPoint/ -20, -9, 0)` e a vítima não recupera. O assassino ganha `CurKill` (limite 200) e
`TotKill` (limite 32767); o `CurKill` da vítima zera e o `TotKill` dela não muda. A migration
`0041_character_kill_streaks.sql` acrescenta `cur_kill`/`tot_kill` a `game.character_chaos`
(`SCHEMA_VERSION=41`), `PersonagemResumo` os carrega e `MobName[13]`/`MobName[14..15]` (LE) os
enviam em `CNFCharacterLogin`/`CreateMob`. `CharacterRewardSave.chaos: Option<ChaosSave>` grava o
CAS de CP/streaks na mesma transação de `SaveCharacterReward`; na morte PvP o chaos do assassino vai
na recompensa do ataque e o da vítima é gravado antes do ack de morte. `restart::renascer` usa para
a penalidade de EXP o `cp` anterior à recuperação da vítima, e o `cp` recuperado permanece
persistido. Cobertura: 3 testes puros novos em `dominio::renascimento::testes` (campo, arena,
tetos/recuperação), teste novo de `SaveCharacterReward` só de chaos em `wyd-core` e loopback
`restart::chaos::morte_pvp_no_campo_persiste_cp_e_streaks_junto_da_morte` (vítima `-55→-54`,
`CurKill` 3→0, `TotKill` 9; assassino `0→-2`, `CurKill` 1, `TotKill` 1, antes do `Restart`; EXP
199.603 no respawn). O teste PostgreSQL real
`restart_carrega_cp_do_character_chaos_no_postgres_real_e_aplica_penalidade` foi ampliado para
conferir `MobName[13..15]`, a gravação real de CP/streaks dos dois personagens e a penalidade pelo
`cp` anterior.

**Item de morte 753/1726 em `Equip[13]` (2026-12-28, `V` unidade/loopback; `H` 7662):**
`dominio::renascimento::item_de_morte` modela o item como `Equip[13]` (slot Familiar), com a carga de
`EF_SANC` persistida em `ItemResumo.refine`: `mudanca_do_item_de_morte` decrementa um ponto e, ao
zerar (inclusive carga 0), limpa o slot devolvendo `after_item: None`; `aplicar_item_de_morte`
atualiza o resumo em cena. `CharacterRewardSave` ganhou `equip: Option<EquipItemChange>`
(`slot` 0–15, CAS `expected_item`/`after_item`), validado no core (inclui save só de equipamento,
sem mudança de EXP) e gravado em `game.character_item` slot 13 na mesma transação do respawn
(`PyD`/`wyd-db`); `save_de_penalidade` inclui a mudança mesmo sem perda de EXP. Testes puros
`item_de_morte_753_1726_em_equip_13_decrementa_e_limpa_ao_zerar` e
`save_de_penalidade_persiste_item_de_morte_mesmo_sem_perda_de_exp` e loopbacks determinísticos
`restart::item_morte::restart_decrementa_carga_do_item_de_morte_753_em_equip_13_e_persiste`
(753 refine 2→1, persistido e relido no `CNFCharacterLogin` com `EF_SANC` 43) e
`restart::item_morte::restart_limpa_item_de_morte_1726_ao_zerar_carga_e_persiste` (1726 refine 1→
slot vazio, linha removida) cobrem a regra. O envio imediato de `SendItem` ao cliente e a captura
7662 seguem `H`. Verificação (`V`): `cargo test -p wyd-core --test unidade` 55,
`cargo test -p wyd-db --lib` 122, `cargo test -p wyd-server --lib` 510,
`cargo test -p wyd-server --test contrato` 21 e
`cargo clippy -p wyd-core -p wyd-db -p wyd-server --all-targets -- -D warnings` verdes.

**Suíte `--features pg` em PostgreSQL 18.7 descartável (2027-01-01, `V`):** banco recriado do zero
com as migrations e os sete seeds e rodado com `RUST_TEST_THREADS=1`: `lib` 595/595, `contrato`
12/12, `controle_tls` 6/6, `sistema` 61/61 (inclui `restart_pg` 3/3, `arch_pg`, `troca_canal_pg`
4/4 e `sessao_processo_pg`) e `integracao` 31/31. Nessa rodada o `e2e` ficou 10/12 porque
`login_dois_canais::cliente_completa_login_nos_dois_canais_e_recusa_invalidos` e
`pin_sem_log::pin_nao_aparece_em_log_resposta_nem_rotulo` só semeavam `WYD_SERVER_ACCOUNTS`, e o
login lê conta e PIN de `game.account` (`ContasPostgres`).

**Fixtures de login no banco e `e2e` 12/12 (2027-01-01, `V`):** os dois testes passaram a semear
`portal.person`, `game.account` e `game.account_wallet` por `preparar_conta_no_banco` em
`tests/suporte/login_comum.rs` (senha e PIN com hash argon2id), a passar `WYD_DB_URL_GAME` ao
processo filho e a limpar as linhas criadas ao fim; o `login_dois_canais` usa contas distintas
(`teste01` no canal 1, `teste02` no canal 2) para não colidir sessão viva e o `pin_sem_log` confere
que o PIN novo persiste em `game.account.pin_hash`. Banco `wyd_e2e_local` recriado do zero com
migrations e sete seeds no PostgreSQL 17.12 local do Compose (mesmo servidor, removido ao fim) e
`cargo test -p wyd-server --features pg --test e2e -- --test-threads=1`: 12/12 verdes `RC=0`.

**Revisão de olhos frescos (2027-01-01, `V`):** `listener::processar_respawn_automatico` passou a
liberar o morto (`esquecer_morto`) e encerrar o socket quando `renascer_automatico` devolve erro
(`CommitUncertain` de `SaveCharacterHp`/`SaveCharacterReward`), igual ao `Restart` manual incerto;
antes a sessão ficava em `renascendo` sem corpo em `mortos`, com o timeout ocioso renovado para
sempre e sem respawn. O loopback
`restart::automatico::respawn_automatico_com_commit_incerto_fecha_a_conexao_e_libera_o_morto`
prova o EOF e a liberação; `cargo test -p wyd-server --lib respawn_automatico_com_commit_incerto`
verde (1/1). A rodada `--features pg` achou fixtures desatualizadas por mudanças anteriores e elas
foram corrigidas: `arch_pg` passou a esperar o rosto evoluído (`face + 5 = 36`) e `restart_pg`
semeia `skill_bonus` derivado sem a skill 5 para a seleção não sincronizar `skill_bonus` e subir
`version` antes do ataque; nos testes de processo, `trocar_frame_e_manter` usa `peek` (não consome
o primeiro byte da auto-seleção do login com token) e a entrada em cena do token lê
`CNFCharacterLogin` + `CreateMob` + `PKInfo` por `ler_entrada_em_cena`, sem enviar
`CharacterLogin`. `pre-commit run --all-files` passou nos 12 hooks (`RC=0`). O operador decidiu
manter o desenho atual de travas/espera/item de penalidade, sem simplificação. A documentação de
`G-03` passou a ter uma única redação: `g-03-pk-chaos-e-morte.md`
§1 declara a regra vigente (`PKDrop` desligado, sem drop da mochila, item 753/1726 em `Equip[13]`)
e as RFs/§3/§5 deixam de afirmar drop por faixa como regra atual; este registro tirou o item
753/1726 da lista de pendências acima.

## 46. PvP em cidade e Arena_PvP de Armia (2026-12-28, `V` referência/cliente; `H` 7662)

A referência OpenWYD (`/tmp/w2pp_openwyd`, commit `7404db3`) **não bloqueia PvP em toda a cidade**:
`tmserver/internal/world/city.go` define `PvPZone = Arena || Village` e `Source/Code/TMSrv/_MSG_Attack.cpp:1345-1410`
só aplica `CantKillUser`/`Guilty` fora de cidade/guerra; o gate de atributo `0x40` sob o atacante exige
alvo com PK ou `Guilty` (`_MSG_Attack.cpp:405-419`), e `MobKilled.cpp:3131-3140` não tira EXP em
cidade/arena. Os testes Go `pvp_zone_test.go` confirmam dano em `armia square` e `armia arena` e a
área de guerra de Armia em `(220,220)`; o campo leste `(2185,2100)` fica fora de `PvPZone`.

No cliente 7662 (`V`), `client/minimap.dat` traz `Arena_PvP` em `(2123,2144)`; `client/Env/AttributeMap.dat`
marca `0x40` em `x=2124..2147, y=2140..2155` (células `x=531..536, y=535..538`), dentro do
`CityLimit` de Armia `2052..2171 × 2052..2163`; `Campo_(Armia)` em `(2144,2102)` tem atributo `0x01`
e `Zona_de_Teleporte(Campo_Armia)` em `(2141,2069)` tem `0x11`, não `0x40` (medido nos três
`AttributeMap.dat`; o retângulo é o mesmo em `Env`, `Mesh` e `UI`). Não há prova de zona PvP no
"campo" de Armia; a `Arena_PvP` fica dentro da cidade.

No servidor Rust atual o gate de PvP continua `regras.pvp_permitido(true)` (`acoes.rs`), sem consultar
posição, `CityLimit` ou bit `0x40`; portanto o runtime libera PvP em qualquer ponto do canal normal.
A diferença entre esse comportamento e os gates da referência (`PvPZone`, alvo sem PK/`Guilty` em tile
`0x40`) e o comportamento real do cliente/servidor 7662 em cidade seguem `H` até captura e decisão;
nenhum código foi alterado nesta rodada. Ver `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-03-pk-chaos-e-morte.md`
(regra) e `planejamento-0.1.0/wyd-db/lacunas.md` §10.3 (localização medida no cliente).

**Limites ainda `H`/fora desta fatia:** (1) o gatilho real no cliente 7662 não foi capturado
(`H`); a regra de 180 s é de produto (`V`), não da referência, e o timeout ocioso do morto é adiado
até o respawn; (2) a penalidade é aplicada
no `Restart` (fluxo atual), enquanto a referência desconta no evento de morte e envia `UpdateEtc`+
chat — diferença de momento documentada; (3) `SameClan` real, `Guilty`, guerra e capa 548/549 ×3
não estão integrados (sem dados no resumo);
as três faixas de chaos da RF-PVP-002 (limiares e efeito em drop/tempo) não estão
implementadas porque a referência não as implementa; (4) layout/ordem/valores
da morte no cliente 7662 seguem `H` até a captura real; o restante de `G-03` (captura 7662,
`SameClan`/`Guilty`/guerra/capa e faixas da RF-PVP-002) e `MobKilled` continuam pendentes.

## 47. Regeneração de HP/MP, poções, familiares e macro (2026-12-28, `V` unidade/loopback; `H` 7662)

**Regeneração natural (`V` referência Go/C++; `H` 7662):** o legado (`ProcessSecMinTimer.cpp`,
`mobai.go`/`hpmp.go`) mantém `ReqHp`/`ReqMp` por sessão, roda 10 ticks de 1 s e cresce o alvo em
`Level+30` (nível do banco é 1-based; o legado usa nível−1) a cada 10º tick; cada tick aplica até
2000 do alvo (`ApplyHp`/`ApplyMp`) e o crescimento e a aplicação acontecem no mesmo tick. Morto
(`HP <= 0`) não regenera. Dano reduz `ReqHp` com piso no `HP`; custo de skill reduz `ReqMp` (skill 22
zera `ReqMp` em Go `combat.go:758`). HP alterado gera `UpdateScore` ao próprio e aos visíveis; só MP
alterado gera `SetHpMp` ao próprio; a persistência usa o checkpoint de HP/MP (`SaveCharacterHP`/`MP`).
O domínio puro está em `crates/wyd-server/src/dominio/vida.rs` e o tick em
`visibilidade/vida_regen.rs` + `cpsock/regeneracao.rs` (`processar_regeneracao`, thread de 1 s fora de
teste).

**Poções 400–409 (`V` seed antigo/loopback):** valores atuais vêm do seed antigo (HP 50/200/300/400/
500; MP 50/200/300/400/500). `PotionDelay=100ms`; o uso soma no `ReqHp`/`ReqMp` limitado ao máximo
(HP só se `HP > 0`), consome 1 unidade/limpa o slot, responde `SendItem` + `SetHpMp`; dentro do delay
reenvia `SendItem` sem consumir. A persistência é feita via `CharacterRewardSave.items`
(`CarryItemChange`) **antes** de aplicar a poção; `CommitUncertain` devolve `Erro::Persistencia`.
Handler em `selecao/item.rs` (`Opcode::UseItem`).

**Familiares Imp 753 / Nyerds 769 / Griupan 1726 (`V` referência/loopback; `H` 7662):** Imp (753) e
Griupan (1726) já eram itens de morte no respawn (`Equip[13]`, carga em `EF_SANC`/`refine`): cada
morte consome uma carga e limpa o slot ao zerar, persistido com `CharacterRewardSave.equip`. O Nyerds
(769) salva a vítima do golpe mortal: consome carga de `Equip[13]`/limpa o slot, restaura
`HP=MaxHp` e `req_hp=MaxHp`, mantém a vítima em cena (não entra em `mortos` nem envia
`RemoveMob::DEATH`), persiste `equip` na mesma transação e enfileira `SendItem(Equip,13)` +
`UpdateScore`. O protocolo 7662 não tem `Emotion`/`SendEquip`; o envio imediato ao cliente e a
classificação de zona (C++ só ignora 753/1726/769 em RvR/GTorre/Castle) seguem `H`/fora desta fatia.
A referência **não tem ataque/IA de familiar**: eles são itens passivos/reativos de `Equip[13]`.

**Lacunas nomeadas:** (1) **refino** não está implementado no servidor; `_MSG_UseItem.cpp` também tem
refino (incluindo Nyerds 769 com cap +9 em `refine.go`/C++:802) — registrar como lacuna aberta;
(2) **macro/auto-ataque** não existe no servidor nem na referência: o cliente inicia o ataque e o
handler `Attack`/`AttackOne`/`AttackTwo`/skill já existe, não há laço servidor de macro; (3) captura
7662 real de poção/regeneração/Nyerds (`Emotion`/`SendEquip`/valores de tela) e o E2E completo
portal → launcher → cliente real continuam `H`; o fluxo portal → admin → conta de jogo está em
`wyd-portal/tests/e2e/fronteira-papel.mjs` (`V` 2026-12-28 verde contra `wyd_test`, após corrigir
`Content-Length` no cliente HTTP do portal), o login CPSock com conta do banco em
`crates/wyd-server/tests/e2e/login_com_dsn.rs` e a automação do cliente em
`wyd-client/automacoes/`, mas não há um caso único encadeado nem cliente real executado nesta rodada.

**Testes desta fatia (`V`):** 5 unitários em `dominio::vida::tests` (tabela 400–409, poção em morto e
no máximo, dano com piso, regeneração com crescimento/teto) e 3 em
`dominio::renascimento::testes::item_morte` (753/1726, 769, save de equip sem EXP); 4 loopbacks em
`testes_visibilidade/vida` e `vida_familiares` (`useitem_consum...` com delay e persistência,
regeneração natural com `UpdateScore` próprio/vista, regeneração só de MP com `SetHpMp`, Nyerds 769
sem `RemoveMob::DEATH` e com `SaveCharacterReward.equip`). A guarda de 300 linhas obrigou a dividir
módulos novos (`vida_regen.rs`, `sessao.rs`, `ataque_nyerds.rs`, `regeneracao.rs`, `aceite.rs`) e
testes em `vida_apoio.rs`/`vida_familiares.rs`/`cena_selecao.rs`. `cargo clippy -p wyd-server
--all-targets -- -D warnings` e `cargo fmt --all -- --check` verdes; prova completa da rodada em
`testes-analise.md` §14.


---

## 48. Comandos de GM por sussurro e equipe oficial de testes (2026-12-29, `V`/`P`)

**Implementado (`V`):**
- **Protocolo:** o cliente 7662 envia `/gm <comando>` como `MessageWhisper` ao alvo `gm`, com o
  restante da linha no texto (`move 2095,2050`). O servidor aceita somente o alvo `gm` e os
  comandos canônicos abaixo, sem prefixo `+` e sem aliases. Nenhum comportamento normal do jogo
  muda com a flag desligada.
- **Gate:** feature flag `gm-commands` ligada por `WYD_SERVER_GM_COMMANDS=1` (também `true`,
  `on`, `yes`) + `game.account.role IN ('moderator', 'admin')` na conta do personagem em cena.
  Produção fica desligada por padrão; auditoria em log `result=gm_comando`/`result=gm_recusado`
  com sessão, conta, comando e resultado, sem segredo nem texto livre da mensagem.
- **Comandos:** `/gm move x,y`, `/gm goto nome`, `/gm set [alvo] campo valor`
  (`level`, `exp`, `coin`, `hp`, `mp`, `magic`, `learned`, `skillbonus`, `scorebonus`,
  `specialbonus`, `critical`, `savemana`, `str`, `int`, `dex`, `con`, `ac`, `damage`,
  `attackrun`, `cp`, `special1..4`), `/gm item index [qty]`, `/gm heal`, `/gm notice texto`,
  `/gm save`, `/gm kick nome`, `/gm mute nome [on|off]`, `/gm snoop nome`, `/gm allsummon`,
  `/gm create mob_id`.
- **Extras e `/gm save` (`V`, 2027-01-01):** `kick` encerra a conexão do alvo; `mute` silencia
  ou libera o chat global; `snoop` alterna a cópia do chat do alvo para a sessão do GM;
  `allsummon` teleporta os personagens em cena para a posição do GM; `create` cria mob combatente
  do template na posição do GM; `set alvo campo valor` aplica e persiste em outro personagem em
  cena. `/gm save` executa o checkpoint do canal (`persistir_gm`) e responde "GM: estado
  persistido" somente quando a posição da sessão foi gravada; falha de checkpoint responde
  "GM: falha ao persistir". Evidência em `tests/sistema/gm_extras_pg.rs` e nos testes de parser
  `dominio::gm::testes`; no fio, o mesmo teste prova que o alvo silenciado recebe
  "Voce esta silenciado" e não entrega o `/g`, e que o `snoop` entrega ao GM o chat local do alvo
  fora de alcance enquanto desligado não entrega.
- **Persistência e cena:** cada ajuste é gravado na transação de `game.character`/status/scores/
  special/chaos/item via `AdaptadorCore::aplicar_gm`; a cena recebe `UpdateScore`, `SendItem`,
  `MessagePanel` e o teleporte responde `Action` de viagem, com validação de slot e limites.
- **Equipe oficial:** `seeds/personagens.sql` foi redesenhado para as contas de
  `WYD_ADMIN_ACCOUNTS` (`admin1`..`admin5`): vaga 0 Mortal 400 completo, vaga 1 Arch 400 completo
  com todas as skills/linhagens do catálogo, montarias e consumíveis; vagas 2 e 3 vazias. `teste01`
  fica sem personagens (`Aprendiz`/`Cavaleiro`/`Feiticeira`/`Caçadora` por soft-delete).
  `staff.sql` cria as contas oficiais com `role = 'moderator'`. `admin.sql` e `mercado.sql`
  passaram a referenciar os novos personagens; `login_com_dsn.rs` usa a conta oficial com senha por
  ambiente (`WYD_E2E_ADMIN_PASSWORD`/`WYD_ADMIN_ACCOUNTS_PASSWORD`, vaga 0 `Aegis`).
- **Armia:** o respawn oficial `(2096, 2096)` já está fixado em `dominio/cidade.rs` e nos
  testes de `Restart`/entrada em cena; o teste de PvP deve teleportar do respawn oficial para o
  local de teste com `/gm move 2135,2147` (ou `/gm move 2123,2144`).
- **Evidência desta rodada:** `cargo test -p wyd-server --lib dominio::gm` — 4/4;
  `cargo check -p wyd-server --all-targets` — sem erros; `make db-seeds-check`
  (`wyd-ops/scripts/ci/seeds-aceite.sh`) — `OK`, 7 consultas em 0 e contagens estáveis na segunda
  execução com os novos seeds.
- **Atualização 2026-12-31 (`V`):** sintaxe canônica `/gm <comando>` sem `+` e sem aliases;
  `cargo test -p wyd-server --lib dominio::gm::testes` — 4/4; `cargo check -p wyd-server
  --all-targets --features pg` — RC 0; automação `pytest` (21 testes) e `ruff` verdes; captura
  real `captura-gm-2026-12-31-01` (`F-habilidades`) registrou `result=gm_comando sessao=114
  conta=2 comando=move resultado=ok x=2095 y=2050` e `gm_teleport_ok=True`; a captura fechou
  `ok=false` porque o Skillmaster não abriu (`skillmaster_aberto=False`, §53); a sessão posterior
  `captura-skillmaster-2026-12-31-02` repetiu `result=gm_comando sessao=115 conta=2 comando=move
  resultado=ok x=2095 y=2050` e abriu o Skillmaster (`skillmaster_aberto=True`, §53), com `ok=false`
  por `arquivos_originais=false`.
- **Captura `F-gm` (2026-12-31, `V`):** a sessão real `captura-gm-2026-12-31-04` (`F-gm`,
  `sessao_servidor=117`) exercitou no cliente 7662 `/gm set hp 1`, `/gm heal`,
  `/gm notice captura gm`, `/gm item 3003 2`, `/gm save` e `/gm goto Aegis`; todas as linhas
  `result=gm_comando sessao=117 conta=2 comando=<nome> resultado=ok` foram confirmadas
  (`gm_comandos_ok=True`, `acao_ok=true`; `notice destinos=1`; `goto x=2096 y=2096`), com telas
  `06-gm-set.png`..`11-gm-goto.png` e painéis `GM: ok`, `GM: aviso enviado` e `[GM] captura gm` no
  cliente. A captura fechou `captura_completa=true` (`verify=0`, `restore=0`), mas `ok=false` por
  `arquivos_originais=false` (fora do GM). A automação usa a ação `gm_comandos`; o cliente reabre o
  chat com `/` residual depois de um comando de barra, então ela limpa o campo com `BACKSPACE` antes
  de digitar cada `/gm`.
- **Fechamento dos originais (2026-12-31, `V`):** a captura `captura-gm-2026-12-31-04` fechou com
  `arquivos_originais=false` porque o `serverlist.bin` do cliente estava adaptado de uma sessão
  anterior (`305485…` em vez de `d835aef9…`): `preparar_sessao_canal` não restaurava o cliente antes
  do `start`, e `wyd-captura restore` repunha o backup adaptado da sessão depois do restaurador
  Python. `preparar_sessao_canal` passou a restaurar o cliente antes do backup/`start`;
  `parar_sessao` e `parar_sessao_cliente` reaplicam o restaurador validado depois do `restore` da
  CLI. A captura real `captura-gm-2026-12-31-05` (`F-gm`, `sessao_servidor=118`) repetiu os seis
  comandos GM e fechou `ok=true` (`acao_ok=true`, `arquivos_originais=true`, `verify=0`,
  `restore=0`), com `serverlist_sha256_antes` original `d835aef9…`; evidências em
  `D:\WYD\evidencias\captura-gm-2026-12-31-05\`.

**Pendências declaradas (`P`, sem fingir fechamento):**
- **Testes de integração GM (`V`, 2026-12-31):** `cargo test -p wyd-server --features pg --test
  sistema gm_pg:: -- --nocapture --test-threads=1`, com `WYD_SERVER_TEST_URL` exportada do `.env`
  para o PostgreSQL local `wyd` (sem imprimir DSN), terminou **4 passed, 0 failed, 0 ignored** em
  11,32 s (56 testes filtrados): flag desligada recusa com `motivo=flag_desligada` e banco intacto;
  conta sem papel recusa com `motivo=sem_permissao` e banco intacto; `move 2135,2147` responde
  `Action` e `comando=move resultado=ok` e persiste `(2135,2147)`; `set magic 4321` e `item 3003 2`
  respondem `UpdateEtc`/`SendItem` e persistem `magic=4321` e `(3003,2)` na vaga 17. O parser, a
  compilação e os testes de unidade seguem verdes. Os comandos extras do conjunto de referência
  (`kick`, `mute`, `snoop`, `allsummon`, `create`, `set` de outros alvos) seguem sem teste de fio em
  `tests/sistema/gm_pg.rs`. A captura com o cliente 7662 real confirmou `/gm move 2095,2050` (`V`)
  e os seis comandos acima (`V`), com `MessagePanel` observado no cliente. As três pendências `H`
  restantes foram fechadas em 2026-12-31 (abaixo); `goto` para alvo distinto e as recusas no
  cliente 7662 estão cobertos.
- **Fechamento das pendências `H` de GM no cliente 7662 (2026-12-31, `V`):**
  - **Recusa por flag desligada:** `captura-gm-recusa-flag-2026-12-31-01` (sessão 123) enviou
    `/gm heal` com `WYD_SERVER_GM_COMMANDS=0` e confirmou
    `result=gm_recusado sessao=123 motivo=flag_desligada`; a tela `06-gm-recusa.png` mostra
    `GM: comando indisponivel`; `ok=true`, `arquivos_originais=true`; a flag foi restaurada para `1`.
  - **Recusa por conta sem papel:** `captura-gm-recusa-papel-2026-12-31-01` (sessão 124) enviou
    `/gm heal` com `admin1` rebaixado a `player` e confirmou
    `result=gm_recusado sessao=124 conta=2 personagem=1 motivo=sem_permissao`; a tela mostra
    `GM: sem permissao`; `ok=true`, `arquivos_originais=true`; `admin1` foi restaurado e verificado
    como `moderator`.
  - **`notice`/`goto` com segundo cliente:** `captura-gm-dois-clientes-2026-12-31-01` (A = sessão
    125, `admin1`/`Aegis`; B = sessão 126, `admin2`/`Sylph`) confirmou em B
    `/gm move 2135,2147` (`resultado=ok x=2135 y=2147`), em A
    `/gm notice aviso dois clientes` (`resultado=ok destinos=2`) com
    `[GM] aviso dois clientes` na tela de B (`cliente-b/08-b-notice.png`) e em A
    `/gm goto Sylph` (`resultado=ok x=2135 y=2147`; `09-a-goto.png`/`09-b-goto.png`); `Aegis` ficou
    em `(2135,2147) version=104` no banco e ambos os clientes foram restaurados; `ok=true`,
    `arquivos_originais_a/b=true`.
  - **Persistência do `save` após relogin:** `captura-gm-save-2026-12-31-03` (sessão 130) confirmou
    `/gm set level 399`, `/gm move 2145,2147` e `/gm save` (`resultado=ok`), com banco após a sessão
    em `level=399`, `exp=3817000000`, `pos=(2145,2147)`, `version=114`.
    `captura-gm-relogin-2026-12-31-03` (sessão 131) confirmou `em_cena` em `(2096,2096)` e a tela
    `06-relogin-mundo.png` mostra `Nv 399 Aegis`, provando que o estado salvo sobreviveu ao relogin;
    em seguida `/gm set level 400` e `/gm move 2096,2096` restauraram o personagem (`level=400`,
    `exp=4000000000`, `pos=(2096,2096)`, `version=117`). `ok=true`, `arquivos_originais=true`.
    Regra observada: `posicao_de_entrada` (`dominio/cidade.rs`) usa o spawn de Armia `(2096,2096)`
    quando `last_city=0`, então a posição salva no banco não é a posição de entrada nesse caso; a
    persistência foi provada pelo nível visível na tela e no banco. A tentativa
    `captura-gm-save-2026-12-31-02` usou `set hp` e o HP voltou ao máximo antes da consulta; o fluxo
    passou a usar `level` para a prova visível.
  - **Posição salva restaurada com `last_city` diferente de 0:** `captura-gm-save-2026-12-31-04`
    (sessão 135) confirmou `/gm set level 399`, `/gm move 2145,2147` e `/gm save` (`resultado=ok`),
    com banco após a sessão em `level=399`, `exp=3817000000`, `pos=(2145,2147)`, `last_city=0`,
    `version=124`. Para o relogin, o setup local ajustou `last_city=4` (Noatum legado, aceito pelo
    CHECK 0–4 e ignorado como spawn por `posicao_de_entrada`) no personagem 1 (`Aegis`), mantendo
    `pos=(2145,2147)`. `captura-gm-relogin-2026-12-31-04` (sessão 136, `--relogin-entrada
    2145,2147`) confirmou `em_cena sessao=136 ... pos_x=2145 pos_y=2147`, com
    `gm_relogin_entrada_esperada=2145,2147`, `gm_relogin_entrada_ok=True` e tela
    `06-relogin-mundo.png`; `/gm set level 400` e `/gm move 2096,2096` restauraram o personagem e o
    banco final ficou `level=400`, `exp=4000000000`, `pos=(2096,2096)`, `last_city=0`, `version=127`.
    A sessão fechou `ok=true`, `arquivos_originais=true`, `verify=0`, `restore=0`; evidências em
    `D:\WYD\evidencias\captura-gm-relogin-2026-12-31-04`. Fica confirmado que, com `last_city`
    diferente de 0 (aqui o valor legado 4), a posição salva por `/gm save` é a posição de entrada
    restaurada no mundo; com `last_city=0`, a entrada continua usando o spawn de Armia `(2096,2096)`.
- **Capturas reais e segunda leitura (`V`, 2027-01-01):** `servidor-2027-01-01-03` (`F-servidor`,
  `complete=true`, 21 registros, login e cena no peer local; `acao_ok=false` por
  `troca_canal=sem_peer_canal2`) e `cidade-2027-01-01-01` (`F-cidade`, `ok=true`,
  `complete=true`, 22 registros, login/cena) foram executadas via `wyd-automacao`; `verify`
  exit 0 nas duas. O QA designado `Lucas Cantarelli` assinou a segunda leitura das sessões dos
  grupos 1–3 em 2027-01-01T16:36:16Z: 15 `concorda` e 2 `inconclusivo` (`servidor-2027-01-01-03`
  e `cidade-2027-01-01-01`, sem telas na pasta da sessão). Em revisão de 2027-01-01T17:19:41Z,
  as telas e o `resumo.json` de `cidade-2027-01-01-01` foram recuperados da raiz de
  `D:\WYD\evidencias` para `D:\WYD\evidencias\cidade-2027-01-01-01` (SHA-256 e datas dentro do
  intervalo da captura) e a revisão 1 do parecer concluiu `concorda`, mantendo o parecer anterior
  `inconclusivo` como registro (`segunda-leitura-revisao-1.md`, SHA-256
  `caae63fc049e483580d48b8031447ba1a0038e11c0e2e28154f1ab3dbb794c05`). `servidor-2027-01-01-03`
  não tem telas nem resumo recuperáveis; o veredito `inconclusivo` fica mantido e, pela regra §4.7,
  a captura foi repetida em sessão nova `servidor-2027-01-01-34` (`V`, `F-servidor`, `ok=true`,
  `acao_ok=true`, `verify` exit 3 com `complete=false`, `reason=peer_eof` aceito pela regra de troca,
  23 registros, `c2s=376`, `s2c=10212`, bruto SHA-256
  `dc22fad24b4fc6b5dd86b9c492b1955544c97074ee3ec2023ce801e3b213d9de`, `troca_emitida sessao=344`,
  `em_cena` no canal 2 `sessao=345`, telas em `D:\WYD\evidencias\servidor-2027-01-01-34`), com
  parecer `concorda` assinado (SHA-256 `79117a0a93eeffc09b7fb0dfeaa977b431288863b612513f7790a53cbf1cf1c4`).
  Nenhum frame anonimizado nem golden foi criado: continuam pendentes (`P`) da anonimização
  aprovada. O fio real de `MSG_Trade`/`MSG_Party*` de `party`/`trade` continua `H`.
- **Capturas base dos cenários em aberto e grupo 4 (`V`/`P`, 2027-01-01):** o QA designado
  `Lucas Cantarelli` assinou a segunda leitura das 11 capturas base de login+cena de 2026-12-30 em
  2027-01-01T17:34:23Z. `captura-cidade-2026-12-30-01` e `captura-pvp-2026-12-30-01` têm telas e
  `resumo.json` em `D:\WYD\evidencias\<sessao>` (modificações dentro do intervalo da sessão) e
  receberam `concorda` para a captura base (pareceres SHA-256
  `cab024329e97df179625b75586a21363fbe917e734a964bb6da069f88ac354b4` e
  `b01f284d4afc5994d63498304f5f0ab3f842d007784472a14594bdeea94ffa8a`); a ação de mundo específica
  de cada cenário não aparece nas telas e continua pendente de operador (`P`). As outras 9
  (`captura-combate-2026-12-30-01`, `captura-inventario-2026-12-30-01`,
  `captura-comercio-2026-12-30-01`, `captura-quest-2026-12-30-01`, `captura-chat-2026-12-30-01`,
  `captura-treino-2026-12-30-01`, `captura-regeneracao-2026-12-30-01`,
  `captura-gm-2026-12-30-01` e `captura-arch-2026-12-30-01`) não têm telas nem `resumo.json` e
  receberam `inconclusivo` (checklist §4.9 A/D); não viram golden sem tela ou nova decisão do QA
  (§4.9 E). As 11 têm `verify` exit 0, `complete=true`, `reason=stop`, `client_changed=false`,
  hashes conferidos e pareceres em `D:\WYD\qa\<sessao>\segunda-leitura.md`.
- **Troca de canal com `peer_canal2` no cliente 7662 (`V`, 2027-01-01):** a sessão real
  `servidor-2027-01-01-32` (`F-servidor`) confirmou `troca_emitida sessao=340 conta=admin1 de=1 para=2
  slot=0` (`post_401=True`), `token_aceito account=admin1` e `em_cena sessao=341 conta=2 personagem=1
  slot=0 client_id=341` no canal 2. A sessão fechou `ok=true`, `acao_ok=true`, `arquivos_originais=true`,
  `verify=3`, `restore=0`, `captura_motivo=peer_eof` (fim aceito para troca) e `captura_completa=false`.
  As telas `08-transicao-canal2.png`, `09-canal2-selecao-personagem.png` e `10-canal2-mundo.png` mostram
  o personagem no mundo do canal 2, e o canal 2 não registra mais `movimento_recusado`. A automação espera
  `em_cena` e não clica em `Conectar`. A repetição `servidor-2027-01-01-33` (`V`, 2027-01-01,
  wheel reconstruído e instalado no venv, SHA-256 `ab5d3ef8a5abc6b76ec0327951ea99999bec56c5bff8c6e3519c4b369bc17f75`)
  confirmou o mesmo fluxo sem clique de fallback: `troca_emitida sessao=342`, `post_401=True`,
  `token_aceito account=admin1`, `em_cena sessao=343 conta=2 personagem=1 slot=0 client_id=343
  pos_x=2096 pos_y=2096` e `ok=true`, `acao_ok=true`, `arquivos_originais=true`, `verify=3`,
  `restore=0`, `captura_motivo=peer_eof`, 23 registros, `c2s=376`, `s2c=10212`, bruto SHA-256
  `90701746ebfd0ff127e6b04b1d040648e15c5a963f0f748f7ab07e5161845fc9`; `originais` e `WYD.exe`
  conferem, sem processos restantes, e as evidências estão em
  `D:\WYD\evidencias\servidor-2027-01-01-33\` com bruto em
  `D:\WYD\capture\servidor-2027-01-01-33\`. A sessão
  `servidor-2027-01-01-31` fechou com o mesmo `em_cena sessao=339`, mas o clique extra abriu loja no
  canal 2; ela foi movida para `D:\WYD\capture-incompletas\` e `D:\WYD\evidencias-incompletas\` e
  fica fora da fila de segunda leitura. Evidências
  em `D:\WYD\evidencias\servidor-2027-01-01-32\` e bruto em `D:\WYD\capture\servidor-2027-01-01-32\`.
- **Animação de entrada no mundo no login com token (`V`, 2027-01-01):** a sessão real
  `servidor-2027-01-01-32` confirma que o cliente 7662 dispara a entrada em cena ao receber
  `CNFCharacterLogin` + `CreateMob` + `PKInfo` no login com token, sem `CharacterLogin` do cliente.
  O servidor envia os três frames nessa ordem (`auto_selecionar` → `entrar_em_cena`; `testes_troca`
  confere a ordem no fio), e o log do canal 2 registra `visibilidade_pk_proprio sessao=341
  pk_infos=1`, `visibilidade_npcs_entrada sessao=341 criacoes=26` e `em_cena sessao=341 conta=2
  personagem=1 slot=0 client_id=341 pos_x=2096 pos_y=2096`. O cliente não envia `CharacterLogin`;
  o único frame de 12 B recebido no canal 2 é `tolerado camada=selecao`, o mesmo `ChangeCity
  parm=0` do canal 1. No cliente, `D:\wyd-client\client\WYD.log` registra o segundo `New Field
  Scene` em 10:55:01 (`Init Field Scene::Start` 10:55:01, `End` 10:55:03; o primeiro foi 10:54:42
  no canal 1); a tela `08-transicao-canal2.png` (10:55:04) mostra um quadro do efeito de entrada
  (luz azul/branca em círculos sobre `Aegis` em Armia), e `09` (10:55:07) e `10` (10:55:11) mostram
  o personagem no mundo do canal 2 no spawn `(2096,2096)`. O dono observou a animação na sessão
  real. O bruto `capture.wydcap` cobre só o canal 1 (ECAP escuta `127.0.0.2:8281` → canal 1; o canal
  2 usa o túnel de apoio em `127.0.0.3:8281`), e nele os frames 3–5 decodificados são `0x0114`
  (1832 B), `0x0364` (232 B, `Aegis`, `(2096,2096)`) e `0x0166` (16 B), a mesma sequência do login
  normal; os bytes do canal 2 não estão no bruto, então a prova desse lado é o log do canal 2, o
  teste de fio e as telas. A duração e os quadros da animação não foram medidos; a tela 08 registra
  um quadro do efeito.
- `party` (`G-04`) e `trade` (`G-06`): regra pura, estado de sessão, fluxo de convite/aceite/saída
  e liderança, ofertas/duas confirmações/cancelamento e transferência atômica de itens/ouro no
  PostgreSQL foram implementados e testados (`party_trade` no core, `testes_social` e
  `party_trade_pg` no servidor; rateio de EXP em equipe no abate com total conservado e alcance
  de cena). O vínculo de party já atualiza o chat e o drop/EXP por membro elegível foi ligado ao
  abate. O fio real de `MSG_Trade` e `MSG_Party*` continua pendente da captura A1 (`H`), assim como
  o pacote de vida/posição no mini-mapa; guilda (criação/convite/guerra), primeira quest
  individual/equipe seguem pendentes, enquanto os fluxos de level-up já estão cobertos pela fatia
  de `content.level_item` + fila de entrega.
- Montaria (equipar/montar/desmontar) segue pendente de implementação no servidor. O fluxo
  oficial Mortal→Arch foi implementado (`wyd-core::dominio::arch`,
  `SessoesDoCanal::{concluir_quest_arch,criar_arch}`, transação PostgreSQL e migration 0043 com
  `arch_of_id`): quests `a_procura_da_vida_eterna` e `um_novo_comeco`, Pedra da Imortalidade
  (1742), Sephirot (1760..1763), Arch na vaga 1 com nome e classe do Sephirot. O fluxo está
  ligado ao CPSock/NPC por `_MSG_Quest`: Oráculo (`merchant=131`) oferece e conclui as duas
  quests e Rei (`merchant=132`) cria o Arch; `confirm=0` responde fala/oferta e `confirm!=0`
  conclui/cria, com `MessageChat` pelo `mob_id`, `SendItem` ao consumir Pedra/Sephirot e
  `SessoesDoCanal::estado_de_arch`; NPCs custom `6312`/`6313` entraram em `conteudo.sql`.
  Cobertura: `dominio::arch_npc` (3), loopback `arch_quest` (2), processo real
  `arch_processo_pg` (1) e regressão de quest/CPSock (6 + 145).
- **Consumo de objetivos e refresh (2026-12-29, `V`):** as duas quests agora exigem e consomem
  itens da mochila/equipamento na transação de conclusão (`character_item_consumir` e
  `planejar_conclusao_quest_arch`); Quest 1 consome `1741` + `1740` e Quest 2 consome `1744..=1751`
  (8 pedras Sephira), com `content.quest_step` no seed (`conteudo.sql`, 10 passos) e recusa tipada
  `ObjetivoNaoCumprido`. Oferta (`confirm=0`) valida só pré-requisitos; conclusão (`confirm!=0`)
  valida e consome, com fala `quest_sem_itens` em `arch_dialogo.tsv` (13 chaves). A criação do Arch
  envia `SendItem` do consumo e reenvia `CNFNewCharacter` com a lista atualizada de personagens
  (`sessoes.listar_personagens`), permitindo selecionar o Arch sem novo login. GOLD de quest não é
  modelado (`H`, sem coluna/saldo em `game.character`).
- **Evidência PostgreSQL (2026-12-29, `V`):** `wyd_test` foi reconstruído pelo `db-init` (43
  migrations, `content_version` 9, 3 quests, 10 `quest_step`); `cargo test -p wyd-server --features
  pg --test sistema arch` passou 6/6 (`arch_pg`, `arch_extra_pg` com rollback forçado, vaga 1
  soft-deletada e concorrência, e `arch_processo_pg`) e `level_item_pg` passou 3/3 (entrega de
  prêmio, mochila cheia com fila e refino 3). `cargo test -p wyd-core --test unidade arch` 3/3,
  `cargo test -p wyd-server --lib arch` 8/8, `cargo test -p wyd-db --test qualidade` 3/3 e
  `cargo test -p wyd-server --test contrato` 21/21 verdes.
- **Refino na fila de entrega (`H`):** o fallback `ops.delivery_queue` registra apenas a avaliação;
  persistir refino exige coluna aditiva futura (`item_refine smallint NOT NULL DEFAULT 0`), não
  implementada nesta rodada. Skills/atributos do Arch e bônus de nível 370 seguem o estado
  documentado em `planejamento-0.1.0/wyd/classes.md` §4 e `progressao.md` §1 (`H` para regras de
  progressão além da ficha base).
- **Pendências de captura (`H`):** a captura A1 só cobre handshake/login; roteamento/`confirm` e
  textos dos NPCs vêm do cliente 7662 e da referência OpenWYD.

**Decisão de nível do Arch (2026-12-29, `V`):** o nível mínimo do Mortal para criar o Arch é
**300**. `planejamento-0.1.0/wyd/classes.md` §4 e `planejamento-0.1.0/wyd/progressao.md` §1
confirmam 300 como mínimo de criação (dois guias de 2009; dossiê §2.1/D-3); a referência
OpenWYD usa `CurrentScore.Level >= 299` (nível 300 no banco). O **400** é o requisito do
**Celestial** e a recomendação para maximizar pontos. A divergência de
`planejamento-0.1.0/wyd/sistemas/quests.md` §5 ("Mortal 400" na criação) foi corrigida para
**Mortal 300+**. A regra `NIVEL_MINIMO_ARCH = 300` e os testes de fronteira 299/300 não
mudaram.

---

## 49. Fluxo Mortal→Arch — estado consolidado (2026-12-30, `V`/`H`/`P`)

**Dono do registro:** este `lacunas.md` (fluxo do servidor). O DDL é de
`crates/wyd-db/migrations/0043_character_arch.sql`; a regra pura é de
`crates/wyd-core/src/dominio/arch.rs`; o consumo gravado é de
`crates/wyd-core/src/dominio/arch_consumo.rs`; a transação é de
`crates/wyd-db/src/adaptador/postgres/core_repository/commit/arch.rs`; o handler CPSock é de
`crates/wyd-server/src/adaptador/entrada/cpsock/selecao/quest/arch.rs`.

**Decisão da migration `0043` (`V`):** duas linhas vivas com o mesmo nome e a mesma conta
(Mortal na vaga 0, Arch na vaga 1) ligadas por `arch_of_id`, com FK `ON DELETE NO ACTION`.
A unicidade do nome fica em dois índices parciais: `ux_character_nome` para o Mortal
(`arch_of_id IS NULL AND (deleted_at IS NULL OR tem_arch_vivo)`) e `ux_character_nome_arch`
para o Arch vivo. O gatilho `BEFORE` `trg_character_arch_vinculo` exige mesmo nome e conta do
Mortal vinculado e bloqueia mudança de nome/conta do Mortal com Arch vivo; o gatilho `AFTER`
`trg_character_arch_flag` mantém `tem_arch_vivo` e só reage a `arch_of_id`, `deleted_at`,
`account_id`, `name` e `DELETE`. O `down` restaura o índice único antigo e faz soft-delete do
Arch vivo que colide com Mortal vivo; o vínculo `arch_of_id` não é reconstruído por um `up`
posterior. A migration está aplicada em `wyd_test` e o ciclo `up → down → up` da série passa
no alvo `reversibilidade` (4/4, RC=0) em transação com `ROLLBACK` sobre a base local preparada,
sem criar nem esvaziar base.

**Consumo real emprestado na transação (`V`):** as duas quests consomem os objetivos da
mochila/equipamento (`1741` + `1740`; `1744..=1751`) em `character_item_consumir`, e a criação
consome Pedra da Imortalidade (`1742`) e Sephirot (`1760..=1763`) em
`character_item_deletar_retornando`, tudo na mesma transação que grava quest, Arch e `version`.
A transação devolve o consumo que ela realmente efetivou: `concluir_quest_arch` retorna
`Vec<ConsumoDeArch>` e `criar_arch` retorna `CriacaoDeArchGravada { arch_id, consumo }`, com
`esperado` (item do slot antes) e `resultado` (item gravado depois ou `None`) lidos da linha
travada. O handler empresta esse retorno — não o snapshot lido antes da transação — para montar
`SendItem` e atualizar a cena (`arch_consumo.rs`), sem segunda leitura; falha no meio desfaz
consumo, Arch e `version` juntos (coberto por `arch_extra_pg` com rollback forçado).

**Aberto (`H`/`P`):**
- **Captura 7662 (`H`):** a captura A1 cobre só handshake/login; o roteamento de `_MSG_Quest`,
  o valor de `confirm`, os textos dos NPCs e o formato dos frames de quest/Arch vêm do cliente
  7662 e da referência OpenWYD, sem captura real que os confirme.
- **GOLD de quest (`H`):** a recompensa em ouro não é modelada; não há coluna/saldo de GOLD em
  `game.character`.
- **Progressão do Arch além da ficha base (`H`):** a cópia/sincronização de skills e atributos
  com o Mortal segue sem decisão (alternativas em `planejamento-0.1.0/wyd/classes.md` §4), e o
  `+8` atributo/nível e o bônus do nível 370 não são aplicados.
- **Página da migration (`V`, 2026-12-30):** `planejamento-0.1.0/wyd-db/migrations/0043_character_arch.md`
  escrita contra o `.sql` real; a página da `0042` também foi escrita e a lista/checklist estão em 43
  migrations (`SCHEMA_VERSION=43`). A fila de segundas leituras e os guias das capturas `H` foram
  preparados em `wyd-client/docs/planos/programa-de-captura.md` §8–§9 e `guias-de-captura.md` §21.

---

## 50. Ajustes de seed, itens, montaria, canais e logout (2026-12-30, `V`/`H`/`P`)

**Dono do registro:** este `lacunas.md` (servidor/seed). O seed é de
`crates/wyd-db/seeds/personagens.sql`, `staff.sql` e `dev.sql`; a regra de adicionais é de
`crates/wyd-core/src/modelo/adicionais.rs`; o fio do item é de
`crates/wyd-server/src/adaptador/entrada/cpsock/item_wire.rs`; a velocidade é de
`crates/wyd-server/src/dominio/velocidade.rs`; o logout é de
`crates/wyd-server/src/adaptador/entrada/cpsock/logout.rs`.

**Verificado (`V`):**
- **Refino e Brinco:** equipamento dos 10 personagens seed com refino +11 em set/armas/capa/brinco,
  +9 nos acessórios 9–12 e 0 em Nyerdes/montaria; `591` Brinco_de_Athena no slot 8 (acessório),
  slot 11 com `1738` Amuleto dos Amantes; slots 9, 10 e 12–15 preenchidos; `refine_pity` nos slots
  1–8 e 15.
- **Mochila e Bolsa do Andarilho:** mochila 16–79 completa (montarias/ovos, consumíveis, segundo
  conjunto, acessórios, materiais, gemas e kill mark `547`); `3467` Bolsa_do_Andarilho no slot 35.
  O item existe no cliente/ItemList e no catálogo, mas não há mecânica de expansão de inventário no
  cliente 7662 nem no servidor (`Carry[64]` fixo) — a ativação real fica **`H`**.
- **Gold e seleção:** `character.coin = 1e9`, `account_wallet.coin = 1e9`; `character_special = 0`
  nas quatro posições (o `1000` antigo era a origem provável dos "1000 pontos de skill" na
  seleção); atributos base = template `BaseMob`; `score_bonus = (nível-1)×5` e
  `skill_bonus = (nível-1)×3`, sem pontos gastos.
- **Skills:** `character_skill` só com skills universais + classe do personagem; `learned_skill_mask`
  calculado pelos índices aprendidos; `character_learned_skill` completo (255) para as quatro
  páginas.
- **Adicionais:** códigos `EF` 2/3/4/26/42/45/46/54/60 em `character_item.flags` (dois pares) para
  cada peça; `item_wire` envia `EF_SANC` + adicionais em slots livres; gema não vira mais `ef_hp`.
- **Montaria:** montaria no `equip[14]` eleva `attack_run` ao nibble 6 (`0x52` → `0x56`), na seleção
  e no mundo, conforme `item.go:2560-2586` da referência OpenWYD.
- **ESC → personagem:** `_MSG_CharacterLogout` `0x0215` responde `_MSG_CNFCharacterLogout`
  `0x0116` header-only e encerra a conexão, liberando a sessão para voltar à seleção.
- **Canal 1/2 e troca:** Compose publica o canal 1 em `172.25.163.142:8281` (TCP+UDP, mais
  `127.0.0.1:8281`) e o canal 2 em `172.25.163.143:8281` (TCP+UDP) → `8282`; o seed aponta
  status/canal 1 para `.142` e canal 2 para `.143`, e `WYD_SERVER_CROSSOVER_KEY`
  local não é vazia (valor fora de docs/log/chat), habilitando `/srv`. `make docker-deploy-local`
  agora sobe todos os serviços com `docker compose up -d --wait` após o `db-init`.

**Hipóteses abertas (`H`/`P`):**
- Mecânica de expansão de inventário da Bolsa do Andarilho (`3467`) não existe no código; o item
  fica apenas no inventário até prova de uso/implementação.
- Adicional "aprendizagem de skill" (`ef_bonus` 55 candidato) e codificação de fio da gema seguem
  sem prova local; não são enviados no `STRUCT_ITEM`.
- Tela de seleção do cliente 7662 não foi capturada com o gold/skills corrigidos; a correção de
  `character_special`/bonus precisa de confirmação visual no cliente real (`P`).

---

## 51. Fase 3 — `_MSG_ApplyBonus` tipos 0 e 1 (2026-12-31, `V`/`H`/`P`)

**Dono do registro:** este `lacunas.md` (servidor). Regra pura:
`crates/wyd-server/src/dominio/apply_bonus.rs`; handler:
`crates/wyd-server/src/adaptador/entrada/cpsock/selecao/{despacho.rs,bonus.rs}`; persistência:
`crates/wyd-core/src/modelo/bonus.rs`, `crates/wyd-db/src/adaptador/postgres/core_repository/commit/bonus.rs`
e `RepositorioSessao::aplicar_bonus`; plano: `planejamento-0.1.0/wyd-server/docs/planos/fase-3-apply-bonus.md`.

**Verificado (`V`):**
- **Regra (tipos 0/1):** tipo 0 gasta `100` pontos se `score_bonus >= 300` e `1` se `score_bonus > 0`
  (senão `SomenteScore`), valida `detail` 0..3 e soma o atributo; INT/CON somam `2×pontos` a
  `base_score.max_mp/max_hp` e o `current_score` é recalculado por `dominio::score::recalcular`.
  Tipo 1 valida `detail` 0..3, teto por nível `3 × level_db >> 1` (o banco guarda 1-based), cap
  200 ou 255 conforme o bit 7/15/23 do índice 1/2/3 em `learned_skill_mask`; sem pontos devolve
  `SomenteEtc`. Morto, detalhe fora da faixa, atributo no limite e especial no limite devolvem
  decisão tipada sem mutação. O tipo 2 é roteado pelo handler da Fase 5 (§53) antes de
  `apply_bonus::decidir`, que mantém `Ignorar("tipo_fora_do_escopo")` para chamadas diretas.
- **Fio e respostas:** `Opcode::ApplyBonus` (`0x0277`) roteado em `selecao/despacho.rs`; gates de
  sessão/personagem em cena/vivo/corpo válido; tipo 0 envia `UpdateEtc` (48 B) antes de
  `UpdateScore` (152 B); tipo 1 envia `UpdateScore` antes de `UpdateEtc`; o `UpdateScore` vai ao
  sujeito e aos observadores que o veem com `HEADER.ID` do sujeito; tipo 0 sem pontos envia só
  `UpdateScore` e tipo 1 sem pontos só `UpdateEtc` (ordem e `SendScore`/`SendEtc` de
  `_MSG_ApplyBonus.cpp`); recusa/corpo inválido/sem seleção/morto só loga e não responde.
- **Persistência atômica:** `AlteracaoDeBonus` carrega expected/after de `score_bonus` e
  `special_bonus`, além de `atributos`, `especial` e `vida_max`; `commit/bonus.rs` trava
  sessão/personagem, faz CAS em `game.character` (`score_bonus`/`special_bonus`), atualiza
  `game.character_scores.base_*/current_*`, faz upsert de `game.character_special`, atualiza
  `game.character_status.hp_max/mp_max` quando INT/CON mudam o máximo e chama
  `character_touch_version` na mesma transação; `CommitUncertain` devolve `Erro::Persistencia`
  sem reenvio; falha comum não altera a cena.
- **Testes:** 6 unitários em `dominio/apply_bonus/testes.rs` (saldo 299/300, INT/CON base+corrente,
  STR/DEX sem máximo, morto/detalhe/limite, `3×level_db`, caps 200/255 e bits 7/15/23, tipo 2 e
  desconhecido); 3 loopbacks em `testes_visibilidade/bonus.rs` (tipo 0 + multicast +
  `SomenteScore`; tipo 1 com recusa sem gastar + `SomenteEtc` + tipo 2 ignorado; corpo
  inválido/sem seleção/morto); 1 sistema PostgreSQL em `tests/sistema/bonus_pg.rs` (tipo 0 STR e
  CON com status, tipo 1 em `character_special`, rollback por CHECK em atributo inválido sem
  alterar linhas), executado contra o PostgreSQL 17 do Compose local via `WYD_DB_TEST_DSN` (DSN
  não exposta). `dominio::apply_bonus` 6/6; `testes_visibilidade::bonus` 3/3; `bonus_pg` 1/1.
- **Revisão com olhos frescos (2026-12-31, `V`):** o handler deixou de duplicar o gate de morte
  (o domínio devolve `Recusar("morto")`); `PlanoDeBonus.tipo` foi removido e o handler usa o
  `bonus_type` do pedido; `commit/bonus.rs` confere `rows_affected == 1` em `character_scores`,
  `character_status` e `character_touch_version`; não restam campos `coin`, `skill_bonus` ou
  `learned_skill_mask` em `AlteracaoDeBonus`. 6 unitários, 3 loopbacks, `bonus_pg` 1/1 e contrato
  21/21 reexecutados verdes; `pre-commit run --all-files` com os 12 hooks `Passed`.

**Hipóteses abertas (`H`/`P`):**
- **Textos de recusa (`H`):** `g_pMessageStringTable`/`notify` do legado não estão no repositório;
  o servidor só registra `result=applybonus_recusado`/`result=applybonus_ignorado`.
- **Celestial/Subcelestial e `ClassMaster` (`H`):** `+3×400` no teto de maestria e
  `myskillbonus=1500` dependem do modelo de tier/linhagem e ficam fora da Fase 3.
- **Fase 5 (`H`/`P`):** tipo 2 (Skillmaster), gate SOUL (`Limite_da_Alma` 102 só Mortal) e
  pré-requisitos fail-closed de `g_pItemList[5000+idx]`/`game.character_skill` foram entregues na
  §53 pelo plano `planejamento-0.1.0/wyd-server/docs/planos/fase-5-skillmaster-soul.md`.
  `AlteracaoDeBonus` também não carrega `skill_bonus`, `learned_skill_mask` nem `coin`, pois os
  tipos 0/1 não alteram esses campos; a moeda da 8ª skill entra no tipo 2.
- **Captura 7662 (`H`):** o cliente real ainda não foi exercitado para `ApplyBonus`/mensagens de
  teto.
- **Bônus de nível (`H`/`P`):** a concessão de `score_bonus`/`special_bonus`/`skill_bonus` e AC no
  level-up (`MobKilled.cpp`/Go) não pertence à Fase 3; a fatia Mortal foi entregue na Fase 3.1
  (§52). A seed/criação define os saldos iniciais.

---

## 52. Fase 3.1 — Bônus de nível do Mortal (2026-12-31, `V`/`H`/`P`)

**Dono do registro:** este `lacunas.md` (servidor). Regra pura: `crates/wyd-server/src/dominio/nivel.rs`;
modelo: `crates/wyd-core/src/modelo/{personagem.rs,recompensa.rs}`; persistência:
`crates/wyd-db/src/adaptador/postgres/{core_repository/commit/recompensa.rs,personagem/recompensa.rs}`;
plano: `planejamento-0.1.0/wyd-server/docs/planos/bonus-de-nivel.md`.

**Verificado (`V`):**
- **Tier e escopo:** `PersonagemResumo.tier` (`Tier::{Mortal, Arch, Outro}`) é lido de
  `game.character.tier`; só `Mortal` recebe os bônus. `Arch`, God/Subcelestial/God2/Nightmare e
  valores desconhecidos ficam sem bônus (`H` até o modelo completo de tier). A regra não muta o
  resumo quando não há subida, tier fora do escopo, classe inválida ou nível fora de 1..400.
- **Regra Mortal:** `ScoreBonus` = `leveluse - totaluse` (piso zero), com nível 0-based
  (`level_db - 1`), atributos-base de `BaseSIDCHM` (sem equipamento) e breakpoints 254/299/354;
  `SpecialBonus += 2` por nível; `SkillBonus += 3` por nível até DB 200 e `+4` a partir do DB 201;
  `base_ac`/`current_ac += 1` por nível. Nível 400 sem gasto dá `ScoreBonus = 3360` e
  `SkillBonus = 1397`; o `skill_bonus = 897` da seed permanece compatível com 500 pontos gastos.
  O resumo final recalcula o score corrente quando há base válida e preserva HP/MP correntes.
- **Abate e respostas:** `conceder_com_exp` aplica o plano de nível quando há subida Mortal e grava
  `BonusDeNivel` no `CharacterRewardSave`; `acumular` combina expected do primeiro abate com after
  do último. `UpdateEtc` mostra `score_bonus`, `special_bonus` e `skill_bonus`; `UpdateScore` traz
  o AC novo; `dublê` de `recarga` aplica os mesmos campos.
- **Persistência atômica:** `character_bonus_update` atualiza `game.character.score_bonus`,
  `special_bonus` e `skill_bonus` com CAS dos esperados e `game.character_scores.base_ac` e
  `current_ac` com CAS dos esperados; divergência devolve `VersionConflict` e a transação faz
  rollback. `recompensa_valida` exige o bloco apenas com subida de nível e valores não negativos e
  monotônicos. Sem migration; schema e rotas inalterados.
- **Testes:** 5 unitários em `dominio/nivel/testes.rs`; loopback de level-up (3/3 com
  `premio_nivel`) e `dominio::score` 7/7; PostgreSQL real `tests/sistema/bonus_nivel_pg.rs` 1/1
  (bônus/AC persistidos e rollback por CAS divergente) via Compose local com `WYD_DB_TEST_DSN`
  sem expor a DSN; `salvar_recompensa` 4/4 no core; contrato 21/21; `pre-commit run --all-files`
  com os 12 hooks `Passed`.

**Hipóteses abertas (`H`/`P`):**
- **Arch/Celestial (`H`):** fórmula de Arch/Celestial, `MortalLevel` do Arch, `+3×400` e
  `ClassMaster` dependem do modelo de tier completo.
- **Cura cheia e status (`H`):** o level-up não cura HP/MP cheios nem persiste
  `character_status.hp/mp/hp_max/mp_max`; a Fase 2 continua derivando MaxHp/MaxMp do nível.
- **Skill derivado (`V`):** `BASE_GetBonusSkillPoint` por skills aprendidas foi entregue na §54;
  `skill_bonus` desta fatia é o incremento de nível do C++.
- **Captura 7662 (`H`):** o cliente real ainda não foi exercitado para level-up/`UpdateEtc`/`UpdateScore`.

---

## 53. Fase 5 — `ApplyBonus` tipo 2 (Skillmaster) e gate SOUL (2026-12-31, `V`/`H`/`P`)

**Dono do registro:** este `lacunas.md` (servidor). Regra pura: `crates/wyd-server/src/dominio/skill_master.rs`;
modelo: `crates/wyd-core/src/modelo/skill.rs`; leitura/transação:
`crates/wyd-db/src/adaptador/postgres/core_repository/{conteudo_skill.rs,commit/skill.rs}`; handler:
`crates/wyd-server/src/adaptador/entrada/cpsock/selecao/bonus_skill.rs`; porta:
`RepositorioSessao::{dados_de_skill_master,aplicar_skill}`; plano:
`planejamento-0.1.0/wyd-server/docs/planos/fase-5-skillmaster-soul.md`.

**Verificado (`V`):**
- **Fonte fail-closed (decisão do dono):** `dados_de_skill_master(Detail)` lê `content.item_catalog`
  (`item_index = Detail`, habilitada) e `content.skill_catalog` (`skill_index = Detail - 5000`,
  `enabled`), com `req_level/req_str/req_int/req_dex/req_con` e `skill_point`; no seed `5000` dá
  skill 0/custo 24/requisitos 0 e `5102` devolve `None` (fora de 5000..5095). Linha
  ausente/desabilitada, índice divergente, custo ou requisito inválido devolvem
  `DadoAusente`/`DadoInvalido`; sem migration.
- **Regra e SOUL:** `gate_soul` recusa `skill_index == 102` fora de `Mortal`
  (`SoulSomenteMortal`, log `motivo=soul_somente_mortal`), inclusive `Detail 5102`, antes da
  checagem de faixa; em Mortal `5102` continua `DetalheForaDaFaixa` (Sephira 97–101/241 não
  sofrem o gate). A regra valida classe (`skill_index / 24`), bit já aprendido, custo
  (`skill_point <= skill_bonus`), 8º/16º/24º slot (7 bits anteriores, nenhum bit 7/15/23 ligado,
  50.000.000 de ouro), nível e `Special[1..3]` contra `req_int/req_dex/req_con`; `req_str` só é
  lido/validado. O aprendizado liga o bit, debita `skill_point`, cobra ouro só nos slots especiais
  e recalcula o `current_score`.
- **Fio, persistência e respostas:** `ApplyBonus` tipo 2 valida `hp > 0` e `TargetID` em
  `MAX_USER..MAX_MOB` (fora disso ignora sem resposta); sucesso persiste `learned_skill_mask`,
  `skill_bonus`, `coin`, `game.character_scores` correntes e `game.character_skill` (upsert com
  `GREATEST(mastery, 300)`) em transação com CAS e `character_touch_version`; falha/`CommitUncertain`
  não muta a cena (`CommitUncertain` vira `Erro::Persistencia`); resposta `UpdateScore` +
  `UpdateEtc`, com `UpdateScore` multicast aos observadores. Recusa loga
  `result=applybonus_recusado` e, quando `RecusaSkill::mensagem_cliente()` tem texto legado, responde
  `MessagePanel` (ID 0, CP1252) sem gravar; as recusas sem texto legado (`DetalheForaDaFaixa`,
  `DadoAusente`, `DadoInvalido`, `SoulSomenteMortal`, morte, alvo fora da faixa e falha de
  leitura/persistência) só logam.
- **Testes:** 7 unitários em `dominio/skill_master/testes.rs` (6) e `testes_textos.rs` (1);
  4 loopbacks em `testes_visibilidade/skill_master.rs` (sucesso com máscara/pontos sem ouro, 8º slot
  com 50.000.000, SOUL em Arch sem resposta/sessão viva e recusa `JaAprendida` com `MessagePanel` ID 0
  em CP1252 sem gravar); `testes_visibilidade::bonus` 3/3; PostgreSQL real
  `tests/sistema/bonus_skill_pg.rs` 1/1 (lê 5000/5102, grava e prova rollback por CHECK de
  `skill_index` e CAS divergente) via Compose local com `WYD_DB_TEST_DSN` sem expor a DSN; contrato
  21/21. Nesta revisão, `cargo test -p wyd-server --lib skill_master` — 11/11 (`V`).
- **Textos de recusa (`V`):** `RecusaSkill::mensagem_cliente()` usa os textos exatos de
  `Language.txt` (blob `70668d5d…`) e `_MSG_ApplyBonus.cpp` para classe diferente, já aprendida,
  ponto de skill insuficiente, 8º/16º/24º slot (anteriores e já usado), ouro insuficiente, nível e
  especiais; o typo legado de `SlotEspecialExigeAnteriores` foi preservado. `None` para fora da
  faixa, dado ausente/inválido e SOUL. `bonus_skill.rs` envia   `MessagePanel` ID 0 quando há texto.
- **Captura real 7662 (`V`, 2026-12-31):** `skillmaster-2026-12-31-05` (`F-habilidades`,
  `sessao_servidor=134`, cliente 7662 com relay dev-only injetando `ApplyBonus` tipo 2
  `type=0x0277`/18 B) abriu os 4 Skillmasters reais de Armia (`merchant=19`, `shop_type=3`,
  `itens=24`): Foema alvo 1150, Mestre Archi 3782, ForeLearner 1371, Cap.Cavaleiros 1029. Sucesso
  no TK com `detail=5000` -> `result=applybonus ... skill_bonus=873 learned_skill_mask=127
  coin=1000000000`; repetição -> `motivo=ja_aprendida`; `detail=5024/5048/5072` nos outros 3 ->
  `motivo=classe_diferente`. Banco pós-captura: personagem 1 com `learned_skill_mask=127`,
  `skill_bonus=873`, `coin=1000000000`, `version=122`, e `game.character_skill` com `skill_index=0`.
  A captura fechou `ok=true`, `arquivos_originais=true`, `verify=0`, `restore=0`. Quatro
  Skillmasters duplicados fora de Armia (ids 37, 263, 464 e 2843, em `Campo_de_Treino`, com 96
  slots de loja) foram removidos do seed e do banco local (`content.npc_definition` 6.109;
  `content.npc_shop_item` 6.608; 4 Skillmasters restantes); o baú `guarda_carga_4227` id 1212
  `(2104,2050)` (`merchant=2`) foi mantido.

- **Revisão (2026-12-31):** `bonus_skill.rs` não chama mais `pode_aprender` antes de
  `aplicar_aprendizado`; `aplicar_aprendizado` recebe `Option<&DadosDeSkillMaster>` e valida uma
  única vez por `pode_aprender`, preservando `SoulSomenteMortal` para `Detail 5102` em Arch mesmo
  sem dado de catálogo. Plano atualizado com as assinaturas/arquivos reais; o teste de tipo 2
  antigo em `testes_visibilidade::bonus.rs` virou tipo desconhecido.

**Hipóteses abertas (`H`/`P`):**
- **Textos/UI e `TargetID` (`V`/`P`):** os textos legados estão implementados no servidor (`V` em
  `testes_textos.rs` e no loopback de `MessagePanel`) e foram exibidos no cliente 7662 na sessão
  `skillmaster-2026-12-31-05` (`V`: `MessagePanel` ID 0, por exemplo "Não pode aprender
  habilidades de outra classe."). O `TargetID` usado no fio foi o `target` de `result=loja_aberta`
  (1150/3782/1371/1029). A segunda leitura independente está preparada em
  `D:/WYD/capture/skillmaster-2026-12-31-05/segunda-leitura.md` e aguarda a assinatura do QA; o
  aceite/golden da sessão 05 seguem `P`.
- **Origem Sephira e `ClassMaster` (`H`):** livro/quest/drop das Sephira, Celebração/Subcelestial,
  respec, 9ª–12ª skills e uso/cooldown de skill ficam fora da Fase 5.

---

## 54. Derivação de `skill_bonus` por skills aprendidas (2026-12-31, `V`/`H`/`P`)

**Dono do registro:** este `lacunas.md` (servidor). Regra pura:
`crates/wyd-server/src/dominio/skill_bonus.rs`; leitura:
`crates/wyd-db/src/adaptador/postgres/core_repository/conteudo_skill.rs`; adaptador:
`crates/wyd-server/src/adaptador/saida/postgres/sessao/derivacao.rs`; plano:
`planejamento-0.1.0/wyd-server/docs/planos/skill-bonus-derivado.md`.

**Verificado (`V`):**
- **Fórmula:** `derivar_skill_bonus` usa nível 0-based (`level_db - 1`), `+3` por nível, `+1`
  por nível acima de 199, `+112` para `Arch` e subtrai o custo das skills aprendidas; piso zero.
  Mortal 400 sem skills dá `1397`, Arch `1509`; com as Sephira do seed (custo `500`) dá
  `897`/`1009`; `PilulaOrc` soma `9` por parâmetro explícito (padrão `false`).
- **Fonte do custo:** `game.character_skill` é a fonte das skills aprendidas no modelo atual
  (classe + Sephira); `custo_de_skills_aprendidas` soma `content.skill_catalog.skill_point`;
  catálogo ausente devolve `None` e preserva o `skill_bonus` persistido. A máscara `% 24` da
  seed não é usada como índice de custo.
- **Aplicação:** `SessaoPostgres` deriva na leitura de `listar_personagens`, `criar_personagem`
  e `excluir_personagem` e grava o derivado em `game.character.skill_bonus` quando diverge do
  persistido (`sincronizar_skill_bonus`, condicional ao valor lido, incrementa `version`; se outra
  escrita concorrente mudou o campo devolve `VersionConflict` sem sobrescrever); assim o CAS de
  `ApplyBonus` e level-up vê o mesmo valor no resumo e no banco. `Tier::Outro`, classe fora de
  `0..=3`, nível `< 1` e custo negativo não derivam (`H`).
- **Testes:** 5 unitários em `dominio/skill_bonus/testes.rs`; PostgreSQL real
  `tests/sistema/skill_bonus_pg.rs` 3/3 (Mortal/Arch com e sem Sephira sincronizam o persistido;
  personagem com `skill_bonus = 1` antigo vira `27` na leitura, aprende skill 0 com CAS `27 -> 3`
  e sobe de nível 10 -> 11 com CAS `3 -> 6`; skill sem linha em `content.skill_catalog` preserva o
  persistido `55` sem gravar); `sessao_processo_pg::conferir_estado_no_fio` atualizado para
  `skill_bonus = 42` (nível 42, skill 5 custo 81); lib 590/590 e contrato 21/21 verdes.
  `bonus_skill_pg` e `bonus_nivel_pg` verdes.

**Hipóteses abertas (`H`/`P`):**
- **`PilulaOrc` (`H`):** flag do item 470/quest não existe no modelo; a regra aceita o
  parâmetro e o adaptador passa `false`.
- **`Tier::Outro`/`ClassMaster` (`H`):** God/Subcelestial/God2/Nightmare e `+1500` permanecem
  sem derivação até o modelo de tier completo.
- **Sincronização parcial (`H`):** `PilulaOrc` e `Tier::Outro`/`ClassMaster` não derivam nem
  sincronizam; nesses casos o persistido segue no CAS.

---

## 55. Fases S-BOT-0 e S-BOT-1 — plano de população de bots (2027-01-01, `P`)

**Dono do registro:** este `lacunas.md` (fases do servidor). O plano-mestre é de
`planejamento-0.1.0/wyd-bots/docs/planos/populacao-de-bots-e-ia.md`; os planos executáveis são
[`s-bot-0-limite-de-rede.md`](docs/planos/s-bot-0-limite-de-rede.md) e
[`s-bot-1-contratos-de-fio.md`](docs/planos/s-bot-1-contratos-de-fio.md); o limite de transporte
está registrado em `../wyd-net/lacunas.md` `LNET-05`. As fatias de `B7` estão em
`../wyd-bots/docs/planos/b7-sessao-cpsock.md`.

**Registrado:**
- **`LSRV-06` / `S-BOT-0`:** override de dev/teste por
  `WYD_SERVER_CPSOCK_MAX_CONEXOES_POR_IP` e `WYD_SERVER_CPSOCK_MAX_CONEXOES_POR_SHARD`, com padrão
  10/10 preservado; leitura em `bootstrap/configuracao.rs`, aplicação em `subir_login` via
  `RedeCpsock::com_perfil_e_operacoes`, construtor em `PerfilDeRede::com_limites` (`wyd-net`),
  `.env.example`/Compose documentados, testes de padrão 10 e 29 conexões em loopback; critério de
  aceite e pontos de código no plano dono. **Implementado e verificado em 2027-01-01 (`V`)**:
  `cargo test -p wyd-net perfil`, `cargo test -p wyd-server --lib testes_rede_limites` (2/2),
  `cargo test -p wyd-server --lib perfil_de_rede` (2/2), `cargo fmt --all --check` e
  `git diff --check` verdes; sem commit.
- **`LSRV-07` / `S-BOT-1`:** contratos de fio por família, na ordem party → trade → guilda → loja
  pessoal → crafting/guerras. Party e trade já têm regra/casos de uso e prova em banco, mas o fio
  é `H`; `MSG_Trade` tem só candidato de 156 B contra 154 B do porte Go, não portado. Cada família
  só libera cenário no `wyd-bots` depois de captura/golden quando houver fio novo, payload portado,
  handler e prova feliz/recusa/concorrência em loopback; crafting/guerras seguem `H`/`P` até
  proposta de regra e captura. Nenhum código alterado nesta rodada.
