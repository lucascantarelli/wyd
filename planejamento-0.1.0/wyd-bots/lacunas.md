# `wyd-bots` — lacunas e decisões pendentes (registro único)

> **Estado: registro vivo (2026-12-17).** Único lugar onde uma lacuna do `wyd-bots` tem dono,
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
> 300 linhas por nome (`tests/contrato/guardas.rs`) e a documentação; o plano `B0`–`B6` está concluído.
> As famílias de jogo ainda sem contrato de fio ficam em `LBOT-05` (bloqueada) e `LBOT-03` segue fechada
> no escopo de processo, com a medição de jogo pendente. **Fila em 2026-12-17 (`V`):** não há item
> desbloqueado; `LBOT-05` depende de contrato CPSock no `wyd-server` para combate, skill, item, trade,
> quest, morte e canal; `LBOT-03` (escada de jogo) depende de `LPRT-03`/EPROD; a mudança do piso de 80%
> no CI permanece fora desta fila por restrição explícita.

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
| Jogo | 1 | 1 | 0 |
| **Total** | **5** | **2** | **3** |

## 2. Lacunas

| ID | Pergunta | Por que importa | Dono | Estado |
|---|---|---|---|---|
| `LBOT-01` | Em que ambiente o bot roda: efêmero do CI, homologação ou máquina local? | bot em produção simula jogador real e distorce métrica; bot em CI efêmero precisa de servidor completo, que ainda não existe | `wyd-ops` + arquitetura | fechada (2026-11-23: decisão do dono, `Q-BOT-1` opção **A** — o ambiente alvo é o **job de CI em runner hospedado**, com Postgres e servidor descartáveis por execução e sem estado entre cenários; o contrato B2 passa a `CI efêmero` e o replay pode ser verificação de PR; homologação fica só como paliativo declarado, com data e dono, até a fatia do `wyd-server` caber no job; não implementa o job, o servidor, a fixture nem o bot; registro em `docs/proposta-decisoes-bots.md` §4 e §6) |
| `LBOT-02` | Como nasce a conta e o personagem sintético de cada cenário? | conta real ou banco compartilhado produz teste não reprodutível e risco de dado pessoal | `wyd-db` + QA | fechada (2026-11-23: decisão do dono, `Q-BOT-2` opção **A** — **seed declarativo** em `crates/wyd-db/seeds/dev.sql`, aplicado depois das migrations no banco recriado por execução; o seed grava 5 linhas em 5 tabelas (`portal.person`, `game.account`, `content.content_version`, `game.character`, `game.server_channel`), com hash Argon2id de `dev-only`; não é migration, a série de 34 arquivos e o `SCHEMA_VERSION` não mudam, os seis seeds de conteúdo continuam bloqueados e o arquivo é dev-only (`M19`); registro em `docs/proposta-decisoes-bots.md` §4 e §6) |
| `LBOT-03` | Qual é o limiar de carga (conexões, duração, latência aceitável) e o que reprova? | limiar sem medição vira promessa; `AGENTS.md` §8 exige verificação medido | QA + `wyd-ops` | fechada no escopo de processo (2026-12-04: 64 conexões, 0 erros, P50 46 ms, P95 63 ms, P99 65 ms, máximo 65 ms em execução local datada; o job `bots-carga` repete o perfil no CI com piso P95 <= 500 ms e artefato; a escada de processo 1/10/25/50/100/200 × 60 s × 2 de 2026-12-17 está em `../wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.6.2. A escada de jogo e as recusas por motivo do CPSock continuam dependentes de `LPRT-03`/EPROD; registro em §4.6.1/§4.6.2) |
| `LBOT-04` | O que uma execução falha entrega: log, captura, trace ou nada? | sem artefato a falha não é reproduzível e o custo do teste não se paga | QA | fechada (2026-11-23: **derivada das regras vigentes, sem escolha do usuário** — a verificação do sistema já exige “log + captura” por execução falha e proíbe segredo de jogador (`wyd-bots-0.1.0.md` §6, itens 4–5), e `AGENTS.md` §5, item 7 e `P-22` restringem o artefato a metadados/frame anonimizado; registro em `docs/proposta-decisoes-bots.md` §4 e §6) |
| `LBOT-05` | Quais famílias de jogo já têm contrato CPSock para virar cenário de bot? | o bot não pode inventar contrato nem regra de jogo; sem resposta autoritativa do servidor, o cenário vira teste falso | `wyd-server` + QA | bloqueada (2026-12-16: a `B5` cobre login e movimento com feliz, recusa e isolamento em `tests/jogo.rs`; combate, skill, item, trade, quest, morte e canal seguem `H` porque o CPSock do `wyd-server` ainda não oferece contrato de fio para essas famílias; desbloqueio: implementar e provar o contrato CPSock de cada família no `wyd-server`, com fixture/golden, e então criar o cenário correspondente no `wyd-bots`) |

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
| `Q11` teto | **A** — 300, alvo 150, guarda | nenhum arquivo de `src/` passa de 300 hoje (maior `adaptador/cliente/cpsock.rs`, 288); a guarda entrou na `B6` (`tests/contrato/guardas.rs`) |
| `Q13` GAP | **A** — seção e item | citação mantém seção, número e data |
| `Q14` registro | **A** — `lacunas.md` + §3.2 | esta tabela é o registro da decisão |
| `Q17` verificação | **A** — aceite documental | a verificação roda na fase `B0` e no primeiro PR |
| `Q18` alvo | **A** — meta de leitura | o alvo de 150 está na §3.1 deste plano, sem reprovar arquivo |
| `Q19` guarda | **A** — teste na fase de guarda | a guarda que reprova por nome de módulo foi aplicada na `B6` (`tests/contrato/guardas.rs`, prova sintética 300/301; inclui `lib.rs`/`main.rs` e `sqlx`) |
