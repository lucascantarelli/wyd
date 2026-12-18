# Decisões do `wyd-core` — escopo, estado, fronteira e persistência

> Pergunta: "o que o core entrega na 0.1.0, o que é memória × durável, onde termina a regra e começa
> a fórmula, e como ele persiste sem SQL?"
> Público: produto, arquitetura, `wyd-core`, `wyd-sim` e `wyd-db`
> Dono: equipe do `wyd-core`
> Base: `lacunas.md` (`LCORE-01`–`LCORE-04`); `docs/index.md`; `wyd-core-0.1.0.md` §1–§6;
> `wyd-0.1.0.md` §1.5, §7.1, §7.3 (X5, X6) e §7.6; `AGENTS.md` §5, item 8 e §8
> Revisado em: 2026-12-17

**Estado:** vigente (2026-12-17). **Cinco perguntas respondidas**: as quatro de 2026-11-23 e a
`Q-CORE-5` em 2026-12-17 (opção A aceita e implementada pelo dono; `LCORE-22` fechada). A fronteira
`core` × `sim` e a fronteira de persistência têm regra verificável e prova definida; o contrato C4
adotado define `Operacao::OpenSessionWithHandoff` e concentra consumo do handoff e abertura da sessão
na mesma transação. A implementação foi entregue em 2026-12-17 (`wyd-core`, `wyd-db`, `wyd-server`,
testes e docs; 68 testes core, 73 sistema db, 276/290 server, sem compensação). O catálogo funcional
completo ainda não existe; os números atuais do crate estão em
[`docs/planos/metricas.md`](planos/metricas.md), medidos em 2026-12-17; nenhum número desta página é
medição.

## 1. Fronteira

**Fecha:** escopo funcional sem catálogo, estado em memória × durável, fronteira `core` × `sim` e
contrato de persistência — `LCORE-01`, `LCORE-02`, `LCORE-03` e `LCORE-04`. As quatro fecharam em 2026-11-23; a classificação de
estado e a porta C4 estão em `wyd-core-0.1.0.md` §3.2. **Não fecha:** a implementação da fórmula e da aritmética decididas (`LSIM-01` e `LSIM-04`, 2026-11-23),
que são execução do `wyd-sim`.

**Não decide:** fórmula e balanceamento (`wyd-sim`), SQL/DDL (`wyd-db`), fio (`wyd-protocol`),
socket (`wyd-net`), processo/canal (`wyd-server`).

## 2. O que o planejamento permite medir (`V`, 2026-11-23)

| Fato | Medição | Fonte |
|---|---|---|
| lacunas do sistema | **0 abertas, 0 propostas, 4 fechadas** (`LCORE-01`–`LCORE-04`) | `lacunas.md` §1 |
| catálogo funcional | **não existe**; cobertura "não medido" | `wyd-0.1.0.md` §1.5 |
| arquivos de código | **0** em 2026-11-23; **12** em 2026-11-29 (esqueleto, sem comportamento) | `wyd-core-0.1.0.md` §4 |
| testes | nenhum | `wyd-0.1.0.md` §7.6 |
| contratos herdados | payload tipado (`LPRT-18`), ordem (`LPRT-12`), controle (`LAC-ADM-03`) | `docs/index.md` |

## 3. Já decidido — não reabrir

| Item | Decisão vigente | Fonte | Efeito |
|---|---|---|---|
| payload tipado | o core recebe tipo validado, nunca offset | `LPRT-18`; `wyd-0.1.0.md` X3 | não é decisão do core |
| ordem por conexão | o `wyd-net` entrega serializado | `LPRT-12`; X2 | não é decisão do core |
| controle administrativo | HTTP síncrono com ack do admin | `LAC-ADM-03`; X8 | não é decisão do core |

## 4. Decisões

### Q-CORE-1 — Qual é o escopo funcional da 0.1.0 sem inventar catálogo?

**Medido.** O catálogo funcional não existe; a 0.1.0 é "jogo completo" sem lista (`wyd-0.1.0.md` §1.5).
Não há requisito numerado nem código.

