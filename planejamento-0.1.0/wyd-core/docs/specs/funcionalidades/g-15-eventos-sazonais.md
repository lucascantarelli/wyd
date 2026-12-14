# G-15 — Eventos sazonais: Kefra, invasão e Battle Royale

> Pergunta: "quais eventos entram, como são agendados e o que sobrevive ao reinício?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-core` (regra) + `wyd-ops` (agendamento)
> Base: `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-20`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LCORE-20`); sem código. O
módulo `events` vira porta com barramento em memória (decisão de 2026-12-14, §8.1 do plano de camadas)
e recebe a regra de eventos depois desta página.

## 1. Escopo decidido

Entram Kefra, invasão e Battle Royale; o agendamento é por conteúdo, com cron configurável pela
operação; a recompensa é item e EXP com anúncio global; o BR é variação de cena, reusando o sistema
de cena; o estado durável guarda agendamento, participantes e resultado.

## 2. Requisitos

### RF-EVT-001 — Três eventos
- **Entrada:** tipo de evento.
- **Saída:** evento executado.
- **Aceitação:** Kefra, invasão e BR têm definição própria no conteúdo; tipo desconhecido não agenda.

### RF-EVT-002 — Agendamento por conteúdo
- **Entrada:** agenda do conteúdo e cron da operação.
- **Saída:** evento aberto e fechado.
- **Aceitação:** a agenda vem do conteúdo; a operação ajusta o cron sem recompilar; evento não abre
  duas vezes ao mesmo tempo.

### RF-EVT-003 — Recompensa e anúncio
- **Entrada:** fim de evento com participantes elegíveis.
- **Saída:** recompensa entregue e anúncio global.
- **Aceitação:** a recompensa é item e EXP, entregue de forma idempotente; o anúncio usa o canal
  global.

### RF-EVT-004 — Battle Royale como variação de cena
- **Entrada:** BR agendado.
- **Saída:** cena de BR com regra própria.
- **Aceitação:** o BR reusa o sistema de cena; entrada e saída de participantes são explícitas; a cena
  volta ao estado normal ao fim.

### RF-EVT-005 — Estado durável
- **Entrada:** reinício do processo.
- **Saída:** agendamento, participantes e resultado preservados.
- **Aceitação:** reinício não perde evento em andamento nem duplica recompensa; o resultado fica
  registrado.

### RNF-EVT-001 — Sem duplicidade
- **Critério:** a entrega de recompensa usa chave de idempotência; reprocessar o fim do evento não
  paga duas vezes.

## 3. Dados

O estado do evento é durável: agendamento, participantes e resultado. A definição de cada evento e a
recompensa vivem no conteúdo.

## 4. Fio e payloads

Os eventos usam os canais existentes para anúncio e os pacotes de cena para o BR; opcodes próprios do
legado ficam `H` até a captura.

## 5. Pendente de captura (`H`)

- Se o cliente 7662 desenha Kefra e invasão com pacotes próprios.
- Formato do anúncio global e limite de tamanho.

## 6. Evidência

- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-20`)
  e em `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3.
- Prova futura: teste de agendamento, de recompensa idempotente e de reinício no meio do evento.
