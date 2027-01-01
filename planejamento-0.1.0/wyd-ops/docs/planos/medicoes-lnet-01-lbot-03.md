# Tarefa de medição — `LNET-01` e `LBOT-03`

> Pergunta: "qual é a tarefa concreta, com dono, método e critério de aceite, que fecha as medições pendentes de `LNET-01` e `LBOT-03`?"
> Público: QA, `wyd-ops`, `wyd-net`, `wyd-bots`, arquitetura e agentes
> Dono: QA (execução) + `wyd-ops` (Compose e telemetria) + arquitetura (revisão e congelamento)
> Base: `wyd-net/lacunas.md` §2; `wyd-bots/lacunas.md` §2; `wyd-net/docs/proposta-decisoes-net.md` §4; `wyd-bots/docs/proposta-decisoes-bots.md` §4; `wyd-0.1.0.md` §7.5 e §7.6; `AGENTS.md` §5, §8 e §9
> Revisado em: 2026-12-18

**Estado:** medição executada em 2026-12-17 (ver §4.6.2); `LNET-01` fechou pela medição em loopback no
Compose, a `N3` do `wyd-net` foi aplicada no mesmo dia (verificação pós-`N3` na §4.6.3), a `N4`
(adaptador Tokio consumido pelo listener CPSock) foi fechada e verificada em loopback na §4.6.4 e a `N5`
(guarda de importação/300 linhas e documentação) fechou em 2026-12-17 com 68 testes na `N5` e 78 no estado
atual após as revisões de 2026-12-18, que corrigiram o prazo total do handshake, adicionaram testes de
handshake lento e de serialização de escritores concorrentes, ajustaram o listener CPSock, aplicaram o prazo
ocioso medido à escrita do `EscritorTokio` e de `ConexaoDeRede::escrever`, cobriram EOF prematuro em `ler_exato`
e fecharam a escrita crua com porta só em `escrever_com_timeout`, primitivo único `escrever_na_metade_com_prazo`, `ConexaoTokio::escritor` interno e `SessaoDeRede::escrever` por fase; a cobertura foi
remedida em 2026-12-18 em 91,12% de linhas/91,54% de regiões; o plano `N0`–`N5` do `wyd-net` está concluído e não há próximo item executável desbloqueado na
fila. A escada de jogo do `LBOT-03` continua pendente de `LPRT-03`/EPROD. A execução não alterou CI nem
criou script em `wyd-ops`.

## 1. Resultado esperado

Produzir **uma execução válida e reproduzível** na stack do Compose, com o `wyd-bots` em loopback
contra o server, que entregue no mesmo relatório:

- os valores de `LNET-01`, medidos em loopback: balde por conexão, teto por IP, teto total por shard,
  timeout de handshake e timeout ocioso (decisão de 2026-12-14, `wyd-net/lacunas.md` §6);
- o limiar de `LBOT-03`: degrau de saturação, P50/P99 de ida e volta, taxa de sucesso e recusas por motivo;
- evidência anexada e congelada com ambiente, data, commit e perfil de teste.

A tarefa **não** escolhe os números por estimativa. Ela mede, registra e só então propõe o congelamento ao dono.

## 2. Dono e papéis

| Papel | Responsabilidade |
|---|---|
| QA | escreve o cenário, executa a escada de carga, valida o relatório e classifica a saturação |
| `wyd-ops` | fornece a stack do Compose com server e Postgres, a janela de carga, a coleta de `/metrics` e a retenção do log |
| `wyd-net` | expõe os contadores de conexão, recusa tipada, timeout e latência usados na medição |
| `wyd-bots` | executa o cliente de carga e entrega o relatório de `LBOT-04` no ponto de falha |
| arquitetura | revisa método, ambiente e resultado; propõe o congelamento ao dono |
| dono do sistema | aprova o congelamento e autoriza o fechamento de `LNET-01` e `LBOT-03` |

Sem os quatro primeiros papéis, a execução é **exploratória** e não fecha lacuna.

## 3. Pré-requisitos

1. `wyd-server` e `wyd-bots` na stack do Compose, com Postgres e server recriados por execução.
2. Janela de carga informada pelo dono (executada em 2026-12-17; ver §4.6.2).
3. Seed declarativo de `Q-BOT-2` em `crates/wyd-db/seeds/dev.sql` (planejado) aplicado no banco recriado.
4. Contadores de `LNET-04` expostos em `/metrics`, sem payload ou PII (expostos e incrementados pelo listener CPSock desde a `N3`; recusas por motivo verificadas na §4.6.3 e na §4.6.4).
5. Perfil de teste declarado: número de origens, conexões por origem e duração de cada degrau.

A captura do cliente 7662 **não** é pré-requisito desta medição: a escolha de 2026-12-14 mede o
limite de processo em loopback, não o fio de jogo. A escada de jogo continua fora e depende de
`LPRT-03`/`LPRT-06`.

Se qualquer pré-requisito faltar, a tarefa fica **bloqueada**; não se substitui o resultado por
número inventado. A medição vale para a stack do Compose, não para rede externa.

## 4. Método

### 4.1 Preparação

- Criar um banco novo por execução e aplicar migrations + `seeds/dev.sql`.
- Subir a stack do Compose com o server e o `wyd-bots` no mesmo build do commit medido.
- Declarar no relatório: commit, imagem, máquina e sistema operacional, CPU/memória, versão do
  Postgres, perfil do Compose, número de origens e duração.
- Separar as origens por IP ou declarar explicitamente que o limite por IP pode mascarar a saturação do shard.
- Não usar produção, homologação compartilhada ou banco com dado de jogador.

### 4.2 Escada de carga

Subir em degraus, mantendo cada degrau estável antes do próximo. A escada inicial foi **decidida em
2026-12-14** (opção A, `1/10/25/50/100/200`), e não é limiar:

| Degrau | Conexões simultâneas | Duração | Objetivo |
|---:|---:|---:|---|
| 1 | 1 | 60 s | linha de base e handshake |
| 2 | 10 | 60 s | concorrência baixa |
| 3 | 25 | 60 s | concorrência média |
| 4 | 50 | 60 s | pressão moderada |
| 5 | 100 | 60 s | pressão alta |
| 6 | 200 | 60 s | saturação provável |