**O que está em jogo.** Declarar o catálogo como escopo preserva a meta de 100%, mas não fixa lista;
cortar a 0.1.0 para o esqueleto libera o core agora e muda a meta declarada; esperar o catálogo bloqueia
o passo 5; uma lista fixa inventada não tem prova.

| Opção | O que é | Consequência |
|---|---|---|
| **A (recomendada)** | A `0.1.0` continua jogo completo; o escopo é o catálogo medido no 7662, e o primeiro domínio é entrar na cena com posição/estado inicial, sem inventário, combate ou chat | preserva a meta e libera o passo 5; a lista completa continua execução, não bloqueio de A1 |
| B | Cortar a `0.1.0` para o recorte do esqueleto; catálogo completo vira 1.1 | core desbloqueia agora; muda `wyd-0.1.0.md` §1.5/§4.2 e a verificação de 100% |
| C | Lista funcional fixa fornecida pelo dono agora | lista imediata; sem medição no 7662 e com risco de conflito |
| D | Esperar o catálogo completo antes do passo 5 | nenhum retrabalho; o esqueleto e o caminho do fio ficam parados |

**Recomendação: A.** É a única opção que preserva a meta de 100% sem transformar o catálogo inexistente
em bloqueio do primeiro fio; "entrar no mundo" ganha uma fronteira verificável. **Custo:** a cobertura
continua não medida e o catálogo completo segue trabalho de descoberta. **Fontes:** `lacunas.md`
`LCORE-01`; `wyd-0.1.0.md` §1.5, §4.2 e §7.7; `wyd-core-0.1.0.md` §6. **Recusa B** por mudar a meta;
**C** por lista sem prova; **D** por parar o esqueleto.

**Resposta do dono em 2026-11-23: A.** `LCORE-01` fechada.

### Q-CORE-2 — O que é memória, o que é durável e com que frequência se grava?

**Medido (antes da resposta).** Não havia contrato de save nem frequência; `X6` estava em lacuna, e o
`wyd-db` tem `WYDDB-017`/`WYDDB-021` como destinos. Nada foi medido.

**O que está em jogo.** Gravar a cada tick custa I/O; gravar só no encerramento perde estado em queda;
save no release limita a perda ao intervalo desde o último release e evita um job periódico na primeira
fatia; um snapshot periódico reduziria mais a janela, mas custa I/O e job.

| Opção | O que é | Consequência |
|---|---|---|
| **A (recomendada)** | Estado vivo em memória; durável crítico antes do ack; posição/cena como durável eventual no release, sem snapshot periódico na primeira fatia; perda limitada ao intervalo desde o release | equilíbrio entre I/O e perda; a frequência é decisão proposta, não medição |
| B | Persistir a cada tick | perda quase zero; custo de I/O e de transação em todo tick |
| C | Só no encerramento | mínimo de I/O; queda do processo perde toda a sessão |

