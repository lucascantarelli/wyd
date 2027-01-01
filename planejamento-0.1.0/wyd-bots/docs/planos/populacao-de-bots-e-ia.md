# População de bots, interação com o cliente e IA local

> Pergunta: "é viável logar uma população de bots, fazer os bots jogarem como jogadores reais, interagirem com o cliente 7662 e com o jogador, e qual IA local cabe na infraestrutura?"
> Público: QA, arquitetura, desenvolvimento do `wyd-bots` e donos de `wyd-server`, `wyd-protocol`, `wyd-net` e `wyd-client`
> Dono: equipe do `wyd-bots` (plano); cada contrato de fio e adaptador mantém o dono citado
> Base: [`reorganizacao-em-camadas.md`](reorganizacao-em-camadas.md); [`../../lacunas.md`](../../lacunas.md); [`../specs/requisitos.md`](../specs/requisitos.md); `crates/wyd-bots/`; `crates/wyd-server/src/adaptador/entrada/cpsock/`; `crates/wyd-net/src/modelo/perfil.rs`; `crates/wyd-db/seeds/{staff,personagens}.sql`; `wyd-client/automacoes/`
> Revisado em: 2027-01-01

**Estado:** planejamento aceito pelo operador em 2027-01-01 (`V` no questionário registrado em §2). Nenhum código foi escrito nesta rodada; as fases de §8 começam depois da abertura da issue/fase correspondente (`AGENTS.md` §5, itens 1 e 8). Marcações: `V` = verificado por arquivo/comando citado, `H` = hipótese ou medição externa, `P` = planejado.

## 1. Análise de viabilidade (medida)

### 1.1 O que o servidor já expõe no CPSock

| Família | Contrato no `wyd-server` | Evidência (`V`, 2027-01-01) |
|---|---|---|
| Login e PIN | `AccountLogin` → `CNFAccountLogin`/`AlreadyPlaying`; conta com PIN exige `AccountSecure` (`0x0FDE`) antes da seleção | `crates/wyd-server/src/adaptador/entrada/cpsock/{mod.rs,pin.rs}`; `crates/wyd-server/src/adaptador/entrada/cpsock/selecao.rs` |
| Seleção e cena | `CharacterLogin` → `CNFCharacterLogin` + `CreateMob`; `PKInfo` próprio; visibilidade multicast entre sessões em cena (`CreateMob`, `Action`, `RemoveMob`) | `selecao.rs`, `visibilidade.rs`, `visibilidade/multicast.rs` |
| Movimento e cidade | `Action` autoritativo com velocidade efetiva; `ReqTeleport`; `Restart`; `ChangeCity` (só log) | `selecao/movimento.rs`, `teleporte.rs`, `restart.rs`, `cidade.rs` |
| Combate e morte | `Attack`/`AttackOne`/`AttackTwo` (corpo a corpo e skill por `skill_index`), morte por `RemoveMob::DEATH`, respawn/restart, EXP/drop/moeda | `selecao/ataque.rs`, `visibilidade/combate.rs`, `visibilidade/renascimento.rs` |
| NPC e economia | `REQShopList` (loja de NPC e baú por `merchant`), `Buy`/`Sell`, `UseItem`, `ApplyBonus` (skill master) | `selecao/{loja,comercio,item,bonus}.rs` |
| Baú | `Deposit`/`Withdraw`/`TradingItem` e abertura via `REQShopList` (`merchant=2`) | `selecao/bau.rs`, `resposta_bau.rs` |
| Quest | `Quest` (Campo de Treinamento e NPCs de arquétipo) | `selecao/quest.rs`, `selecao/quest/arch.rs` |
| Chat e sussurro | `MessageChat` com canais local/global/party/guilda/sussurro/grito, `/mute`, `/unmute`, `/filtro`; `MessageWhisper` para `/srv` e comandos GM | `chat.rs`, `conversa.rs`, `troca.rs`, `gm.rs` |
| Canal e sessão | `/srv <canal>` com token, logout e liberação de sessão | `troca.rs`, `logout.rs`, `selecao.rs` |

### 1.2 O que o `wyd-bots` tem hoje