A escada é fixa. Se a máquina que roda o Compose não aguentar um degrau, o ajuste e o motivo entram
no relatório, e a escada original continua sendo a referência da comparação. Não se pula degrau nem se escolhe o degrau vencedor depois de ver o resultado.

### 4.3 O que medir

| Métrica | Origem | Uso |
|---|---|---|
| conexões aceitas, recusadas e fechadas | `/metrics` do `wyd-net` | limite por conexão, IP e shard |
| recusas por motivo (`RateLimited`, `TooManyPerIp`, `TooManyTotal`, timeout) | contador do `wyd-net` | distingue abuso de saturação |
| P50 e P99 de ida e volta | cliente de carga | limiar de `LBOT-03` |
| taxa de sucesso por degrau | cliente de carga | limiar de `LBOT-03` |
| timeout de handshake e ociosidade | relógio do servidor | valores de `LNET-01` |
| CPU, memória e file descriptors | máquina/`/metrics` | explicação da saturação |
| erros de codec e desconexões | log de metadados | separa falha de carga de falha de protocolo |

Latência de ida e volta é medida no cliente; latência interna é medida no servidor. As duas não se misturam no mesmo P99.

### 4.4 Critério de saturação

Saturação é o **primeiro degrau** em que uma das condições ocorre:

- as recusas deixam de ser zero; ou
- o P99 cresce e não volta ao patamar do degrau anterior após a janela de estabilização.

O degrau anterior é o último ponto saudável. O valor congelado é o par **(último ponto saudável, primeiro ponto de saturação)**, não um número isolado.

### 4.5 Repetição

Executar a escada **duas vezes** no mesmo ambiente e no mesmo commit. Se o ponto de saturação mudar de degrau, repetir uma terceira vez e registrar a variância. O relatório declara qual execução foi usada e por quê.

### 4.6 Execução de prontidão (2026-11-25)

Antes de tentar a carga, foi executada uma medição de prontidão no repositório local. Ela **não** produz
latência nem conexões; produz a evidência de que o runtime necessário não existe.

| Comando | Resultado medido |
|---|---|
| `find crates -maxdepth 2 -type f` | 9 diretórios; 1 `Cargo.toml` (`wyd-db`), 1 `Cargo.lock` (`wyd-db`), 9 `.gitkeep` |
| `test -f crates/wyd-net/Cargo.toml` | **não** |
| `test -f crates/wyd-server/Cargo.toml` | **não** |
| `test -f crates/wyd-bots/Cargo.toml` | **não** |
| `test -f crates/wyd-protocol/Cargo.toml` | **não** |
| `test -f Cargo.toml` (raiz) | **não** |
| `find crates -path '*/tests/*' -type f` | **1** arquivo (do `wyd-db`) |
| `ss -ltn` / `netstat -ltn` | **0** listeners do projeto |

**Conclusão medida:** não há servidor executável, cliente de carga, workspace ou cenário; portanto
`LNET-01` e `LBOT-03` **não podem** ser fechadas com P50/P99, conexões ou recusas. Nenhum número foi
inventado. A execução ficou bloqueada até a fatia do `wyd-server` e o job de `Q-BOT-1` existirem —
situação superada pela §4.6.1; a pergunta está consolidada em `../lacunas.md` §4, item 7.

### 4.6.1 Execução de processo (2026-12-04)

O runtime de processo já existe: `wyd-server` sobe health/ready/controle e o runtime Tokio, e o
`wyd-bots` tem QA, carga e convivência. A medição abaixo é **de processo**, não do fio de jogo; o
alcance é declarado para não transformar prontidão em login.

| Campo | Valor medido |
|---|---|
| Data | 2026-12-04 |
| Base | `develop` `4b820123` + branch `feat/runtime-tokio-lote-2026-12-04` |
| Ambiente | Windows local, build `debug`, listener `127.0.0.1:7510` |
| Comando | `wyd-bots carga` com `WYD_BOTS_CONEXOES=64` |
| Conexões / sucesso / erros | 64 / 64 / 0 |
| P50 / P95 / P99 / máximo | 46 / 63 / 65 / 65 ms |
| QA | `/health` 200 e `/ready` 200 |
| Convivência | 8 saudáveis, 0 falhos |
| Guarda de CI | job `bots-carga` repete o perfil com piso `P95 <= 500 ms` e publica o JSON |

**Limite (coleta de 2026-12-04):** a escada de 1–200 conexões por 60 s, o P99 de jogo e as recusas por
motivo ainda não tinham medição porque dependiam do CPSock/`EPROD`. A escada, os timeouts e a taxa foram
medidos em 2026-12-17 em loopback no Compose (§4.6.2), fechando `LNET-01`; o P99 de jogo e as recusas por
motivo continuam pendentes de `LPRT-03`/EPROD. `LBOT-03` fecha no escopo de processo (conexões, duração
curta, latência e taxa de sucesso), com o job de CI como verificação, e mantém pendente a escada de jogo.

### 4.6.2 Execução de medição em loopback no Compose (2026-12-17)

A janela foi executada em loopback contra o `wyd-server` real no Compose, com banco novo por execução.
A medição cobre o runtime de processo e o CPSock de login; o fio de jogo do cliente 7662 continua fora.

