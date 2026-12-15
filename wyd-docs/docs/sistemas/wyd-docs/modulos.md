# Módulos do `wyd-docs` — detalhamento

> Pergunta: "o que cada módulo do `wyd-docs` entrega, suas interfaces, dependências, testes, segurança, monitoramento e DoD?"
> Público: Desenvolvimento
> Dono: `wyd-docs`

**Estado:** proposto.

## montagem
- **Objetivo:** publicar `wyd-docs/docs/` com o Zensical.
- **Escopo:** `wyd-docs/zensical.toml` e `make doc-build`.
- **Interfaces:** build estrito; link e âncora reprovam.
- **Dependências:** sistemas e páginas de `wyd-docs/docs/`.
- **Testes:** `make doc-build` verde.
- **Segurança:** nenhum conteúdo interno publicado.
- **Monitoramento:** n/a.
- **DoD:** site gerado em `wyd-docs/site/`.

## tema
- **Objetivo:** tema, cores, busca e claro/escuro.
- **Escopo:** `wyd-docs/zensical.toml` e `wyd-docs/docs/assets/stylesheets/wyd.css`.
- **Interfaces:** configuração do Zensical.
- **Dependências:** Zensical 0.1.x.
- **Testes:** build estrito.
- **Segurança:** n/a.
- **Monitoramento:** n/a.
- **DoD:** tema aplicado no site publicado.

## publicacao
- **Objetivo:** workflow de CI e GitHub Pages.
- **Escopo:** `.github/workflows/ci.yml` (job `imagem-docs`) e `.github/workflows/pages.yml`.
- **Interfaces:** push em `develop` e dispatch.
- **Dependências:** `make doc-build`.
- **Testes:** build + publicação no CI.
- **Segurança:** permissões mínimas.
- **Monitoramento:** status da publicação.
- **DoD:** Pages publica `develop`.

## redirects
- **Objetivo:** mapa origem → destino em `redirects.tsv`.
- **Escopo:** `wyd-docs/redirects.tsv`.
- **Interfaces:** redirect de página renomeada.
- **Dependências:** build estrito.
- **Testes:** link e redirect válidos.
- **Segurança:** n/a.
- **Monitoramento:** n/a.
- **DoD:** origem duplicada reprova na revisão.

## metricas
- **Objetivo:** definição e coleta da métrica do site.
- **Escopo:** `planejamento-0.1.0/wyd-docs/docs/planos/metricas.md`.
- **Interfaces:** número reproduzível.
- **Dependências:** revisão.
- **Testes:** métrica reproduzível.
- **Segurança:** n/a.
- **Monitoramento:** n/a.
- **DoD:** uma fonte, um dono.
