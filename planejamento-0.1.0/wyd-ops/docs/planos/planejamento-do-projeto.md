# Planejamento do projeto — do A1 à 0.1.0

> Pergunta: "qual é a ordem real de execução do projeto, o que bloqueia cada passo, quem responde por ele e como se prova que o passo saiu do caminho?"
> Público: produto, arquitetura, operador da captura, QA da segunda leitura, equipes dos 13 sistemas e agentes
> Dono: `wyd-ops` (processo e ordem); cada etapa cita o sistema dono da tarefa e a página dona do número
> Base: `planejamento-0.1.0/wyd-0.1.0.md`; `planejamento-0.1.0/checklist-aceite-donos.md`; `planejamento-0.1.0/wyd-client/docs/planos/programa-de-captura.md`; `planejamento-0.1.0/wyd-client/docs/planos/guias-de-captura.md`; `planejamento-0.1.0/wyd-client/docs/planos/roteiro-manual-de-captura-a1.md`; `planejamento-0.1.0/wyd-client/docs/specs/pacote-de-decisao-captura-a1.md`; `planejamento-0.1.0/wyd-server/docs/specs/endpoint-de-captura.md`; `planejamento-0.1.0/wyd-protocol/wyd-protocol-0.1.0.md` §9.1; medições de 2026-12-04
> Revisado em: 2026-12-04

**Estado:** proposto (2026-12-04) — plano de execução consolidado, escrito sobre o estado medido do
repositório e da máquina. Ele **ordena** e **cita**; não é dono de contagem, de matriz de cenário nem de
passo a passo. O censo é de `planejamento-0.1.0/GAP_INVENTORY.md`, a matriz é de
`programa-de-captura.md` e os comandos são de `guias-de-captura.md`.

## 1. Regra deste plano

1. **Nenhuma etapa depende de algo que aparece depois dela.** A ordem da §4 é a ordem de execução; a §5
   repete as arestas para conferência.
2. **Não há data de calendário.** `programa-de-captura.md` §7 recusa prometer data, e a janela de
   `D-CAP-5` é alvo, não contrato. Por isso cada etapa tem **gatilho verificável**, não prazo.
3. **Não há percentual de conclusão.** O que existe é contagem medida com fonte e data; cobertura
   funcional continua "não medido" enquanto o catálogo funcional não existir (`wyd-0.1.0.md` §1.5).
4. **Quem captura não assina** a segunda leitura (`D6`), e captura sem `verify complete=true`, ficha
   datada, segunda leitura, frame anonimizado e golden citado é **registro, não prova** (`programa-de-captura.md` §4).

## 2. Estado medido (2026-12-04)

### 2.1 Documentação e planejamento

| Grandeza | Medida | Fonte |
|---|---:|---|
| Páginas no censo | **534** = **276 publicadas** + **258 de planejamento** | `wyd-docs-0.1.0.md` §9.1 (dono único), verificação `contagens` |
| Estado editorial | **164 `aceito`** · **369 `proposto`** · 0 sem linha | idem |
| Páginas montadas no site | **281** | verificação `links`/`build` |
| Páginas de issue | **112** | `checklist-aceite-donos.md` §8 |
| Lacunas no ledger | **121** = 114 fechadas + 7 bloqueadas | `checklist-aceite-donos.md` §8; verificação `lacunas` |
| Issues abertas na API | **16** = 3 `estado/bloqueada` + 11 `estado/aceita` + 2 `estado/proposta` | `gh issue list`, 2026-12-04 |

As 7 lacunas bloqueadas são `LPRT-03`, `LPRT-06`, `LCLI-03`, `LNET-01`, `A11`, `A20` e `M21`. Cinco
delas (`LPRT-03`, `LPRT-06`, `LCLI-03`, `A11` e a janela de captura) dependem da captura do cliente;
`LNET-01` é medição autorizada e `A20`/`M21` são telas e rotas do portal (`checklist-aceite-donos.md` §9).

### 2.2 O cliente e o pré-voo