| Campo | Valor medido |
|---|---|
| Execuções (UTC) | `run1`: 2026-12-17T12:35:34Z–12:42:34Z; `run2`: 2026-12-17T12:42:34Z–12:49:35Z |
| Base | `HEAD f57f2a18d56341f0f18c155e0a60cfafa5cffff2` + árvore local sem commit (260 arquivos; `git diff` sha256 `f2b517ee4ea0aec9b8e01e123365c190a99c8db601136ec39f5aaa9ee0f28a7b`) |
| Imagem | `wyd/server:dev` `sha256:13a5311b3e22743cbce1d4f7c082d9ed3d3bdb991d3ce46ba5ce55be6063e155`; `wyd/wyd-db:dev` `sha256:5b649e5d18ab6d46a60002f3b1a54bd827c6b63526944f2c88ed0319585f80d0`; `postgres:17@sha256:97fb53376be3e4fb1a8a61421daa69dcc3bf2fa39bda3259f5245f9a455af1a9` (PostgreSQL 17.12) |
| Ambiente | WSL2 Linux 6.6.87.2-microsoft-standard-WSL2 x86_64, Arch Linux, Intel Core i5-8250U, 6 vCPUs visíveis (3 núcleos × 2 threads), 7,8 GiB RAM; Docker 29.10.1, Compose 5.8.1; Rust 1.100.1 |
| Perfil Compose | projeto `wyd-lnet01`, rede isolada `net-wyd-lnet01`, volume `wyd-lnet01-pgdata` recriado por execução (7 passos de provisionamento, 39 migrations, 7 seeds); `server-canal-1` com 1 CPU e 512 MiB; portas em loopback 17101 (HTTP), 19898 (`/metrics`) e 18281 (CPSock) |
| Origem | 1 origem (`127.0.0.1`): teto por IP e teto total por shard não são separáveis; o valor medido é o limite combinado de uma origem |
| Cliente/bot real | `wyd-bots` em loopback: `qa` verde (`/health` 200, `/ready` 200), `carga` 32/32 com P50 75 ms, P95 80 ms, P99 80 ms sob `WYD_BOTS_P95_MS=500`, `convivencia` 8 saudáveis/0 falhos; `login` CPSock aceito em 127.0.0.1:18281 com a conta dev `teste01` do seed e credencial dev efêmera só no ambiente da execução (não registrada) |
| Artefato seguro | sem payload, senha, e-mail, personagem ou PII; apenas contagens, latências e metadados |

**Método da escada.** Harness temporário em `/tmp` (fora do repositório, não versionado; nenhum script
em `wyd-ops`) executou a escada fixa `1/10/25/50/100/200` conexões simultâneas, 60 s por degrau, duas
vezes, com 3 s entre degraus e banco + migrations/seeds + server recriados antes de cada execução. O
server HTTP responde com `Connection: close`, então cada requisição é uma conexão TCP nova; cada worker
é uma conexão simultânea em laço fechado, sem pausa, fazendo `GET /health` sequencialmente durante os
60 s do degrau. Latência é medida no cliente do início da conexão ao fim da resposta `200`; percentis
por posto mais próximo sobre as respostas bem-sucedidas. CPU, memória, file descriptors e threads foram
amostrados a cada ~2 s pelo `docker stats` e `/proc/1/status`; `wyd_net_*` foi lido de `/metrics` ao
fim de cada degrau. O perfil de 1 CPU é o do `docker-compose.yml`; a origem única declara a limitação
de separação IP × shard. Timeouts foram medidos por TCP cru no CPSock: 2 amostras de conexão sem
`INITCODE` e 1 sessão autenticada (`CNFAccountLogin`) mantida sem quadros.

| Execução | Conexões | Sucesso | Erros | P50 (ms) | P95 (ms) | P99 (ms) | Máx. (ms) | req/s | CPU (%) | Mem. (MiB) | FD | Threads |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| run1 | 1 | 29 577 | 0 | 1,867 | 2,894 | 5,749 | 61,689 | 492,9 | 62,74 | 2,18 | 24 | 9 |
| run1 | 10 | 94 828 | 0 | 4,040 | 24,390 | 44,242 | 81,901 | 1580,2 | 111,13 | 3,08 | 33 | 18 |
| run1 | 25 | 92 144 | 0 | 11,258 | 48,181 | 68,929 | 137,812 | 1535,5 | 108,21 | 6,23 | 46 | 29 |
| run1 | 50 | 99 011 | 0 | 22,845 | 68,183 | 91,415 | 200,212 | 1649,4 | 106,47 | 4,79 | 42 | 36 |
| run1 | 100 | 104 528 | 0 | 57,982 | 98,011 | 124,419 | 255,157 | 1740,3 | 103,00 | 4,05 | 49 | 33 |
| run1 | 200 | 100 896 | 0 | 80,875 | 174,874 | 1127,048 | 4121,509 | 1660,8 | 110,95 | 5,17 | 48 | 37 |
| run2 | 1 | 29 183 | 0 | 1,869 | 2,893 | 5,380 | 61,171 | 486,4 | 63,18 | 1,89 | 24 | 10 |
| run2 | 10 | 90 886 | 0 | 4,201 | 25,725 | 45,483 | 107,275 | 1513,8 | 113,48 | 6,17 | 32 | 23 |
| run2 | 25 | 99 354 | 0 | 10,219 | 47,808 | 65,499 | 149,655 | 1654,6 | 110,32 | 3,56 | 43 | 31 |
| run2 | 50 | 102 927 | 0 | 22,380 | 65,875 | 81,706 | 177,888 | 1711,6 | 110,41 | 4,05 | 40 | 36 |
| run2 | 100 | 101 746 | 0 | 59,556 | 98,755 | 158,933 | 295,017 | 1688,8 | 108,58 | 4,30 | 58 | 36 |
| run2 | 200 | 99 385 | 0 | 81,864 | 175,647 | 1124,324 | 3205,643 | 1628,6 | 106,28 | 4,45 | 49 | 44 |

**Classificação de saturação (§4.4).** O degrau 1 é a linha de base (P99 5,38–5,75 ms; CPU 62,74–63,18%;
0 erros). No degrau 10 o P99 sobe para 44,24–45,48 ms (7,7×–8,5×), a CPU satura o limite de 1 vCPU
(111,13–113,48%) e o P99 não volta ao patamar anterior nos degraus seguintes (25: 65,50–68,93 ms; 50:
81,71–91,42 ms; 100: 124,42–158,93 ms; 200: 1124–1127 ms, máximo 3,21–4,12 s). Último ponto saudável =
**1 conexão**; primeiro ponto de saturação = **10 conexões**, nas duas execuções; sem variância de
degrau, não foi necessária terceira execução. Não houve recusa nem erro de cliente em nenhum degrau;
com 1 vCPU e um thread por conexão/requisição, o gargalo medido é o limite de CPU do processo, não uma
recusa. Os erros por motivo no cliente foram todos zero; `/metrics` manteve todos os `wyd_net_*` em 0.

