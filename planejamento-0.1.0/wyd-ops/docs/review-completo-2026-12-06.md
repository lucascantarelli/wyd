# Review completo do projeto — WYD 0.1.0 (2026-12-06)

> Prompt: `.agents/prompts/review-completo.md`
> Base: `develop` (sem push). Revisão de engenharia, arquitetura, decisões, ADRs, gaps, qualidade,
> SOLID e boas práticas, comparando projeto novo, `deprecated/` e referência OpenWYD.
> Artefato durável equivalente: Freebuff Doc "Review de engenharia e arquitetura — WYD 0.1.0 (2026-12-06)".

**Estado:** aceito (2026-12-06)

## Escopo confirmado

- Cada arquivo de planejamento/ADR serve à issue de review? Sim — todos os arquivos tocados são de
  documentação/planejamento/ADR, sem código de produto.
- Mudança de passagem? Não identificada; gate `layout`/`caminhos`/`contagens` verdes.
- Evidência: comandos e saídas citados abaixo.

## Referências cruzadas

- **Legado (`deprecated/`):** nível 4 (inspira, não decide). Usado como referência para launcher e
  comportamento; material entra como hipótese `H`.
- **OpenWYD (`w2pp-OpenWYD`, Go):** referência de arquitetura externa; gRPC/mTLS foi herdado dele
  e removido por ADR-OPS-0019 (sem medição, sem necessidade comprovada).
- **Planejamento (`planejamento-0.1.0/`):** decide o que a 0.1.0 é; lacunas com dono único.
- **ADRs aceitos (`wyd-docs/docs/sistemas/*/arquitetura/adr/`):** decisão estrutural vigente.

## Achados priorizados

| Severidade | Arquivo:linha | Achado | Norma/skill | Correção mínima | Prova |
|---|---|---|---|---|---|
| Crítico | `crates/wyd-core/src/combat/mod.rs` (P0-1) | Fórmula de dano duplicada em `wyd-core` e `wyd-sim` | ADR-OPS-0001 (workspace único), `estrategia-de-testes.md` | Reexportar do `wyd-sim` (opção A) | `cargo test`/`clippy`/`fmt` verdes (2026-12-05) |
| Crítico | `wyd-docs/docs/sistemas/wyd-protocol/...` (LPRT-03/LPRT-06) | Nenhum handshake provado por captura | `wyd-protocol-0.1.0.md` §4, lacunas | Capturar handshake antes de F1 do `wyd-net` | Lacunas registradas, priorizadas 2026-12-06 |
| Alto | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0015-...md` | gRPC/mTLS no link interno herdado do OpenWYD (Go) sem medição | AGENTS.md §3 (legado é H), ADR-OPS-0015 | Remover gRPC, codec binário custom (ADR-OPS-0019) | ADR-OPS-0019 aceito 2026-12-06 |
| Alto | `planejamento-0.1.0/wyd-portal/lacunas.md` (LAC-POR-09/10) | Custódia real do binário admin e carga de 10k anúncios não exercitadas | `wyd-portal-0.1.0.md`, E2E | Fechar antes de produção | Lacunas abertas |
| Alto | `planejamento-0.1.0/wyd-db/...` | Piloto parcial; migrations e reversibilidade não fechadas | ADR-DB-0005 (aceito 2026-12-06) | Fechar migrations antes de dependentes | ADR-DB-0005 aceito |
| Médio | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0016-...md` | Estrutura de módulos não formalizada | ADR-OPS-0016 (aceito 2026-12-06) | Aplicar `make layout` como norma | ADR-OPS-0016 aceito |
| Médio | Documentação (558 páginas) | Sobrecarga de manutenção; risco de drift | Gate `contagens`/`lacunas` | Manter piso do gate, medir cobertura (Q-2/Q-3 fechados) | Gate verde |
| Baixo | `deprecated/` | Referência nível 4, nunca fonte | AGENTS.md §3 | Manter ignorado pelo git | `.gitignore` |

## Decisões e ADRs

- 45 ADRs no índice: 44 aceitos e 1 rejeitado (ADR-OPS-0013); nenhum proposto — índices em
  `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`.
- Decisões aprovadas em 2026-12-06 incluem ADR-OPS-0016, ADR-DB-0005, ADR-OPS-0019 (supersede ADR-OPS-0015) e as 11 propostas de 2026-12-05.
- Nenhuma decisão de arquitetura segue `proposta`; restam as decisões de governança e aceite `GOV-01`–`GOV-07` (pauta canônica) e 7 bloqueios de captura/medição.

## Gaps de implementação (resumo)

- Handshake de fio (LPRT-03/LPRT-06) — bloqueante F1.
- Produção/release — fora do escopo atual.
- Custódia real do binário admin e carga de 10k anúncios (LAC-POR-09/10).
- Piloto `wyd-db` parcial (migrations/reversibilidade).
- `wyd-protocol`: nenhum ADR, codec/opcodes gerados mas não provados.

## Funcionalidades