| Item | Valor medido | Como foi medido |
|---|---|---|
| `WYD.exe` 7662 | **2.347.008 B**, SHA-256 `04c9d2a1235cba57f7b588347fae935a2466824ddf9d7d92e541e0cc8a27ddf8` | `sha256sum`/`stat` em `wyd-client/files/client/WYD.exe`; confere com `registro-do-cliente.md` §4 |
| `serverlist.bin` | **7.040 B**, SHA-256 `d835aef985d7256683f5370a526bf783c72a611cccb62eba714e483370e8cec0` | idem; original, sem adaptação |
| Conteúdo do `serverlist.bin` | grupo 1: célula 0 `http://192.168.100.3/serv00.htm`, canal 1 `192.168.100.3`, canal 2 `192.168.100.4` | `node acervo de referência do jogo --print` |
| `sn.bin` | **143 B**, SHA-256 `6ab77fae68f77b29d53f1375c6eaeabe85728b21b8a8f0013d0bf99513cd047a` | `sha256sum` |
| `wyd-capture-endpoint.exe` | **817.664 B** | `stat` em `crates/wyd-server/target/debug/` |
| `wyd-peer-a1.exe` | **358.912 B** | idem |
| `wyd-captura.exe` | **738.304 B** | `stat` em `wyd-client/tools/target/debug/` |
| Portas 8281 e 80 | **livres** | `netstat -ano` |
| `capture-root` | existe, gravável e **fora do worktree** | `%LOCALAPPDATA%\WYD\capture` |
| Sessão `a1-7662-2026-12-04` | **livre** | a pasta só contém as sessões `a1-7662-2026-12-03*` |

O `serverlist.bin` do cliente tem **um grupo e dois canais**. Toda a captura planejada hoje usa o grupo 1;
o canal 2 (`192.168.100.4`) continua original e é o segundo alvo de canal, ainda não capturado.

### 2.3 O que já foi capturado — 0 provas e 5 tentativas reais

Nenhuma captura do cliente é prova: `LPRT-03` e `LPRT-06` seguem bloqueadas e `programa-de-captura.md`
registra "nenhuma captura executada". O que **existe** fora do repositório são **cinco sessões reais de
2026-12-03** em `%LOCALAPPDATA%\WYD\capture`, todas com operador `Lucas Cantarelli` e cliente
`wyd-client/files/client/WYD.exe`:

| Sessão | `Completa` | Motivo | Bytes c2s/s2c | Marcas |
|---|---|---|---|---|
| `a1-7662-2026-12-03` | `false` | `sem_cliente` | 0 / 0 | `capture_start`, `timeout` |
| `a1-7662-2026-12-03-r1` | `false` | `stop` | 0 / 0 | `capture_start`, `capture_stop` |
| `a1-7662-2026-12-03-r2` | `false` | `stop` | 0 / 0 | idem |
| `a1-7662-2026-12-03-r3` | `false` | `stop` | 0 / 0 | idem |
| `a1-7662-2026-12-03-r4` | `false` | `stop` | 0 / 0 | idem |

A sessão `a1-7662-2026-12-03-r5` não tem `ficha.md` nem `capture.sha256`: foi interrompida antes do
`stop`. A leitura medida é uma só: **o cliente nunca abriu conexão com o ECAP** nas cinco sessões — não
há `client_connected`, e o bruto tem 0 byte nos dois sentidos. O motivo não foi registrado; a §4 trata o
diagnóstico como a primeira tarefa, antes de repetir a A1. O ensaio a seco de 2026-12-04 provou apenas o
caminho automático com cliente sintético (`guias-de-captura.md` §19), não este bloqueio.

### 2.4 Código e comunicação mapeada