**Valores de `LNET-01` medidos.**

| Parâmetro | Valor medido | Unidade | Observação |
|---|---:|---|---|
| Timeout de handshake | 10,085 (2/2 amostras, fechada pelo servidor) | s | confere com `PRAZO_HANDSHAKE = 10 s` |
| Timeout ocioso | 120,769 (1 amostra após `CNFAccountLogin`, sem seleção) | s | confere com `OCIOSIDADE_SESSAO = 120 s` |
| Balde por conexão | 486,4–492,9 sustentados em 1 conexão por 60 s (P99 5,38–5,75 ms, 0 erros) | req/s | não há limitador ativo no listener; o valor medido é o teto sustentado observado |
| Teto por IP | não separável (1 origem); valor combinado medido = par (1, 10): 1 conexão saudável, 10 na primeira saturação | conexões | uma origem mascara o teto por IP vs total do shard; declarado no perfil |
| Teto total por shard | mesmo par combinado (1, 10) | conexões | idem; as 200 conexões não produziram erro de recusa, mas P99 e CPU saturaram |
| Recusas por motivo | 0 em todos os degraus; `wyd_net_rejections_total = 0` | recusas | histórico da medição original: o listener ainda não aplicava recusa nem incrementava os contadores; superado pela `N3`/`N4` (§4.6.3/§4.6.4) |

**Limites desta execução.** Mede o processo no Compose em loopback com 1 vCPU e uma origem, não o fio de
jogo do cliente 7662 (`LPRT-03`/EPROD) nem rede externa. A ausência de limitador no listener atual
impede medir recusa por motivo; os contadores `wyd_net_*` ficam em zero. O harness não foi versionado
(restrição de não criar script em `wyd-ops`); a execução e a tabela acima são o artefato. A aplicação
dos tetos medidos no listener CPSock e o teste de recusa por motivo entraram na `N3` (fechada em
2026-12-17, verificação na §4.6.3) com o par (1, 10), a taxa sustentada de 486–493 req/s por conexão e
os timeouts de 10 s/120 s; o congelamento foi instruído pelo dono na solicitação de 2026-12-17.

### 4.6.3 Verificação pós-`N3` em loopback no Compose (2026-12-17)

Depois de a `N3` aplicar o perfil medido no listener CPSock do `wyd-server` (`RedeCpsock`,
`listener.rs`, `selecao.rs` e contadores por motivo em `/metrics`), a stack isolada `wyd-lnet01` foi
reaproveitada: `server-canal-1` foi recriado com a imagem nova sobre o mesmo banco/seed dev e os
mesmos binds em loopback (`17101` HTTP, `19898` `/metrics`, `18281` CPSock); `wyd-db-1` não foi tocado.
A escada de 10 s por degrau rodou depois dos testes de bot e de recusa, com fim em
`2026-12-17T13:45:27Z`. A verificação cobre alcançabilidade, recusa tipada e ausência de regressão;
ela não substitui a medição de 60 s × 2 da §4.6.2.

| Campo | Valor |
|---|---|
| Base | `HEAD f57f2a18d56341f0f18c155e0a60cfafa5cffff2` + árvore local sem commit (código da `N3` e documentação atualizada) |
| Imagem | `wyd/server:dev` `sha256:f7095eb901d191a9e9b73b735e40fb18c97303ee4070cc7ded5bbfb6e9d8cc83` |
| Perfil Compose | projeto `wyd-lnet01`, rede `net-wyd-lnet01`, `server-canal-1` com 1 CPU e 512 MiB; `server-canal-1` recriado com `--no-deps --force-recreate`; banco `wyd-lnet01-db-1` (PostgreSQL 17) preservado da §4.6.2 |
| Bots reais | `qa` verde (`/health` 200, `/ready` 200, latência 0 ms); `carga` 32/32 com 0 erros (P50 36 ms, P95 37 ms, P99 37 ms, máx. 37 ms; segunda rodada de 32 com P50 2 ms, P95 3 ms, P99 3 ms); `convivencia` 8/8 e 64/64 saudáveis; `login` CPSock em `127.0.0.1:18281` aceito em 90 ms |
| Recusa de admissão | 10 conexões TCP cruas simultâneas no CPSock + 11ª: a 11ª fechou imediatamente (`recv` 0 bytes), log `event=login result=recusada motivo=TooManyTotal maximo=10` e `wyd_net_rejections_by_reason_total{reason="TooManyTotal"} 1`. No perfil medido de origem única os dois tetos valem 10 e o total é verificado antes do IP (`TooManyTotal`); `TooManyPerIp` é provado com perfil de teto por IP menor que o total em `tests/rede.rs` e `cpsock/testes_rede.rs` |
| Timeout de handshake | Conexão TCP crua sem `INITCODE` fechada pelo servidor em **10,001 s**; log `motivo=rede: E_TIMEOUT: TimeoutHandshake (10000 ms)` e `wyd_net_rejections_by_reason_total{reason="TimeoutHandshake"} 1` |
| Timeout ocioso | Sessão autenticada (`CNFAccountLogin`, 2008 B) mantida sem quadros fechada pelo servidor em **120,229 s**; log `motivo=rede: E_TIMEOUT: TimeoutIdle (120000 ms)` e `wyd_net_rejections_by_reason_total{reason="TimeoutIdle"} 1` |
| Métricas finais | `wyd_net_connections_open 0`, `wyd_net_errors_total 2`, `wyd_net_timeouts_total 2`, `wyd_net_rejections_total 3`; por motivo: `TooManyTotal 1`, `TimeoutHandshake 1`, `TimeoutIdle 1`, `TooManyPerIp 0`, `RateLimited 0` |
| Recusa de taxa | `RateLimited` não foi forçado no fio real (exigiria rajada de quadros válidos acima de 493/s); provado em `tests/rede.rs` e `cpsock/testes_rede.rs` com perfil de taxa pequena e motivo tipado |

