# Tarefa de medição — `LNET-01` e `LBOT-03`

> Pergunta: "qual é a tarefa concreta, com dono, método e critério de aceite, que fecha as medições pendentes de `LNET-01` e `LBOT-03`?"
> Público: QA, `wyd-ops`, `wyd-net`, `wyd-bots`, arquitetura e agentes
> Dono: QA (execução) + `wyd-ops` (Compose e telemetria) + arquitetura (revisão e congelamento)
> Base: `wyd-net/lacunas.md` §2; `wyd-bots/lacunas.md` §2; `wyd-net/docs/proposta-decisoes-net.md` §4; `wyd-bots/docs/proposta-decisoes-bots.md` §4; `wyd-0.1.0.md` §7.5 e §7.6; `AGENTS.md` §5, §8 e §9
> Revisado em: 2026-12-14

**Estado:** proposto (2026-11-25; alinhado à decisão de 2026-12-14 para `LNET-01`). Planejamento de
medição; nenhum código, workflow, execução, número ou fechamento de lacuna foi produzido por esta
página. Não há valor provisório da `N3`: a decisão de 2026-12-14 é esperar a medição, e esta página
não fixa número.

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
2. Janela de carga informada pelo dono; ela é a **entrada pendente** da decisão de 2026-12-14.
3. Seed declarativo de `Q-BOT-2` em `crates/wyd-db/seeds/dev.sql` (planejado) aplicado no banco recriado.
4. Contadores de `LNET-04` expostos em `/metrics`, sem payload ou PII.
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

**Limite:** a escada de 1–200 conexões por 60 s, o P99 de jogo e as recusas por motivo continuam
sem medição porque dependem do CPSock/`EPROD`. `LNET-01` continua aberta; `LBOT-03` fecha apenas no
escopo de processo (conexões, duração curta, latência e taxa de sucesso), com o job de CI como verificação.

## 5. Critérios de aceite

A tarefa só é aceita quando todos os itens forem verdadeiros:

1. **Ambiente declarado:** commit, imagem, máquina, CPU/memória, Postgres, perfil do Compose, origens e duração estão no relatório.
2. **Duas execuções:** a escada rodou duas vezes; a variância e a execução escolhida estão registradas.
3. **Métricas completas:** P50, P99, sucesso, recusas por motivo, timeouts, CPU, memória e file descriptors existem por degrau.
4. **Saturação classificada:** último ponto saudável e primeiro ponto de saturação estão explícitos, com a regra de §4.4.
5. **`LNET-01` mensurado:** balde por conexão, porte por IP, teto total por shard, timeout de handshake e timeout ocioso têm valor medido e unidade.
6. **`LBOT-03` mensurado:** limiar de carga tem degrau, P50/P99, sucesso e recusas; nenhum número foi inventado.
7. **Artefato seguro:** relatório e captura não contêm payload, credencial, nome de personagem, e-mail ou dado de jogador (`AGENTS.md` §5, item 7).
8. **Rastreável:** o relatório aponta para o log da execução, o commit e a data; o log é retido pelo período definido em `wyd-ops`.
9. **Revisão:** arquitetura revisou o método e o resultado; o dono aprovou o congelamento.
10. **Fechamento:** `LNET-01` e `LBOT-03` são atualizadas em `lacunas.md` com data, valores, ambiente e link do relatório; a verificação do sistema passa.

## 6. Entregáveis

| Entregável | Onde | Dono |
|---|---|---|
| cenário de carga | `crates/wyd-bots` (implementação futura) | QA |
| stack de medição | `docker-compose.yml` com server e Postgres | `wyd-ops` |
| contadores de limite/timeout | `crates/wyd-net` (implementação futura) | `wyd-net` |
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
| `wyd-net/lacunas.md` §2 | `LNET-01` aberta como medição |
| `wyd-net/lacunas.md` §6 | decisão de 2026-12-14: medir com `wyd-bots` em loopback contra o server no Compose |
| `wyd-bots/lacunas.md` §2 | `LBOT-03` aberta como medição |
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

- **Valor de `LNET-01`:** não há valor provisório; a `N3` espera a medição em loopback. Nenhum número
  é definido nesta página.
- **Janela de carga:** é o pré-requisito 2 da §3. Sem ela, a execução fica bloqueada e nenhum número
  é registrado.