| Item | Estado | Fonte |
|---|---|---|
| Catálogo de opcodes | **198** opcodes congelados; **103** são comparados pelo build 7662 | `referência do cliente 7662` §"O que o build 7662 realmente trata" |
| Layouts no crate | **28 layouts** implementados na `0.1.0` (`V`, 2026-12-17) | `GAP_INVENTORY.md`; `wyd-protocol-0.1.0.md` §9.1 |
| Versões fechadas por captura | **0**; a `0.1.0` é pré-requisito de captura, não entrega provada | idem |
| `ECAP` e peer A1 | implementados (loopback, porta 8281, `serv00.htm` na 80 no IP da escuta, sonda UDP, um cliente por sessão; duas sessões simultâneas em IPs de loopback distintos desde 2026-12-17; desde 2026-12-17 o listener CPSock de produção do `wyd-server` também ecoa a sonda UDP de 4 bytes na mesma porta TCP/UDP e o Compose de dev publica `/serv00.htm` em `127.0.0.1:80` e o canal 2 no alias `127.0.0.2:8281` TCP+UDP, `wyd-server/lacunas.md` §22/§23) | `endpoint-de-captura.md` §2.1/§9.2 |
| `EPROD` (listener jogável) | passo 0/login CPSock, seleção/entrada em cena, persistência, movimento, sonda UDP de produção, `/serv00.htm` na porta 80 e alias `127.0.0.2:8281` do canal 2 no Compose de dev implementados em 2026-12-16/17 (288/302 testes; e2e com PostgreSQL real; revisão da N3 do `wyd-net` com recuo de aceite e liberação real de vaga/cota); falta a cena jogável com catálogo de mapas e o deploy/ingresso de produção do `EPROD` | `wyd-server/lacunas.md` §17–§23; `GAP_INVENTORY.md` |
| Peer A1 | responde ao primeiro `HEADER` com outro `HEADER` de 12 B; não leva o cliente ao login nem ao mundo | `roteiro-manual-de-captura-a1.md` §"Peer"; `endpoint-de-captura.md` §9.2 |
| Fluxos de jogo | login, personagem, cena, movimento, combate, inventário, comércio, quest, guilda e chat **sem captura** | `programa-de-captura.md` §1/§3 |

### 2.5 Alteração não commitada

`planejamento-0.1.0/wyd-client/docs/planos/guias-de-captura.md` está **modificado e não commitado** no
working tree (181 inserções, 68 remoções): é a revisão dos 15 guias não executados, com a regra de
`handshake_end`, os limites provados de referência e o ensaio de §19. Este plano usa o **conteúdo do working
tree** — a regra de `handshake_end`, os limites de dois clientes e a saída do ensaio —, não o de `HEAD`.
Nada foi commitado nem enviado. O item `B8` da §4 fecha essa pendência.

## 3. O que está bloqueando o projeto

