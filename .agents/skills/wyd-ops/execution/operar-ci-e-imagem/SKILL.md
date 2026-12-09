---
name: operar-ci-e-imagem
description: Mexe em workflow, action composta, imagem GHCR ou rollback do WYD sem quebrar gate, permissões ou custo do plano gratuito. Use ao adicionar job, corrigir workflow vermelho, publicar imagem ou executar rollback por tag.
---

# Operar CI e imagem

## Quando usar

- Alterar `.github/workflows/*.yml`, `.github/actions/*` ou `docker-compose*.yml`.
- Publicar/rollback de imagem `ghcr.io/lucascantarelli/wyd-docs`.

## Pré-requisitos

- `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` (estado real do CI).
- `ADR-OPS-0010` (camada única de gate) e `plano-imagem-e-compose-do-site.md`.

## Passos

1. **Um workflow por gatilho**: `ci.yml` concentra os domínios como estágios (`fmt`, `clippy+unit`,
   `cobertura`, `pg`, `gate-docs`, `audit e deny`, `gate-security`, `imagem-docs`); `pages.yml` publica,
   `code-stable.yml` e `images.yml` são sentinelas agendadas, `release.yml` assina e `issue-status.yml`
   mexe em label. Não crie arquivo por domínio nem `full-workflow` de novo — este foi removido em
   2026-11-26 e os arquivos por domínio foram centralizados no `ci.yml`.
2. **Permissões mínimas** no topo (`permissions:`) e por job; nada de `write-all`.
3. **Action fixada por SHA** com comentário da versão; action nova é decisão, não conveniência.
4. **Gate em um ponto só**: job que precisa verificar usa `make gate-fast`/`make gate`, não comando
   novo inventado no YAML.
5. **Imagem**: `build:` não entra no Compose base; `docker-compose.override.yml` traz build, `:dev` e
   `restart: "no"`, e `docker-compose.monitoring.yml` é opt-in.
6. **Rollback** se prova contra tag existente: `make rollback TAG=<sha>` servindo HTTP 200, sem build.
7. **Segredo** só em secret do repositório/ambiente; nunca em workflow, log ou documento.

## Como verificar

```bash
make gate-fast                                    # layout, alvos, caminhos, capacidades, skills, lacunas, contagens, censos, hoje, workflows — sem Docker
gh run list --workflow=ci.yml --limit 3           # actionlint roda aqui, no job `workflow-lint`
gh run list --workflow=images.yml --limit 3
curl -sI http://127.0.0.1:8080/ | head -1         # após subir a tag
```

## Quando parar e perguntar

- A mudança exige runner self-hosted, secret novo ou serviço pago.
- O limite do plano gratuito (minutos, armazenamento de imagem) pode ser atingido.
- A alteração muda gate obrigatório de branch protection.

## Armadilhas

- **Action em `@v3`** em vez de SHA.
- **Job que roda código de PR com permissão de escrita.**
- **Publicar `:latest` a partir de branch que não é `develop`.**
- **Deploy/release sem pedido explícito** do dono.
