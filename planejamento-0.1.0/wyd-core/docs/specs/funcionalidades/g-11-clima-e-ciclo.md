# G-11 — Clima e ciclo dia/noite

> Pergunta: "quando é dia, quando é noite e o que isso muda na regra?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-core` (relógio e efeito) + `wyd-sim` (fase determinística)
> Base: `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-16`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LCORE-16`); sem código.

## 1. Escopo decidido

O ciclo entra na `0.1.0` sem efeito em dano, velocidade ou drop — é só visual; o ciclo dura duas horas
reais (uma de dia e uma de noite) com transição suave de cinco minutos; a fonte é o relógio do
servidor; e o cliente desenha iluminação, céu e efeitos conforme a fase.

## 2. Requisitos

### RF-WTH-001 — Fase por tempo de servidor
- **Entrada:** instante do servidor.
- **Saída:** fase (dia, noite ou transição) e progresso.
- **Aceitação:** a fase é função do instante, sem estado por jogador; dois servidores com o mesmo
  instante calculam a mesma fase.

### RF-WTH-002 — Ciclo e transição
- **Entrada:** instante do servidor.
- **Saída:** ciclo de duas horas.
- **Aceitação:** uma hora de dia e uma de noite; a transição dura cinco minutos e é contínua, sem
  salto de iluminação.

### RF-WTH-003 — Nenhum efeito mecânico
- **Entrada:** fase do ciclo.
- **Saída:** regra de jogo inalterada.
- **Aceitação:** dano, velocidade e drop não dependem da fase; nenhum cálculo de combate lê o clima.

### RF-WTH-004 — Estado visual no fio
- **Entrada:** mudança de fase.
- **Saída:** fase enviada aos conectados.
- **Aceitação:** o cliente recebe a fase e desenha o efeito; o cliente não calcula a fase por conta
  própria.

### RNF-WTH-001 — Sem relógio local
- **Critério:** a fase nunca vem do relógio do cliente nem de `now()` de banco; a fonte é o relógio
  do servidor.

## 3. Dados

Nenhuma tabela nova: a fase é derivada do instante. Duração e transição vivem no conteúdo.

## 4. Fio e payloads

A fase viaja em pacote próprio ou no de ambiente; o opcode do legado fica `H` até a captura. O
cliente só aplica o que recebe.

## 5. Pendente de captura (`H`)

- Opcode e formato do pacote de ambiente do cliente 7662.
- Lista de efeitos visuais aceitos pelo cliente por fase.

## 6. Evidência

- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-16`)
  e em `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3.
- Prova futura: teste de fase por instante (determinístico) e de ausência de efeito em dano.