- Cliente CPSock com login, seleção e um passo `Action` (`crates/wyd-bots/src/adaptador/cliente/cpsock.rs`), sem `AccountSecure` (PIN), sem loop de eventos/leitura concorrente e sem as demais ações de jogo.
- Cenários `login` e `movimento`; `LBOT-05` ainda marca combate, skill, item, trade, quest, morte e canal como `H` (`planejamento-0.1.0/wyd-bots/lacunas.md` §2).
- CLI por variáveis `WYD_BOTS_*` (`crates/wyd-bots/src/bootstrap/configuracao.rs`), sem orquestração de população nem leitura de `WYD_ADMIN_ACCOUNTS`.

### 1.3 Contas, personagens e automação do cliente

- O seed grava 29 contas com personagem (`admin1`..`admin5` e `admin7`..`admin30`; `admin6` sem personagem) com senha e PIN do `.env` (`crates/wyd-db/seeds/staff.sql`, `personagens.sql`) — `V`.
- `admin1`..`admin5` têm 2 personagens oficiais cada (vaga 0 Mortal e vaga 1 Arch); `admin7`..`admin30` têm 2 builds (vaga 0 e 1); vagas 2 e 3 estão livres — `V`.
- A automação Python abre no máximo 2 clientes 7662 simultâneos com diretórios distintos (fluxo `visibilidade validar` com `client-dir-a` e `client-dir-b`) — `V` em `wyd-client/automacoes/src/wyd_automacao/aplicacao/fluxo_visibilidade.py` e `cli/visibilidade.py`.
- Conclusão: 30 clientes 7662 reais na mesma máquina não são viáveis (memória, foco de janela, OCR, ECAP e diretórios). A população realista é híbrida: `admin1` no cliente real e `admin2`..`admin30` como bots CPSock.

### 1.4 Limites e ausências que bloqueiam o escopo

| Achado | Efeito | Evidência |
|---|---|---|
| `max_conexoes_por_ip = 10` e `max_conexoes_por_shard = 10` fixos no perfil medido, sem override por ambiente | não cabem 29 bots em um canal | `crates/wyd-net/src/modelo/perfil.rs`; `crates/wyd-server/src/adaptador/entrada/cpsock/rede.rs` |
| Contas `admin*` têm PIN; o cliente CPSock do `wyd-bots` não envia `AccountSecure` | login do bot para na seleção (`selecao_antes_do_pin`) | `crates/wyd-db/seeds/staff.sql`; `crates/wyd-bots/src/adaptador/cliente/cpsock.rs`; `cpsock/pin.rs` |
| Party, guilda (convite/gestão), troca entre jogadores, loja pessoal, crafting/forja e guerras não têm handler de fio | cenário de bot para essas famílias seria teste falso | `cpsock/despacho.rs`; `cpsock/acoes.rs`; `crates/wyd-protocol/src/payload/comercio.rs` (`MSG_Trade` candidato, não portado) |
| O domínio de party existe, mas `party` de produção fica `None` até o subsistema ser ligado | `/p` responde sem party; não há convite pelo fio | `planejamento-0.1.0/wyd-server/lacunas.md` §17 e §48 |

## 2. Questionário do operador — respostas (2027-01-01)

| # | Pergunta | Resposta aceita |
|---|---|---|
| 1 | Arquitetura de população | **Híbrida**: `admin1` no cliente real + `admin2`..`admin30` como bots CPSock; 29 contas com personagem; `admin6` para teste de criação |
| 2 | Limite de 10/IP e 10/shard | **Configuração de dev/teste por ambiente** para elevar os dois limites, mantendo o padrão medido 10 |
| 3 | Famílias funcionais | **Aceitar as 6 famílias**: sessão/presença; combate/progressão; NPC/economia/quest/baú; social/convivência; orquestração/cenários/observabilidade; decisão FSM+IA |
| 4 | Famílias sem contrato de fio | **Incluir a implementação dos contratos de fio no `wyd-server` neste trabalho** (fase própria, com dono e prova; execução após abertura da issue/fase) |
| 5 | Modelo de decisão | **FSM determinística** como motor principal + LLM opcional `qwen3:0.6b` (~523 MB, ~1 GB RAM) via Ollama Docker, com fallback para FSM |
| 6 | Motor de IA no projeto | **Compose opcional de IA** (perfil dev/teste) com Ollama, fora do CI e da produção |
| 7 | Ferramentas de terceiros | **Somente Ollama** e Prometheus/Grafana já existentes no Compose |
| 8 | Contas | **Sim**: 29 contas com personagem (`admin1`..`admin5`, `admin7`..`admin30`); `admin6` para criação; segredos só via ambiente |
| 9 | Leveling | Bots **criam personagens nível 1** nas vagas livres (2/3) e apagam depois; nível 400 fica para combate/quest/economia |
| 10 | Balanceamento | `wyd-bots` **mede e reporta** dano, tempo de abate, EXP/h e economia; ajuste de fórmula vira proposta para `wyd-core`/`wyd-sim` |
| 11 | Interação com o jogador real | Bots reagem a `admin1` em cena em **chat, movimento, combate PvE, loja NPC, quest e baú**; party/trade/guilda somente após contrato de fio |
| 12 | Registro | Página nova em `planejamento-0.1.0/wyd-bots/docs/planos/` + atualização de `lacunas.md`, `wyd-bots-0.1.0.md` e `GAP_INVENTORY.md` |
| 13 | Próxima ação | **Somente documentar** análise, aceites, bloqueios e fases; implementar depois em issue/fase aprovada |
| 14 | Commit | **Commit local** dos documentos, sem push |

