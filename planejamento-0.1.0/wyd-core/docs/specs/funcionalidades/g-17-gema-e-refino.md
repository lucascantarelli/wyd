# G-17 — Gema e refino no inventário

> Pergunta: "como a gema transforma o item, o que a falha degrada e qual é o limite por peça?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-sim` (fórmula) + `wyd-core` (aplicação no inventário)
> Base: `planejamento-0.1.0/wyd-sim/lacunas.md` (`LSIM-06`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LSIM-06`); sem código.

## 1. Escopo decidido

Taxa percentual por nível de gema, com falha degradando o item (nível -1); bônus empilhável até o
limite por peça (máximo de três gemas); custo em ouro e gema consumida; a gema é aplicada no
inventário, consome a gema e a falha pode reduzir durabilidade; offsets de payload ficam `H` até a
captura.

## 2. Requisitos

### RF-GEM-001 — Taxa por nível de gema
- **Entrada:** nível da gema e item alvo.
- **Saída:** sucesso ou falha.
- **Aceitação:** a taxa é função pura da entrada; o sorteio vem do RNG de paridade (G-20).

### RF-GEM-002 — Bônus empilhável
- **Entrada:** gema aplicada com sucesso.
- **Saída:** bônus somado ao item.
- **Aceitação:** o bônus soma até o limite da peça; a quarta gema é recusada; o limite vem do
  conteúdo.

### RF-GEM-003 — Custo
- **Entrada:** aplicação de gema.
- **Saída:** ouro debitado e gema consumida.
- **Aceitação:** o custo é debitado antes da tentativa; a gema é consumida mesmo na falha.

### RF-GEM-004 — Degradação na falha
- **Entrada:** falha na aplicação.
- **Saída:** item com nível reduzido e possível perda de durabilidade.
- **Aceitação:** a falha reduz o nível do item em uma unidade; a durabilidade pode cair; o item nunca
  some por essa regra.

### RF-GEM-005 — Interação com inventário
- **Entrada:** item equipado ou preso.
- **Saída:** recusa ou aplicação.
- **Aceitação:** só item aplicável recebe gema; item preso ou em uso é recusado; a operação é atômica
  com o consumo da gema.

### RNF-GEM-001 — Fórmula no `wyd-sim`
- **Critério:** taxa e degradação são função pura no `wyd-sim`; o core aplica e persiste.

## 3. Dados

O bônus e o nível do item ficam no inventário; o limite de gemas é propriedade do item base no
conteúdo. Nenhuma tabela nova.

## 4. Fio e payloads

Os offsets de payload da gema ficam `H` até a captura. O servidor decide a aplicação e o resultado.

## 5. Pendente de captura (`H`)

- Offsets do pacote de refino do cliente 7662.
- Efeito visual de sucesso e de falha.

## 6. Evidência

- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-sim/lacunas.md` (`LSIM-06`)
  e em `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3.
- Prova futura: fixture de taxa e teste de limite de gemas e de degradação.
