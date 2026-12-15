# Imagem do site e `docker compose` do projeto — plano e decisão

> Pergunta: "quem constrói a imagem do site, quem a publica e como o Compose a consome?"
> Público: quem opera, arquitetura e quem edita o site
> Dono: frente `wyd-ops`
> Base: `wyd-docs/docs/arquitetura/adr/adr-ops-0002-hospedagem-producao.md`; `wyd-docs/docs/arquitetura/adr/adr-ops-0003-arquitetura-hibrida-de-workflows.md`; `wyd-docs-0.1.0.md` §9.1

**Estado:** decidido pelo dono.

## 1. Decisão

1. **A verificação de documentação é nativa:** `make doc-build` roda `zensical build --clean --strict` na árvore de trabalho. O Docker e o Compose não executam verificação documental.
2. **O CI constrói e publica a imagem do site:** o job `imagem-docs` de `.github/workflows/ci.yml` publica `ghcr.io/lucascantarelli/wyd-docs` com `SHA`, `develop` e `latest`; o GitHub Pages publica o site em `develop`.
3. **O Compose do repositório** é formado por `docker-compose.yml` (serviços base, sem `build:`), `docker-compose.override.yml` (build de desenvolvimento) e `docker-compose.monitoring.yml` (perfil `opt-in` de monitoramento).
4. **O runtime da imagem do site** serve apenas `site/` por `python -m http.server`.

## 2. Fora do escopo

| Fora | Dono |
|---|---|
| publicar o site em host de produção | deploy real é decisão separada (`ADR-OPS-0002`, válido a partir da `1.1.0`, e `ADR-OPS-0007`) |
| servir o portal Next.js pelo Compose | `wyd-portal` |
| publicar o site no GitHub Pages | `pages.yml` |
| fixar `latest` por digest no Compose | `WYD_DOCS_TAG` no override; digest é próximo passo se houver necessidade |

## 3. Arquivos e responsabilidade

| Arquivo | Responsabilidade |
|---|---|
| `wyd-ops/wyd-docs.Dockerfile` | constrói e publica o site estático da imagem |
| `docker-compose.yml` | serviços base, portas, volumes, rede `wyd` e perfis; valores de ambiente vêm do `.env` |
| `docker-compose.override.yml` | carregado automaticamente; sobrescreve `build:`, tag `:dev` e `restart: "no"` no desenvolvimento |
| `docker-compose.monitoring.yml` | `opt-in` (`-f`) com Prometheus, Loki, Alloy e Grafana em loopback |
| `.dockerignore` | mantém fora do contexto `.git`, `referência do jogo`, `wyd-client/`, `**/site`, `**/.build`, `.venv` e `.env` |
| job `imagem-docs` de `.github/workflows/ci.yml` | Buildx com cache GHA, fumaça HTTP 200, push no GHCR e provenance/SBOM |

## 4. Operação

```bash
make doc-build   # build estrito do site
make doc-serve   # prévia local
TAG=<sha> docker compose up -d --no-build   # rollback por tag publicada
```
