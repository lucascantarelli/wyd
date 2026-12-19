> Pergunta: "como o `wyd-portal` prova que lê certo, não vaza segredo e não escreve em `game` direto?"
> Público: QA e desenvolvedor do `wyd-portal`
> Dono: equipe do wyd-portal
> Base: `AGENTS.md` §8; [fronteira.md](../../../../wyd-docs/docs/sistemas/wyd-portal/arquitetura/fronteira.md); [rotas-e-permissoes.md](../../../../wyd-docs/docs/sistemas/wyd-portal/arquitetura/rotas-e-permissoes.md); [componentes.md](../../../../wyd-docs/docs/sistemas/wyd-portal/arquitetura/componentes.md); `wyd-admin/docs/planos/plano-de-testes.md` (molde, não conteúdo)
> Revisado em: 2026-12-18

**Estado:** vigente (2026-12-18). Os alvos unitário, contrato, integração, sistema e E2E/UI têm arquivos no portal (22 arquivos em `tests/`, `V`, 2026-12-18), reorganizados nas fases `P1`–`P7`; `npm run test:unit` roda 3 arquivos/25 testes verdes (inclui os clientes HTTP com servidores locais); a cobertura de linha segue não medida (`npm run test:cov` existe, sem job de cobertura no CI).

## Pirâmide e alvos

| Nível | Alvo | O que prova | Dado |
|---|---|---|---|
| Unitário | `auth`, `cache`, `monitoramento` | validação, papel, hash, TTL, allowlist de LogQL | funções puras, sem banco |
| Contrato | `tests/contrato/` | cada rota devolve o envelope e o status de `rotas-e-permissoes.md` | banco efêmero por teste |
| Integração | `tests/integracao/` | leitura pelo adapter, transação por requisição, cache de 60 s | banco efêmero + fixture de conta/personagem |
| Sistema | `tests/integracao/` (fronteira) | `wyd_portal` sem `USAGE` em `game`; mutação administrativa chama o `wyd-admin` e grava `audit_log` | banco efêmero com o papel de `P-17` |
| E2E | `tests/e2e/` (Node) e `tests/e2e/ui.spec.ts` (Playwright) | tela → gateway → banco/admin; `member` recebe `403` em `/admin/*`; P95 < 1 s | ambiente efêmero com dados sintéticos |
| Acessibilidade | `tests/acessibilidade/` | contraste ≥ 4,5:1 e foco visível em todos os controles, nos dois temas | varredura automatizada |

O E2E de contrato e de fluxo é **Node**; o nível de tela usa **Playwright** desde 2026-12-13
(`@playwright/test` em `devDependencies`). `scripts/e2e.mjs` sobe o `wyd-admin` real e o portal em
`127.0.0.1:3110` e roda `tests/e2e/ui.spec.ts` com `npm run test:ui`.

A fronteira de papel (item 6 da lista de provas) tem prova executável fora do Playwright:
`make e2e-fronteira` sobe o `wyd-admin` e o portal reais e roda `tests/e2e/fronteira-papel.mjs`
com `DATABASE_URL` do papel `wyd_portal` — `201` no cadastro de conta, `coin` 0 e `42501` no
`INSERT` direto. O banco tem dois modos: `db-test` descartável no host e o PostgreSQL já
preparado do job no CI, migrado como `wyd_migrator`.

**O que existe (medido em 2026-12-18):** `wyd-portal/tests/` tem 22 arquivos; `tests/unidade/` tem
`guarda.test.ts` (5 testes), `gateway-sessoes.test.ts` (7 testes, incluindo `error.code` malformado)
e `gateway-http.test.ts` (13 testes, servidores HTTP/TCP locais para prazos, envio lento do corpo,
handshake TLS, teto de corpo, fechamento de socket e mapeamento de erro); `tests/contrato/`,
`tests/e2e/` (13 arquivos) e `tests/comum/setup.mjs` completam os alvos. `tests/integracao/` e
`tests/acessibilidade/` seguem com `.gitkeep`. O `package.json` declara `test`, `test:unit`,
`test:integration`, `test:cov`, `test:contrato:abuso`, `test:e2e`, `test:e2e:planejamento`,
`test:e2e:fronteira`, `test:ui` e `test:smoke`; `npm run test:unit` passou com 25 testes em 3
arquivos. `crates/wyd-portal` continua não existindo: o portal é o Next.js em `wyd-portal/`.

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

`npm run test:unit` cobre a unidade (25 testes em 3 arquivos, incluindo o cliente HTTP com prazos e
teto de corpo); `npm run test:integration` existe e retorna sem alvos enquanto `tests/integracao/`
tiver só `.gitkeep`. A tela roda com `npm run test:ui` (`npx playwright test` sob o script que sobe o
ambiente).

## CI, cobertura e monitoramento

- **CI:** o job `portal` de `.github/workflows/ci.yml` roda `npm run typecheck`,
  `npm run test:contrato:abuso`, `npm run build`, `npm run test:e2e:planejamento`, `make e2e-fronteira` e
  `npm run test:ui` contra PostgreSQL 17, com `chromium` instalado no passo do UI E2E; o job `imagem`
  constrói a imagem. `npm test` existe no `package.json`; o job do CI permanece intacto nesta fila.
- **Cobertura:** o alvo é 85% (`RNF-POR-006`), medido na verificação do sistema; `npm run test:cov` existe no `package.json` e não há job de cobertura para o portal.
- **Monitoramento:** Latência e status por rota, `trace_id`, erros de BFF, cache hit/miss e falha das fontes Prometheus/Loki. A página `arquitetura/monitoramento.md` é o dono; fonte fora aparece como “não medido”, nunca como zero.
- **Critério verificável:** o comando de teste e a verificação de documentação exit 0; nenhuma falha é mascarada por `| tail`, `--no-fail-fast` ou `SKIP` silencioso.

## Critério de saída da `0.1.0`

Todos os testes de contrato, integração, fronteira e E2E verdes; nenhum `skip`/`ignore` sem issue dona; os comandos acima exit 0. As rotas de monitoramento (38–43) entram no critério com dublê das fontes externas, porque o contrato é de leitura HTTP.
