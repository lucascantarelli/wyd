# G-06 — Trade entre jogadores

> Pergunta: "como a troca entre dois jogadores acontece sem duplicar item?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-core` (regra) + `wyd-protocol` (fio)
> Base: `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-11`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-07). A decisão do dono em 2026-12-06 foi "capturar e implementar"
(`LCORE-11`); sem código. O formato do `MSG_Trade` depende da captura A1, mas o fluxo e a atomicidade
estão decididos e são o que esta página fixa.

## 1. Escopo decidido

A troca acontece em duas confirmações dentro de uma janela; qualquer mudança de oferta reinicia a
confirmação do outro lado; não há taxa nem imposto decidido; a troca entre os dois inventários é
atômica; e o `MSG_Trade` do 7662 é mapeado pela captura antes do código de fio.

## 2. Requisitos

### RF-TRD-001 — Pedido e aceite
- **Entrada:** pedido de troca de um jogador ao outro.
- **Saída:** sessão de troca aberta entre os dois.
- **Aceitação:** o pedido expira; o alvo pode recusar; só existe uma sessão de troca por personagem.

### RF-TRD-002 — Duas confirmações
- **Entrada:** oferta de cada lado e confirmação de cada lado.
- **Saída:** troca efetivada ou cancelada.
- **Aceitação:** os dois lados precisam confirmar a mesma oferta; alterar a oferta depois da
  confirmação do outro lado derruba a confirmação dele; cancelar por qualquer lado encerra a sessão.

### RF-TRD-003 — Atomicidade
- **Entrada:** troca confirmada dos dois lados.
- **Saída:** itens trocados e ouro movido.
- **Aceitação:** a troca é uma transação única; se qualquer lado falhar, nada muda; item não é
  duplicado nem perdido em nenhum caminho de falha.

### RF-TRD-004 — Validação de posse
- **Entrada:** oferta de cada lado.
- **Saída:** oferta aceita ou recusada.
- **Aceitação:** só se oferece item que o personagem possui; item preso, equipado ou em uso não
  entra; o ouro ofertado é reservado até o fim da sessão.

### RNF-TRD-001 — Sem perda em concorrência
- **Critério:** duas tentativas simultâneas sobre o mesmo item não podem ambas concluir; a segunda
  falha com erro tipado e o inventário permanece íntegro.

## 3. Dados

Nenhuma tabela nova: a troca move linhas existentes de inventário e de carteira. A sessão de troca é
estado de sessão, sem persistência própria.

## 4. Fio e payloads

`MSG_Trade` do cliente 7662: a captura A1 é pré-requisito do código de fio, e os offsets ficam `H`
até ela. Enquanto não houver captura, a regra e o teste de atomicidade podem ser escritos contra a
porta de domínio, sem payload.

## 5. Pendente de captura (`H`)

- Offsets e ordem dos `MSG_Trade` no cliente 7662.
- Se o cliente impõe limite de itens ou de ouro por oferta.

## 6. Evidência

- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-11`)
  e em `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3.
- Prova futura: teste de atomicidade com falha no meio e teste de oferta alterada após confirmação.
