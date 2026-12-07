> Pergunta: "quais são os próximos passos do projeto WYD 0.1.0, agrupados por fase, com critério de pronto e esforço?"
> Público: dono do produto, arquitetura, equipes de sistema e quem coordena as frentes
> Dono: arquitetura (foco) + wyd-ops (execução e CI)
> Base: missão de 9 itens concluída (2026-12-06); `planejamento-0.1.0/wyd-0.1.0.md`; `planejamento-0.1.0/wyd-ops/docs/prioridade-do-projeto.md`
> Revisado em: 2026-12-06

**Estado:** proposto (2026-12-06) — backlog de definição; nenhum item implementado.

# WYD 0.1.0 — próximos passos

Fila global de próximos passos. Não repete lacunas nem critérios de saída de fase; ordena por **fase**, depois desbloqueio × custo.

## 1. Fase imediata — prova de realidade

| # | Item | Sistema(s) | Esforço | Pronto quando |
|---:|---|---|---|---|
| 1 | Provar handshake do cliente real 7662 contra o servidor (captura + replay) | `wyd-protocol`, `wyd-server`, `wyd-client` | médio | captura datada e anonimizada registrada, com handshake reproduzido no CI |
| 2 | Fechar a lacuna de assinatura do launcher no fluxo de update | `wyd-launcher`, `wyd-launcher-ui` | médio | manifesto assinado verificado pelo launcher em update real |
| 3 | Rodar E2E do portal com custódia real do admin e 10 mil anúncios | `wyd-portal`, `wyd-admin` | médio | cenário de carga/mercado passando no CI sem falha |

## 2. Fase curta — pronto para produção

| # | Item | Sistema(s) | Esforço | Pronto quando |
|---:|---|---|---|---|
| 4 | Ciclo de segredos e configuração (rotação, ambientes, segredo ausente) | `wyd-ops`, `wyd-server` | médio | rotação documentada e smoke de segredo ausente passando |
| 5 | Tracing ponta a ponta com `trace_id` compartilhado | `wyd-server`, `wyd-portal`, `wyd-admin` | médio | `trace_id` propagado e correlacionável em painel |
| 6 | Soak/load em escala com SLOs definidos | `wyd-bots`, `wyd-server` | médio-grande | carga sustentada por horas com SLOs (P95, erro, disponibilidade) verdes |
| 7 | Hardening de segurança do protocolo de jogo (fuzz, rate limit, anti-replay) | `wyd-server`, `wyd-protocol` | médio | fuzz e rate limit no CI para opcodes críticos |

## 3. Fase média — lançamento e operação

| # | Item | Sistema(s) | Esforço | Pronto quando |
|---:|---|---|---|---|
| 8 | Plano de migração de dados legados com rollback testado | `wyd-db`, `wyd-server`, `wyd-portal` | grande | migração reversível executada em ambiente de homologação |
| 9 | Runbooks de incidente e drill de rollback | `wyd-ops` | pequeno-médio | runbook documentado e drill executado com tempo medido |
| 10 | Stack de desenvolvimento local em um comando | `wyd-ops` | médio | `make dev` sobe DB, servidor, portal e admin com dados determinísticos |

## 4. Fora do escopo imediato

| # | Item | Sistema(s) | Esforço | Pronto quando |
|---:|---|---|---|---|
| 11 | Pipeline de conteúdo data-driven (classes, skills, quests, itens) | `wyd-core`, `wyd-server` | grande | definições em dados versionados com validação no CI |
| 12 | Runtime de produção do site e imagens (nginx definitivo + monitoramento) | `wyd-docs`, `wyd-ops` | médio-grande | runtime publicado com smoke HTTP e monitoramento ativo |

## Limites

- Não implementa itens; cada um exige decisão/PR próprio.
- Não substitui `lacunas.md` nem `prioridade-do-projeto.md`.
- Não autoriza commit, push, merge ou mudança de ruleset.