**Recomendação: A.** É o único desenho que declara a perda e cabe no contrato de save em lote do
`wyd-db`. **Custo:** uma janela de perda; o job de snapshot fica fora da primeira fatia. **Fontes:**
`lacunas.md` `LCORE-02`; `wyd-0.1.0.md` X6; issue [#98](https://github.com/lucascantarelli/wyd/issues/98) e issue [#102](https://github.com/lucascantarelli/wyd/issues/102);
`wyd-core-0.1.0.md` §6. **Recusa B** por I/O; **C** por perda silenciosa.

**Resposta do dono em 2026-11-23: A, com recorte de escopo.** O durável crítico é escrito antes do ack;
posição/cena é durável eventual com checkpoint no release e **sem snapshot periódico na primeira
fatia**; memória é derivada/rebuildável. O recorte não muda a classificação, apenas retira o job
periódico do primeiro marco.

### Q-CORE-3 — Onde termina a regra do `core` e começa a fórmula do `sim`?

**Medido.** `X4`/`C3` já exigem função pura e determinística, mas não havia critério que separasse
decisão de cálculo; `LCORE-03` estava aberta e o passo 6 não sabia onde colocar a regra.

**Decisão de 2026-11-23.** A responsabilidade é do `wyd-sim` quando pode ser escrita como função
**total, pura e determinística** `f(entrada tipada e imutável) -> saída tipada`, sem estado de mundo,
sessão ou banco, sem relógio, RNG ou I/O; o mesmo vetor produz sempre o mesmo vetor. É do `wyd-core`
quando precisa ler ou alterar estado, escolher alvo/ordem/momento, validar pré-condição, consumir
sorteio, aplicar efeito, emitir evento ou persistir. O `sim` devolve probabilidade/limiar ou recebe o
resultado do sorteio; o RNG e o estado ficam no core.

**Como verificar.** (1) API do `sim` só recebe entrada tipada e devolve saída tipada, sem `&mut World`,
sessão, repositório, `Clock`, `Rng` ou I/O; (2) cada fórmula tem vetor de entrada/saída (`LSIM-03`), cujo
local/formato foi decidido em 2026-11-23 (`Q-SIM-3` = A), mas cujas fixtures ainda não foram implementadas;
(3) o core é testado com mundo/repositório falso e não repete a expressão da fórmula; (4) no passo 6 o core
valida sessão/personagem, resolve mapa/colisão e aplica a posição, enquanto o `sim` calcula apenas o
deslocamento puro. A fórmula concreta está decidida em `LSIM-01` (`Q-SIM-1` = A) e a aritmética em `LSIM-04`
(`Q-SIM-4` = A), ambas em 2026-11-23.

**Efeito.** `LCORE-03` fecha; a fórmula de movimento continua sendo execução, não uma nova decisão de
fronteira.

### Q-CORE-4 — Como o core lê e grava sem SQL, e o que é transacional?

**Medido (antes da resposta).** `X5` estava proposto; `LCORE-04` aberta; não havia porta, adapter nem
teste de contrato. `C4`/`X5` e a separação de papéis (`P-18`) mantêm SQL fora do core; `P-17` é a view
de leitura entre domínios, não a regra de SQL do core.

**O que está em jogo.** A granularidade da porta muda o contrato e a fronteira transacional: uma porta
C4 única reduz interfaces, mas exige uma `UnitOfWork` explícita para não esconder a transação; portas
por agregado deixam a unidade de trabalho explícita, mas multiplicam tipos antes de existir operação
que as separe; separar leitura de comandos aumenta a superfície sem exigência da primeira fatia.

| Opção | O que é | Consequência |
|---|---|---|
| **A (recomendada)** | Uma porta C4 (`CoreRepository`) para sessão/personagem, com `UnitOfWork` por comando; adapter no `wyd-db`, que é dono da transação | contrato pequeno e testável; a ordem e o conteúdo da UoW ficam no core; a transação fica explícita no `commit` |
| B | Portas por agregado, cada uma com sua unidade de trabalho | separação maior; mais interfaces e mais composição sem operação que as exija agora |
| C | Portas de leitura separadas de comandos, cada comando com sua unidade de trabalho | leitura e escrita explícitas; mais tipos e mais código de composição |

**Recomendação: A.** É a forma que o contrato X5 já desenha, permite testar o core com repositório
falso e mantém o `wyd-db` como dono da transação. **Custo:** uma porta e uma `UnitOfWork`; a primeira
fatia usa uma operação de escrita por comando. **Fontes:** `lacunas.md` `LCORE-04`; `wyd-0.1.0.md` X5;
`wyd-core-0.1.0.md` §3.2; `wyd-db/padrao-banco.md` `P-18`; `AGENTS.md` §5, item 8. **Recusa B** por criar
interfaces sem operação que as exija; **C** por aumentar a composição sem exigência da fonte.

**Resposta do dono em 2026-11-23: A, com o recorte C4.** A primeira fatia tem **uma** porta
`CoreRepository` com `load_session`, `load_character` e `commit(UnitOfWork)`; o `wyd-db` abre, executa e
fecha a transação; o core define apenas o conteúdo e a ordem da UoW. Leitura ausente é `None`; os erros
são tipados; `CommitUncertain` exige nova leitura e nunca retry cego. O contrato completo, as operações
e a prova estão em `wyd-core-0.1.0.md` §3.2; a obrigação do adapter está em
`wyd-db/docs/guia-desenvolvedor/portas-e-contratos.md` §5.

### Q-CORE-5 — Uma operação de UoW deve combinar o consumo do token de troca de canal com a abertura da sessão?

**Estado:** decidida e implementada em 2026-12-17 pela **opção A** (`LCORE-22` fechada). A decisão
adotou no contrato C4 `Operacao::OpenSessionWithHandoff` e `InvariantViolation::HandoffAlreadyConsumed`;
o `wyd-db` consome `game.channel_handoff` e abre a sessão na mesma transação; o `wyd-server` retirou
`consumir_troca`/`devolver_troca`, `consumir_token`/`devolver_token` e
`ErroSessaoPersistida::TrocaNaoCompensada` (`lacunas.md` §21 do `wyd-server`). A entrega está no fim
desta seção.

**Medido antes da decisão (`V`, 2026-12-17).** No fluxo anterior, `abrir_para_login_com_token`
(`crates/wyd-server/src/aplicacao/sessao_persistida/troca.rs`) validava o token, chamava
`RepositorioSessao::consumir_troca` (instrução autocommit em `game.channel_handoff` via
`AdaptadorCore::consumir_token`) e só depois chamava `abrir_sessao` (UoW C4 com transação própria).
Em erro antes do commit da abertura, o servidor compensava com `devolver_troca`
(`AdaptadorCore::devolver_token`, `DELETE ... WHERE token_digest = $1`); com `CommitUncertain`, mantinha
o consumo para barrar replay. O contrato C4 tinha `CoreRepository::{load_session, load_character,
commit}`, `UnitOfWork` com `OpenSession`, `SelectCharacter`, `ReleaseSession` e
`SaveCharacterPosition` (`crates/wyd-core/src/modelo/sessao.rs`). A tabela `game.channel_handoff`
existe desde `0039` (`planejamento-0.1.0/wyd-db/migrations/0039_channel_handoff.md`).
Essa separação deixava dois residuais: (1) queda do processo entre o consumo autocommit e o commit da
abertura deixava o token consumido sem sessão; (2) `CommitUncertain` na abertura mantinha o token
consumido mesmo quando o commit não chegava a valer, e a falha da própria devolução virava
`TrocaNaoCompensada`. O contrato C4 anterior não prometia estado atômico entre token e sessão.

**O que está em jogo.** A troca de canal já fechou a origem; perder o token sem sessão confirmada no
destino obriga o jogador a relogar com senha. A compensação resolve recusas e falhas normais, mas não
elimina a janela entre duas transações nem a incerteza de `CommitUncertain`; mover a operação para a
UoW fecha essa janela dentro do banco. O custo é ampliar o contrato C4 e o adaptador PostgreSQL.

| Opção | O que é | Efeito no contrato C4 | Custo e risco |
|---|---|---|---|
| **A (recomendada)** | Nova variante `Operacao::OpenSessionWithHandoff { account_id, group_id, channel, client_version, digest, expires_at }`; `OpenSession` continua para login comum | `CoreRepository` e `commit` não mudam de assinatura; a UoW ganha uma operação; `InvariantViolation` ganha `HandoffAlreadyConsumed` | muda `wyd-core`, `wyd-db` e a porta do `wyd-server`; sem DDL nova; exige testes transacionais reais |
| B | Duas operações na mesma UoW: `ConsumeChannelHandoff` antes de `OpenSession` | mesmo ganho atômico, reutilizando `OpenSession` | cresce a superfície; `commit` precisa tratar operação sem sessão e a ordem vira invariante de quem monta a UoW; permite consumo isolado por engano |
| C | Manter o C4 atual e a compensação do servidor | nenhuma mudança | preserva os dois residuais e a deleção compensatória; `TrocaNaoCompensada` continua possível |

**Recomendação: A.** Uma operação nomeia a intenção (abrir sessão a partir de troca de canal), força a
ordem no core sem expor duas operações acopláveis por engano e mantém SQL/DDL no adaptador. B serve se
outro consumidor precisar consumir um token sem abrir sessão; hoje não há esse consumidor. C só é
preferível se o dono aceitar o residual de queda/`CommitUncertain` como operacional.

**Resposta do dono em 2026-12-17: A.** `LCORE-22` fechada; a decisão foi implementada na mesma data
(entrega abaixo).

**Contrato C4 adotado (opção A, 2026-12-17).**

- **Operação:** `Operacao::OpenSessionWithHandoff { account_id: AccountId, group_id: i16, channel: i16,
  client_version: i32, digest: [u8; 32], expires_at: i64 }`. O `digest` é o SHA-256 de 32 bytes do token
  (nunca o token em claro); `expires_at` é o instante Unix em segundos que já acompanha o consumo. O
  core não lê tabela nem SQL; só transporta esses dados na UoW.
- **`CoreRepository`:** a trait continua com `load_session`, `load_character` e `commit(UnitOfWork)`.
  `UnitOfWork`, `CommitReceipt`, `SessionSnapshot` e `CharacterSnapshot` preservam a forma. O recibo
  continua sendo o estado final da sessão aberta.
- **Erro:** `InvariantViolation` ganha `HandoffAlreadyConsumed` para o conflito de digest já consumido;
  o `wyd-server` traduz para `TrocaJaUsada`, como hoje. Demais erros de admissão (`AlreadyLive`,
  `ChannelNotFound`, `ChannelDisabled`, `ChannelMaintenance`, `ChannelFull`, `Unavailable`) continuam
  com o mesmo mapeamento; `CommitUncertain` mantém a regra de não reenviar a mesma UoW às cegas.
- **Adaptador PostgreSQL:** dentro da mesma transação de `commit`, executa primeiramente a limpeza e o
  `INSERT ... ON CONFLICT DO NOTHING` de `game.channel_handoff` (a mesma instrução de hoje, agora em
  `&mut PgConnection`); se nenhuma linha for inserida, devolve `HandoffAlreadyConsumed` e faz rollback.
  Em seguida executa a admissão do canal e `session_open` já existentes. Qualquer falha em qualquer
  etapa desfaz consumo e sessão juntos. Nenhuma migration nova: a tabela e o índice de `0039` servem.
  `expires_at` continua sendo validado pela verificação HMAC no `wyd-server`; o adaptador só o grava
  para a limpeza de retenção (o horário do banco continua sendo a fonte da limpeza).
- **Casos de uso:** `aplicacao/sessao.rs` ganha `abrir_sessao_com_troca` (ou nome equivalente na
  implementação) que monta a UoW de uma operação; `abrir_sessao` continua para o login sem token.
- **Consumidores:** `abrir_para_login_com_token` chama o caso de uso com digest e `expires_at`;
  `RepositorioSessao::consumir_troca`/`devolver_troca`, `AdaptadorCore::consumir_token`/`devolver_token`
  e `ErroSessaoPersistida::TrocaNaoCompensada` saíram na mesma entrega, sem protocolo novo e sem mudar
  o token HMAC/TTL.

**O que se ganha contra o residual de `CommitUncertain` e queda do processo.**

1. **Queda do processo:** o banco nunca fica com o consumo do token sem a sessão (ou com a sessão sem o
   consumo). Antes do commit, a transação cai e o token não foi consumido; depois do commit, consumo e
   sessão existem juntos e o token não pode ser reusado. O residual atual de token queimado sem sessão
   na janela entre as duas transações desaparece.
2. **Falha de admissão ou da abertura antes do commit:** o rollback desfaz o consumo e a sessão; o mesmo
   token continua válido para nova tentativa. Não há chamada de compensação nem o erro
   `TrocaNaoCompensada`; a recusa de canal continua a mesma.
3. **`CommitUncertain`:** a incerteza de saber se o commit foi reconhecido não desaparece — o banco pode
   ter aplicado a transação sem a resposta chegar. O que muda é que o estado observável é binário:
   consumo + sessão existem, ou nenhum dos dois existe. Uma nova tentativa com o mesmo token é segura
   do ponto de vista de duplicidade: se o commit anterior venceu, o `INSERT ... ON CONFLICT` devolve
   `HandoffAlreadyConsumed` (sem abrir outra sessão); se não venceu, a nova UoW consome e abre. O core
   continua proibido de reenviar a mesma UoW; resolver automaticamente a incerteza de resposta (nova
   leitura por token/conta, reaper ou UX) fica fora desta proposta.
4. **Limite:** não elimina queda do processo depois do commit antes da resposta, sessão órfã já existente
   no banco, nem o custo de uma nova tentativa; esses pontos seguem as regras de sessão/reaper e de
   operação do `wyd-server`.

**Entrega (2026-12-17).**

1. **`wyd-core`:** `Operacao::OpenSessionWithHandoff` e `InvariantViolation::HandoffAlreadyConsumed`
   no contrato C4; caso de uso `abrir_sessao_com_troca` (UoW de uma operação); `abrir_sessao` mantido
   para login comum; `sessao.rs` com 15 testes de dublê (4 novos) e 68 testes no crate.
2. **`wyd-db`:** `handoff::consumir` recebe `&mut PgConnection` e roda dentro da transação de
   `commit` antes da admissão do canal e de `session_open`, com `INSERT ... ON CONFLICT DO NOTHING`,
   retornando `HandoffAlreadyConsumed` quando não insere; `devolver_token` removido; 13 cenários em
   `tests/sistema/core_repository.rs` (replay, rollback e concorrência), 73 testes de sistema em
   PostgreSQL 17; sem migration nova (série `0039`).
3. **`wyd-server`:** `RepositorioSessao::consumir_troca`/`devolver_troca` substituídos por
   `abrir_sessao_com_troca`; `abrir_para_login_com_token` mapeia `HandoffAlreadyConsumed` para
   `TrocaJaUsada`; `AdaptadorCore::consumir_token`/`devolver_token` e
   `ErroSessaoPersistida::TrocaNaoCompensada` removidos; testes de sessão/token atualizados; 277
   testes sem `pg` e 291 com `--features pg` no estado atual (após a §22 do `wyd-server`).
4. **Docs e registro:** `lacunas.md` (core/server), `wyd-core-0.1.0.md`, `0039_channel_handoff.md`,
   `GAP_INVENTORY.md`, `proximos-passos.md`, `portas-e-contratos.md`, páginas do site e
   `registro-de-execucao.md` do `wyd-db` atualizados.
5. **Fora do escopo da decisão:** DDL/coluna, política de reaper, UX de erro para `CommitUncertain`,
   formato/TTL do token (donos `wyd-server`/`wyd-protocol`) e outro consumidor de token sem sessão.

## 5. Cobertura das lacunas

| Lacuna | Pergunta | Situação |
|---|---|---|
| `LCORE-01` | `Q-CORE-1` | fechada (A, 2026-11-23) |
| `LCORE-02` | `Q-CORE-2` | fechada (A, 2026-11-23; checkpoint no release, sem snapshot periódico na primeira fatia) |
| `LCORE-03` | `Q-CORE-3` | fechada (regra de 2026-11-23) |
| `LCORE-04` | `Q-CORE-4` | fechada (A, recorte C4, 2026-11-23) |
| `LCORE-22` | `Q-CORE-5` | fechada (A, 2026-12-17; implementada em 2026-12-17 — `OpenSessionWithHandoff`/`HandoffAlreadyConsumed`, sem compensação) |

## 6. Registro da decisão

**Respondidas em 2026-11-23 e 2026-12-17.** As cinco perguntas têm resposta do dono e as lacunas
associadas estão fechadas; a `Q-CORE-5` foi respondida em 2026-12-17 pela opção A, a `LCORE-22`
fechou e foi implementada na mesma data (§4).

| Pergunta | Lacuna | Resposta |
|---|---|---|
| `Q-CORE-1` | `LCORE-01` | A — 0.1.0 = catálogo completo; primeiro domínio = entrada na cena |
| `Q-CORE-2` | `LCORE-02` | A — crítico antes do ack; posição no release, sem periódico na primeira fatia; memória derivada |
| `Q-CORE-3` | `LCORE-03` | Regra — sim puro; core dono do estado/decisão/RNG/aplicação |
| `Q-CORE-4` | `LCORE-04` | A — C4 única com `load_session`, `load_character` e `commit(UoW)`; `wyd-db` dono da transação |
| `Q-CORE-5` | `LCORE-22` | A — `OpenSessionWithHandoff` na UoW; handoff e sessão na mesma transação, sem compensação |
