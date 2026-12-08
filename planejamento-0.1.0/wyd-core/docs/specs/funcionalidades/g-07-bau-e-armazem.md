# G-07 — Baú/armazém

> Pergunta: "quanto cabe no baú, quem acessa e o que o portal pode ver?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-core` (regra) + `wyd-db` (schema)
> Base: `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-12`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LCORE-12`); sem código. O
armazém é estado durável crítico e exige migração antes da regra.

## 1. Escopo decidido

Cem slots por personagem, expansíveis por item; acesso por personagem, não por conta nem por cidade;
mover entre inventário e baú acontece no jogo, e o portal só consulta; a tabela é `game.storage`, com
migração aplicada pelo runner; os offsets de payload ficam `H` até a captura.

## 2. Requisitos

### RF-STG-001 — Capacidade
- **Entrada:** personagem com baú.
- **Saída:** cem slots, ampliáveis por item.
- **Aceitação:** o limite inicial é cem; item de expansão aumenta o limite; guardar acima do limite é
  recusado.

### RF-STG-002 — Acesso por personagem
- **Entrada:** personagem e seu baú.
- **Saída:** conteúdo do baú do personagem.
- **Aceitação:** outro personagem da mesma conta não vê o baú; o acesso é sempre do dono.

### RF-STG-003 — Mover entre inventário e baú
- **Entrada:** comando do jogador no jogo.
- **Saída:** item no destino e fora da origem.
- **Aceitação:** a movimentação é atômica; item não existe nos dois lugares ao mesmo tempo; item
  preso ou equipado não se move.

### RF-STG-004 — Portal somente leitura
- **Entrada:** consulta do portal.
- **Saída:** lista do baú.
- **Aceitação:** o portal nunca escreve no baú; a consulta é escopada ao dono autenticado.

### RNF-STG-001 — Estado durável
- **Critério:** o baú sobrevive a reinício e a queda do processo; a fonte é a tabela, não a memória.

## 3. Dados

`game.storage` guarda personagem, slot e item, com unicidade por personagem e slot. A migração é
escrita depois desta página e antes do código que a usa; a expansão de limite é dado do personagem,
não coluna nova por item.

## 4. Fio e payloads

`MSG_Storage*` do cliente 7662 fica `H` até a captura. O servidor é dono do limite e da atomicidade;
o cliente só pede a movimentação.

## 5. Pendente de captura (`H`)

- Offsets e ordem dos `MSG_Storage*` no cliente 7662.
- Se o cliente desenha um número fixo de slots e exige paginação.

## 6. Evidência

- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-12`)
  e em `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3.
- Prova futura: teste de limite, de atomicidade da movimentação e de isolamento entre personagens.
