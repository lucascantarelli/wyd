# wyd-core 0.1.0 — abertura do planejamento

> Pergunta: "o que o `wyd-core` faz, o que ele consome dos outros sistemas e o que falta para começar o código?"
> Público: Produto, arquitetura e equipe do `wyd-core`
> Dono: equipe do `wyd-core`
> Base: `wyd-protocol-0.1.0.md` §1.4/§1.2; `LPRT-18`; `wyd-ops/proposta-versoes-e-cobertura-funcional.md` §7.2; `AGENTS.md` §6
> Revisado em: 2026-12-17
>
> Estado do conjunto: [`checklist-aceite-donos.md`](../checklist-aceite-donos.md) · decisões do dono:
> [`checklist-aceite-donos.md`](../checklist-aceite-donos.md) · inventário de
> issues: [`github-mapping.md`](../wyd-ops/docs/github-mapping.md) · lacunas: [`lacunas.md`](lacunas.md)
> (`V`, 2026-11-29).

**Estado:** em implementação (2026-12-17). Abertura em 2026-11-22; F1–F4 entregaram tick/ECS, cena,
combate, classes, IA, skills e quests. O plano de camadas foi aceito em 2026-12-15 e as fases `C0`,
`C1` e `C2` foram aplicadas no mesmo dia; `C3`, `C4` e `C6` foram aplicadas em 2026-12-16. A `C0`
criou portas/adaptadores em memória e a matriz regra → módulo → teste → fonte; a `C2` separou
`modelo/` e `dominio/` por assunto; a `C3` levou a orquestração para `aplicacao/tick.rs` e os seis
sistemas para `sistema/*.rs`, com `tick/mod.rs` como fachada; a `C4` injetou eventos, persistência e
relógio por `Simulacao::com_portas` (preservando `Simulacao::nova`), com eventos/relógio no tick e
persistência no checkpoint explícito do release (`LCORE-02`), sem gravação por tick; a `C6` entregou
`tests/qualidade/guardas.rs` (6 testes) com importação entre camadas/domínio, termos proibidos
(drivers, I/O e SQL), dependência de produção restrita a `wyd-sim` no `Cargo.toml` e teto de 300 por
nome; em 2026-12-17 a `Q-CORE-5` (opção A) adicionou `OpenSessionWithHandoff`/`HandoffAlreadyConsumed`
ao contrato C4 e casos de uso de handoff atômico. Números atuais em [`métricas`](docs/planos/metricas.md):
57 `.rs` em `src/` (2715 linhas, maior 242), 8 arquivos de teste (2096 linhas) e 68 testes verdes
(20 lib + 48 unidade). O plano de
camadas está concluído; `C5` está bloqueada por `LPRT-03`/captura e catálogo/curadoria do `wyd-db`, e
não há próximo item desbloqueado no `wyd-core`. Os **8 `RF-CORE` + 6 `RNF-CORE`** estão em
`docs/specs/requisitos.md` e o roadmap tem DoD por fatia desde 2026-11-25. O catálogo funcional
completo ainda não existe (`wyd-0.1.0.md` §1.5), mas o escopo de `LCORE-01` foi decidido em
2026-11-23: `0.1.0` é o catálogo completo, e o primeiro domínio é a entrada na cena.

## 1. O que ele faz

É a simulação do mundo em memória: o tick, as entidades e componentes, a cena, o combate e a IA.
Recebe a mensagem já decodificada do `wyd-net`, aplica a regra do jogo — chamando as fórmulas do
`wyd-sim` quando a regra é cálculo — e pede ao `wyd-db` o que precisa ser lido ou persistido. É o
dono do **comportamento**: classes, skills, combate, guerra, guilda e estados especiais, conforme a
divisão de catálogo decidida em 2026-11-20.

## 2. O que ele **não** faz

| Fora | Dono |
|---|---|
| byte, cabeçalho, opcode e encoding do fio | `wyd-protocol` |
| socket, timeout, rate-limit, ordem de entrega | `wyd-net` |
| fórmula, curva, chance, dano e drop como cálculo | `wyd-sim` |
| DDL, migrations, SQL e transação | `wyd-db` |
| processo por canal, bind e ciclo de vida do servidor | `wyd-server` |
| escrita administrativa e custódia de item | `wyd-admin` |
| patch e arquivo do cliente | `wyd-client` / `wyd-launcher` |