## 3. Funcionalidades aceitas (escopo do plano)

Todas as famílias abaixo são `P` (planejadas) e dependem das fases de §8.

### 3.1 Sessão e presença

- Login CPSock com senha e PIN (`AccountSecure`; `change_numeric=0`), seleção de vaga (`CharacterLogin`), entrada em cena (`CNFCharacterLogin` + `CreateMob` + `PKInfo`), múltiplas conexões persistentes simultâneas.
- Leitura concorrente da conexão: respostas do servidor, multicast de outros jogadores, `RemoveMob`, chat e `MessagePanel` entram na mesma fila de eventos do bot.
- Movimento `Action` com destino e `ClientTick`; teleporte (`ReqTeleport`), `Restart`/`ChangeCity`, logout e reconexão.
- Visibilidade bidirecional com o cliente 7662 (`admin1`) e entre bots.

### 3.2 Combate e progressão

- `Attack`/`AttackOne`/`AttackTwo` contra mobs/NPCs, skill por `skill_index` e consumo de MP.
- Morte, retorno pela última cidade, `Restart` e persistência de posição/HP/MP.
- Leveling com personagem nível 1 criado por `CreateCharacter` nas vagas livres (2/3) e removido por `DeleteCharacter`; coleta de EXP, level-up, drop e moeda.
- Medição de tempo de abate, dano por classe/linhagem, EXP/h e renda; sem alterar fórmula de jogo.

### 3.3 NPC, economia, quest e baú

- `REQShopList` em NPC comerciante, `Buy`/`Sell` respeitando moeda e espaço; `UseItem` (poções); `ApplyBonus` para os skill masters.
- Baú da conta: abertura (`REQShopList` em `merchant=2`), `Deposit`, `Withdraw`, `TradingItem`.
- Quests: Campo de Treinamento e NPCs de arquétipo; aceitar, consumir objetivos, receber recompensa e registrar falha de espaço.
- Comandos GM (`/gm ...`) somente em setup controlado de cenário, com `WYD_SERVER_GM_COMMANDS=1`, registrada a razão no relatório; a população normal não depende de GM.

### 3.4 Social e convivência

- Chat local, global, party, guilda, sussurro e grito; `/mute`, `/unmute`, `/filtro`; sussurro de `/srv` e GM.
- Guildas já existentes no seed (`[GM] Staff`, `Guardiões`, `Mercadores`, `Forasteiros`) para chat, visibilidade e relações; convite/gestão de guilda dependem de `LBOT-07`.
- Bot↔bot e bot↔`admin1`: reação a chegada/saída da vista, movimento, ataque, convite, fala e evento de quest.

### 3.5 Orquestração, cenários e observabilidade

- Orquestrador de população: até 29 bots CPSock + `admin1` no cliente real, com agenda, papeis (caçador, comerciante, andarilho, questor, grupo) e semente determinística.
- Cenários de convivência, carga, soak, jornada completa, economia, quest, baú e caos (queda/reconexão de bot).
- Relatório por execução sem segredo/PII (conta/senha/PIN nunca impressos); artefato de falha com log estruturado e frame anonimizado (`LBOT-04`).
- Métricas Prometheus existentes (`/metrics`) lidas pelo relatório; logs JSON com correlação por `session_id`; tracing como opção.

