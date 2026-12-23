# Esqueleto de ponta a ponta — login, entrada no mundo e um passo

> Pergunta: "qual é a menor fatia que prova, com bytes e com banco, que o cliente entra no mundo e anda?"
> Público: Produto, arquitetura, `wyd-server`, `wyd-protocol`, `wyd-net`, `wyd-core`, `wyd-db`, `wyd-client`, `wyd-bots` e QA
> Dono: equipe do `wyd-server` (composição); o fio é de `wyd-protocol`, a captura é de `wyd-client`, o dado é de `wyd-db`
> Base: `wyd-0.1.0.md` §7.3 e §7.7; `wyd-protocol-0.1.0.md` §9.1; `wyd-protocol/docs/goldens/como-capturar.md` §1, §2 e §7; `wyd-client/lacunas.md` (`LCLI-04`, D3–D6); `wyd-core/lacunas.md` (`LCORE-01`–`LCORE-04`); `wyd-db/migrations/0006_game_character.md` §6.1 e `0007_game_session.md` §6.2/§7; `docs/specs/endpoint-de-captura.md`; `LPRT-10`
> Revisado em: 2026-12-17

**Estado:** proposto (`P`, 2026-11-23). Define **qual** fatia prova o encaixe das fronteiras e **como** se reconhece
que ela passou. Não afirma byte, nome de mensagem nem valor de opcode do handshake completo: nenhum dos três
está medido sem captura nova; o passo 0 tem login CPSock provado pelos bytes medidos do legado (`V`,
2026-12-15) e, desde 2026-12-16, a persistência de sessão/personagem no login/release, a lista de
personagens, a seleção e a entrada em cena pelo fio CPSock estão implementadas e provadas com PostgreSQL
real (inclusive no e2e `tests/e2e/login_com_dsn.rs` contra PostgreSQL 17 descartável e dois processos reais, sem `sleep`; `V`, 2026-12-16).
O passo 6 (`Action`/movimento) e o vínculo de produção entre entidade e sessão/personagem no
`CheckpointPostgres` estão implementados e provados com PostgreSQL real (inclusive e2e, sem `sleep`; `V`,
2026-12-16): a seleção cria a entidade na posição inicial e vincula, o release faz despawn/limpa a sessão e
grava a posição resultante pelo checkpoint, com duas sessões liberadas em sequência seguras. O catálogo de mapas/cena jogável continua fora. O passo 6 passou a consumir o deslocamento puro do
`wyd-sim` em 2026-12-17 (`LSIM-09`, `FORMULA_VERSION = 1`): `Action.speed` chega como `velocidade`,
`MotorDoCanal::mover_para_com_velocidade` calcula o passo por eixo com
`wyd_sim::movement::deslocamento(velocidade, 1, TERRENO_NEUTRO_BPS)` e o core valida a cena/avança 1 tick
(`lacunas.md` §19). A conversa de jogo completa de `G-05` via `MessageChat` entrou em 2026-12-17, fora do
esqueleto (`lacunas.md` §17, com party em produção pendente do subsistema de party e valores `H` pendentes
de `F-chat`/C); `LCLI-03`/`LPRT-03`/`LPRT-06` fecharam como decisão de escopo/registro; as capturas reais do `WYD.exe`
foram executadas em 2026-12-20/21 (6 completas, 0 aceitas), mas falta a segunda leitura independente e o
aceite. O consumo de controle (`kick`/`broadcast`) pelo CPSock
entrou em 2026-12-17 (`lacunas.md` §18): a fila aceita pelo HTTP é consumida com o listener no ar,
`broadcast` entrega `MessagePanel` CP1252/128 B no escopo e `kick` encerra só o alvo com release `Admin`.
Em 2026-12-17 o listener CPSock do processo de produção passou a ecoar a sonda UDP de 4 bytes na mesma
porta TCP/UDP (`status::servir_sonda_udp`, `8281/udp`/`8282/udp` no Compose, teste em
`cpsock/testes_rede.rs`; `lacunas.md` §22); na revisão da N3 do `wyd-net` (2026-12-17) o mesmo listener
passou a conter erro persistente de aceite com recuo de 50 ms–1 s (log e recuperação testados) e a provar
em socket real a devolução de vaga total/cota por IP no limite (`cpsock/testes_rede.rs`, 10 testes), pré-requisito para o cliente 7662 habilitar `Conectar`; no
Compose de dev, o override publica `/serv00.htm` do canal 1 em `127.0.0.1:80` (`WYD_SERVER_STATUS_PORT`)
e o canal 2 no alias `127.0.0.2:8281` TCP+UDP (`lacunas.md` §23), fechando o caminho da lista do cliente
7662; o deploy/ingresso de produção do `EPROD` segue aberto (`endpoint-de-captura.md`). O próximo item em aberto é o catálogo de mapas/cena jogável, bloqueado por fonte/curadoria, além da
capturas reais A1/F executadas em 2026-12-20/21 (0 aceitas; falta segunda leitura independente e anonimização). A decisão sobre `economy/repasse` foi fechada em
2026-12-17 pela opção A: fica fora do `wyd-server` (`reorganizacao-em-camadas.md` §9) e o passo 6 fecha
com o movimento (`lacunas.md` §19). Em 2026-12-17 o ECAP/CLI passaram a suportar duas sessões
simultâneas em IPs de loopback distintos (`127.0.0.1:8281` e `127.0.0.2:8281`), cada uma com seu
`serverlist.bin` próprio, habilitando as capturas com dois clientes (`B5`/`E13`, `lacunas.md` §20);
em 2026-12-18 o adaptador ganhou `--dois-canais` (canal 1 `127.0.0.1`, canal 2 `127.0.0.2`) e o
`bootstrap/contas` passou a criar todas as contas declaradas em `WYD_SERVER_ACCOUNTS_SEED` quando o
destino não existe.