## 3. Contratos

| # | Contrato | Direção | Forma | Garantia | Dono | Estado |
|---|---|---|---|---|---|---|
| C1 | payload tipado por família | core ← `wyd-protocol` | tipo já validado em faixa | offset cru não entra | `wyd-core` | **decidido** (`LPRT-18`) |
| C2 | entrega de mensagem e ordem | core ← `wyd-net` | mensagem tipada, em ordem por conexão | nenhuma mensagem fora de ordem | `wyd-net` | **decidido** (`LPRT-12`) |
| C3 | fórmula de dano, EXP, drop, cooldown | core ← `wyd-sim` | função pura, determinística | mesma entrada, mesma saída | `wyd-sim` | **decidido** (`LCORE-03`); fórmulas em `LSIM-01`, com a aritmética de `LSIM-04` |
| C4 | leitura e persistência de estado | core → `wyd-db` | porta `CoreRepository` com `load_session`, `load_character` e `commit(UnitOfWork)`; sem SQL no core | `wyd-db` executa a transação; nenhuma query fora do adapter | `wyd-core` (forma), `wyd-db` (adapter) | **decidido** (`LCORE-04`) |
| C5 | comando de processo (kick, broadcast) | core ← `wyd-server` | chamada interna do processo | ack do `wyd-admin` antes de efeito | `wyd-server` | **decidido** no elo (`LAC-ADM-03`) |
| C6 | o que é estado em memória e o que é durável | core decide | durável crítico, durável eventual e memória | escrita crítica antes do ack; posição no release; sem checkpoint periódico na primeira fatia | `wyd-core` | **decidido** (`LCORE-02`) |

### 3.1 Fronteira `core` × `sim` (`LCORE-03`, 2026-11-23)

**Regra.** Uma responsabilidade é do `wyd-sim` quando pode ser escrita como função **total, pura e
determinística** `f(entrada tipada e imutável) -> saída tipada`, sem ler ou mutar estado de mundo,
sessão ou banco, sem relógio, sem RNG e sem I/O; o mesmo vetor de entrada produz sempre o mesmo vetor
de saída. É do `wyd-core` quando precisa ler ou alterar estado, escolher alvo/ordem/momento, validar
pré-condição, consumir sorteio, aplicar efeito no mundo, emitir evento ou persistir.

**Consequências verificáveis.**

1. `sim` não recebe `&mut World`, sessão, repositório, `Clock`, `Rng` nem faz I/O; sua API é entrada
   tipada -> saída tipada.
2. `core` chama `sim` para o número/curva/limiar e **não recalcula** a fórmula; a duplicação de uma
   expressão de dano, EXP, drop ou chance no core é defeito de revisão.
3. Sorteio pertence ao core: o `sim` devolve probabilidade/limiar ou recebe o resultado do sorteio
   como entrada; o estado do RNG não entra no `sim`.
4. A prova é dupla: vetor de entrada/saída no `sim` (`LSIM-03`) e teste de estado/decisão no core com
   repositório ou mundo falso; mudar só o estado muda a decisão do core, não a saída do `sim` para o
   mesmo vetor.
5. No passo 6, o core valida a sessão/personagem, resolve mapa e colisão, aplica a posição resultante
   e emite o resultado; o `sim` calcula apenas o deslocamento puro a partir da entrada tipada. A
   fórmula concreta está decidida em `LSIM-01` (`Q-SIM-1` = A) e a aritmética em `LSIM-04`,
   ambas em 2026-11-23.

### 3.2 Fronteira de persistência (`LCORE-02`/`LCORE-04`, 2026-11-23)

