> Pergunta: "qual é a próxima fatia do `wyd-admin`, o que está bloqueado e onde está o DoD?"
> Público: produto, arquitetura, desenvolvimento e QA
> Dono: equipe do wyd-admin
> Base: `roadmap.md`; `../specs/requisitos.md`; `../../../wyd-docs/docs/sistemas/wyd-admin/arquitetura/contrato-c4.md`; `planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md`
> Revisado em: 2026-12-01

**Estado:** proposto (2026-11-26; entregas medidas em 2026-12-01). As 10 fatias foram entregues nas
issues #208–#217; não há fatia de código pendente na fase 1.

A fila tem **10 fatias**, uma por página citada abaixo. Cada página é dona do estado, fase,
prioridade, entregável, DoD, fora de escopo, dependência, skills e evidência; este índice só cataloga
e aponta o campo.

## 1. Fila

A ordem é a de `roadmap.md` §2. A fase e a prioridade de cada issue são os campos `**Fase:**` e
`**Prioridade:**` da página dela; esta página não repete fila, fase nem prioridade.

## 2. O que está bloqueado

O bloqueio de cada issue é o `## Depende de` da página dela; esta página não repete o motivo nem a
lista de afetadas. Nenhuma issue depende de decisão aberta: as sete lacunas do `wyd-admin` fecharam
até 2026-11-22.

## 3. Como ler uma fatia

Cada página tem: título, estado, fase, prioridade, contexto, entregável, DoD, fora de escopo,
dependência, bloco de skills e evidência ao fechar. O DoD cita comando, arquivo, status HTTP ou teste.

## 4. Páginas de issue

| Issue | Título | Estado |
|---|---|---|
| [`ADM-01`](WYDADM-01.md) §Skills | esqueleto HTTP, config e saúde | entregue (#208) |
| [`ADM-02`](WYDADM-02.md) §Skills | autenticação de serviço e trace_id | entregue (#209) |
| [`ADM-03`](WYDADM-03.md) §Skills | idempotência, replay e consulta de ação | entregue (#210) |
| [`ADM-04`](WYDADM-04.md) §Skills | moderação de conta | entregue (#211) |
| [`ADM-05`](WYDADM-05.md) §Skills | ajuste de carteira | entregue (#212) |
| [`ADM-06`](WYDADM-06.md) §Skills | configuração de canal | entregue (#213) |
| [`ADM-07`](WYDADM-07.md) §Skills | imposto e preço | entregue (#214) |
| [`ADM-08`](WYDADM-08.md) §Skills | kick e broadcast | entregue (#215) |
| [`ADM-09`](WYDADM-09.md) §Skills | auditoria, log e cobertura | entregue (#216) |
| [`ADM-10`](WYDADM-10.md) §Skills | custódia de item do mercado | entregue (#217) |

## 5. O que esta página não cobre

- Prazo e custo: não há estimativa aprovada.
- Regra de negócio ou schema: são de `specs/`; o roadmap só fatia o trabalho.
- Criação de issue, label, milestone ou board: ato explícito do dono.
