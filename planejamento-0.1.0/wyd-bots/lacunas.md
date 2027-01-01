# `wyd-bots` — lacunas e decisões pendentes (registro único)

> **Estado: registro vivo (2026-12-18).** Único lugar onde uma lacuna do `wyd-bots` tem dono,
> impacto e estado. `LBOT-04` fechou em 2026-11-23 por **regra vigente** (`Q-BOT-4` = A derivada),
> sem escolha do usuário, e `LBOT-01`/`LBOT-02` fecharam na mesma data pelas respostas do dono
> (`Q-BOT-1` = A: CI efêmero; `Q-BOT-2` = A: seed declarativo em `crates/wyd-db/seeds/dev.sql`, planejado).
> `Q-BOT-3` = A fixou a **política** do limiar em 2026-11-23; `LBOT-03` fechou no **escopo de processo**
> em 2026-12-04, com execução datada de 64 conexões (P50 46 ms, P95 63 ms, P99 65 ms, 0 erros) e um
> job de CI que repete o perfil com piso P95 <= 500 ms. Em 2026-12-17 a escada de processo
> 1/10/25/50/100/200 conexões × 60 s × 2 execuções foi medida em loopback no Compose (P50/P99 do
> `/health`, 0 erros; ver `../wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.6.2). O fio de jogo e
> as recusas por motivo do CPSock continuam bloqueados por `LPRT-03`/EPROD e não são prometidos. A pauta em
> `../checklist-aceite-donos.md` §2 e os documentos donos registram as respostas. Em 2026-12-16 a `B5`
> cobriu login e movimento no contrato CPSock disponível e a `B6` fechou a guarda de importação/teto de
> 300 linhas por nome (`tests/qualidade/guardas.rs`) e a documentação; o plano `B0`–`B6` está concluído.
> As famílias de jogo ainda sem contrato de fio ficam em `LBOT-05` (bloqueada) e `LBOT-03` segue fechada
> no escopo de processo, com a medição de jogo pendente. **Fila em 2026-12-17 (`V`):** não há item
> desbloqueado; `LBOT-05` depende de contrato CPSock no `wyd-server` para combate, skill, item, trade,
> quest, morte e canal; `LBOT-03` (escada de jogo) depende de `LPRT-03`/EPROD; a mudança do piso de 80%
> no CI permanece fora desta fila por restrição explícita. Em 2026-12-18 a revisão de endurecimento
> fechou prazos e teto de corpo no cliente HTTP (`adaptador/cliente/http`) e deu prazo total único ao
> cliente CPSock (`adaptador/cliente/cpsock` + `cpsock/prazo.rs`); o gateway e os demais clientes HTTP
> do `wyd-portal` foram endurecidos na mesma data, e o cliente TCP de controle de
> `wyd-client/tools` (`responder`) também foi endurecido (`src/controle.rs`) em 2026-12-18, sem
> próximo candidato registrado da revisão completa; não é uma lacuna `LBOT-*`.
> **Atualização de 2027-01-01 (`V`):** o operador aceitou o plano de população de bots e IA local
> (`docs/planos/populacao-de-bots-e-ia.md` §2): população híbrida (`admin1` no cliente real e
> `admin2`..`admin30` em bots CPSock, 29 contas), override de dev/teste para o limite de rede,
> implementação dos contratos de fio no `wyd-server`, FSM + LLM opcional `qwen3:0.6b` via Ollama em
> compose dev/teste, 6 famílias funcionais aceitas e execução somente após issue/fase. As lacunas
> novas são `LBOT-06` (limite de rede configurável), `LBOT-07` (contratos de fio de
> party/trade/guilda/loja pessoal/crafting/guerras), `LBOT-08` (cliente CPSock de sessão completa) e
> `LBOT-09` (IA local opcional), todas bloqueadas por execução; o total passa a 9 (6 bloqueadas, 3
> fechadas).

## 0. Como ler

Estados: **fechada** (com evidência citada) e **bloqueada** (falta decisão, execução ou evidência; a
linha nomeia o desbloqueio — dono e documento). `arquitetura` propõe; o dono do
sistema aprova.

## 1. Situação em uma linha

| Grupo | Lacunas | Bloqueadas | Fechadas |
|---|---:|---:|---:|
| Ambiente | 1 | 0 | 1 |
| Dado | 1 | 0 | 1 |
| Medição | 1 | 1 | 0 |
| Relatório | 1 | 0 | 1 |
| Jogo | 2 | 2 | 0 |
| Rede | 1 | 1 | 0 |
| Sessão | 1 | 1 | 0 |
| IA | 1 | 1 | 0 |
| **Total** | **9** | **6** | **3** |

## 2. Lacunas

| ID | Pergunta | Por que importa | Dono | Estado |
|---|---|---|---|---|
| `LBOT-01` | Em que ambiente o bot roda: efêmero do CI, homologação ou máquina local? | bot em produção simula jogador real e distorce métrica; bot em CI efêmero precisa de servidor completo, que ainda não existe | `wyd-ops` + arquitetura | fechada (2026-11-23: decisão do dono, `Q-BOT-1` opção **A** — o ambiente alvo é o **job de CI em runner hospedado**, com Postgres e servidor descartáveis por execução e sem estado entre cenários; o contrato B2 passa a `CI efêmero` e o replay pode ser verificação de PR; homologação fica só como paliativo declarado, com data e dono, até a fatia do `wyd-server` caber no job; não implementa o job, o servidor, a fixture nem o bot; registro em `docs/proposta-decisoes-bots.md` §4 e §6) |
| `LBOT-02` | Como nasce a conta e o personagem sintético de cada cenário? | conta real ou banco compartilhado produz teste não reprodutível e risco de dado pessoal | `wyd-db` + QA | fechada (2026-11-23: decisão do dono, `Q-BOT-2` opção **A** — **seed declarativo** em `crates/wyd-db/seeds/dev.sql`, aplicado depois das migrations no banco recriado por execução; o seed grava 5 linhas em 5 tabelas (`portal.person`, `game.account`, `content.content_version`, `game.character`, `game.server_channel`), com hash Argon2id de `dev-only`; não é migration, a série de 34 arquivos e o `SCHEMA_VERSION` não mudam, os seis seeds de conteúdo continuam bloqueados e o arquivo é dev-only (`M19`); registro em `docs/proposta-decisoes-bots.md` §4 e §6) |
| `LBOT-03` | Qual é o limiar de carga (conexões, duração, latência aceitável) e o que reprova? | limiar sem medição vira promessa; `AGENTS.md` §8 exige verificação medido | QA + `wyd-ops` | fechada no escopo de processo (2026-12-04: 64 conexões, 0 erros, P50 46 ms, P95 63 ms, P99 65 ms, máximo 65 ms em execução local datada; o job `bots-carga` repete o perfil no CI com piso P95 <= 500 ms e artefato; a escada de processo 1/10/25/50/100/200 × 60 s × 2 de 2026-12-17 está em `../wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.6.2. A escada de jogo e as recusas por motivo do CPSock continuam dependentes de `LPRT-03`/EPROD; registro em §4.6.1/§4.6.2) |
| `LBOT-04` | O que uma execução falha entrega: log, captura, trace ou nada? | sem artefato a falha não é reproduzível e o custo do teste não se paga | QA | fechada (2026-11-23: **derivada das regras vigentes, sem escolha do usuário** — a verificação do sistema já exige “log + captura” por execução falha e proíbe segredo de jogador (`wyd-bots-0.1.0.md` §6, itens 4–5), e `AGENTS.md` §5, item 7 e `P-22` restringem o artefato a metadados/frame anonimizado; registro em `docs/proposta-decisoes-bots.md` §4 e §6) |
| `LBOT-05` | Quais famílias de jogo já têm contrato CPSock para virar cenário de bot? | o bot não pode inventar contrato nem regra de jogo; sem resposta autoritativa do servidor, o cenário vira teste falso | `wyd-server` + QA | bloqueada (2026-12-16: a `B5` cobre login e movimento com feliz, recusa e isolamento em `tests/jogo.rs`; combate, skill, item, trade, quest, morte e canal seguem `H` porque o CPSock do `wyd-server` ainda não oferece contrato de fio para essas famílias; desbloqueio: implementar e provar o contrato CPSock de cada família no `wyd-server`, com fixture/golden, e então criar o cenário correspondente no `wyd-bots`; em 2027-01-01 o plano aceitou as 6 famílias e as fases `B7`–`B12` de `docs/planos/populacao-de-bots-e-ia.md` §8) |
| `LBOT-06` | Como logar até 29 bots no mesmo canal com o limite medido de 10 conexões por IP e 10 por shard? | o perfil fixo `PerfilDeRede::medido()` recusa a 11ª conexão; a população aceita não cabe sem override de dev/teste | `wyd-server` + `wyd-net` + QA | bloqueada (2027-01-01: decisão do operador = criar configuração de dev/teste por ambiente para `max_conexoes_por_ip`/`max_conexoes_por_shard`, mantendo o padrão 10; desbloqueio: implementar o override, preservar o padrão em teste e provar 29 conexões no perfil de teste; fase `S-BOT-0`) |
| `LBOT-07` | Quais famílias de convivência não têm contrato de fio no CPSock e como resolvê-las? | party, trade entre jogadores, operações de guilda, loja pessoal, crafting/forja e guerras não têm handler/pacote completo; cenário agora seria teste falso | `wyd-server` + `wyd-protocol` + QA | bloqueada (2027-01-01: decisão do operador = incluir a implementação dos contratos de fio no `wyd-server` neste trabalho; desbloqueio: fase `S-BOT-1` com payload, handler, persistência e prova feliz/recusa/concorrência por família antes do cenário no `wyd-bots`) |
| `LBOT-08` | O cliente CPSock do `wyd-bots` consegue manter uma sessão de jogador real (PIN, eventos, ações)? | hoje `cpsock.rs` só faz login sem PIN e um passo `Action`; as contas `admin*` têm PIN e o jogo exige loop de eventos e ações | `wyd-bots` | bloqueada (2027-01-01: decisão do operador = aceitar as 6 famílias e a população híbrida; desbloqueio: fases `B7` (sessão/PIN/fila de eventos) e `B8`–`B9` (ações de jogo) com testes em loopback; progresso: `B7.1` implementada em 2027-01-01 (`V`) em `porta/sessao_cpsock.rs`, sem alterar `login`/`mover`; `B7.2`–`B7.6` seguem) |
| `LBOT-09` | Qual motor de decisão e IA local cabe na infraestrutura? | LLM por frame tem custo/latência incompatíveis; é preciso FSM determinística e LLM opcional barato | `wyd-bots` + `wyd-ops` | bloqueada (2027-01-01: decisão do operador = FSM determinística como motor principal + LLM opcional `qwen3:0.6b` via Ollama em compose dev/teste, fora do CI/produção, com fallback FSM; desbloqueio: fase `B11` com compose opcional, adaptador de decisão e teste com dublê/servidor real) |