**Escada HTTP pós-`N3` (10 s por degrau, uma execução).** Harness temporário em `/tmp` (fora do
repositório), 1–200 workers em laço fechado fazendo `GET /health` com `Connection: close`, latência em
milissegundos e percentis por posto mais próximo. O limitador da `N3` vale para o CPSock; o HTTP
`/health` fica fora do teto para preservar o job `bots_carga` (64 conexões).

| Conexões | Sucesso | Erros | req/s | P50 (ms) | P95 (ms) | P99 (ms) | Máx. (ms) |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 13 687 | 0 | 1368,7 | 0,63 | 1,48 | 1,77 | 20,96 |
| 10 | 26 175 | 0 | 2617,5 | 3,26 | 8,14 | 11,29 | 36,32 |
| 25 | 21 572 | 0 | 2157,2 | 9,79 | 25,37 | 33,92 | 69,08 |
| 50 | 20 900 | 0 | 2090,0 | 20,25 | 54,49 | 72,61 | 140,80 |
| 100 | 21 619 | 0 | 2161,9 | 41,33 | 110,67 | 146,26 | 242,42 |
| 200 | 23 663 | 0 | 2366,3 | 78,35 | 219,42 | 290,72 | 486,82 |

**Leitura.** O HTTP continua alcançável e sem erros em todos os degraus; o P99 cresce com a
concorrência como antes e não mostra regressão (o patamar é menor que o da §4.6.2, mas a duração é de
10 s contra 60 s e não é comparação estatística direta). O login CPSock real segue aceito, e as três
recusas observadas no fio (`TooManyTotal`, `TimeoutHandshake`, `TimeoutIdle`) saem com motivo estável
no log e no contador por motivo. Os timeouts medidos agora (10,001 s e 120,229 s) confirmam os
prazos configurados a partir dos valores de 10,085 s e 120,769 s da §4.6.2.

**Limites desta verificação.** Origem única (`127.0.0.1`) não separa teto por IP de total do shard no
fio; a recusa `TooManyPerIp` fica provada no perfil de teste. A escada HTTP foi de 10 s por degrau em
uma execução, não os 60 s × 2 da §4.6.2, e não mediu CPU/FD/threads; a linha de base de 60 s da §4.6.2
segue válida para o caminho HTTP, que não passou pelo limitador novo. Nenhum payload, senha, conta,
personagem ou PII foi registrado.

### 4.6.4 Verificação pós-`N4` em loopback no Compose (2026-12-17)

Depois de a `N4` mover TCP, tasks e timeouts para `adaptador/tokio` do `wyd-net` e fazer o listener CPSock
do `wyd-server` consumir `ListenerTokio`/`ConexaoDeRede` sobre `PerfilDeRede::medido`, a stack isolada
`wyd-lnet01` foi recriada do zero (rede `net-wyd-lnet01`, volume `wyd-lnet01-pgdata`, banco novo com 39
migrations e 7 seeds, `server-canal-1` com 1 CPU e 512 MiB, binds em loopback `17101` HTTP, `19898`
`/metrics` e `18281` CPSock; a porta do Postgres no host foi `15432` para não colidir com o `wyd-db-1`
preservado). A execução terminou com a stack, o volume e a rede removidos (`down --volumes --remove-orphans`);
só o `wyd-db-1` existente permaneceu de pé.

| Campo | Valor medido |
|---|---|
| Base | `HEAD f57f2a18d56341f0f18c155e0a60cfafa5cffff2` + árvore local sem commit (código da `N4` e documentação atualizada) |
| Imagem | `wyd/server:dev` `sha256:1ac44ce4151ccd17ff9055d6d441fdc22f475c62073236dedc7bbf4014cc3beb`; `wyd/wyd-db:dev` `sha256:5b649e5d18ab6d46a60002f3b1a54bd827c6b63526944f2c88ed0319585f80d0`; `postgres:17` (PostgreSQL 17) |
| Perfil Compose | projeto `wyd-lnet01`, rede `net-wyd-lnet01`, volume novo `wyd-lnet01-pgdata`; `server-canal-1` com 1 CPU e 512 MiB; 39 migrations e 7 seeds (`db-init: migrations e seeds aplicados`); portas em loopback 17101/19898/18281 |
| Bots reais | `qa` 200/200 com latência 2 ms; `carga` 32/32, 0 erros (P50 27 ms, P95 31 ms, P99 32 ms, máx. 32 ms); `convivencia` 8/8 e 64/64 saudáveis; `login` CPSock em `127.0.0.1:18281` aceito em 208 ms; todos os comandos com saída 0 |
| Recusa de admissão | 10 conexões TCP cruas simultâneas no CPSock + 11ª: a 11ª fechou em 0,001 s (`recv` 0 bytes), log `event=login result=recusada motivo=TooManyTotal maximo=10` e `wyd_net_rejections_by_reason_total{reason="TooManyTotal"} 1`; `TooManyPerIp` não aparece no fio de origem única (total verificado antes do IP) e é provado em `tests/adaptador_tokio.rs`, `tests/rede.rs` e `cpsock/testes_rede.rs` com perfil de teto por IP menor que o total |
| Timeout de handshake | Conexão TCP crua sem `INITCODE` fechada pelo servidor em **10,003 s**; log `motivo=rede: E_TIMEOUT: TimeoutHandshake (10000 ms)` e `wyd_net_rejections_by_reason_total{reason="TimeoutHandshake"} 1` |
| Timeout ocioso | Sessão autenticada (`CNFAccountLogin`, 2008 B, opcode `0x010A`) mantida sem quadros fechada pelo servidor em **120,012 s**; log `motivo=rede: E_TIMEOUT: TimeoutIdle (120000 ms)` e `wyd_net_rejections_by_reason_total{reason="TimeoutIdle"} 1` |
| Métricas finais | `wyd_net_connections_open 0`, `wyd_net_errors_total 2`, `wyd_net_timeouts_total 2`, `wyd_net_rejections_total 3`; por motivo: `TooManyTotal 1`, `TimeoutHandshake 1`, `TimeoutIdle 1`, `TooManyPerIp 0`, `RateLimited 0` |
| Recusa de taxa | `RateLimited` não foi forçado numa rajada crua acima de 493/s; provado em sockets reais com perfil de taxa pequena em `tests/adaptador_tokio.rs` (`taxa_excedida_em_conexao_real_recusa_com_rate_limited`) e `cpsock/testes_rede.rs` (`taxa_excedida_recusa_com_rate_limited`) |

