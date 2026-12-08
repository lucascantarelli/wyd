# G-12 — Buffs, debuffs e affects

> Pergunta: "como um affect dura, empilha e entra na cadeia de dano?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-core` (aplicação) + `wyd-sim` (cálculo)
> Base: `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-17`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LCORE-17`); sem código. O
affect é a peça entre a skill e o dano; sem ordem definida, o resultado diverge do cliente.

## 1. Escopo decidido

Duração em segundos, empilhamento por tipo com máximo e dispel por skill ou item; `buff_bps` entra na
cadeia de dano como multiplicador; aplicação por skill, item e clima; `MSG_Affect*` mapeado do
legado; buffs persistem e sobrevivem a relogar.

## 2. Requisitos

### RF-AFX-001 — Duração e expiração
- **Entrada:** affect aplicado e passagem de tempo.
- **Saída:** affect ativo até expirar.
- **Aceitação:** a duração é em segundos; ao expirar, o efeito sai sem depender de nova ação; o tempo
  é o do servidor.

### RF-AFX-002 — Empilhamento por tipo
- **Entrada:** aplicação repetida do mesmo tipo.
- **Saída:** pilha atualizada.
- **Aceitação:** cada tipo tem máximo de pilhas; acima do máximo, a aplicação mais antiga cede; tipos
  diferentes não compartilham limite.

### RF-AFX-003 — Dispel
- **Entrada:** skill ou item de dispel.
- **Saída:** affects removidos.
- **Aceitação:** o dispel remove o que a fonte declara remover; não remove effect de tipo protegido.

### RF-AFX-004 — Ordem na cadeia de dano
- **Entrada:** cálculo de dano com `buff_bps`.
- **Saída:** dano final.
- **Aceitação:** `buff_bps` entra como multiplicador na posição fixada pela fórmula do `wyd-sim`; a
  ordem não muda entre execuções.

### RF-AFX-005 — Persistência
- **Entrada:** reconexão do personagem.
- **Saída:** affects ativos restaurados.
- **Aceitação:** buff ativo sobrevive a relogar; o tempo restante é o do servidor, não recomeçado.

### RNF-AFX-001 — Cálculo no `wyd-sim`
- **Critério:** a fórmula do multiplicador é função pura no `wyd-sim`; o core só aplica o resultado.

## 3. Dados

O affect ativo é estado do personagem e persiste com o tempo restante. A definição de cada affect
(tipo, duração, `buff_bps`, máximo de pilhas) vive no conteúdo.

## 4. Fio e payloads

`MSG_Affect*` do cliente 7662, com offsets do legado por ora. O servidor decide aplicação e
expiração; o cliente só desenha o ícone e o tempo.

## 5. Pendente de captura (`H`)

- Offsets e ordem dos `MSG_Affect*` no cliente 7662.
- Formato do ícone e do tempo restante aceitos pelo cliente.

## 6. Evidência

- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-17`)
  e em `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3.
- Prova futura: fixture de empilhamento no `wyd-sim` e teste de expiração e de persistência.
