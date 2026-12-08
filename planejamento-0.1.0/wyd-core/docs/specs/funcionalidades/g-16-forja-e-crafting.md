# G-16 — Forja e crafting

> Pergunta: "qual é a fórmula da forja, o que a falha custa e como se prova o resultado?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-sim` (fórmula) + `wyd-core` (aplicação)
> Base: `planejamento-0.1.0/wyd-sim/lacunas.md` (`LSIM-05`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LSIM-05`); sem código. Sem
fórmula própria, a regra nasceria dentro do core — o defeito que `LCORE-03` fechou.

## 1. Escopo decidido

Chance percentual por nível de forja, com falha perdendo materiais; custo em ouro e itens
consumidos, com receita no conteúdo; bônus do item forjado por nível (+1 a +10), com faixa por item
base; coeficiente vindo do conteúdo com `formula_version` (`LSIM-02`); fixture com seed fixa.

## 2. Requisitos

### RF-CRF-001 — Chance de sucesso
- **Entrada:** nível de forja, item base e `formula_version`.
- **Saída:** sucesso ou falha.
- **Aceitação:** a chance é função pura da entrada; o sorteio vem do RNG de paridade (G-20); o mesmo
  vetor e a mesma seed produzem o mesmo resultado.

### RF-CRF-002 — Custo
- **Entrada:** receita do conteúdo.
- **Saída:** ouro e itens consumidos.
- **Aceitação:** custo é debitado antes da tentativa; receita ausente recusa a tentativa; falha
  consome os materiais.

### RF-CRF-003 — Bônus do item forjado
- **Entrada:** sucesso e nível de forja.
- **Saída:** item com bônus de +1 a +10.
- **Aceitação:** o bônus respeita a faixa do item base; o limite de +10 nunca é ultrapassado.

### RF-CRF-004 — Coeficiente do conteúdo
- **Entrada:** coeficiente e `formula_version`.
- **Saída:** chance calculada.
- **Aceitação:** coeficiente e versão vêm do conteúdo; mudar o conteúdo sem mudar a versão é erro
  detectado, não resultado silencioso.

### RF-CRF-005 — Vetor determinístico
- **Entrada:** fixture com seed fixa.
- **Saída:** vetor de entrada e saída.
- **Aceitação:** o vetor cobre sucesso e falha; roda em teste e falha se o resultado mudar.

### RNF-CRF-001 — Fórmula no `wyd-sim`
- **Critério:** a função é total, pura e determinística; o core só lê estado, consome sorteio e
  aplica o efeito.

## 3. Dados

A receita e o coeficiente vivem no conteúdo, versionados por `formula_version`. O bônus mora no item
forjado, no inventário. Nenhuma tabela nova.

## 4. Fio e payloads

O pedido de forja carrega item e receita; o resultado é do servidor. Opcodes do legado ficam `H` até a
captura.

## 5. Pendente de captura (`H`)

- Se o cliente 7662 exibe animação ou pacote próprio de forja.
- Valores de chance e coeficiente, que são conteúdo e não regra.

## 6. Evidência

- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-sim/lacunas.md` (`LSIM-05`)
  e em `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3.
- Prova futura: fixture com seed fixa e teste de custo consumido na falha.