| # | Bloqueio | Evidência | Resolução | Quem resolve | Prova de saída |
|---|---|---|---|---|---|
| B1 | **O cliente não discou** nas 5 sessões reais de 2026-12-03: 0 byte nos dois sentidos e nenhum `client_connected` | §2.3; `ficha.md`/`events.jsonl` das sessões | Sessão de diagnóstico (§4 E1): subir `start` com janela maior (`WYD_CAPTURE_SEM_CLIENTE_SECS`), conferir `serv00.htm` na 80, as escutas TCP/UDP em 8281 e a grade do `serverlist.bin`, e abrir o cliente elevado no prazo | operador (Lucas) + `wyd-server` | `status` com `client=true` e `c2s>0`; ou `events.jsonl` com a recusa exata do cliente, registrada |
| B2 | **Operador e QA divergem entre páginas**: `programa-de-captura.md` §5 e `D-CAP-1` dizem que o dono opera e o dono do `wyd-protocol` assina; `wyd-client/lacunas.md` `LCLI-03` diz que Lucas assina e **não** é o operador | §2.2 acima; as duas páginas citadas | Vale a decisão mais nova (`D-CAP-1` = A, 2026-12-04): Lucas opera, dono do `wyd-protocol` assina; corrigir o texto de `LCLI-03` na mesma entrega | decisão do usuário; `wyd-client` registra | ficha com operador e QA nomeados, diferentes; `LCLI-03` sem a frase antiga |
| B3 | **A2/`F-*` dependem da captura real e da cena jogável**: o fluxo CPSock de login, seleção/entrada em cena e movimento já está implementado e provado em e2e com PostgreSQL real (2026-12-16/17), mas o peer A1 de captura não encaminha ao mundo e o catálogo de mapas/cena jogável segue pendente | `wyd-server/lacunas.md` §17–§21; `GAP_INVENTORY.md` | Executar a captura A1 e operar a cena jogável com mapas/curadoria | `wyd-server` + `wyd-db` | A2 com `complete=true` e tela no mundo; golden do fio |
| B4 | **O passo 0/`EPROD` não tem issue aberta** e o plano do `wyd-server` não o nomeia | `gh issue list` (16 abertas, nenhuma de `EPROD`); `wyd-server/docs/planos/reorganizacao-em-camadas.md` | Abrir issue com DoD e página aceita antes do código (`AGENTS.md` §5.1/§5.8) | decisão do usuário autoriza; `wyd-server` escreve | issue criada, com dependência de `LPRT-03` e critério de A2 |
| B5 | **Dois clientes não coexistem** — **resolvido em 2026-12-17; complementado em 2026-12-18:** cada sessão do ECAP continua aceitando um cliente; o adaptador passou a gravar o IP de loopback de `--listen` nas células de canal e na URL de status, e o ECAP publica o status no mesmo IP; duas sessões simultâneas usam `127.0.0.1:8281` e `127.0.0.2:8281`, cada uma com seu `serverlist.bin`/`sn.bin` em diretórios de cliente distintos; `--dois-canais` grava o canal 1 em `127.0.0.1` e o canal 2 em `127.0.0.2` e o `bootstrap/contas` cria todas as contas declaradas em `WYD_SERVER_ACCOUNTS_SEED` quando o destino não existe | `crates/wyd-server/src/adaptador/captura/ecap/{escuta.rs,mod.rs}`; `wyd-client/tools/src/{adapters.rs,main.rs}`; `crates/wyd-server/src/bootstrap/contas.rs`; `endpoint-de-captura.md` §2.1/§6.2 | Estender o adaptador/CLI para uma segunda escuta de loopback (`127.0.0.2:8281`) com `serverlist.bin` próprio | `wyd-client` + `wyd-server` | código e testes verdes (duas sessões simultâneas em loopbacks distintos, ambas `complete=true`); `serverlist.bin` misto e contas declaradas sem passo manual; procedimento operacional de dois clientes reais com `/srv`/`/w` em `planejamento-0.1.0/wyd-client/docs/planos/roteiro-manual-de-captura-a1.md` §12 (2026-12-18, não executado); falta a execução real e a segunda leitura |
| B6 | **Funções sem pacote no fio** não são capturáveis: skill, mix, baú, drop no chão, party/guilda/duelo, PvP, teleporte e clima | `referência do cliente 7662` §0/§4; `guias-de-captura.md` §13–§18 | Implementar handler e payload na frente correspondente da `0.1.0` (com `H` até a captura da família), antes de capturar a família | `wyd-server`/`wyd-core`/`wyd-protocol` | golden da família com ação observada, não evidência negativa |
| B7 | **O 7662 não desenha `0x0117`**, então a recusa de senha pode ser muda | `referência do cliente 7662` §"O que o build 7662 realmente trata"; `guias-de-captura.md` §8 | Não afirmar `0x0117`: registrar o literal exibido ou `sem mensagem visível` na ficha da recusa | operador + QA | ficha de `F-login` com o comportamento observado |
| B8 | **A revisão dos guias não está commitada** | §2.5; `git status --porcelain` | Commit único da revisão, depois da revisão do dono | decisão do usuário | `git status` sem a modificação; hash do commit citado |
| B9 | **Censo divergente fora da seção dona**: `wyd-0.1.0.md` §1.1.1 ainda cita 528/531 páginas e 255/366, contra 534/258/369 de §9.1 | as duas seções citadas | Reconciliar as citações com §9.1 sem mover o dono do número | `wyd-docs` | verificação `contagens` PASS com as citações iguais |

## 4. Próximas etapas, em ordem