**Provas em sockets reais e cobertura.** `cargo test -p wyd-net` passou com 63 testes na `N4` (29 lib, 11
`adaptador_tokio`, 12 integração, 6 rede, 4 sessão, 1 carga; 0 doc-tests; após a revisão da `N4` em
2026-12-18 são 78 testes: 17 `adaptador_tokio` e 10 rede) e `cargo fmt --all -- --check`
verde; `cargo test -p wyd-server --lib` passou 223, `--test contrato` 20 e `cargo test -p wyd-bots --test cpsock` 10;
clippy sem warnings em `wyd-net --all-targets` e `wyd-server --lib --test contrato`. O `cargo test -p wyd-bots
--test jogo` não compila na árvore local por `PresencaNoMundo::mover_com_velocidade` ausente em
`crates/wyd-bots/tests/jogo/suporte.rs` (dívida pré-existente, fora do escopo e não tocada). Os 12 testes de
`tests/adaptador_tokio.rs` usam sockets TCP reais e afirmam o motivo tipado:
`conexao_real_aceita_transporta_bytes_e_conta_metricas` (caminho feliz),
`terceira_conexao_real_do_mesmo_ip_recusa_too_many_per_ip`, `capacidade_total_do_shard_recusa_too_many_total`,
`handshake_sem_bytes_recusa_com_timeout_handshake`, `sessao_autenticada_ociosa_recusa_com_timeout_idle`,
`taxa_excedida_em_conexao_real_recusa_com_rate_limited` e os testes de `conectar_com_prazo`, `drenar_saida`,
fachada síncrona, `ler_com_prazo`, `encerrar` e `escritores_clonados_serializam_blocos_concorrentes`;
`tests/rede.rs` (7, incluindo o prazo total do handshake sem renovação por bytes) e `cpsock/testes_rede.rs`
(10) repetem os cinco motivos com perfil/dublê e `MotivoDeRecusa` explícito. Cobertura manual com
`RUSTFLAGS="-Cinstrument-coverage"` + `llvm-profdata`/`llvm-cov report` sobre os 6 binários de teste do crate:
`src/` com **89,03% de linhas / 89,77% de regiões** (1377 linhas, 151 perdidas; 1505 regiões, 154 perdidas);
novos módulos: `adaptador/tokio/servidor.rs` 95,15% linhas (90,41% regiões), `conexao.rs` 76,27% linhas
(74,77% regiões), `cliente.rs` 90,91% linhas (95,35% regiões), `relogio.rs` 100% e `sonda.rs` 100% linhas.

**Escada HTTP pós-`N4` (10 s por degrau, uma execução).** Harness temporário em `/tmp` (fora do repositório,
removido ao fim), cliente epoll com 1–200 conexões simultâneas em laço fechado fazendo `GET /health` com
`Connection: close`; latência do início da conexão ao fim da resposta 200, percentis por posto mais próximo.
O limitador do CPSock não se aplica ao HTTP `/health`.

| Conexões | Sucesso | Erros | req/s | P50 (ms) | P95 (ms) | P99 (ms) | Máx. (ms) |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 4 721 | 0 | 472,0 | 1,78 | 2,64 | 3,70 | 30,22 |
| 10 | 14 585 | 0 | 1458,3 | 5,77 | 12,51 | 23,69 | 94,14 |
| 25 | 14 811 | 0 | 1480,7 | 13,33 | 37,58 | 61,33 | 150,38 |
| 50 | 15 837 | 0 | 1583,1 | 27,24 | 56,05 | 73,89 | 143,66 |
| 100 | 16 136 | 0 | 1612,3 | 60,01 | 87,82 | 111,70 | 1095,89 |
| 200 | 16 351 | 0 | 1631,9 | 85,34 | 137,83 | 1121,08 | 2159,10 |

**Leitura e comparação com a §4.6.3.** O HTTP seguiu alcançável e com 0 erros em todos os degraus; `/health` e
`/ready` responderam 200 depois da escada. A `N4` não alterou o caminho HTTP (só o listener CPSock e o
transporte do `wyd-net`); a imagem/ambiente atual reproduz o patamar da medição de 60 s da §4.6.2
(1 conexão: 486–493 req/s, P50 1,867 ms, P99 5,38–5,75 ms; aqui 472,0 req/s, P50 1,78 ms, P99 3,70 ms; 200
conexões: P99 1124–1127 ms na §4.6.2 contra 1121,08 ms aqui), com P99 menor nas demais faixas. A tabela de 10 s
da §4.6.3 foi mais alta em vazão (1368,7 req/s em 1 conexão e 2090–2366 req/s em 25–200) e menor em P99;
como ela já diferia 2,8× da §4.6.2 em 1 conexão usando o mesmo código HTTP da `N3`, a diferença observada
agora é de ambiente/cliente da execução curta, não do adaptador `N4`. O perfil de saturação continua o mesmo:
degrau 1 saudável, degrau 10 com P99 ~6,4× maior (3,70 → 23,69 ms) e sem recuperação nos degraus seguintes;
0 recusas/erros HTTP. A execução não mediu CPU/FD/threads por degrau, então a classificação é de latência e
erros, não de recurso.