**Estado no código (2026-12-16).** A porta de entidades `PortaDePersistencia` (`salvar`,
`C0`) continua injetada em `Simulacao` e chamada por `Simulacao::checkpoint` no release da sessão
(`C4`/`LCORE-02`), sem gravação por tick, com `RepositorioEmMemoria::carregar` como leitura do
adaptador de teste e todas as falhas do checkpoint devolvidas em ordem. O contrato C4 desta seção foi
implementado no `wyd-core`: `CoreRepository` (`load_session`, `load_character`, `commit`),
`UnitOfWork` (`OpenSession`, `OpenSessionWithHandoff`, `SelectCharacter`, `ReleaseSession`,
`SaveCharacterPosition`), `SessionSnapshot`, `CharacterSnapshot`, `CommitReceipt`,
`StoreError`/`InvariantViolation` (inclui `HandoffAlreadyConsumed`) e os casos de uso de sessão em
`aplicacao/sessao.rs` (incluindo `abrir_sessao_com_troca` e `salvar_posicao_personagem`); testes com
repositório falso em `tests/unidade/sessao.rs` (15 testes) provam ausência `None`, ordem/atomicidade
da UoW, recusa de pré-condição sem `commit`, gravação e recusa de posição, idempotência da liberação,
`CommitUncertain` com nova leitura e handoff consumido/desfeito na mesma UoW. O adaptador PostgreSQL
que implementa `CoreRepository` foi entregue no `wyd-db` em 2026-12-16 em
`adaptador/postgres/core_repository/` (13 cenários no `core_repository.rs` em 2026-12-17, incluindo
handoff atômico e replay); esta decisão não cria coluna nem DDL.

**Regra C6 — classificação do estado.** Todo estado do core pertence a uma das três classes abaixo.
A classe decide quando o estado é gravado e qual perda é aceitável; ela não decide schema, coluna ou
frequência de job.

| Classe | O que entra | Quando é gravado | Perda aceitável |
|---|---|---|---|
| **Durável crítico** | identidade/auth, sessão, personagem, inventário, economia, progressão, quests e auditoria | antes do ack que depende do estado; a operação só responde depois do commit | nenhuma perda observável; falha impede o ack |
| **Durável eventual** | posição e cena do personagem | aplicação em memória no passo; checkpoint no release da sessão | desde o último release; não há checkpoint periódico na primeira fatia |
| **Memória** | buffers, caches, entidades, estado efêmero e derivados de durável + `content_version` | não é gravado; é reconstruído ou descartado | total, desde que o durável e o `content_version` permitam reconstruir |

**Regra de dado novo.** Se a perda for observável ou o dado não puder ser reconstruído a partir do
durável + `content_version`, ele é **durável**; se for reconstruível, é **memória**. Na dúvida, a
classificação falha fechada como **durável crítico**. Todo estado novo entra nesta tabela antes de
aparecer em código; a classificação não é inferida pela tabela do banco.

**Posição hoje.** `game.character` tem `pos_x`/`pos_y` desde `0035`, separadas de `recall_x`/`recall_y`
(`wyd-db/migrations/0006_game_character.md` §6.1 e `0035_game_character_save.md`); a posição é
**durável eventual**. A UoW tem `SaveCharacterPosition` (gravada em `salvar_posicao_personagem` e mapeada
pelo adaptador C4) e o checkpoint de release existe (`CheckpointPostgres` no `wyd-server`); o CPSock passo 0
ainda não seleciona personagem nem tem entidades no mundo, então o checkpoint real é no-op nesse fluxo.

**Contrato C4 — porta `CoreRepository`.** O core define a forma da porta; o `wyd-db` implementa o
adapter. A composição do `wyd-server` injeta o adapter no core. O core não importa `wyd-db`, `sqlx`,
conexão, transação, linha ou nome de tabela.

| Operação | Entrada | Saída | Garantia |
|---|---|---|---|
| `load_session` | identificador da sessão | `Option<SessionSnapshot>` ou erro tipado | leitura de uma sessão; ausência é `None`, nunca erro |
| `load_character` | identificador do personagem e da conta | `Option<CharacterSnapshot>` ou erro tipado | leitura escopada à conta; personagem de outra conta ou excluído é `None` |
| `commit` | `UnitOfWork` consumida | `CommitReceipt` ou erro tipado | única operação de escrita; abre, aplica na ordem, faz commit ou rollback |

