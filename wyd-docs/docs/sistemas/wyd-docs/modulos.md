# Módulos do `wyd-docs` — detalhamento

> Pergunta: "o que cada módulo do `wyd-docs` entrega, suas interfaces, dependências, testes, segurança, monitoramento e DoD?"
> Público: Desenvolvimento
> Dono: `wyd-docs`
> Base: `docs/arquitetura/componentes.md`; `docs/specs/requisitos.md`
> Revisado em: 2026-11-25

**Estado:** proposto (2026-11-25; módulo `gate` implementado em 2026-11-26).

## Módulos

### montagem
- **Objetivo:** montar `.build/docs/` a partir de `wyd-docs/docs/` e gerar navegação.
- **Escopo:** `wyd-ops/src/wyd_ops/docs/build.py`.
- **Interfaces:** build.
- **Dependências:** sistemas.
- **Testes:** caminho relativo preservado; sem conteúdo interno.
- **Segurança:** sem conteúdo interno publicado.
- **Monitoramento:** n/a.
- **DoD:** build gera `.build/docs/`.

### gate
- **Objetivo:** orquestrar `full`, `fast` e `check` com resumo curto e `--json`.
- **Escopo:** `wyd-ops/src/wyd_ops/cli.py`, `wyd-ops/src/wyd_ops/gate/workspace.py`, `Makefile` (`make doc-build`).
- **Interfaces:** pass/fail e JSON; detalhes sob demanda.
- **Dependências:** site gerado no full; checks nativos no fast.
- **Testes:** um teste por domínio em `wyd-ops/tests/gate/checks/test_lacunas.py` e irmãos; `make test-gate`.
- **Segurança:** n/a.
- **Monitoramento:** n/a.
- **DoD:** gate verde.

### checks
- **Objetivo:** regras de layout, links, alvos, lacunas, contagens, censos, capacidades, hoje, skills e workflows; `_texto.py` guarda a leitura comum (linha lógica, frase e isenção por data).
- **Escopo:** `wyd-ops/src/wyd_ops/gate/checks/*.py`.
- **Interfaces:** pass/fail.
- **Dependências:** `Workspace` compartilhado.
- **Testes:** fixtures por domínio em `wyd-ops/tests/gate/fixtures_lacunas.py` e irmãos.
- **Segurança:** n/a.
- **Monitoramento:** n/a.
- **DoD:** gate verde.

### tema
- **Objetivo:** tema Jinja (base.html, estilo.css, site.js, mermaid.js).
- **Escopo:** templates + assets.
- **Interfaces:** renderização.
- **Dependências:** MkDocs 2.0.dev6.
- **Testes:** claro/escuro.
- **Segurança:** n/a.
- **Monitoramento:** n/a.
- **DoD:** tema próprio.

### publicacao
- **Objetivo:** workflow de CI e GitHub Pages.
- **Escopo:** `.github/workflows/ci.yml` (job `gate-docs`), `.github/workflows/pages.yml`, `.github/actions/docs-check/`.
- **Interfaces:** push.
- **Dependências:** wyd-ops.
- **Testes:** build + verificação no CI.
- **Segurança:** permissões mínimas.
- **Monitoramento:** status de publicação.
- **DoD:** rollback validado.

### redirects
- **Objetivo:** mapa origem → destino.
- **Escopo:** `redirects.tsv`.
- **Interfaces:** stub de redirect.
- **Dependências:** `wyd-ops/src/wyd_ops/gate/checks/links.py`.
- **Testes:** redirect válido/inválido.
- **Segurança:** n/a.
- **Monitoramento:** n/a.
- **DoD:** origem duplicada reprova.

### metricas
- **Objetivo:** definição e coleta da métrica do site.
- **Escopo:** `docs/planos/metricas.md`.
- **Interfaces:** número reproduzível.
- **Dependências:** `wyd-ops/src/wyd_ops/gate/checks/contagens.py`.
- **Testes:** métrica reproduzível.
- **Segurança:** n/a.
- **Monitoramento:** n/a.
- **DoD:** uma fonte, um dono.