## 1. O que a fatia prova — e o que fica fora

"Esqueleto" é o caminho mínimo que atravessa **cliente real → fio → processo do canal → mundo em memória →
banco**, sem nenhuma regra de jogo além de mover um passo. Ele existe para provar que as fronteiras se encaixam
antes de qualquer família de mensagem nova; não é demonstração, não é feature e não substitui o E2E de nenhum
sistema.

| Dentro | Fora, e por quê |
|---|---|
| handshake e enquadramento provados por captura | — |
| autenticação de conta de jogo | cadastro e login web: `wyd-portal` (auto-cadastro decidido em `A7`); a fatia usa conta sintética do seed de desenvolvimento |
| lista e seleção de personagem | criação/edição de personagem: não é necessária para entrar e andar |
| entrada na cena com estado inicial | combate, inventário, chat completo (canais/sussurro/grito/`/gm`) e comércio: famílias de `0.4.0`–`0.7.0` (`wyd-protocol-0.1.0.md` §9.1) |
| mapa e passo observável: `Action` chega pelo CPSock, a velocidade e o destino atravessam `SessoesDoCanal`/`PresencaDoCanal` até `MotorDoCanal::mover_para_com_velocidade`, que consome `wyd_sim::movement::deslocamento` em terreno neutro (`FORMULA_VERSION = 1`), avança 1 tick e deixa o core validar/limitar à cena real 4096×4096 (`LADO_DO_MAPA`, `lacunas.md` §39); save de posição no release é provado pelo checkpoint real (posição/versão em `game.character`), e catálogo de mapas/cena jogável segue fora |
| ciclo de vida da sessão: aberta e liberada | dois canais no mesmo verificação; o segundo entra depois da primeira fatia (`LSRV-02`) |
| — | patch, launcher e serverlist: `X11` decidida em 2026-11-23 (JSON canônico + Ed25519), launcher implementado (`L0`–`L6`) e instalador/updater (`LLCH-04`) pendente; carga e convivência: bots implementados (`B0`–`B6`, 68 testes), com `seeds/dev.sql` e escada de jogo (`LBOT-03`) pendentes |

A consequência prática: a fatia prova fio, sessão, entidade em memória, o passo recebido pelo cliente e a
posição resultante gravada no release pelo `CheckpointPostgres` (posição/versão em `game.character`, também
no e2e real). O vínculo de produção `PresencaDoCanal` → `SessoesDoCanal::com_mundo` cria a entidade na
posição inicial e vincula; o release faz despawn e limpa a sessão sem estado residual, tratando duas sessões
liberadas em sequência. O consumo do deslocamento puro (`LSIM-09`) pelo passo 6 entrou em 2026-12-17; o que não é provado é o mapa jogável;
a seleção/entrada em cena e o passo `Action` foram implementados e provados em 2026-12-16 (e2e real com
PostgreSQL, sem `sleep`), com `LPRT-06`/`LPRT-03` fechadas como escopo/registro; as capturas reais do `WYD.exe` foram executadas
em 2026-12-20/21, mas o aceite/golden segue pendente.