`SessionSnapshot` contém apenas o que o core precisa para decidir: `session_id`, `account_id`,
`character_id`, `group_id`, `channel`, `client_version`, `opened_at`, `released_at` e
`released_reason`. `CharacterSnapshot` contém `character_id`, `account_id`, `deleted_at`,
`content_version` e os campos de estado que a regra do primeiro domínio exigir; não é uma entidade
lazy nem um registro de tabela. `CommitReceipt` devolve `session_id`, `character_id`, `released_at` e
o estado final observado, construído a partir de `SessionSnapshot` (`From<SessionSnapshot>`).

**`UnitOfWork` e operações transacionais.** A unidade de trabalho é do core: ele escolhe as operações,
a ordem e o conteúdo. O `wyd-db` é dono da transação, do commit/rollback, do isolamento, da execução
na ordem recebida e do mapeamento de constraint para erro. O core não recebe `begin`, `rollback`,
`Transaction`, `Connection`, `Row` ou `Pool`.

| Operação da UoW | Efeito esperado | Falha sem escrita |
|---|---|---|
| `OpenSession` | cria a sessão viva com `account_id`, canal, `client_version` e `character_id` nulo; devolve o `session_id` gerado pelo banco | conta já tem sessão viva, canal inexistente, versão inválida ou FK inválida |
| `OpenSessionWithHandoff` | consome o digest do token em `game.channel_handoff` (limpeza + `INSERT ... ON CONFLICT DO NOTHING`) e abre a sessão viva na mesma transação; devolve o `session_id` gerado | digest já consumido (`HandoffAlreadyConsumed`), conta já viva, canal inexistente/desabilitado/manutenção/lotado, versão ou FK inválida; qualquer falha desfaz consumo e sessão |
| `SelectCharacter` | grava `character_id` somente se a sessão está viva, ainda sem personagem, pertence à conta e o personagem não está excluído | sessão ausente, já liberada, já com personagem, personagem de outra conta ou excluído |
| `ReleaseSession` | grava `released_at` e `released_reason` uma vez; repetir a mesma liberação é idempotente e não sobrescreve o instante | sessão ausente ou já liberada com motivo diferente |
| `SaveCharacterPosition` | grava a posição `SMALLINT` não negativa do personagem selecionado na sessão viva e devolve o estado final observado | sessão ausente, liberada ou com outro personagem, personagem indisponível/excluído ou posição fora de `SMALLINT` |

A primeira fatia usa **uma operação de escrita por comando**, mas a UoW aceita mais de uma operação
quando a atomicidade entre elas for necessária. Todas as operações de C4 vivem em `game`; nenhuma UoW
do core cruza `portal`, `ops` ou `content` na primeira fatia. Uma falha em qualquer operação desfaz
todas as anteriores: não existe commit parcial.

**Leitura e erro.** `load_session` e `load_character` são leituras independentes; não abrem uma
transação longa nem garantem snapshot comum entre duas chamadas. A ausência é `None`; o core a converte em
`NotFound` para sessão inexistente ou em `CharacterNotAvailable` quando `load_character` não devolve o
personagem (outra conta ou excluído, conforme o contrato da porta). O adapter não devolve linha crua e
não expõe SQLSTATE ao core.

| Erro tipado | Quando | Efeito no core |
|---|---|---|
| `NotFound` | uma operação de atualização aponta para linha que não existe mais | trata como estado obsoleto; não repete a UoW cegamente |
| `VersionConflict` | a pré-condição de estado da operação não vale mais: sessão já selecionada, já liberada ou estado esperado divergente | recarrega o estado e decide de novo; não sobrescreve |
| `InvariantViolation` | constraint ou invariante: sessão viva duplicada (`AlreadyLive`), handoff já consumido (`HandoffAlreadyConsumed`), personagem de outra conta/excluído, canal inexistente, motivo inválido | rejeita a operação; nada é gravado |
| `Unavailable` | conexão, timeout ou conflito de concorrência antes do commit; carrega `retryable` | pode reconstruir a UoW após nova leitura; não há retry automático |
| `CommitUncertain` | o commit pode ter sido aplicado, mas a resposta não chegou | **nova leitura obrigatória** de `load_session`/`load_character`; nunca reenvia a UoW às cegas |