- Implementadas: `wyd-server` (health/ready/serv00, UDP, control, ECAP, peer A1), `wyd-net` (F1–F4),
  `wyd-core` (F1–F4), `wyd-sim` (F1–F3), `wyd-bots` (F1–F3), `wyd-portal` (F0–F11), `wyd-launcher`/`wyd-launcher-ui`.
- Não implementadas: handshake de fio, produção, release, custódia real admin.

## Testes

- 25 arquivos Python, 317 casos; 1 arquivo Node, 35 casos. Cobertura real não medida (Q-2 fechado: manter piso).
- Anti-padrões proibidos: id mágico, sleep como sincronização, estado global (estratégia §4).

## Qualidade, SOLID e boas práticas

- Planejar antes de codar (invariante 1) — forte.
- Legado como H, não fato (invariante 2) — forte.
- ADR só com decisão (invariante 3) — forte.
- Evidência V/H/P (invariante 4) — forte.
- Um fato, um dono (invariante 5) — forte.
- SOLID/SRP parcial: 1 crate = 1 razão de mudar (open-mmorpg), WYD tem árvore por domínio mas
  ADR-OPS-0016 recém-aceito.

## Benefícios da arquitetura

- Rastreabilidade, reversibilidade, testabilidade (`wyd-sim` puro), operação (imagem publicada,
  rollback ensaiado), segurança (mTLS, segredos em secret/.env).

## Erros/risks

- Sobrecarga de documentação (558 páginas, 144 lacunas).
- gRPC para tudo (mitigado por ADR-OPS-0019).
- Nada em produção (mitigado por fatias F1.. com gate por fatia).
- Dependência de captura do cliente (LPRT-03/06).

## Veredito

**Aprova com observações.** Nenhum achado bloqueia o merge; críticos corrigidos e verificados.

## Verificado

- `make gate-fast` → PASS.
- `wyd-ops gate check links --root .` → PASS (267 páginas, 301 fontes).
- `make gate` (full) → PASS (25.2s).
- MCP `server-memory` funcional; integrações GitHub/Slack listadas.

## Não verificado

- `make gate` com Docker/MkDocs em ambiente CI (passou localmente).
- Decisões `proposto`/`bloqueada` e catálogo funcional (G-01..G-15 exceto G-06) — ação do dono.
- Handshake por captura não executado.

## Risco residual

- Documentação volumosa (manutenção).
- Nada em produção (descoberta tardia de problemas).
- ADR-OPS-0019 (remoção de gRPC) sem medição real — pode ser revisado se medição mostrar
  necessidade.

## Follow-up ideas (ranked, não iniciadas)

Ideias adicionais (incluindo as 9 do brainstorm de 2026-12-06), ordenadas por valor para o estado
atual (pré-produção, captura de fio bloqueada). Nenhuma iniciada.

1. **Threat model + casos de abuso (auth/portal)** — segurança é cara de corrigir tarde; repo é
   público e tem auth/MFA. Alto valor, baixo custo agora.
2. **Builds reproduzíveis + artefatos assinados do launcher** — completa a história de anti-tamper
   (já tem manifesto assinado); pré-requisito de update seguro.
3. **Harness E2E de smoke em CI (server+client, login)** — prova wiring real; bloqueado por
   LPRT-03/LPRT-06, mas preparar o harness já desbloqueia quando o fio for provado.
4. **Auditoria de supply chain (cargo/npm audit)** — baixo custo, alto sinal; parcialmente no CI
   (dependency-review); formalizar gate.
5. **Backup/restore + runbook de DR** — pré-requisito de release; testar antes de produção.
6. **Orçamentos de performance + benchmarks de hot paths** — evita degradação silenciosa; só tem
   sentido após hot paths existirem (wyd-net/wyd-core).
7. **Baseline de observabilidade (logs/métricas/traces)** — valioso, mas custo cresce com código;
   fazer quando o server estabilizar.
8. **Drill de rollback de migrations (down testado)** — evita lock-in de dados; fazer após
   fechar o piloto wyd-db.
9. **Feature flags para features do server** — rollout gradual; server features ainda não existem.
10. **Testes golden para fórmulas (wyd-sim)** — trava paridade com legado (P0-1 já ocorreu).
11. **Testes de propriedade (proptest) para inventário** — padrão open-mmorpg; invariante crítico.
12. **Lint de estado de ADR no gate** — automatiza transições; hoje manual.
13. **Chaos/fault injection no wyd-server** — Photon desenvolve sob 100ms simulado; nosso gate
    não testa falha.
14. **Referência de predição/reconciliação (rustcraft)** — documentar contrato antes de implementar.
15. **Contract tests do codec binário (ADR-OPS-0019)** — trava framing/versionamento.

## Bloqueadores (ação do usuário)

- Aprovação do dono para `GOV-01`–`GOV-07` (pauta canônica §3).
- Captura do handshake (LPRT-03/LPRT-06) antes de F1.
- Fechamento de LAC-POR-09/10 e piloto `wyd-db`.