## 2. A sequência mínima

Oito linhas: a pré-condição 0 e sete passos, nesta ordem. Nenhuma delas precisa de família de mensagem fora
de §3.

| # | O que precisa acontecer | Contrato | Estado hoje | O que falta |
|---|---|---|---|---|
| 0 | um processo abre TCP no canal jogável e aceita a conexão do cliente | `X7` | composição, canais, `ready` e shutdown decididos (`LSRV-01`–`LSRV-04`); processo com sondas e login CPSock provado nos canais 1 e 2 (`tests/e2e/login_dois_canais.rs`, 2026-12-15), Compose com cinco serviços healthy na R5 (`docker compose up -d`, 2026-12-15) e prova R6 na stack: login correto/errado nos dois canais, health/ready/métricas e kick/broadcast 200 de dentro da rede, monitoramento do portal sem “Não medido” (`V`, 2026-12-15); consumo de `kick`/`broadcast` pelo CPSock implementado e provado no fio em 2026-12-17 (`lacunas.md` §18), sonda UDP do CPSock de produção ecoada na mesma porta TCP/UDP em 2026-12-17 (`lacunas.md` §22) e `/serv00.htm` na porta 80 e alias `127.0.0.2:8281` do canal 2 publicados no Compose de dev em 2026-12-17 (`lacunas.md` §23) | nada de decisão; passos 1–7 feitos no escopo do esqueleto; falta o deploy/ingresso de produção do `EPROD` (decisão de deploy fora do spec); capturas reais executadas em 2026-12-20/21 (0 aceitas; falta segunda leitura independente e anonimização) e mapa/catálogo de cena; o deslocamento `LSIM-09` é consumido no passo 6 desde 2026-12-17 (`lacunas.md` §19) |
| 1 | o cliente e o servidor trocam o handshake CPSock (enquadramento, ofuscação, checksum) | `X1` | forma decidida; login CPSock do passo 0 usa os bytes medidos do legado; `LPRT-03`/`LPRT-06` fechadas como escopo/registro em 2026-12-16 | golden do fio (capturas reais executadas em 2026-12-20/21; aceite pendente de segunda leitura independente e anonimização) |
| 2 | a conta de jogo autentica | `X3`, `X5` | login CPSock do passo 0 implementado e provado nos dois canais; `CNFAccountLogin` leva a lista de personagens da conta; build-alvo fixado (`LPRT-09`) | capturas reais do `WYD.exe` para golden (executadas em 2026-12-20/21, 0 aceitas) |
| 3 | o servidor devolve a lista de personagens da conta | `X3`, `X5` | implementado em 2026-12-16: `listar_personagens` no `wyd-db`/`RepositorioSessao` e `CNFAccountLogin` (2008 B, `SelChar` 840 B) montado com `CP1252` | nada de decisão; captura real executada em 2026-12-20/21, aceite pendente |
| 4 | a seleção grava `character_id` na mesma sessão | `X5` | implementado em 2026-12-16: `CharacterLogin` (20/36 B, slot @12) → `SessoesDoCanal::selecionar_personagem` → `CNFCharacterLogin` (1832 B; `CharacterLoginFail` 12 B para corpo inválido, slot fora de 0–3/vazio, sessão ausente ou falha de persistência), com `character_id` persistido na mesma linha de `game.session` e provado no e2e real `tests/e2e/login_com_dsn.rs` | nada de decisão; captura real executada em 2026-12-20/21, aceite pendente |
| 5 | o personagem entra na cena com estado inicial | `X3` | implementado em 2026-12-16: `CNFCharacterLogin` (`ID 30000`, `StructMob` 816 B) + `CreateMob` (`CreateType=2`, `HEADER.ID=30000`, `mob_id=client_id`) enviados pelo `selecao.rs`, verificados pelo fio no e2e real; a seleção cria a entidade em `posicao_inicial()` via `PresencaDoCanal` e vincula no `CheckpointPostgres` | catálogo de mapas/cena jogável continua fora; a fórmula do deslocamento (`LSIM-09`) é consumida no passo 6 desde 2026-12-17 (`lacunas.md` §19) |
| 6 | um passo muda a posição e o resultado chega ao cliente | `X2`, `X3` | implementado em 2026-12-16 e ampliado em 2026-12-17: `Action` do CPSock → `SessoesDoCanal::mover_personagem_com_velocidade` → `PresencaDoCanal::mover_com_velocidade` → `MotorDoCanal::mover_para_com_velocidade`; a velocidade do `Action.speed` vira entrada de `wyd_sim::movement::deslocamento(velocidade, 1, TERRENO_NEUTRO_BPS)` (`FORMULA_VERSION = 1`), o passo é limitado por eixo e o core valida/limita à cena real 4096×4096 (`LADO_DO_MAPA`), avança 1 tick em `Simulacao::avancar` e drena eventos; resposta `Action` com posição resultante/target, `HEADER.ID=30000` e `ClientTick` ecoado; testes unitários (7 do motor + 6 da presença), CPSock (velocidade chega à presença), PostgreSQL e e2e (posição esperada por `passo_esperado` a partir da posição inicial do CNF) | mapa jogável/catálogo de cena; `economy/repasse` decidido fora do servidor em 2026-12-17 (opção A, `lacunas.md` §19) |
| 7 | a sessão é liberada com `released_at` e motivo | `X5` | decidido (`A10`, `A14`); `liberar_sessao` grava `released_at`/motivo e o login CPSock libera a sessão persistida com `ReleaseReason::Disconnect` ao fim da conexão (2026-12-16) e com `ReleaseReason::Admin` quando o `kick` consome o comando e encerra o socket alvo (2026-12-17, `lacunas.md` §18), provado no processo real + PostgreSQL + cliente TCP em `tests/sistema/sessao_processo_pg.rs` (incluindo relogin que recupera a posição do checkpoint) e no e2e `tests/e2e/login_com_dsn.rs` (login, seleção, entrada em cena, passo `Action`, sessão persistida e release `disconnect`, sem `sleep`); o vínculo de produção `PresencaDoCanal`/`SessoesDoCanal::com_mundo` faz despawn e `CheckpointPostgres::limpar_sessao` limpa alvos e contagem sem estado residual, com duas sessões liberadas em sequência provadas em `tests/sistema/sessao_pg.rs` | mundo jogável completo/mapa seguem fora; o deslocamento `LSIM-09` é consumido no passo 6 desde 2026-12-17; captura real executada em 2026-12-20/21, aceite pendente |

