---
name: escrever-infra
description: Escreve infraestrutura do WYD — Makefile, Compose, Dockerfile, workflow do GitHub Actions, action composta, script de CI e sinal de observabilidade — com permissão mínima, pin por SHA e rollback provado. Use ao criar job, imagem, alvo de make, alerta ou notificação de Slack.
---

# Escrever infra

Infraestrutura aqui é uma camada só: `make` como fachada, Compose como ambiente e `ci.yml` como
agregador. Arquivo novo é exceção
justificada. O que não tem rollback e sinal não está pronto, mesmo que o YAML esteja verde.

## Quando usar

- Criar ou alterar job, workflow, action composta ou script em `wyd-ops/scripts/` (hoje `db-init.sh`, monitoring e `notificacao/*.mjs`).
- Dockerfile, `docker-compose*.yml`, alvo do `Makefile`.
- Log, métrica, trace, alerta, dashboard ou notificação de Slack.
- Corrigir workflow vermelho, permissão ampla, action sem pin ou imagem sem smoke.

## Quando não usar

- Código de aplicação: `escrever-codigo-rust`, `escrever-codigo-python` ou `escrever-codigo-nextjs`.
- Revisar PR que só toca workflow: `revisar-infra`.
- Publicar imagem ou fazer deploy: exige pedido explícito do dono.

## Pré-requisitos

- `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` lido: estado real de CI, imagem e deploy.
- `planejamento-0.1.0/wyd-ops/docs/planos/pipeline-ci-cd.md` aberto.
- Baseline de observabilidade do sistema (sinal, limiar, dono) na página, não inventado no YAML.

## Passos

1. **Um workflow por gatilho.** `ci.yml` concentra os domínios; `pages.yml`, `images.yml`,
   `code-stable.yml`, `release.yml` e `issue-status.yml` têm gatilho próprio. Não crie arquivo por
   domínio nem ressuscite workflow único desativado.
2. **Permissão mínima.** `permissions:` no topo e por job; `write` só no job que publica. PR de fork não
   recebe segredo nem permissão de escrita.
3. **Action por SHA.** `uses: owner/action@<sha> # vX.Y.Z`; action nova é decisão registrada, não
   conveniência de marketplace.
4. **Verificação de documentação em um ponto.** Job que verifica documentação chama `make doc-build`;
 não invente comando equivalente no YAML.
5. **Cache e concorrência declarados.** `concurrency` cancela run velho; cache tem chave por lockfile e
   não guarda segredo. Custo do plano gratuito é restrição de desenho.
6. **Imagem com prova.** `build:` não entra no Compose base; `docker-compose.override.yml` é de dev
   (build, `:dev`, `restart: "no"`) e `docker-compose.monitoring.yml` é opt-in. Publicação leva tag por
   SHA, provenance/SBOM e smoke HTTP antes de promover `:latest`.
7. **Rollback antes do deploy.** Rollback por tag (`TAG=<sha> docker compose up -d --no-build`) provado
 contra tag existente; use `TAG=<sha> docker compose up -d --no-build`; rollback que
   nunca rodou não é plano.
8. **Segredo só em secret.** Nome no workflow, valor no secret do repositório/ambiente; nunca em YAML,
   log, artefato, issue ou chat. Notificação usa a action `resultado` e o secret já previsto, sem
   repetir o valor.
9. **Sinal com dono.** Todo serviço expõe `/health` e `/ready`; log estruturado sem PII, métrica com
   unidade, trace com correlação e alerta com limiar e responsável. Baseline transversal mínimo —
   detalhe por sistema fica no plano dele.
10. **Script de CI testável.** Shell com `set -euo pipefail`, caminho relativo à raiz do repositório,
    saída que nomeia o que falhou e código de retorno real; nada de `|| true` para ficar verde.

## Critérios de geração — prova por item

<!-- prova-por-item: devops -->
| Critério | Norma dona | Prova |
|---|---|---|
| Dockerfile multi-stage | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §3 | `docker compose config` |
| base por digest | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §5 | `docker compose config` |
| container sem root | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §5 | `docker compose config` |
| contexto de build | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §3 | `docker compose config` |
| Compose base sem `build:` | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §12.1 | `docker compose config` |
| healthcheck e dependência | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §3 | `docker-compose.yml` |
| Make como fachada | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §12.1 | `make help` |
| workflow e action | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §12.1 | `.github/workflows/ci.yml` |
| reusable workflow | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §12.1 | `.github/workflows/ci.yml` |
| imagem publicada | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §3 | tag publicada com smoke HTTP e rollback por tag |
| Slack | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §7 | `.github/actions/resultado/action.yml` |
| monitoramento | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §7 | `docker compose config` |
| script de CI | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §12.1 | `.github/workflows/ci.yml` |
| custo | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §4 | `.github/workflows/ci.yml` |

Workflow e imagem em profundidade continuam em `operar-ci-e-imagem`; esta skill não copia o catálogo.

## Ferramentas

| Ferramenta | Uso | Limite |
|---|---|---|
| `make doc-build` | build estrito do site (links e âncoras) | não prova o conteúdo nem o runtime |
| `docker compose config` | validar Compose sem subir | não prova runtime |
| `gh run list` / `gh run view --log-failed` | run real e primeira falha | sem `--watch` em laço |
| Slack (integração) | conferir a mensagem do canal após o run | leitura; envio só com pedido |
| `github-actions-docs` (cloud) | dúvida de sintaxe e permissão | a regra do projeto é a página dona |

Contrato completo em `usar-ferramentas`.

## Como verificar

| Alegação | Prova |
|---|---|
| workflow válido | job `workflow-lint` (actionlint) verde e `gh run list` do run |
| permissão mínima | bloco `permissions` revisado job a job |
| action fixada | SHA no diff, com comentário de versão |
| Compose válido | `docker compose config` sem erro |
| imagem serve | tag publicada com smoke HTTP e rollback por tag |
| sinal existe | amostra de log/métrica e alerta com limiar e dono |
| notificação chegou | mensagem no canal do Slack após o run, não só `gh` verde |

## Quando parar e perguntar

- A mudança exige runner self-hosted, secret novo, serviço pago ou aumento de retenção.
- O check obrigatório de branch protection muda.
- A publicação é de produção, release ou push: só com pedido explícito.
- O alerta exige limiar que nenhum documento mediu.

## Armadilhas

- **Action em `@v3`** em vez de SHA.
- **Job que roda código de PR com permissão de escrita.**
- **`:latest` a partir de branch que não é `develop`.**
- **`|| true`, `continue-on-error` e `if: always()`** escondendo falha real.
- **Alerta sem dono** e dashboard que ninguém olha.
- **Segredo ecoado** em `run:` ou em mensagem de Slack.