**Proibições verificáveis.**

1. O core não contém `sqlx`, `SELECT`, `INSERT`, `UPDATE`, `DELETE`, `game.` ou nome de tabela; a
   porta de escrita de sessão/personagem é `CoreRepository`, e a porta de entidades
   `PortaDePersistencia` (`C0`) atende ao checkpoint explícito de `LCORE-02`, sem SQL.
2. O `sim` não importa `CoreRepository`, `UnitOfWork`, `StoreError`, snapshot nem qualquer tipo de
   persistência; ele continua função pura de entrada/saída.
3. O core não faz I/O fora da porta: sem arquivo, socket, pool ou conexão; o relógio e o RNG continuam
   no core, mas não viram tipos de banco.
4. O `wyd-db` não decide regra de jogo: ele executa a UoW, aplica a transação e mapeia constraint; a
   ordem e o conteúdo são do core.
5. O adapter é o único ponto de SQL; a prova de revisão é o grep e o teste de contrato com repositório
   falso, não a inspeção visual.

**Prova mínima.**

- teste de contrato com repositório falso: `load_session`/`load_character` ausentes devolvem `None`;
  `commit` recebe as operações na ordem e falha sem chamar o adapter quando a pré-condição do core já
  rejeitou;
- teste de sistema com PostgreSQL: uma UoW com duas operações grava as duas ou nenhuma; constraint
  vira `InvariantViolation`; segunda sessão viva vira `InvariantViolation(AlreadyLive)`;
- teste de ambiguidade: adapter devolve `CommitUncertain`; o core faz nova leitura e não reenvia a UoW;
- `grep -R "sqlx\|SELECT\|INSERT\|UPDATE\|DELETE\|game\." crates/wyd-core` não encontra nada;
- `grep -R "CoreRepository\|UnitOfWork\|StoreError" crates/wyd-sim` não encontra nada.

**O que esta seção não decide.** Schema, coluna de posição, DDL, isolation level, timeout, pool,
política de retry do adapter e tabelas de outros domínios. A classificação de estado é C6; a porta é
C4; ambas foram decididas em 2026-11-23.

**Decisão Q-CORE-5 (2026-12-17, opção A).** A lacuna [`LCORE-22`](lacunas.md) fechou com a operação
`OpenSessionWithHandoff` na UoW: o `wyd-db` consome o token em `game.channel_handoff` e abre a sessão
na mesma transação; `HandoffAlreadyConsumed` recusa replay sem sessão extra e qualquer falha desfaz
consumo e sessão. O contrato C4 desta §3.2 já inclui a operação; o `wyd-server` usa
`RepositorioSessao::abrir_sessao_com_troca` e não tem mais compensação. Detalhes e prova estão em
[`docs/proposta-decisoes-core.md`](docs/proposta-decisoes-core.md) §4 (`Q-CORE-5`).

**Organização (D-04 = A): fechada em 2026-11-25.** A auditoria (`wyd-ops/auditoria-de-organizacao.md`) listava para este sistema: árvore de `src/`/`tests/` ausente, `RF-CORE`/`RNF-CORE` não numerados, plano de teste próprio ausente, roadmap parcial. Fechado em 2026-11-25 com `src/.gitkeep` + `tests/.gitkeep`, `docs/arquitetura/componentes.md`, `docs/planos/plano-de-testes.md`, `docs/specs/requisitos.md` (8 `RF-CORE` + 6 `RNF-CORE`) e `docs/roadmap/` (index.md + roadmap.md com DoD por fatia). `LCORE-01`–`LCORE-04` já fechadas; `C0`/`C1`/`C2` aplicadas em 2026-12-15 e `C3`/`C4`/`C6` aplicadas em 2026-12-16 (68 testes verdes em 2026-12-17); o contrato C4 `CoreRepository`/`UnitOfWork` da §3.2 foi implementado em 2026-12-16; `C5` bloqueada por `LPRT-03`/captura e catálogo/curadoria do `wyd-db`; plano de camadas concluído, sem próximo item desbloqueado no `wyd-core`.

## 4. Estado medido (`V`, 2026-11-22; páginas recontadas em 2026-11-29)