### 2.1 Regra `core` × `sim` aplicada ao passo 6 (`LCORE-03`, 2026-11-23)

O `wyd-sim` calcula apenas o **deslocamento puro**: recebe entrada tipada e imutável (por exemplo,
velocidade, tick e modificador de terreno) e devolve saída tipada, sem ler sessão/mapa, sem mutar
estado, sem relógio, RNG ou I/O; o mesmo vetor produz o mesmo vetor. O `wyd-core` valida sessão e
personagem, resolve mapa/colisão, consome o `ClientTick`, aplica a posição resultante e emite o
resultado. A fórmula concreta **não** é decidida aqui: é a de `LSIM-01` (`Q-SIM-1` = A) e a aritmética
é a de `LSIM-04` (`Q-SIM-4` = A), ambas em 2026-11-23.

**Prova mínima:** vetor de entrada/saída no `sim`; teste do core com mundo falso mostrando que um
estado inválido rejeita o passo sem mover a posição. A inexistência de fórmula duplicada no core é
defeito de revisão, não uma segunda implementação. A expressão A foi adotada pelo dono em 2026-12-17
(`LSIM-09`) e o passo 6 do `wyd-server` passou a consumi-la em `bootstrap/composicao/mundo.rs`
(`lacunas.md` §19); `economy/repasse` fica fora do servidor por decisão de 2026-12-17 (opção A).

## 3. Opcodes mínimos

**Regra desta seção:** nome e valor de opcode **não** aparecem aqui. O catálogo é gerado (`LPRT-16`) e a página
dona é `wire/opcodes/*`, com o total medido em `wire/tabela-de-opcodes.md` (a escrever, `LPRT-20`) — páginas do
`wyd-protocol` que ainda **não foram escritas**. Até o golden existir, cada
linha é `H` com a lacuna que a fecha — inclusive a quantidade, que é o **mínimo desta fatia**, não o total do
sistema.