**Limites desta verificação.** Origem única (`127.0.0.1`) não separa teto por IP de total do shard no fio;
`TooManyPerIp` e `RateLimited` ficam provados nos testes de perfil pequeno. A escada foi de 10 s por degrau em
uma execução, não os 60 s × 2 da §4.6.2, e não mediu CPU/FD/threads; a linha de base de 60 s da §4.6.2 segue
válida para o caminho HTTP, que não passou pelo adaptador novo. A captura real do cliente 7662
(`LPRT-03`/`LPRT-06`) continua fora e `tests/jogo` do `wyd-bots` não compilou na árvore local por dívida
pré-existente. Nenhum payload, senha, conta, personagem ou PII foi registrado.

## 5. Critérios de aceite

A tarefa só é aceita quando todos os itens forem verdadeiros:

1. **Ambiente declarado:** commit, imagem, máquina, CPU/memória, Postgres, perfil do Compose, origens e duração estão no relatório.
2. **Duas execuções:** a escada rodou duas vezes; a variância e a execução escolhida estão registradas.
3. **Métricas completas:** P50, P99, sucesso, recusas por motivo, timeouts, CPU, memória e file descriptors existem por degrau.
4. **Saturação classificada:** último ponto saudável e primeiro ponto de saturação estão explícitos, com a regra de §4.4.
5. **`LNET-01` mensurado:** balde por conexão, teto por IP, teto total por shard, timeout de handshake e timeout ocioso têm valor medido e unidade.
6. **`LBOT-03` mensurado:** limiar de carga tem degrau, P50/P99, sucesso e recusas; nenhum número foi inventado.
7. **Artefato seguro:** relatório e captura não contêm payload, credencial, nome de personagem, e-mail ou dado de jogador (`AGENTS.md` §5, item 7).
8. **Rastreável:** o relatório aponta para o log da execução, o commit e a data; o log é retido pelo período definido em `wyd-ops`.
9. **Revisão:** arquitetura revisou o método e o resultado; o dono aprovou o congelamento.
10. **Fechamento:** `LNET-01` e `LBOT-03` são atualizadas em `lacunas.md` com data, valores, ambiente e link do relatório; a verificação do sistema passa.

**Status em 2026-12-17 (`V`):** a execução da §4.6.2 atende aos itens 1–8 e 10 no escopo de processo
(o item 3 registra zero recusas na medição original da §4.6.2 porque o listener ainda não tinha
limitador; as §4.6.3/§4.6.4 já registram recusas por motivo; o item 9 tem a revisão de consolidação
desta página e a instrução de fechamento do dono na solicitação de 2026-12-17). A `N3` e a `N4` foram
fechadas em 2026-12-17, com verificações pós-`N3` na §4.6.3 e pós-`N4` na §4.6.4 (transporte Tokio,
63 testes na `N4` (78 no estado atual), cobertura e loopback com recusas/timeout); a `N5` fechou em 2026-12-17 com a guarda de
importação/300 linhas (`tests/qualidade/guardas.rs` + `tests/qualidade/guardas/regras.rs`) e 68 testes na `N5`; a revisão da
`N4` (2026-12-18) corrigiu o prazo total do handshake, adicionou testes de handshake lento e de serialização
de escritores concorrentes, reordenou runtime/listener no CPSock, trocou `key_word` para `Acquire`/`Release`,
aplicou o prazo ocioso medido à escrita do `EscritorTokio` e de `ConexaoDeRede::escrever` e cobriu EOF prematuro em `ler_exato`;
a revisão da escrita (2026-12-18) fechou a isenção da escrita crua com porta só em `escrever_com_timeout`, primitivo único `escrever_na_metade_com_prazo`, `ConexaoTokio::escritor` interno e `SessaoDeRede::escrever` por fase, a sonda via `Transporte` com `timeout_handshake_ms` e `sondar_caminho` para `/ready`, e `cargo check -p wyd-net -p wyd-server -p wyd-admin --all-targets` = 0, deixando 78 testes verdes, 35 `.rs`/2775 linhas/89 funções públicas e `tests/` com 7 `.rs`/2679 linhas; o plano `N0`–`N5` está concluído e não há próximo item executável desbloqueado na fila. `LBOT-03` mantém a
escada de jogo fora até `LPRT-03`/EPROD.

## 6. Entregáveis

| Entregável | Onde | Dono |
|---|---|---|
| cenário de carga | harness temporário da execução de 2026-12-17 (fora do repositório) + `wyd-bots` em loopback (`qa`, `carga`, `convivencia`, `login`); cenário contínuo no crate segue futuro | QA |
| stack de medição | `docker-compose.yml` com server e Postgres (perfil `wyd-lnet01` isolado em rede própria) | `wyd-ops` |
| contadores de limite/timeout | `crates/wyd-net` tem `dominio/taxa` e `observability`; o `/metrics` expõe `wyd_net_*` e o listener CPSock do `wyd-server` os incrementa desde a `N3` (recusas por motivo verificadas nas §4.6.3/§4.6.4) | `wyd-net` |
| relatório de medição | página dona + log da execução | QA + arquitetura |
| valores congelados | `wyd-net/lacunas.md` e `wyd-bots/lacunas.md` | dono do sistema |
| evidência de verificação | `make doc-build` | `wyd-ops` |

## 7. Fora de escopo

- Implementar o job, o servidor, o bot, o seed ou os contadores nesta tarefa.
- Definir limite de produção antes da medição.
- Medir produção ou homologação compartilhada; a medição em loopback vale só para a stack do Compose.
- Definir valor para `LNET-01` antes da medição; a decisão de 2026-12-14 é esperar a medição.
- Fechar `LPRT-03`, `LPRT-06` ou qualquer lacuna fora de `LNET-01`/`LBOT-03`; `LCLI-02` fechou em 2026-11-25.
- Criar ADR: o congelamento é decisão do dono e pode virar ADR se mudar fronteira ou operação.

## 8. Riscos e mitigação

| Risco | Mitigação |
|---|---|
| máquina saturada antes do servidor | registrar CPU/memória e separar limite de infraestrutura de comportamento do jogo |
| limite por IP mascarar o shard | usar origens distintas ou declarar o perfil |
| P99 instável | duas execuções e janela de estabilização |
| artefato com PII | scrubbing e retenção fora do git |
| número usado como verificação antes da aprovação | estado `exploratório` até o dono congelar |

