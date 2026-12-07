# ADR-OPS-0020 — Ratificação da árvore atual de deploy e infraestrutura

> Pergunta: "qual árvore de código, ferramentas e infraestrutura está em vigor, e o que o `ADR-OPS-0013` rejeitou?"
> Público: arquitetura, desenvolvimento e operação
> Dono: equipe do `wyd-ops`
> Base: `ADR-OPS-0013` (rejeitado); `ADR-OPS-0001`; `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md` §2–§3; `Cargo.toml`; `docker-compose*.yml`; `.github/workflows/`; `wyd-ops/`
> Revisado em: 2026-12-06

**Estado:** aceito (2026-12-06) — ratifica a árvore atual; sucede o `ADR-OPS-0013` (rejeitado).

**Implementação:** [#417](https://github.com/lucascantarelli/wyd/issues/417)

## Contexto

O `ADR-OPS-0013` rejeitou a divergência do `ADR-0028` do legado: não há `apps/`, a CLI de captura
mora em `wyd-client/tools/` e a operação fica em `wyd-ops/`. A rejeição deixou uma pergunta aberta —
se a árvore atual seria ratificada — e essa pergunta foi respondida pelo dono em 2026-12-06
(`GOV-06`): a árvore existente é a árvore em vigor.

A árvore não é suposição; é o que os manifests e o código contêm (`V`, 2026-12-06):

| Fato | Medição |
|---|---|
| Workspace Cargo | `Cargo.toml` na raiz com **11 membros** — os 10 crates de `crates/` e `wyd-client/tools`; `default-members` exclui `wyd-launcher-ui`; um `Cargo.lock` e um `rust-toolchain.toml` |
| Produtos | `crates/wyd-admin`, `wyd-bots`, `wyd-core`, `wyd-db`, `wyd-launcher`, `wyd-launcher-ui`, `wyd-net`, `wyd-protocol`, `wyd-server` e `wyd-sim` |
| CLI de captura | pacote `wyd-captura` em `wyd-client/tools/`, com `version.workspace = true`, testado pelo job `cli / wyd-client` do CI |
| Imagens e operação | **5 Dockerfiles** em `wyd-ops/` (`wyd-admin`, `wyd-db`, `wyd-docs`, `wyd-portal`, `wyd-server`), scripts de CI, gate e `deny.toml` no mesmo dono |
| Compose | `docker-compose.yml` na raiz, com `docker-compose.override.yml` e `docker-compose.dev.yml`; o base consome imagem publicada e **não** tem `build:` |
| CI | `.github/workflows/` orquestra; `.github/actions/` tem as actions compostas; a lógica é do CLI `wyd-ops` |
| `apps/` | ausente (`test -d apps` falha) |

O `ADR-OPS-0001` já sustenta o workspace único. O que faltava era declarar que a árvore descrita
acima é a decisão vigente, e não um estado provisório à espera de outra pasta.

## Decisão

A árvore atual é ratificada como a árvore de deploy e infraestrutura da `0.1.0`:

1. **Workspace único na raiz.** `Cargo.toml`, `Cargo.lock` e `rust-toolchain.toml` na raiz; os
   produtos ficam em `crates/` e a CLI de captura em `wyd-client/tools/`, ambos como membros.
2. **Sem `apps/`.** Não há pasta `apps/` para crate, script ou ferramenta; recriá-la reabre a
   divergência que o `ADR-OPS-0013` rejeitou.
3. **`wyd-ops/` é dono da operação.** Os cinco Dockerfiles, os scripts de CI, o gate, o `deny.toml` e
   o ambiente Python do CLI vivem em `wyd-ops/`.
4. **Compose na raiz.** `docker-compose.yml`, `docker-compose.override.yml` e `docker-compose.dev.yml`
   ficam na raiz porque o `docker compose` os procura no diretório de trabalho; o base não constrói,
   o build local é opt-in (`override`/`dev`).
5. **CI em `.github/`.** Workflows em `.github/workflows/` e actions compostas em `.github/actions/`;
   a regra e a coleta ficam no CLI `wyd-ops`, não duplicadas no YAML.
6. **Produção fora da `0.1.0`.** VPS, contrato, backup e deploy de produção não entram neste marco; o
   `ADR-OPS-0002` vale a partir da `1.1.0`.
7. **`ADR-OPS-0013` fica rejeitado e superado.** Esta ADR é o sucessor; o índice OPS e a página do
   `0013` apontam para cá.

## Consequências

- **Positivas:** uma árvore só, um `Cargo.lock`, versão e dependências herdadas; um dono claro para
  imagem, Compose e gate; o CI não duplica regra que o CLI já tem; a CLI de captura é testada como
  pacote do workspace.
- **Negativas/custos:** `wyd-client/tools` fica fora de `crates/`, então o layout e o CI precisam da
  exceção declarada; o Compose na raiz é exigência da ferramenta, não uma segunda árvore; produto novo
  entra em `members` e no gate, não em uma pasta nova.
- **O que muda nos outros sistemas:** `wyd-client` mantém a CLI como ferramenta do sistema;
  `wyd-ops` mantém a operação; nenhum contrato de fio ou schema muda.
- **O que não autoriza:** provisionar VPS, publicar imagem, criar deploy ou tratar produção como
  parte da `0.1.0`.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Recriar `apps/` com um lockfile por produto | contraria o `ADR-OPS-0001` e o `ADR-OPS-0013`; duplica lock, toolchain e CI |
| Mover `wyd-captura` para `crates/` | o dono da ferramenta é o `wyd-client`; `crates/` é pasta de produto, não de ferramenta de sistema |
| Dockerfiles por crate | o dono da imagem é o `wyd-ops`; o contexto de build é a raiz, não o crate |
| Compose dentro de `wyd-ops/` | o Compose resolve a partir do diretório de trabalho; mover forçaria `-f` em todo comando e criaria duas árvores |
| Manter a árvore sem decisão | é o estado que o `GOV-06` encerrou; sem ratificação, a rejeição do `0013` deixaria a árvore sem ADR |

## Como verificar

```bash
# 1. não existe apps/
test -d apps && echo "apps/ existe" || echo "sem apps/"

# 2. workspace único e CLI no dono
grep -n 'wyd-client/tools' Cargo.toml
test -f Cargo.lock
test ! -f wyd-client/tools/Cargo.lock
grep -n 'name = "wyd-captura"' wyd-client/tools/Cargo.toml

# 3. cinco Dockerfiles, todos em wyd-ops/
find wyd-ops -maxdepth 1 -name '*Dockerfile' | sort
find . -maxdepth 2 -name 'Dockerfile*' -not -path './wyd-ops/*' -not -path './deprecated/*' -not -path './target/*' -not -path './wyd-client/tools/target/*'

# 4. o Compose base não constrói
grep -n '^ *build:' docker-compose.yml && echo "build no base" || echo "base sem build"

# 5. CI e gate
test -f .github/workflows/ci.yml
test -d .github/actions
make gate-fast
```

O resultado esperado é: `sem apps/`; `wyd-client/tools` em `Cargo.toml`; nenhum `Cargo.lock` em
`wyd-client/tools/`; **5** Dockerfiles em `wyd-ops/` e nenhum fora dele; `base sem build`; e
`make gate-fast` com PASS.

## Referências

- `ADR-OPS-0013` — rejeitado; alternativa do `apps/` e contexto da CLI.
- `ADR-OPS-0001` — workspace Cargo único, toolchain e versões.
- `ADR-OPS-0002` — hospedagem de produção, válida a partir da `1.1.0`.
- `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md` §2–§3 — onde cada artefato mora.
- `Cargo.toml`, `docker-compose*.yml`, `.github/workflows/ci.yml` e `wyd-ops/` — a árvore medida.
- Issue [#417](https://github.com/lucascantarelli/wyd/issues/417) — implementação e critérios de aceite.
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.1.