| # | Família | Direção | Papel da mensagem | O que ela precisa carregar | Fecha com |
|---|---|---|---|---|---|
| 1 | `autenticacao` | cliente → servidor | pedido de login | login, credencial e a versão que o cliente declara | `LPRT-03`, `LPRT-06`; build em `LPRT-09` |
| 2 | `autenticacao` | servidor → cliente | resultado do login | aceito ou recusado, com motivo tipado | `0.2.0` |
| 3 | `personagem` | servidor → cliente | lista de personagens | vaga, nome (texto), classe e nível | `LPRT-06` e `0.2.0` |
| 4 | `personagem` | cliente → servidor | seleção | vaga ou identificador do personagem | `0.2.0` |
| 5 | `cena-e-mundo` | servidor → cliente | entrada na cena | identificador do personagem, mapa, posição inicial e estado visível | `0.3.0` |
| 6 | `movimento` | cliente → servidor | pedido de passo | direção ou destino, mais o `ClientTick` | `0.3.0` |
| 7 | `movimento` | servidor → cliente | resultado do passo | posição resultante, mais o `ClientTick` | `0.3.0` |

O **envelope** não é opcode e não entra na contagem: `HEADER` de 12 bytes, `Size`, `KeyWord` e `CheckSum`. Os 12
bytes vêm do baseline de referência (nota de abertura de `wyd-protocol-0.1.0.md`; `H` para o codec novo) e são
provados pelo golden do fio, não por esta página.
Se a captura mostrar que o handshake tem mais de uma mensagem, o mínimo sobe — a página registra o número de
partida, não um teto.

## 4. Goldens mínimos

**Cinco cenários, seis capturas**, porque o procedimento proíbe cenário misturado: um cenário por captura, os
dois sentidos, a build na ficha (`goldens/como-capturar.md` §2, itens 2, 3 e 5) e a segunda leitura (§1,
item 4). A captura A foi dividida em A1 (handshake) e A2 (mundo) para que `LPRT-03` não dependa de login e
cena que ainda não existem.

| Captura | Cenário | Família | Goldens de mensagem que alimenta | Pré-requisito |
|---|---|---|---:|---|
| A1 | abrir o cliente contra o `ECAP` e capturar o handshake; registrar a build na ficha antes de qualquer login | fio | 0 (alimenta os 3 goldens do fio) | `ECAP` e `PEER-A1` ([spec](../specs/endpoint-de-captura.md)); peer pela opção A, porque C foi reprovada em 2026-11-23 (§9.1); build fixada em `Q-PRT-1` (7662 + SHA-256); D3 (`wyd-client`) |
| A2 | repetir a sessão e chegar ao mundo, sem outra ação | fio | 0 (confirma o handshake no fluxo) | A1 aceita + passos 1–5 |
| B | um login aceito e um login recusado com conta sintética | `autenticacao` | 2 | `LPRT-06` |
| C | lista de personagens e seleção | `personagem` | 2 | `LPRT-06` fechada |
| D | entrada na cena | `cena-e-mundo` | 1 | `0.2.0` |
| E | um passo e o resultado recebido | `movimento` | 2 | `0.3.0` |

**Mínimo da fatia:** cenários (6 capturas, porque A tem A1 e A2) e **7 goldens de mensagem**, mais os **3
goldens do fio** que a verificação da `0.1.0` já exige (`wyd-protocol-0.1.0.md` §9.1). Medido em 2026-11-23:
**0 capturas e 0 goldens** (`V`, `registro-do-cliente.md` §7). Nenhum ID `G-<familia>-<nn>` é alocado
aqui: o ID nasce na aceitação, no `goldens/catalogo.md`, que ainda não existe (`goldens/como-capturar.md` §7).

## 5. Contratos `X` envolvidos