### 3.6 Decisão e IA local

- FSM determinística por bot com objetivos, memória de curto prazo, reação a eventos e diálogo; é o motor padrão e não depende de rede/IA.
- LLM opcional `qwen3:0.6b` via Ollama em Docker, consultado só em decisões de alto nível (próximo objetivo, resposta de diálogo, escolha de item/rota) com saída JSON e fallback FSM em erro/prazo.

## 4. Funcionalidades não implementáveis agora e resoluções

| Item | Por que não entra agora | Resolução registrada | Lacuna |
|---|---|---|---|
| Party pelo fio (`SendReqParty`/`AcceptParty`/`CNFAddParty`/`RemoveParty`) | domínio existe, mas não há handler no CPSock e `party` de produção fica `None` | implementar contrato no `wyd-server`/`wyd-protocol` (fase `S-BOT-1`) e depois cenário no `wyd-bots` | `LBOT-07` |
| Troca entre jogadores (`Trade`/`QuitTrade`) | `MSG_Trade` tem layout candidato de 156 B, não portado; sem handler | portar payload com captura/golden e implementar handler antes do cenário | `LBOT-07` |
| Operações de guilda (convite, criação, saída, board) | guildas do seed existem para chat/visibilidade, mas opcodes `InviteGuild`/`GuildBoard`/`GuildDisable` não têm handler | implementar contrato de guilda no `wyd-server`/`wyd-protocol`; até lá só leitura do seed | `LBOT-07` |
| Loja pessoal (`SendAutoTrade`/`ReqTradeList`/`ReqBuy`/`CreateMobTrade`) | `acoes.rs` só aplica gate por papel do canal; não há handler nem pacote | implementar pacote/handler e regra de canal verde; então cenário | `LBOT-07` |
| Crafting/forja e guerras | não há regra de fio/handler no CPSock atual; só existe refino em plano/fila | manter fora do `wyd-bots` até existir regra e contrato no servidor; registrar proposta | `LBOT-07` |
| 30 clientes 7662 simultâneos | automação real exige diretório, foco de janela e OCR por cliente; porta limitada a 2 | população híbrida de §2 (item 1); cliente real fica em `admin1` e em provas visuais isoladas | decisão registrada |
| Limite de 10 conexões por IP/shard | valor medido e fixo no código | override de dev/teste por ambiente no `wyd-server`/`wyd-net`, mantendo o padrão 10 (`LBOT-06`) | `LBOT-06` |
| Cliente CPSock do bot sem PIN/loop/ações | `cpsock.rs` só cobre login sem PIN e um passo | implementar cliente de sessão completa (`LBOT-08`) | `LBOT-08` |
| IA por frame | custo de CPU e latência incompatível | FSM por frame; LLM só em decisão de alto nível, opcional (`LBOT-09`) | `LBOT-09` |

## 5. Resoluções técnicas detalhadas

### 5.1 Limite de rede (`LBOT-06`)

**Plano executável (dono `wyd-server` + `wyd-net`):** [`s-bot-0-limite-de-rede.md`](../../../wyd-server/docs/planos/s-bot-0-limite-de-rede.md) — variáveis, pontos de código, testes e critério de aceite.

- **Decisão:** criar variáveis de ambiente de dev/teste no `wyd-server`/`wyd-net` para `max_conexoes_por_ip` e `max_conexoes_por_shard`, com padrão `10`/`10` preservado (`PerfilDeRede::medido()`), documentadas em `.env.example` e proibidas em produção (`AGENTS.md` §9).
- **Prova:** teste de contrato que o padrão continua 10; teste de sistema com 29 conexões (ou valor de perfil de teste) em loopback no canal; atualizar `medicoes-lnet-01-lbot-03.md` somente com medição nova.

### 5.2 Cliente CPSock de sessão completa (`LBOT-08`)

**Plano executável em fatias (`B7.1`–`B7.6`):** [`b7-sessao-cpsock.md`](b7-sessao-cpsock.md).