| Medida | Valor | Comando |
|---|---:|---|
| Páginas de planejamento | 33 | `find planejamento-0.1.0/wyd-core -name '*.md'` (2026-12-07) |
| Arquivos de código | 57 `.rs` em `src/` + 8 arquivos em `tests/` | `find` (2026-12-17); 74 funções `pub fn`, 2715 linhas em `src/` (maior 242), 2096 linhas em `tests/`, 68 testes verdes (20 lib, 48 unidade; `tick.rs` 12, `portas.rs` 4, `guardas.rs` 6, `sessao.rs` 15) |
| Funcionalidades catalogadas | 0 | `wyd-0.1.0.md` §1.5: catálogo não existe |
| Issues no GitHub | 5 abertas | `gh issue list --label area/wyd-core --state all`, 2026-11-29 (5 abertas, 0 fechadas) |

## 5. O que falta

`lacunas.md` é o dono do estado: `LCORE-01`–`LCORE-04` fecharam em 2026-11-23 e `LCORE-05` fechou em 2026-12-05 (fórmula de dano única); `LCORE-06` fechou em 2026-12-06 com seis decisões de escopo de guilda respondidas pelo dono; `LCORE-07`–`LCORE-20` abriram em 2026-12-05 para as áreas `G-02`–`G-15` do catálogo de gaps (guerra, PK, party, chat, trade, baú, loja, teleporte, colisão, clima, affects, montaria, fadas e eventos), todas **bloqueadas** em decisão do dono. `LCORE-01` fixou escopo
(catálogo completo; primeiro domínio: entrada na cena), `LCORE-03` fixou a fronteira `core` × `sim` e
`LCORE-02`/`LCORE-04` fixaram a fronteira de persistência em §3.2 (classificação C6 e porta C4). A
porta e os adaptadores em memória foram criados na `C0`; `C1`/`C2`/`C3`/`C4`/`C6` e o contrato C4 de
sessão/personagem aplicaram 68 testes verdes, a `C4` ligou eventos/relógio ao tick e deixou a persistência
de entidades em `Simulacao::checkpoint` no release, sem gravação por tick, com dublês e sem relógio real,
a `C6` fechou a guarda de importação, termos (drivers, I/O e SQL), dependência do `Cargo.toml` e teto de
300, e o contrato `CoreRepository`/`UnitOfWork` da §3.2 foi implementado em `porta/core_repository.rs`,
`modelo/sessao.rs` e `aplicacao/sessao.rs` com 15 testes de dublê; a opção A da `Q-CORE-5` acrescentou
`OpenSessionWithHandoff` e o adaptador PostgreSQL do contrato C4 foi entregue no `wyd-db` em
`adaptador/postgres/core_repository/`. O que falta é o catálogo funcional
completo, a `C5` (bloqueada por `LPRT-03`/captura e catálogo/curadoria do `wyd-db`) e a prova de fluxo
com o fio real (`LPRT-03`);
não há próximo item desbloqueado no `wyd-core` (a fila externa sem item de camadas desbloqueado: `U5`/Windows, `N3`/`N4`/`N5` do `wyd-net` e `P3`/`P4`/`P5` do `wyd-protocol` concluídos em 2026-12-17, `B4`/`B5`/`B6` do `wyd-bots` aplicados em 2026-12-16, `B2`–`B4` do `wyd-db` entregues e `B5` sem pendência executável; captura A1 e catálogo/curadoria seguem operador/ambiente e `wyd-db`).

## 6. Verificação para sair do papel

1. Catálogo funcional do primeiro domínio escrito, com prova (`wyd-0.1.0.md` §4.2).
2. `lacunas.md` sem bloqueio para os requisitos da primeira versão.
3. `RF-CORE` numerados, com critério verificável e dono.
4. Árvore de `src/` e `tests/` planejada antes do primeiro arquivo.
5. Plano de teste determinístico: tick com semente fixa, sem `sleep` como sincronização.

## 7. Próximas páginas

`docs/arquitetura/fronteira.md`, `docs/specs/` com os `RF-CORE` do primeiro domínio,
`docs/planos/plano-de-testes.md` (determinismo) e `docs/roadmap/` com DoD.