| Contrato | Papel nesta fatia | Estado | O que falta |
|---|---|---|---|
| `X1` codec do fio | todo byte passa por ele, handshake inclusive | decidido (`LPRT-18`, `LPRT-08`, `LPRT-13`) | prova de byte pelos goldens |
| `X2` ordem por conexão | o passo não pode chegar antes da entrada na cena | decidido (`LPRT-12`) | teste de duas mensagens na mesma conexão |
| `X3` payload tipado | login, personagem, cena e movimento | forma decidida; payload aberto | captura por família (`LPRT-04`, `LPRT-06`) |
| `X5` leitura e persistência | conta, personagens e `game.session` | decidido (`LCORE-04`) e implementado em 2026-12-16 (`CoreRepository`, `AdaptadorCore`, `SessaoPostgres`, `CheckpointPostgres`, `listar_personagens`), com seleção/entrada em cena e vínculo de produção `PresencaDoCanal` provados pelo fio e em PostgreSQL real | capturas reais executadas em 2026-12-20/21 (0 aceitas) para golden; mapa completo segue fora (deslocamento `LSIM-09` consumido no passo 6 em 2026-12-17) |
| `X6` estado durável × memória | save de posição no release | decidido (`LCORE-02`); `pos_x`/`pos_y` desde `0035`, `CheckpointPostgres` grava posição/versão resultantes no release (inclusive no e2e real) e `limpar_sessao` remove alvos/contagem sem estado residual; 100 ticks não gravam antes do release | persistência contínua durante o jogo e mapa jogável ficam fora; deslocamento `LSIM-09` consumido no passo 6 em 2026-12-17 (`lacunas.md` §19) |
| `X7` composição do processo | um processo por canal, um canal nesta fatia | decidido (`LSRV-01`, `LSRV-02`) e composto em `bootstrap/composicao` + Compose da R5 | nada de decisão; falta catálogo de mapas e captura real (passos 6–7 parciais) |
| `X12` captura como prova | origem de todos os goldens | processo e D3–D6 decididos; `ECAP`, CLI (`LCLI-04`) e peer A implementados; duas sessões simultâneas em loopbacks distintos para dois clientes implementadas em 2026-12-17, com `--dois-canais` (canal 1 `127.0.0.1`, canal 2 `127.0.0.2`) e `bootstrap/contas` a partir de `WYD_SERVER_ACCOUNTS_SEED` em 2026-12-18 (`lacunas.md` §20); 0 capturas | capturar A1 e operar dois clientes reais (procedimento em `planejamento-0.1.0/wyd-client/docs/planos/roteiro-manual-de-captura-a1.md` §12, 2026-12-18, não executado) |

Fora de `X`, a fatia depende de `N1`, `N2` e `N4` (`wyd-net`), `C1`, `C2` e `C4` (`wyd-core`) e `S5` (`wyd-server`);
todos estão citados em `wyd-0.1.0.md` §7.3 e nenhum é reaberto aqui.

## 6. Critério de prova de ponta a ponta

A fatia está provada quando **C1–C6 passam na mesma build e no mesmo ambiente**, sem `sleep` como sincronização,
sem `SKIP` e sem captura nova para o replay. O passo 0 já tem login CPSock, health/ready/métricas e controle
provados nos dois canais (`tests/e2e/login_dois_canais.rs`, R6); a persistência de sessão/personagem, a
seleção e a entrada em cena pelo fio CPSock foram implementadas e provadas em PostgreSQL real
(`tests/sistema/sessao_pg.rs`, `tests/sistema/sessao_processo_pg.rs` e `tests/e2e/login_com_dsn.rs` no
PostgreSQL 17 descartável, sem `sleep`; 2026-12-16). C3, C4 e C6 estão provados no fluxo real; C5 está provado para o passo observável na cena real
4096×4096 (resposta `Action` com posição resultante e `ClientTick`, posição/versão gravadas no
release; `lacunas.md` §39), para o consumo do deslocamento puro `LSIM-09` em 2026-12-17
(`lacunas.md` §19) e para o passo medido no cliente real 7662 em 2026-12-21 (sessão 272,
2098/2092 → 2100/2088 no banco), mas não para o deslocamento esperado de um mapa com catálogo e
colisão (catálogo de mapas); C1 continua dependente do golden de captura real
(`LPRT-03` fechada como escopo/registro, captura operacional pendente) e C2 depende do replay do golden.
C7 está provado para login, recusas, health/ready/métricas, controle, seleção e passo `Action` nos dois canais (o e2e `login_com_dsn` roda os dois canais com persistência e release); falta repetir C1 e C2 (golden/captura) e C5 com catálogo/colisão de mapa.