## 2.1 Decisões de 2027-01-01 — população de bots e IA

Registro das respostas do operador ao questionário de viabilidade. A análise completa, as 6 famílias
aceitas, as resoluções, as ferramentas e as fases `B7`–`B12`/`S-BOT-0`/`S-BOT-1` moram em
[`docs/planos/populacao-de-bots-e-ia.md`](docs/planos/populacao-de-bots-e-ia.md). Esta página guarda
somente o estado das lacunas.

| Decisão | Resposta |
|---|---|
| População | híbrida: `admin1` no cliente real + `admin2`..`admin30` em bots CPSock; 29 contas com personagem; `admin6` para criação |
| Limite de rede | override de dev/teste por ambiente para 10/IP e 10/shard, mantendo o padrão 10 (`LBOT-06`) |
| Escopo funcional | aceitar as 6 famílias: sessão/presença, combate/progressão, NPC/economia/quest/baú, social/convivência, orquestração/observabilidade, decisão FSM+IA |
| Famílias sem contrato de fio | implementar os contratos no `wyd-server` neste trabalho (`LBOT-07`) |
| IA local | FSM determinística + LLM opcional `qwen3:0.6b` via Ollama em compose dev/teste, fallback FSM (`LBOT-09`) |
| Terceiros | somente Ollama e Prometheus/Grafana existentes |
| Leveling | criar personagens nível 1 nas vagas 2/3 e apagar depois; nível 400 para combate/quest/economia |
| Balanceamento | medir e reportar; ajuste de fórmula vira proposta para `wyd-core`/`wyd-sim` |
| Interação com `admin1` | chat, movimento, combate PvE, loja NPC, quest e baú; party/trade/guilda após contrato de fio |
| Registro e execução | página nova + este registro + `wyd-bots-0.1.0.md` + `GAP_INVENTORY.md`; implementação depois em issue/fase; commit local sem push |

