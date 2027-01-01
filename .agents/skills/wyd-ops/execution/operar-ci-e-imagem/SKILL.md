---
name: operar-ci-e-imagem
description: Mexe em workflow, action composta, imagem GHCR ou rollback do WYD sem quebrar permissões ou custo do plano gratuito. Use ao adicionar job, corrigir workflow vermelho, publicar imagem ou executar rollback por tag.
---

# Operar CI e imagem

## Quando usar

- Alterar `.github/workflows/*.yml`, `.github/actions/*` ou `docker-compose*.yml`.
- Publicar/rollback de imagem `ghcr.io/lucascantarelli/wyd-docs`.

## Pré-requisitos

- `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` (estado real do CI).
- `planejamento-0.1.0/wyd-ops/plano-imagem-e-compose-do-site.md`.

## Passos

1. **Workflow por gatilho**: `ci.yml` concentra as verificações (`verify` via `_rust.yml`,
   `scripts / wyd-ops`, `cobertura`, `bots / carga de processo`, `launcher /`, `pg /`, `dr /`,
   `gate-docs`, `audit e deny`, `portal / F1–F11`, `gate-security`, `imagem-docs`); `pages.yml`
   publica; `code-stable.yml`/`images.yml` são sentinelas; `release.yml` (tag) assina;
   `issue-status.yml` mexe em label. Não crie workflow por área. `gate-docs` e `gate-security` são
   nomes de checks do ruleset, não gate de domínios (removido em 2027-01-01).
2. **Permissões e pins**: `permissions:` mínimo no topo e por job, sem `write-all`; action por SHA
   com versão comentada; action nova é decisão.
3. **Documentação e ambiente**: docs usam `docs-check`/`make doc-build`, sem comando novo no YAML;
   `setup-uv` centraliza Python/uv; `portal` usa `actions/setup-node` direto (Node 26, cache npm);
   `setup-rust` usa `crate`/`chave-compartilhada`; PR só restaura e `salvar-cache: "false"` desliga
   a gravação.
4. **Imagem e rollback**: `build:` fora do Compose base; `docker-compose.override.yml` traz build,
   `:dev` e `restart: "no"`; `docker-compose.monitoring.yml` é opt-in. Rollback: use
   `TAG=<sha> docker compose up -d --no-build` e confira HTTP 200.
5. **Segredo**: só em secret do repositório/ambiente; nunca em workflow, log ou documento.

## Como verificar

```bash
make doc-build
gh run list --workflow=ci.yml --limit 3
gh run list --workflow=images.yml --limit 3
curl -sI http://127.0.0.1:8080/ | head -1
```

## Quando parar e perguntar

- A mudança exige runner self-hosted, secret novo ou serviço pago.
- O limite do plano gratuito (minutos, armazenamento de imagem) pode ser atingido.
- A alteração muda check obrigatório de branch protection.

## Armadilhas

- **Action em `@v3`** em vez de SHA.
- **Job que roda código de PR com permissão de escrita.**
- **Publicar `:latest` a partir de branch que não é `develop`.**
- **Deploy/release sem pedido explícito** do dono.