| # | Critério | Como se observa |
|---|---|---|
| C1 | o fio está provado por captura | ficha datada com build e hash, segunda leitura registrada, `LPRT-03` fechada e os 3 goldens do fio aceitos |
| C2 | o handshake aceita o declarado e recusa o resto | replay do golden de login no servidor local cria sessão com `game.session.client_version` igual à versão da build capturada; byte alterado é recusado com erro tipado e **nada** é gravado (`N2`, `N3`) |
| C3 | o login cria exatamente uma sessão viva | `game.session` nasce com `account_id`, `group_id`/`channel` e `client_version`; credencial errada não cria linha; a segunda sessão viva da mesma conta é recusada por `ux_session_viva_por_conta` (`23505`) |
| C4 | a lista e a seleção são da conta autenticada | a lista é o conjunto de `game.character` da conta com `deleted_at IS NULL` (`A14`); depois da seleção, `game.session.character_id` deixa de ser nulo na **mesma** linha |
| C5 | entrar e andar produz o resultado esperado | a resposta `Action` traz a posição resultante com o destino validado/limitado pelo core (cena 4096×4096 desde 2026-12-21, `LADO_DO_MAPA`; `lacunas.md` §39), o `ClientTick` ecoado e o release grava posição/versão pelo `CheckpointPostgres`; duas execuções do mesmo replay produzem o mesmo resultado; o passo consome o deslocamento puro `LSIM-09` em terreno neutro desde 2026-12-17 (`lacunas.md` §19); o catálogo de mapas (`content.map_definition`) e a colisão por tile seguem fora |
| C6 | a sessão é liberada com motivo | ao desconectar, a linha recebe `released_at` e `released_reason = 'disconnect'` (`A10`, `A14`); o reaper (60 s, órfã acima de 180 s) não é critério desta fatia |
| C7 | isolamento de canal | login, recusas, health/ready/métricas e controle kick/broadcast repetidos no canal 2 em processo próprio, sem estado compartilhado (`tests/e2e/login_dois_canais.rs`, 2026-12-15) e na stack real na R6 (`V`, 2026-12-15); persistência, seleção, passo `Action` e release foram provados nos dois canais em `tests/e2e/login_com_dsn.rs` com PostgreSQL descartável (2026-12-16); falta repetir C1/C2 (captura/golden) e C5 com catálogo/colisão de mapa |

**Não são critério:** taxa de quadros, latência, número de jogadores, combate, balanceamento, aparência da tela.
Medir qualquer um deles aqui seria ampliar a fatia.

Uma pré-condição de banco que o critério C3 expõe: `game.session` tem FK composta para `game.server_channel`
(`fk_session_canal`, `23503`), e essa linha é **dado de instalação**, não seed
(`wyd-db/docs/arquitetura/contexto-c4.md`).
Sem provisionar o canal, nenhuma sessão nasce — e o erro aparece como falha de FK, não como falha de fio.

## 7. O que bloqueia a fatia hoje

| Bloqueio | ID | Dono | Efeito |
|---|---|---|---|
| origem da semente do handshake sem captura | `LPRT-03` | pesquisa + arquitetura | fechada em 2026-12-16 como decisão de escopo/registro; as capturas reais do `WYD.exe` foram executadas em 2026-12-20/21, mas o aceite/golden segue pendente |
| encoding e terminador de texto | `LPRT-06` | pesquisa + arquitetura | fechada em 2026-12-16 como decisão de escopo/registro; `CP1252` com `\0` implementado no servidor e testado; capturas reais executadas em 2026-12-20/21, aceite pendente |
| build não registrada na ficha | `LPRT-09` decidido em 2026-11-23 (7662 + SHA-256) | `wyd-client` | sem a ficha, o `client_version` não é atribuível ao alvo |
| operação da captura real | D3–D6 (`LCLI-04`); `docs/specs/endpoint-de-captura.md` | `wyd-server` + `wyd-client` | ECAP e CLI implementados em 2026-12-03; capturas reais executadas em 2026-12-20/21; falta segunda leitura independente e aceite |
| peer de A1 | condição de `LSRV-05` reprovada em 2026-11-23 (§9.1 da spec) | `wyd-server` | A1 depende da opção A; peer `wyd-peer-a1` implementado em 2026-12-03 |
| segundo canal para C7 | `LSRV-02` | produto + `wyd-server` | login, health/ready/métricas e controle do canal 2 provados localmente e na stack em 2026-12-15 (`tests/e2e/login_dois_canais.rs`, R6); C7 completo depende de C1–C6 (captura, mundo, sessão e banco) |
| catálogo de mapas/cena jogável | `G-10`/`LCORE-15` | `wyd-db` + arquitetura + `wyd-server` | próximo item em aberto da fila do servidor; a cena do canal passou a 4096×4096 e o passo autoritativo foi medido no cliente 7662 em 2026-12-21 (`lacunas.md` §39), mas o repositório segue sem catálogo `content.map_definition` e sem colisão por tile (o consumo do deslocamento `LSIM-09` no passo 6 entrou em 2026-12-17, `lacunas.md` §19) |
| conta sintética do seed de desenvolvimento | `seeds/dev.sql` (`M19`) | `wyd-db` | **fechado:** `crates/wyd-db/seeds/dev.sql` cria `teste01` em `game.account` (`V`, 2026-12-14) |
| senha do seed sob a política de senha | `B3`, `M19` | produto + arquitetura | conferir que a conta semeada autentica sob 15–128 chars sem reabrir `M19` |

