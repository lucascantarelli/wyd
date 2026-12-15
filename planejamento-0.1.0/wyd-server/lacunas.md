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
