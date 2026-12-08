# G-02 — Guerra entre reinos e guerra de castelo

> Pergunta: "como a guerra acontece na `0.1.0`, quem pontua e quem fica com o castelo?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-core` (regra) + `wyd-db` (estado durável)
> Base: `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-07`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LCORE-07`); sem código.
A guerra é o maior agregado de estado compartilhado e depende da guilda (G-01) para a pontuação.

## 1. Escopo decidido

Entra na `0.1.0`; agenda fixa semanal; a maior pontuação captura o castelo e o empate mantém o dono
atual; a recompensa é imposto em ouro do castelo para o reino dono; o anúncio é global; o estado
(dono, pontuação, horário e histórico) é durável.

## 2. Requisitos

### RF-WAR-001 — Agenda semanal fixa
- **Entrada:** calendário do servidor.
- **Saída:** janela de guerra aberta e fechada.
- **Aceitação:** a janela abre e fecha no horário configurado, sem comando manual; duração padrão de
  duas horas, ajustável no conteúdo.

### RF-WAR-002 — Pontuação durante a janela
- **Entrada:** eventos de combate entre reinos durante a janela.
- **Saída:** pontuação por reino.
- **Aceitação:** só pontua dentro da janela; evento fora da janela não altera placar.

### RF-WAR-003 — Dono do castelo
- **Entrada:** fim da janela.
- **Saída:** reino dono do castelo.
- **Aceitação:** maior pontuação captura; empate mantém o dono atual; a troca é atômica.

### RF-WAR-004 — Imposto do castelo
- **Entrada:** período de posse.
- **Saída:** ouro creditado ao reino dono.
- **Aceitação:** o imposto é calculado por período e creditado de forma idempotente; não duplica em
  reprocessamento.

### RF-WAR-005 — Anúncio global
- **Entrada:** abertura, virada de dono e fim.
- **Saída:** mensagem a todos os jogadores conectados.
- **Aceitação:** o anúncio usa o canal global e não depende de o jogador estar na cena da guerra.

### RNF-WAR-001 — Estado durável
- **Critério:** dono, pontuação, horário e histórico sobrevivem a reinício; a fonte é o banco, não a
  memória do processo.

## 3. Dados

O estado de guerra é durável (decisão 6): dono do castelo, pontuação por reino e histórico de
viradas. O imposto é um crédito de economia com chave de idempotência, no mesmo caminho dos grants.

## 4. Fio e payloads

O placar e o anúncio usam os canais existentes; os opcodes do legado para o placar de guerra ficam
`H` até a captura. O cliente não calcula dono nem imposto.

## 5. Pendente de captura (`H`)

- Opcode e formato do placar de guerra no cliente 7662.
- Valores de pontuação por tipo de morte, até a captura confirmar.

## 6. Evidência

- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-07`)
  e em `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3.
- Prova futura: teste de janela, de virada por pontuação e de imposto idempotente.