Em 2027-01-01 o operador aceitou também as cinco ideias novas propostas para a população: modo
observador do `admin1`, relatório JSON sem segredos com métricas de sessão, reconexão com espera
crescente e fim claro, limites de segurança por bot e prova curta de 29 sessões + reconexão. O
detalhe, valor, risco e motivo ficam no plano dono
([`populacao-de-bots-e-ia.md`](docs/planos/populacao-de-bots-e-ia.md) §5.6); esta página só
registra a decisão.

## 3. O que não é lacuna deste sistema

- Codec em modo cliente: **decidido** (`wyd-protocol` §1.4).
- Provisionamento de ambiente: dono é `wyd-ops`.
---

## 4. Bloco de decisão da lacuna bloqueada

A linha `LBOT-03` em §2 não muda de estado até o artefato de fechamento existir; o que segue é a
proposta da arquitetura, **aceita pelo dono em 2026-11-25 na opção A** (`AGENTS.md` §5, item 8).

**LBOT-03 — limiar de carga.**
- **Dono da decisão:** QA + `wyd-ops`, com aprovação do dono do sistema; o método está em
  `planejamento-0.1.0/wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.
- **Pergunta fechada:** qual conjunto de números a execução de carga congela — conexões simultâneas,
  duração, P50/P99 de ida e volta, taxa de sucesso e recusas por motivo — e qual valor reprova o job?
- **Opções:** (A) **limiar absoluto por canal** — conexões e duração fixas, P99 máximo e taxa de
  sucesso mínima, com o job reprovando qualquer degrau abaixo do congelado; custo: o número precisa ser
  re-medido quando o hardware do runner mudar; (B) **limiar relativo ao baseline da própria execução** —
  reprova quando P99 passa de um múltiplo do baseline medido na mesma corrida; custo: não detecta
  regressão global e não serve de promessa ao jogador.
- **Recomendação:** A, porque promessa de capacidade precisa de número absoluto e datado; o relativo
  serve de alerta, não de critério.
- **Aceite do dono (2026-11-25):** opção **A** aprovada — limiar absoluto por canal, com o job reprovando qualquer degrau abaixo do congelado; a execução está autorizada e depende do ambiente de `OPS-03.1`.
- **Artefato que falta (o que fecha):** execução datada preenchendo `medicoes-lnet-01-lbot-03.md` §4.6 com os valores
  congelados e um job de CI que reprova abaixo deles; a linha `LBOT-03` passa a citar a execução.

## 4. Decisões de aceite do plano (2026-12-14)

Respostas às perguntas de aceite. Nenhuma marca aceite: o plano continua `aceito com ressalva`. O
plano registra as mesmas respostas no bloco **Início do planejamento (2026-12-14)**.

| Pergunta | Resposta | Efeito |
|---|---|---|
| `Q1` leitura | **A** — por sistema | o aceite espera a leitura deste plano |
| `Q2` camadas | **A** — confirmar | camadas e dependência `bots → sim` valem |
| `Q3` fases | **A** — confirmar | `B0`–`B6` e o critério de saída valem |
| `Q4` matriz | **B** — matriz reduzida | a prova cita a revisão §2 por sistema |
| `Q6` D2 | **A** — piso do CI desce para 80% | as fases `B4`–`B6` foram aplicadas em 2026-12-16 com o CI intacto; a mudança do piso segue pendente na entrada de CI do bots (fora desta fila) |
| `Q9` ramo | **A** — piso pelo `lcov.info` | a meta de 75% de ramo passa a ter passo |
| `Q11` teto | **A** — 300, alvo 150, guarda | nenhum arquivo de `src/` passa de 300 hoje (maior `adaptador/cliente/cpsock.rs`, 281); a guarda entrou na `B6` (`tests/qualidade/guardas.rs`) |
| `Q13` GAP | **A** — seção e item | citação mantém seção, número e data |
| `Q14` registro | **A** — `lacunas.md` + §3.2 | esta tabela é o registro da decisão |
| `Q17` verificação | **A** — aceite documental | a verificação roda na fase `B0` e no primeiro PR |
| `Q18` alvo | **A** — meta de leitura | o alvo de 150 está na §3.1 deste plano, sem reprovar arquivo |
| `Q19` guarda | **A** — teste na fase de guarda | a guarda que reprova por nome de módulo foi aplicada na `B6` (`tests/qualidade/guardas.rs`, prova sintética 300/301; inclui `lib.rs`/`main.rs` e `sqlx`) |

## Revisão de 2026-12-18 — cliente HTTP

O cliente HTTP de QA/carga/convivência (`adaptador/cliente/http.rs`) usava `TcpStream` com o mesmo
`timeout` para conexão e cada leitura, sem prazo total, e lia a resposta com `read_to_string` sem
teto. Um servidor lento, que responde em conta-gotas ou envia corpo grande podia prender a tarefa ou
crescer a memória do processo. A revisão fechou o cliente com:

- `ConfiguracaoHttp` configurável (e padrão em `ConfiguracaoHttp::padrao()`): prazo de conexão de
  500 ms, prazo de recebimento de 500 ms, prazo total de 1 s e teto de corpo de 64 KiB (alinhados ao
  prazo HTTP de 1 s dos cenários e ao teto de cabeçalho de resposta de 16 KiB);
- erro tipificado `ErroHttp` na porta `porta::cliente_jogo` (`PrazoConexao`, `PrazoRecebimento`,
  `PrazoTotal`, `RespostaGrande`, `CabecalhoGrande`, `Conexao`, `Escrita`, `Leitura`, `RespostaVazia`,
  `StatusAusente`, `StatusInvalido`), com `Display` estável para o relatório;
- leitura em streaming do cabeçalho e do corpo: o corpo é contado bloco a bloco contra
  `limite_corpo`, sem acumular a resposta inteira em memória; `Content-Length` acima do teto é
  recusado antes de ler o corpo, cabeçalho sem linha em branco final ou corpo menor que
  `Content-Length` viram `Leitura`, e o prazo total limita conexão, escrita, cabeçalho e corpo;
- testes novos em `tests/sistema.rs` (7) e `http/testes.rs` (2 adicionais, 4 no total) cobrem corpo
  exatamente no limite, corpo um byte acima, resposta atrasada (`PrazoRecebimento`), envio lento
  (`PrazoTotal`), prazo zero tipificado, cabeçalho incompleto/corpo menor que `Content-Length`
  (`Leitura`), mensagem estável e o mapeamento do prazo no relatório de QA.

## Revisão de 2026-12-18 — cliente CPSock

O cliente CPSock (`adaptador/cliente/cpsock.rs`) usava o mesmo `timeout` para conexão e para cada
leitura/escrita, sem prazo total, e `mover` encadeia login, seleção, `CreateMob` e `Action` na
mesma conexão. Um servidor que responde em conta-gotas ou atrasa cada fase podia prender o bot
muito além do prazo pedido. A revisão fechou o cliente com:

- prazo total único em `adaptador/cliente/cpsock/prazo.rs::Prazo`, iniciado antes da conexão e
  compartilhado por conexão, escrita e leitura; cada bloco recebe só o tempo restante;
- escrita e leitura em laço (`escrever`/`ler_exato`), com timeout atualizado por bloco, tratamento
  de `EINTR`, `Size` validado antes da alocação e erro `prazo total esgotado` quando o limite vence;
- 2 testes novos em `tests/cpsock.rs` (12 no total) cobrem resposta em conta-gotas e atraso entre
  fases do `mover`; o restante segue cobrindo aceite/recusa e erros de protocolo contra o adaptador
  real do `wyd-server` em loopback.

O gateway e os demais clientes HTTP do `wyd-portal` foram endurecidos em 2026-12-18
(`planejamento-0.1.0/wyd-portal/lacunas.md`). Em 2026-12-18 o cliente TCP de controle de
`wyd-client/tools` (`responder`) também foi endurecido, com prazos de conexão, escrita, leitura e
total, teto de resposta e `ErroControle` tipificado; não há próximo candidato registrado da revisão
completa (`GAP_INVENTORY.md`).
