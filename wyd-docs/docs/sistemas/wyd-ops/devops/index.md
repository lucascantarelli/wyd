# DevOps — CI/CD, containers e operação local

> Pergunta: "quais workflows existem, o que cada check prova, como rodar local e como reverter?"
> Público: Desenvolvimento, operação, arquitetura e agentes
> Dono: `wyd-ops`

**Estado:** aceito.

## 1. Workflows

| Workflow | Gatilho | Jobs |
|---|---|---|
| `ci.yml` | push/PR e agenda semanal | `fmt`, `clippy+unit`, `cobertura`, `scripts`, `gate-code`, `pg`, `gate-db`, `verificar` (`gate-docs`), `analise`, `portal`, `dependency-review`, `workflow-lint`, `gate-security`, `imagem-docs`, `imagem`, `notificar resultado` |
| `pages.yml` | push em `develop` e dispatch | `publicar`: `docs-check`, artefato do Pages e `deploy-pages` |
| `code-stable.yml` | agenda diária e dispatch | testes com Rust `stable`; sinal não bloqueante |
| `issue-status.yml` | issue e PR | `sincronizar` labels e Project; `metadados` de área, tamanho e marco |
| `release.yml` | tag `v*` e dispatch | assina e publica o manifesto |
| `images.yml` | agenda semanal e dispatch | frescor do digest das bases |
| `labels.yml` | agenda semanal e dispatch | deriva o catálogo de labels |

Os checks obrigatórios são `gate-code`, `gate-db`, `gate-docs` e `gate-security`. O nome é o do job agregador; jobs internos podem mudar.

## 2. O que cada check prova

- **`gate-db`**: `schema`, `reversibility` e `runner` contra PostgreSQL 17.
- **`gate-docs`**: `docs-check` roda o build estrito do Zensical. Link quebrado e âncora inexistente reprovam.
- **`gate-security`**: `cargo audit`, `cargo deny`, `npm audit`, `dependency-review`, actionlint e revisão de pin.
- **`portal`**: `npm ci`, typecheck, build Next.js, preparo dos papéis do banco, série como `wyd_migrator`, grants de `wyd_portal` e dois E2E contra PostgreSQL 17.

## 3. Operação local

```bash
make doc-build # build estrito do site
make doc-serve # prévia em 127.0.0.1
make rust-fmt # formatação
make rust-lint # clippy
make rust-test-unit # testes unitários
make rust-test-integration # testes de integração
docker compose up -d --wait db # banco de desenvolvimento
docker compose run --rm db-init # aplica a série
wyd-ops/scripts/ca/gerar.sh # material de dev do mTLS do controle em .certs/ (ignorado)
docker compose up -d --wait # stack de dev; portas de controle TLS em 7111/7112 no loopback
```

O controle `admin → server` exige mTLS TLS 1.3 (`ADR-OPS-0022`): rode `wyd-ops/scripts/ca/gerar.sh`
antes de subir o Compose (o bind mount por arquivo precisa existir). As sondas `/health`/`/ready` e o
`/serv00.htm` seguem HTTP em `7101`/`7102` e na porta 80; o controle vive em `7111`/`7112` (loopback) e
as portas internas dos containers são `https://server-canal-1:7111` e `https://server-canal-2:7112`.
Trocar material exige restart dos processos; `ca.key` não é montada nos containers.

Rollback por tag publicada:

```bash
TAG=<sha> docker compose up -d --no-build
```

## 4. Segurança e branches

- Toda action é pinada por SHA; `sha_pinning_required=true` e allowlist seletiva.
- Imagem de terceiro entra por tag e digest; a mesma imagem não pode ter digests diferentes entre workflow e Compose.
- `GITHUB_TOKEN` começa em `contents: read`; permissões de escrita ficam só no job que precisa.
- `SLACK_CI_WEBHOOK` é opcional; sem ele, o aviso é ignorado.
- `develop` e `main` exigem PR e os quatro checks; `main` é release e está arquivada até a `0.1.0`.