- `porta/cliente_cpsock` ganha uma sessão (`SessaoCpsock`) com: conexão persistente, prazo ocioso compatível, escrita serializada, leitura em thread/tarefa separada, fila de eventos tipada e desligamento limpo.
- `adaptador/cliente/cpsock` passa a: enviar `AccountSecure` quando exigido; ler `CNFAccountLogin`, `CNFCharacterLogin`, `CreateMob`, `PKInfo`, `Action`, `Attack*`, `RemoveMob`, `MessageChat`, `MessagePanel`, `ShopList`, `UpdateCargoCoin`, `SendItem`, `SendScore`, `SendAffect`, `UpdateCarry`, `AccountSecureFail`, `CharacterLoginFail` e `AlreadyPlaying` pelos tipos de `wyd-protocol`.
- Nenhuma credencial/PIN/payload entra em log, erro ou relatório; apenas tipo, `session_id`, `client_tick` e contagem.
- Testes: loopback real contra `wyd_server::adaptador::entrada::cpsock::atender` para cada família, sem `sleep`, com timeout/evento.

### 5.3 Contratos de fio no `wyd-server` (`LBOT-07`)

**Plano executável por família (`party` → `trade` → `guilda` → loja pessoal → crafting/guerras):** [`s-bot-1-contratos-de-fio.md`](../../../wyd-server/docs/planos/s-bot-1-contratos-de-fio.md).

Fase própria (`S-BOT-1`), dono `wyd-server` + `wyd-protocol`, com participação de QA do `wyd-bots`:

1. Confirmar/portar payloads no `wyd-protocol` com captura ou layout documentado: `SendReqParty`, `AcceptParty`, `CNFAddParty`, `RemoveParty`, `Trade`, `QuitTrade`, `InviteGuild` e derivados, `SendAutoTrade`, `ReqTradeList`, `ReqBuy`, `CreateMobTrade`, e o que crafting/guerras exigirem.
2. Implementar handlers no CPSock com domínio puro e persistência via `wyd-db` quando aplicável (party em memória, trade com transação, guilda com tabelas existentes, loja pessoal no canal verde).
3. Ligar `party` de produção (hoje `None`) e expor evento de convite/aceite/recusa; corrigir mensagens de erro de `/p`.
4. Provar por família: feliz, recusa e concorrência em loopback; só então criar cenário no `wyd-bots`.
- Regra: bot não inventa contrato; sem resposta autoritativa, cenário fica `H` (`AGENTS.md` §5).

### 5.4 Orquestração da população e interação com o cliente

- `bootstrap/populacao` lê `WYD_ADMIN_ACCOUNTS`, `WYD_ADMIN_ACCOUNTS_PASSWORD` e `WYD_ADMIN_ACCOUNTS_PIN` do ambiente (nunca `.env` direto no crate, `AGENTS.md` §7), seleciona contas/índices, distribui bots e grava relatório sem segredo.
- `admin1` continua no fluxo real do cliente 7662 (`wyd-automacao`); `admin2`..`admin30` são bots CPSock no mesmo canal (ou canais 1/2 conforme cenário).
- Interação: `admin1` logado vê bots (`CreateMob`/`Action`/`RemoveMob`), recebe chat e é alvo de ações; bots reagem a eventos do cliente e do servidor por FSM.
- Cenários aceitos: convivência (todos em cena), jornada (login → cidade → loja/quest/baú → combate), leveling (vaga 2/3), social (chat/guilda), economia (compra/venda/baú), caos (queda/reconexão), soak noturno.

### 5.5 Balanceamento

- `wyd-bots` coleta métricas de dano, tempo de abate, EXP/h, moeda e consumo de itens por classe/tier/linhagem/build (seed já cobre 4 classes × 2 tiers × 3 linhagens × 2 builds em `admin7`..`admin30`).
- Relatório aponta desvios; qualquer ajuste de fórmula é proposta para `wyd-core`/`wyd-sim`, não alteração no bot nem no servidor nesta frente.

### 5.6 Ideias novas aceitas (2027-01-01)

O operador aceitou as cinco ideias novas propostas. Elas complementam `B7`–`B12` e não mudam a
ordem das fases existentes.