Com `LPRT-03` fechada como decisão de escopo/registro e `ECAP`/`PEER-A1` implementados, o que falta para C1 é a segunda leitura independente e a anonimização da captura real (executada em 2026-12-20/21). É o mesmo bloqueio que `wyd-0.1.0.md` §7.5 registra: **a onda jogável não começa antes do handshake provado**.

## 8. O que esta proposta não decide

- Não fixa nome, valor nem total de opcode: catálogo gerado e `wire/opcodes/*` são os donos.
- Não fixa porta de `EPROD`; `ready` e encerramento estão decididos (`LSRV-03`, `LSRV-04`), e a sequência do shutdown é de `WYDDB-021`. O `ECAP` usa loopback e porta efêmera, separado de `EPROD`. Composição e canais já estão decididos (`LSRV-01`, `LSRV-02`).
- Não fixa a fórmula de movimento: a fronteira está decidida (`LCORE-03`), a expressão de `LSIM-09` foi decidida pelo dono em 2026-12-17 e é consumida pelo passo 6; velocidade/colisão do mapa seguem a implementação do core e a aritmética é a de
`LSIM-04`.
- Não altera o schema de posição posterior a `0035`: a classificação e a frequência estão em `LCORE-02`/`X6`; o save provado é o do release pelo `CheckpointPostgres`, não a persistência contínua durante o jogo.
- Não aloca ID de golden nem cria issue, ADR, prazo ou responsável nominal.
- Não muda a verificação de nenhuma onda: a onda C continua com a verificação de `wyd-0.1.0.md` §7.7, e esta página apenas
  detalha a fatia que o serve.
- Não fixa o próprio endereço: se o time decidir que a fatia pertence ao panorama ou a outro sistema, o conteúdo
  e os IDs citados continuam válidos — muda o endereço, não a prova.

## 9. Ordem de fechamento

| Etapa | O que fecha | Dono | Destrava |
|---|---|---|---|
| 1 | `ECAP` de captura (`D3`; `docs/specs/endpoint-de-captura.md`), CLI Rust (`D4`) e peer de A1 pela opção A | `wyd-server` + `wyd-client` | capturas A1 e A2 |
| 2 | captura A1 e os 3 goldens do fio; A2 confirma o fluxo | `wyd-client` captura; `wyd-protocol` aceita | `0.1.0` (A1 executada em 2026-12-21; falta segunda leitura independente e anonimização; `LPRT-03` fechada como escopo/registro) |
| 3 | captura B e C (`LPRT-06` fechada como escopo/registro e CP1252 implementado) | idem | `0.2.0`, passos 2–4 |
| 4 | capturas D e E | idem | `0.3.0`, passos 5–6 |
| 5 | replay dos 7 goldens no bot, em CI | `wyd-bots` + `wyd-ops` | C2–C6 como regressão |
| 6 | repetir o fluxo no canal 2 | `wyd-server` | C7 provado para login, recusas, health/ready/métricas, controle e passo `Action` nos dois canais (2026-12-16); falta repetir C1/C2 (golden/captura) e C5 com catálogo/colisão de mapa |

Cada etapa fecha em issue própria, com DoD copiado do critério que ela serve. Esta página não cria issue
(`AGENTS.md` §5, item 9).
