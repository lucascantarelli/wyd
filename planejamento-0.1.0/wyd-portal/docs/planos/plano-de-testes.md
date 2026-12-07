> Pergunta: "como o `wyd-portal` prova que lê certo, não vaza segredo e não escreve em `game` direto?"
> Público: QA e desenvolvedor do `wyd-portal`
> Dono: equipe do wyd-portal
> Base: `AGENTS.md` §8; [fronteira.md](../arquitetura/fronteira.md); [rotas-e-permissoes.md](../arquitetura/rotas-e-permissoes.md); [componentes.md](../arquitetura/componentes.md); `wyd-admin/docs/planos/plano-de-testes.md` (molde, não conteúdo)
> Revisado em: 2026-12-07

**Estado:** proposto (2026-11-25; revisado em 2026-12-07). Parte dos alvos já tem arquivo e roda no CI; integração, tela e cobertura continuam planejadas.

## Pirâmide e alvos

| Nível | Alvo | O que prova | Dado |
|---|---|---|---|
| Unitário | `auth`, `cache`, `monitoramento` | validação, papel, hash, TTL, allowlist de LogQL | funções puras, sem banco |
| Contrato | `tests/contrato/` | cada rota devolve o envelope e o status de `rotas-e-permissoes.md` | banco efêmero por teste |
| Integração | `tests/integracao/` | leitura pelo adapter, transação por requisição, cache de 60 s | banco efêmero + fixture de conta/personagem |
| Sistema | `tests/integracao/` (fronteira) | `wyd_portal` sem `USAGE` em `game`; mutação administrativa chama o `wyd-admin` e grava `audit_log` | banco efêmero com o papel de `P-17` |
| E2E | `tests/e2e/` (Node; Playwright planejado para a tela) | tela → BFF → banco/admin; `member` recebe `403` em `/admin/*`; P95 < 1 s | ambiente efêmero com dados sintéticos |
| Acessibilidade | `tests/acessibilidade/` | contraste ≥ 4,5:1 e foco visível em todos os controles, nos dois temas | varredura automatizada |

O E2E que existe é **Node**, não Playwright: `@playwright/test` não é dependência declarada em
`wyd-portal/package.json` (medido em 2026-12-07). O Playwright continua planejado para o nível de tela,
que é o que `AGENTS.md` §8 reserva ao portal.

A fronteira de papel (item 6 da lista de provas) tem prova executável fora do Playwright:
`make e2e-fronteira` sobe o `wyd-admin` e o portal reais e roda `tests/e2e/fronteira-papel.mjs`
com `DATABASE_URL` do papel `wyd_portal` — `201` no cadastro de conta, `coin` 0 e `42501` no
`INSERT` direto. O banco tem dois modos: `db-test` descartável no host e o PostgreSQL já
preparado do job no CI, migrado como `wyd_migrator`.

**O que existe (medido em 2026-12-07):** `wyd-portal/tests/` tem
`contrato/abuso-auth-portal.test.mjs`, `e2e/planejamento.mjs`, `e2e/fronteira-papel.mjs` e `e2e/run.mjs`;
`integracao/` e `acessibilidade/` têm só `.gitkeep`. Os scripts de `wyd-portal/package.json` são
`test:e2e`, `test:e2e:planejamento`, `test:e2e:fronteira` e `test:contrato:abuso` — `npm test` e
`test:coverage` não existem. `crates/wyd-portal` continua não existindo: o portal é o Next.js em
`wyd-portal/`.

## O que cada teste precisa provar

1. **Nenhuma escrita em `game` pelo BFF:** toda mutação de estado de jogo chama o `wyd-admin` e não executa SQL em `game` (contador de transações + inspeção de `audit_log`).
2. **Nenhum segredo em resposta ou log:** varredura de resposta HTTP e de log sem `password_hash`, `pin_hash`, `token_hash`, URL interna de métrica ou segredo.
3. **Nenhuma rota administrativa sem papel:** `member` recebe `403` em `/admin/*`; `staff` sem TOTP não recebe sessão quando for `admin`.
4. **Nenhuma escrita duplicada no mercado:** duas requisições com a mesma chave não criam segundo anúncio nem segunda custódia.
5. **Nenhuma escrita parcial:** falha injetada no `audit_log` desfaz a mutação administrativa.
6. **Fronteira de papel:** `wyd_portal` sem `USAGE` em `game` falha com `42501`; leitura de personagem só pela view de `0029`.
7. **Telemetria honesta:** fonte fora deixa só os cartões dela em “não medido”; nenhum card de CPU/RAM/latência vem de tabela de `portal`/`ops`.

## Isolamento

- Um banco efêmero por teste, migrações aplicadas até a série vigente (`0001`–`0036`).
- Fixtures por factory: pessoa, conta, personagem, canal, item; nenhum id mágico.
- Proibido `sleep` como sincronização; concorrência usa barreira de transação.
- Nenhum estado global entre testes; nenhum `SKIP` silencioso.
- Cobertura mínima de 85% (`RNF-POR-006`); cobertura de linha não substitui os sete comportamentos acima.

## Comandos

```bash
# existem e rodam no CI
npm run test:contrato:abuso     # contrato de abuso (auth/portal)
npm run test:e2e:planejamento   # E2E Node das fatias F1–F11, PostgreSQL real
npm run test:e2e:fronteira      # fronteira de papel, portal e wyd-admin reais (make e2e-fronteira)
```

Planejados, ainda sem arquivo ou script: `npm test` (unitário + integração), `npx playwright test`
(tela) e `npm run test:coverage`.

## CI, cobertura e monitoramento

- **CI:** o job `portal / F1–F11` de `.github/workflows/ci.yml` roda `npm run typecheck`,
  `npm run test:contrato:abuso`, `npm run build`, `npm run test:e2e:planejamento` e `make e2e-fronteira`
  contra PostgreSQL 17; o job `imagem` constrói a imagem. `npm test`, `npx playwright test` e
  `npm run test:coverage` ainda não existem no `package.json` e não têm job.
- **Cobertura:** o alvo é 85% (`RNF-POR-006`), medido no gate do sistema; `npm run test:coverage` ainda não existe no `package.json` e não há job de cobertura para o portal.
- **Monitoramento:** Latência e status por rota, `trace_id`, erros de BFF, cache hit/miss e falha das fontes Prometheus/Loki. A página `arquitetura/monitoramento.md` é o dono; fonte fora aparece como “não medido”, nunca como zero.
- **Critério verificável:** o comando de teste e o gate de documentação exit 0; nenhuma falha é mascarada por `| tail`, `--no-fail-fast` ou `SKIP` silencioso.

## Critério de saída da `0.1.0`

Todos os testes de contrato, integração, fronteira e E2E verdes; nenhum `skip`/`ignore` sem issue dona; os comandos acima exit 0. As rotas de monitoramento (38–43) entram no critério com dublê das fontes externas, porque o contrato é de leitura HTTP.
