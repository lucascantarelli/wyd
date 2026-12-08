# G-03 — PK, chaos e penalidade de morte

> Pergunta: "quem pode matar quem, o que o chaos muda e o que se perde ao morrer?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-core` (regra) + `wyd-client` (captura dos valores)
> Base: `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-08`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LCORE-08`); sem código. Os
valores numéricos ficam `H` até a captura do cliente 7662, mas a regra e as faixas estão decididas.

## 1. Escopo decidido

A flag de PK é ativada manualmente (`/pk`) e desativa após tempo sem matar; há três faixas de chaos
(baixo, médio, alto) com efeito em drop e respawn; a morte tira um percentual de EXP e pode dropar
item; o chaos sobe automaticamente ao matar jogador de nível muito menor; o alvo é escolhido pelo
jogador em PK.

## 2. Requisitos

### RF-PVP-001 — Flag de PK manual
- **Entrada:** comando `/pk` e mortes de jogador.
- **Saída:** personagem em estado PK ou fora dele.
- **Aceitação:** ativar é decisão do jogador; a flag desativa após o tempo sem morte definido no
  conteúdo; o estado persiste enquanto durar.

### RF-PVP-002 — Três faixas de chaos
- **Entrada:** mortes de jogador e disparidade de nível.
- **Saída:** faixa baixa, média ou alta.
- **Aceitação:** a faixa só muda por evento de PK; cada faixa altera drop e tempo de respawn conforme
  a tabela do conteúdo.

### RF-PVP-003 — Penalidade de morte
- **Entrada:** morte do personagem.
- **Saída:** EXP reduzida e possível perda de item.
- **Aceitação:** o percentual de EXP vem do conteúdo; a chance de drop de item depende da faixa de
  chaos; personagem não perde nível por essa regra.

### RF-PVP-004 — Chaos automático por disparidade
- **Entrada:** morte de jogador com nível muito menor.
- **Saída:** chaos elevado ao agressor.
- **Aceitação:** a disparidade que dispara o automático vem do conteúdo; o alvo do PK é sempre
  escolhido pelo jogador, nunca pelo servidor.

### RNF-PVP-001 — Valor `H` até captura
- **Critério:** nenhum número de percentual, tempo ou chance é fixado em código antes da captura;
  enquanto isso, a fonte é a tabela de conteúdo, com o valor marcado `H`.

## 3. Dados

A faixa de chaos e a flag de PK são estado do personagem e persistem. A tabela de conteúdo guarda o
tempo de flag, os percentuais de EXP e as chances de drop por faixa.

## 4. Fio e payloads

O estado de PK e a faixa de chaos precisam chegar ao cliente; os opcodes do legado ficam `H` até a
captura. O servidor decide a punição e o cliente só apresenta o resultado.

## 5. Pendente de captura (`H`)

- Percentual de EXP perdido por morte.
- Tempo de flag sem matar.
- Faixas de disparidade de nível e chance de drop por faixa.

## 6. Evidência

- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-08`)
  e em `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3.
- Prova futura: teste de flag expirando, de faixa subindo por disparidade e de penalidade por faixa.