Cada etapa tem dependência explícita, responsável e gatilho. As issues `WYDPRT` citadas são as fatias
`0.1.0`–`0.1.0` (#172–#181), todas `estado/aceita`.

| # | Etapa | Tarefa concreta | Depende de | Responsável | Gatilho / prova |
|---|---|---|---|---|---|
| E0 | Fechar a revisão dos guias | Revisar e commitar a alteração de `guias-de-captura.md` (§2.5) | decisão do usuário | decisão do usuário | commit existe; `git status` limpo para o arquivo |
| E1 | Diagnóstico do "cliente não discou" | Repetir o `start` com `WYD_CAPTURE_SEM_CLIENTE_SECS` alto; conferir `GET http://127.0.0.1/serv00.htm` = `0\n0\n`, escutas TCP/UDP em 8281 e grade do `serverlist.bin` após adaptar; abrir o cliente elevado e observar `status` | E0 (guia congelado); portas 8281/80 livres | operador (Lucas) + `wyd-server` | `status` com `client=true` e `c2s>0`, ou `events.jsonl` com o erro exato do cliente |
| E2 | **A1 real** | Sessão `a1-7662-2026-12-04` com `start`/`mark handshake_end`/`stop`/`verify`/`restore`, screenshot e vídeo | E1 | operador (Lucas); QA designado | `verify` exit 0, `complete=true`, `c2s>0`, `s2c>0`, `client_changed=false`, ficha datada |
| E3 | Segunda leitura | QA recomputa hashes, roda `verify`, confere marcas e vídeo, assina `segunda-leitura.md` | E2 | QA = dono do `wyd-protocol` (`D-CAP-1` = A) | parecer `concorda` assinado, com hashes e data |
| E4 | Frame anonimizado e golden | Anonimizar pelo processo de `como-capturar.md` §6, versionar frame e ficha resumida e citar `G-wire-01` na página dona; fechar `LPRT-03` | E3 | `wyd-protocol` | golden aceito e `LPRT-03` fechada com a citação |
| E5 | Descarte do bruto | Apagar `capture.wydcap` 30 dias após a segunda leitura, fora do repositório | E3 | `wyd-client` | data do descarte registrada na ficha |
| E6 | Issue do passo 0 (`EPROD`) | Abrir issue com DoD, dependência de `LPRT-03` e critério de A2; página aceita antes do código | E4 (fio provado) | decisão do usuário autoriza; `wyd-server` escreve | issue aberta e vinculada a `WYDSRV` |
| E7 | Esqueleto mínimo | Implementar listener jogável, login, lista/seleção, entrada na cena e um passo; usar `CP1252` + `\0` como hipótese decidida, a provar em E9 | E6 | `wyd-server` + `wyd-db` + `wyd-core` | A2 fecha com tela no mundo; `WYDDB`/`WYDSRV` citados |
| E8 | **A2 real** | Conectar, entrar e chegar ao mundo; marcar `login`, `tela-personagens`, `mundo-carregado` e `handshake_end` | E7 | operador + QA | `verify complete=true` com as três telas observadas |
| E9 | Capturas B e C | Nome acentuado e chat com acento/campo cheio, com personagem sintético | E8 | operador + QA | goldens `G-text-01`; `LPRT-06` fechada |
| E10 | `F-login` e `F-personagem` | Credencial (com PIN, se houver), recusa observada, lista/seleção/criação | E9; issue #173 (`0.2.0`) | operador + QA + `wyd-protocol` | golden `autenticacao` e `personagem`; recusa registrada sem inventar texto |
| E11 | `F-cena` e `F-movimento` | Entrada/troca de mapa, andar, correr, colisão e teleporte | E10; #174 (`0.3.0`) | operador + QA | goldens `cena-e-mundo` e `movimento`; teleporte como limite se não houver caminho |
| E12 | `F-combate` e `F-habilidades` | Ataque, dano, morte/respawn; usar habilidade e cooldown | E11; #175 (`0.4.0`) | operador + QA | goldens `combate` e `habilidades`; sem concluir fórmula |
| E13 | Dois clientes — **implementação feita em 2026-12-17; complementada em 2026-12-18** | Estender adaptador/CLI para segunda escuta de loopback com `serverlist.bin` próprio, `--dois-canais` (canal 1 `127.0.0.1`, canal 2 `127.0.0.2`) e bootstrap de contas a partir de `WYD_SERVER_ACCOUNTS_SEED` | E12 (servidor e fio prontos) | `wyd-client` + `wyd-server` | duas sessões simultâneas `complete=true` provadas em teste sintético (`127.0.0.1:8281` e `127.0.0.2:8281`); `serverlist.bin` misto e contas declaradas gerados sem passo manual; procedimento de troca e sussurro com dois clientes reais em `planejamento-0.1.0/wyd-client/docs/planos/roteiro-manual-de-captura-a1.md` §12 (2026-12-18, não executado); execução real e segunda leitura seguem pendentes do operador |
| E14 | `F-inventario` e `F-comercio` | Pegar/equipar/usar; compra/venda; troca entre dois clientes | E13; #176 (`0.5.0`) | operador + QA | goldens `inventario` e `comercio`; drop no chão como `GAME-11` |
| E15 | `F-quest` e `F-guilda` | Aceitar/progredir/concluir; criar/convidar/guerra com dois clientes | E14; #177 (`0.6.0`) | operador + QA + `wyd-server` | goldens `quest-e-eventos` e `guilda-e-guerra`; guilda só com handler |
| E16 | `F-chat` | Geral, sussurro e party | E15; #178 (`0.7.0`) | operador + QA | golden `ui-e-chat`; party só com suporte a dois clientes |
| E17 | Fechamento do protocolo | Fluxos internos `game ↔ db`/`db ↔ np`, matriz de capacidade, fuzz e congelamento | E16; #179–#181 (`0.8.0`–`0.1.0`) | `wyd-protocol` + `wyd-db` + `wyd-server` | catálogo medido do gerador, goldens por família, nenhuma lacuna de prova aberta |

**Trilhas paralelas que não seguram a captura:** `LNET-01` (medição autorizada, QA + `wyd-ops`),
`A20`/`M21` (telas e rotas do portal, `wyd-portal`), os sete seeds do `wyd-db` (`B4` aceito) e a série
renumerada do `wyd-db` (`WYDDB-037`/`WYDDB-040`, #118/#121), `WYDDB-F4` (#158, segredos e deploy),
`WYDDOC-F3` (#144, publicação) e a reconciliação `main`/`develop` (#294). Nenhuma delas produz a prova
de fio e nenhuma é pré-requisito de E2.

## 5. Dependências entre as etapas

A cadeia que não pode ser furada:

```text
E0 → E1 → E2 → E3 → E4 → E6 → E7 → E8 → E9 → E10 → E11 → E12 → E13 → E14 → E15 → E16 → E17
                    └→ E5 (descarte, 30 dias depois de E3)
```

- **E1 antes de E2**: repetir a A1 sem diagnosticar os 0 byte só produz a sexta sessão incompleta.
- **E3 antes de E4**: golden antes da segunda leitura é proibido (`LPRT-10`).
- **E4 antes de E6**: o passo 0 depende do fio provado; o esqueleto não substitui o handshake medido.
- **E7 antes de E8**: sem listener jogável, o peer de 12 B não leva o cliente ao mundo.
- **E9 antes de E10**: o nome do personagem atravessa o fio; sem encoding provado, a família `personagem` não fecha.
- **E13 antes de E14/E15/E16**: troca, guerra e sussurro exigem dois clientes na mesma captura.
- **E17 por último**: o congelamento lê o catálogo inteiro e não pode anteceder as famílias.

E5 é a única etapa fora da cadeia: depende de E3 e não bloqueia ninguém.

## 6. Gaps de implementação

| Gap | Evidência no repositório | Etapa que fecha |
|---|---|---|
| Listener jogável (`EPROD`) parcial: login CPSock, seleção/entrada em cena e movimento implementados (2026-12-16/17); cena jogável com catálogo de mapas pendente | `wyd-server/lacunas.md` §17–§21; `GAP_INVENTORY.md` | E6/E7 |
| Login, lista/seleção e passo implementados em 2026-12-16/17 (e2e com PostgreSQL real; movimento via `LSIM-09`); cena jogável com mapas pendente | `wyd-server/lacunas.md` §17–§21; `tests/e2e/login_com_dsn.rs` | E7/E8 |
| Payloads de autenticação e personagem sem prova de encoding | `wyd-protocol/lacunas.md` `LPRT-06` | E9 |
| Peer A1 só responde 12 B e não encaminha ao servidor | `roteiro-manual-de-captura-a1.md` §"Peer"; `endpoint-de-captura.md` §9.2 | E7/E8 |
| Dois clientes simultâneos implementados em 2026-12-17 em loopbacks distintos (`127.0.0.1:8281`/`127.0.0.2:8281`), com `--dois-canais` e bootstrap de contas a partir de `WYD_SERVER_ACCOUNTS_SEED` em 2026-12-18; falta a prova operacional com dois clientes reais | `crates/wyd-server/src/adaptador/captura/ecap/`; `wyd-client/tools/`; `crates/wyd-server/src/bootstrap/contas.rs` | E13 |
| `CreateItem`/`GetItem`/`DecayItem` sem handler (drop no chão) | `referência do cliente 7662` §4; `guias-de-captura.md` §14 | E14 |
| Trade jogador↔jogador sem captura (layout 156 B × 154 B) | `roteiro-teste-manual.md` §4 (`CLIENT-10`); `guias-de-captura.md` §15 | E13/E14 |
| Party, guilda, duelo, PvP/PK e guerra não implementados (`G-01`–`G-15` no loop da `0.1.0` desde 2026-12-27, ainda não implementados; `G-05` chat implementado no servidor em 2026-12-17) | `roteiro-teste-manual.md` §4; `guias-de-captura.md` §17; `GAP_INVENTORY.md` §Revisão de 2026-12-27 | E15 |
| Skill, mix, baú, teleporte e clima sem payload | `roteiro-teste-manual.md` §4; `guias-de-captura.md` §13/§11 | E12/E11 |
| Regen de HP/MP e respawn de NPC fora do tick | `roteiro-teste-manual.md` §4 (`N-4`, `N-5`) | E12 |
| Colisão de jogador ausente no servidor | `roteiro-teste-manual.md` §4 (`DIV-10`/`PAR-MOV-02`) | E11 |
| 28 layouts para um catálogo de 198 opcodes | `wyd-protocol-0.1.0.md` §9.1; `referência do cliente 7662` | E10–E17 |

## 7. Gaps de projeto

| Gap | Evidência no repositório | Etapa que fecha |
|---|---|---|
| Catálogo funcional inexistente: a cobertura da `0.1.0` não é medida | `wyd-0.1.0.md` §1.5 e §4.2; `wyd-ops/proposta-versoes-e-cobertura-funcional.md` §7 | decisão do usuário + E17 |
| Rótulos e telas reais não inventariados; o guia manda registrar o literal | `guias-de-captura.md` §20; fichas de A1/A2 | E2/E8 |
| Só o grupo 1, canais 1 e 2, está mapeado no `serverlist.bin` | §2.2; `serverlist.mjs --print` | E2/E8 (canal 2) |
| Launcher, seletor de canais e status não estão na matriz de captura | `programa-de-captura.md` §3; T1/T2 de `roteiro-teste-manual.md` | E1/E2 (observação) |
| Operador e QA divergem entre `programa-de-captura.md` e `LCLI-03` | B2 | E0/E2 |
| `#321` (peer A1) segue aberta com o peer implementado | `gh issue list`; `endpoint-de-captura.md` §9.2 | decisão do usuário + `wyd-server` |
| Passo 0 sem issue e sem página aceita | B4 | E6 |
| Censo citado de forma divergente no panorama | B9 | `wyd-docs` |
| 7 seeds no `wyd-db` (`crates/wyd-db/seeds/`, B4 aceito em 2026-12-13) | `GAP_INVENTORY.md`; `checklist-aceite-donos.md` §9 | trilha paralela do `wyd-db` |
| `LCLI-03` fechada como decisão de escopo/registro em 2026-12-16; ficha assinada e captura A1 pendentes | `wyd-client/lacunas.md` §2 | E2/E3 |

## 8. Mapa da captura — telas e comunicações

Os cenários de `programa-de-captura.md` §3 têm guia em `guias-de-captura.md`. A coluna "Estado" diz o
que falta **hoje**, não o que o guia promete.

| Cenário | Tela / comunicação | Guia | O operador faz | O automático faz | Estado (2026-12-04) |
|---|---|---|---|---|---|
| `build` | propriedades do `WYD.exe` | §3 | copia o literal dos campos de versão | hash e tamanho | **medido**: hash/tamanho de §2.2 |
| `A1` | seleção de servidor → login/personagens | §4 | abre elevado, grupo 1/canal 1, `Conectar`, marca `handshake_end` | `start`/`status`/`mark`/`stop`/`verify`/`restore` | **tentado 5×, 0 B** (B1) |
| `A2` | login/personagens → mundo | §5 | conecta e entra no mundo | idem + marcas `login`/`mundo-carregado` | bloqueado por B3 (sem `EPROD`) |
| `B` | criação de nome com acento | §6 | cria personagem sintético com nome acentuado | idem + `nome-digitado`/`nome-aceito` | bloqueado por B3/B6 |
| `C` | chat com acento e campo cheio | §7 | envia chat no limite | idem + `chat-enviado`/`chat-exibido` | bloqueado por B3/B6 |
| `F-login` | credencial, PIN e recusa | §8 | digita credencial sintética; repete com recusa | duas sessões + `credencial-enviada`/`resposta` | bloqueado por B3; recusa por B7 |
| `F-personagem` | lista, seleção e criação | §9 | confere roster, seleciona e inicia criação | idem + `lista-aberta`/`personagem-escolhido` | bloqueado por B3 |
| `F-cena` | entrada, troca de mapa e saída | §10 | entra, troca e volta | idem + `cena-carregada`/`mapa-trocado` | bloqueado por B3 |
| `F-movimento` | andar, correr, colisão e teleporte | §11 | anda, corre, colide; teleporte se houver caminho | idem + marcas de movimento | bloqueado por B3; teleporte por B6 |
| `F-combate` | ataque, dano, morte e respawn | §12 | ataca, sofre dano, morre e renasce | idem + `ataque`/`dano-recebido`/`morte`/`respawn` | bloqueado por B3 |
| `F-habilidades` | aprender, usar e cooldown | §13 | usa habilidade e espera cooldown | idem + `skill-usada`/`cooldown-fim` | bloqueado por B6 (sem payload) |
| `F-inventario` | pegar, equipar, usar e dropar | §14 | pega, equipa e usa; drop no chão não existe | idem + marcas de item | bloqueado por B3/B6 (`GAME-11`) |
| `F-comercio` | compra, venda e troca | §15 | compra/vende no NPC | idem + `compra`/`venda` | bloqueado por B3; troca por B5 |
| `F-quest` | aceitar, progredir e concluir | §16 | fala com o Treinador1, mata o alvo e entrega | idem + marcas de quest | bloqueado por B3 |
| `F-guilda` | criar, convidar e guerra | §17 | registra o que a tela mostra; não há caminho hoje | idem + marcas de guilda | bloqueado por B5/B6 |
| `F-chat` | geral, sussurro e party | §18 | fala no geral; sussurro/party exigem dois clientes | idem + `chat-geral` | bloqueado por B5/B6 |

**Cobertura de comunicação, sem percentual:** o catálogo tem 198 opcodes, o build 7662 compara 103 e o
crate implementa 23 layouts; nenhum golden nasce de captura do cliente. Os cenários acima são o
recorte planejado; a comunicação real de cada família só entra no mapa depois da captura e da segunda
leitura.

## 9. Perguntas ao dono (com recomendação)

| # | Pergunta | Recomendação | O que muda |
|---|---|---|---|
| Q1 | Autorizar o commit da revisão de `guias-de-captura.md`? | **Sim**, um commit único com a revisão e este plano | E0 fecha; o guia deixa de viver só no working tree |
| Q2 | Autorizar a abertura da issue do passo 0 (`EPROD`) e o fecho da #321? | **Sim**, issue com DoD e dependência de `LPRT-03`; #321 fecha citando o peer implementado | B4 e o gap de rastreabilidade saem do caminho |
| Q3 | Confirmar operador = Lucas e QA = dono do `wyd-protocol`? | **Sim**, é o que `D-CAP-1` = A decidiu em 2026-12-04; corrigir `LCLI-03` | B2 fecha; a ficha da A1 tem os dois nomes |
| Q4 | Priorizar `EPROD` logo após a A1? | **Sim**: sem listener jogável, A2–`F-*` não têm para onde discar, e a captura deixa de ser o gargalo | E7 entra em execução; as demais frentes seguem paralelas |

## 10. O que este plano não faz

- não executa captura, não abre o cliente e não gera golden;
- não decide arquitetura, encoding, origem da `KeyWord` nem hospedagem;
- não move o dono de nenhuma contagem: censo é de `wyd-docs-0.1.0.md` §9.1, ledger é de `*/lacunas.md`;
- não promete data nem percentual de conclusão;
- não substitui a matriz de `programa-de-captura.md` nem os comandos de `guias-de-captura.md`.