| Ideia | Valor | Risco | Motivo |
|---|---|---|---|
| Modo observador do `admin1` | bots acompanham o cliente real sem interferir | baixo/médio: leitura de cena e chat precisa ficar separada de ações | valida presença e chat com o cliente real antes de ligar combate, trade ou party; reduz risco de atrapalhar o jogador |
| Relatório de população em JSON sem segredos + métricas de sessão | operador vê bots online, falhas de login, reconexões e ações por segundo | baixo: risco de cardinalidade e volume de log se não limitar rótulos | padroniza cedo o relatório sem segredo já previsto e facilita depurar 29 sessões em `B10` |
| Política de reconexão com espera crescente e fim claro | população volta após queda do servidor sem “enxurrada” | baixo: atraso de reconexão se a espera for grande | 29 bots tentando reconectar juntos podem repetir a carga que causou a queda; limite de tentativas e variação aleatória tornam o comportamento previsível |
| Limites de segurança por bot | evita que um bot venda, destrua ou troque item importante por engano | baixo: pode bloquear cenários legítimos se for rígido | população automatizada precisa de teto de ações, lista de itens permitidos e botão de parada; protege as contas `admin*` e o banco local |
| Prova curta de 29 sessões + reconexão de uma sessão | mede o caso real da população antes do soak longo | médio: pode ficar instável se o ambiente local estiver concorrido | valida `B7.6` + `S-BOT-0` juntos, sem esperar `B10`; um teste curto e determinístico encontra erro de sessão mais cedo |

Destino nas fases: modo observador, relatório/métricas, reconexão e limites por bot entram em
`B10` (com a base de sessão de `B7` e as ações de `B8`/`B9`); a prova curta de 29 sessões +
reconexão entra no aceite de `B7.6` e `S-BOT-0`. A IA local (`B11`) continua depois de `B8`/`B9`,
quando houver eventos e ações reais de jogo para a FSM e para o LLM opcional.

## 6. Ferramentas de terceiros

| Ferramenta | Uso | Aceite | Observação |
|---|---|---|---|
| Ollama (Docker, MIT) | Servidor de LLM local, opcional em dev/teste | aceita | Sem GPU; perfil Compose opcional `ia`, fora do CI e da produção |
| Prometheus/Grafana já existentes no Compose | Leitura de `/metrics` e dashboards | já no projeto | Nenhuma ferramenta nova de observabilidade |
| k6/Locust ou carga externa | — | recusada | `wyd-bots` já faz carga HTTP/CPSock em Rust; não adicionar dependência nova |

## 7. Modelo de IA local

- **Arquitetura:** FSM determinística no bot para movimento, combate, economia, quest, baú, chat e reação a eventos; LLM opcional apenas para decisão de alto nível e diálogo, com contrato JSON (`{"acao": "...", "alvo": "...", "texto": "..."}`) e fallback FSM em prazo/erro.
- **Modelo recomendado:** `qwen3:0.6b` (Ollama, ~523 MB de download, ~1 GB de RAM em CPU; `H` em medições públicas de 2026) — menor modelo com boa relação de JSON/tool calling e velocidade em CPU.
- **Alternativas de menor pegada:** `gemma3:270m` (~292 MB, menor modelo oficial; melhor para classificação/JSON simples) e `smollm2:360m` (~726 MB, JSON limpo em teste de CPU; mais lento). A escolha final do modelo pode ser alterada por variável de ambiente sem mudar o contrato do adaptador.
- **Compose:** arquivo opcional de perfil dev/teste (ex.: `docker-compose.ai.yml`) com serviço Ollama em loopback, sem alterar `docker-compose.yml`, CI ou produção; `WYD_BOTS_IA_URL` e `WYD_BOTS_IA_MODELO` lidas no bootstrap.
- **Custo e limites:** uma instância atende a população em lotes; bot nunca espera o LLM em laço de combate; sem resposta do LLM em prazo (ex.: 50 ms para decisão, 500 ms para diálogo) vale a FSM. Nenhum dado de jogador real, senha ou PIN é enviado ao modelo; apenas estado de jogo sintético.

## 8. Fases de implementação (`P`)