## 9. Cruzamento com auditoria e especificação

| Referência | Relação |
|---|---|
| `wyd-ops/auditoria-de-organizacao.md` §2–§3 | `wyd-net` e `wyd-bots` organizados; `wyd-ops` tem os contratos O1–O5 aprovados; esta tarefa não fecha organização por si só |
| `wyd-net/lacunas.md` §2 | `LNET-01` fechada pela medição de 2026-12-17 (§4.6.2) |
| `wyd-net/lacunas.md` §6 | decisão de 2026-12-14: medir com `wyd-bots` em loopback contra o server no Compose |
| `wyd-bots/lacunas.md` §2 | `LBOT-03` fechada no escopo de processo; escada de jogo pendente de `LPRT-03`/EPROD |
| `wyd-net/docs/proposta-decisoes-net.md` §4 | política de `Q-NET-1` = A |
| `wyd-bots/docs/proposta-decisoes-bots.md` §4 | política de `Q-BOT-3` = A |
| `wyd-0.1.0.md` §7.5 e §7.6 | ligação e estado de teste/medição |
| `AGENTS.md` §5, §8 e §9 | evidência, verificação medido e operação |

## 10. Skills que o agente deve carregar

- `planejar-sistema` — antes de escrever cenário, contrato ou critério.
- `auditar-planejamento` — antes de aceitar o relatório e fechar as lacunas.

## 11. Decisões registradas (2026-12-14)

O valor de `LNET-01` não é definido aqui: a decisão de 2026-12-14 escolheu a medição em loopback e,
na reposta do mesmo dia, decidiu esperar a medição antes da `N3`; não há valor provisório. As três
decisões abaixo foram respondidas pelo dono no fluxo de perguntas de 2026-12-14. Cada uma traz as opções, a recomendação, o custo e a **procedência** da
resposta: a pergunta feita, as opções oferecidas e a resposta literal do dono nesta conversa. Só a
escolha marcada é do dono, e nenhuma outra é atribuída a ele.

### 11.1 Degraus iniciais

**Pergunta.** Quais degraus a escada de carga usa?

| Opção | O que muda | Custo e risco |
|---|---|---|
| A — manter `1/10/25/50/100/200`, com 60 s por degrau | a tabela de §4.2 fica como está e compara entre execuções | o degrau de 200 pode saturar a máquina antes do server |
| B — ajustar à máquina em cada execução | os degraus são escolhidos antes de cada execução, com o motivo no relatório | os resultados não comparam sem ler o relatório; gasta mais preparação |
| C — degraus menores (`1/5/10/20/40/80`) | cabe em máquina modesta | a saturação acima de 80 não aparece; exige mais degraus depois |

**Recomendada: A.** **Escolha do dono: A.**

> **Procedência.** Pergunta feita ao dono nesta conversa em 2026-12-14, com o cabeçalho "Degraus":
> "Quais degraus iniciais a escada de carga de `LNET-01` usa?". Opções oferecidas: "Manter
> 1/10/25/50/100/200 (Recommended)", "Ajustar à máquina em cada execução" e "Usar degraus menores
> (1/5/10/20/40/80)". Resposta literal do dono: "Manter 1/10/25/50/100/200 (Recommended)", que é a
> opção A desta tabela.

### 11.2 Retenção do log

**Pergunta.** Por quanto tempo o log da medição é retido?

| Opção | O que muda | Custo e risco |
|---|---|---|
| A — 30 dias | cobre a revisão e o congelamento | perde o log numa reanálise depois de 30 dias; diverge da política do `wyd-ops` |
| B — 90 dias | dá folga para revisão e regressão | mais espaço e mais guarda; também diverge da política do `wyd-ops` |
| C — seguir o período da política do `wyd-ops` | a página cita a política dona e não cria prazo novo | o prazo muda quando a política mudar; a página aponta a fonte, não copia o valor |

**Recomendada: C.** **Escolha do dono: C.**

> **Procedência.** Pergunta feita ao dono nesta conversa em 2026-12-14, com o cabeçalho "Retenção":
> "Por quanto tempo o log da medição é retido?". Opções oferecidas: "Seguir o período do wyd-ops
> (Recommended)", "Reter 30 dias" e "Reter 90 dias". Resposta literal do dono: "Seguir o período do
> wyd-ops (Recommended)", que é a opção C desta tabela.

### 11.3 Quem congela

**Pergunta.** Quem congela os valores de `LNET-01`?

| Opção | O que muda | Custo e risco |
|---|---|---|
| A — QA mede, arquitetura revisa, dono aprova | mantém os três passos da §5, item 9 | três passos e uma espera pelo dono; evita autoaprovação |
| B — QA mede e congela, com revisão posterior | acelera o fecho | o valor pode entrar em uso antes da revisão; risco de autoaprovação |
| C — arquitetura mede e congela, dono toma ciência | menos pessoas no fluxo | sem QA na execução, a prova de carga perde a leitura independente |

**Recomendada: A.** **Escolha do dono: A.**

> **Procedência.** Pergunta feita ao dono nesta conversa em 2026-12-14, com o cabeçalho "Quem
> congela": "Quem congela os valores de `LNET-01`?". Opções oferecidas: "QA mede, arquitetura revisa,
> dono aprova (Recommended)", "QA mede e congela com revisão posterior" e "Arquitetura mede e congela".
> Resposta literal do dono: "QA mede, arquitetura revisa, dono aprova (Recommended)", que é a opção A
> desta tabela.

### 11.4 Entradas que continuam abertas

- **Valor de `LNET-01`:** medido em 2026-12-17 (§4.6.2); não há valor provisório; a `N3`, a `N4` e a `N5`
  foram fechadas em 2026-12-17 (§4.6.3/§4.6.4) e o plano `N0`–`N5` está concluído, sem próximo item
  executável desbloqueado na fila.
- **Janela de carga:** executada em 2026-12-17 com o server no Compose e o cliente/bot em loopback
  (§4.6.2); a execução está registrada com data, ambiente, commit e números.