| Fase | Dono | Atividade | Critério de saída |
|---|---|---|---|
| `B7` sessão CPSock (`LBOT-08`) | `wyd-bots` | `SessaoCpsock` com PIN, fila de eventos, timeout ocioso e tipos de resposta; CLI `sessao <slot>`; `B7.1`–`B7.6` em [`b7-sessao-cpsock.md`](b7-sessao-cpsock.md) | login+PIN+seleção+entrada+ação+logout verdes em loopback, sem `sleep`, sem segredo em relatório; 29 sessões simultâneas completam o ciclo (o limite de listener 29/29 é prova de `S-BOT-0`) |
| `B8` ações de jogo (`LBOT-05`/`LBOT-08`) | `wyd-bots` | movimento, combate/skill, morte/respawn, teleporte, `Restart`/`ChangeCity`, leveling vaga 2/3 | cenários feliz/recusa/isolamento por família contra `atender` real; `LBOT-05` atualizada |
| `B9` NPC/economia/quest/baú | `wyd-bots` | loja, compra/venda, `UseItem`, `ApplyBonus`, baú, quest | cenário por família com saldo/inventário conferido por resposta do servidor |
| `B10` social e população | `wyd-bots` | chat/canais, guildas do seed, orquestrador de 29 bots + `admin1`, interação com cliente real, cenários de convivência/carga/soak | execução local datada com `admin1` no cliente e bots em cena; relatório e métricas sem segredo |
| `B11` IA local (`LBOT-09`) | `wyd-bots` + `wyd-ops` | compose opcional Ollama, adaptador de decisão com FSM+JSON, métricas de uso | teste com dublê de LLM e execução real opcional com `qwen3:0.6b`; fallback FSM provado |
| `B12` balanceamento | `wyd-bots` | coleta de dano, tempo de abate, EXP/h e economia; relatório comparativo | relatório de desvios para `wyd-core`/`wyd-sim`, sem alterar regra de jogo |
| `S-BOT-1` contratos de fio (`LBOT-07`) | `wyd-server` + `wyd-protocol` | party, trade, guilda, loja pessoal, crafting/guerras: payload, handler, persistência e prova; detalhe em [`s-bot-1-contratos-de-fio.md`](../../../wyd-server/docs/planos/s-bot-1-contratos-de-fio.md) | para cada família, feliz/recusa/concorrência em loopback e captura/golden quando houver fio novo; então cenário correspondente no `wyd-bots` |
| `S-BOT-0` limite de rede (`LBOT-06`) | `wyd-server` + `wyd-net` | override de dev/teste por ambiente (`WYD_SERVER_CPSOCK_MAX_CONEXOES_POR_IP`/`..._POR_SHARD`), padrão 10; detalhe em [`s-bot-0-limite-de-rede.md`](../../../wyd-server/docs/planos/s-bot-0-limite-de-rede.md) | padrão 10 preservado em teste; 29 conexões aceitas no perfil de teste; `.env.example` atualizado |

Ordem: `B7` → `B8` → `B9` → `B10` (pode rodar `S-BOT-0` antes de `B10` para 29 bots); `B11` e `B12` depois de `B10`; `S-BOT-1` em paralelo a partir de `B8`, com cenários no `wyd-bots` depois de cada família provada.

## 9. Como verificar este planejamento

- Leitura das respostas de §2 contra o questionário de 2027-01-01 (registro desta página).
- `make doc-build` quando a página for publicada no site; nesta rodada a página mora no planejamento.
- `git diff --check` e revisão de `lacunas.md`, `wyd-bots-0.1.0.md` e `GAP_INVENTORY.md` contra esta página (um fato, um dono).
- Execução das fases: `cargo test -p wyd-bots`, `cargo test -p wyd-server`, `cargo test -p wyd-net`, `cargo fmt --all --check`, `cargo clippy --all-targets --all-features -- -D warnings`; para `S-BOT-0`/`S-BOT-1`, testes de loopback e contrato novos; para `B11`, execução opcional do compose de IA fora do CI.

## 10. Riscos e limites

- **Limite de rede:** sem `S-BOT-0`, a população simultânea fica em 10 por canal (2 canais = 20), contrariando a população de 29 bots.
- **Contrato de fio:** `S-BOT-1` depende de captura/golden para `Trade` e opcodes de party/guilda; layout inventado reprova (`AGENTS.md` §5).
- **Cliente real:** `admin1` continua sujeito a OCR/foco/janela; falha do cliente não pode derrubar os bots CPSock (isolar relatório).
- **IA local:** CPU sem GPU gera tokens/s baixos; por isso o LLM nunca está no caminho crítico do frame. Sem Ollama, FSM atende tudo.
- **Segredos:** senha e PIN das 29 contas vêm do ambiente; relatório, log, erro e chamada ao LLM não podem carregar segredo nem PII (`AGENTS.md` §5, item 7).
- **Escopo:** balanceamento é medição, não alteração de fórmula; party/trade/guilda/crafting/guerras só viram cenário depois do contrato de fio aprovado e provado.
