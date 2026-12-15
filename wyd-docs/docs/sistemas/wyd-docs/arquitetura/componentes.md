> Pergunta: "quais unidades de código o `wyd-docs` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-docs`
> Dono: equipe do wyd-docs

**Estado:** proposto.

## `montagem`

- **Responsabilidade:** publicar `wyd-docs/docs/` com o Zensical.
- **API:** `make doc-build` (`zensical build --clean --strict`).
- **Invariantes:** caminho relativo preservado; nenhum conteúdo interno publicado; publica só `wyd-docs/docs/` — `planejamento-0.1.0/` não entra no build.
- **Depende de:** `wyd-docs/docs/`, `wyd-docs/zensical.toml`.
- **Testes:** build estrito do site.
- **Risco:** alto — é a fonte do site.

## `tema`

- **Responsabilidade:** tema, cores, busca e claro/escuro.
- **API:** `wyd-docs/zensical.toml` e `wyd-docs/docs/assets/stylesheets/wyd.css`.
- **Invariantes:** a configuração é do Zensical.
- **Depende de:** Zensical 0.1.x.
- **Testes:** build estrito.
- **Risco:** médio.

## `publicacao`

- **Responsabilidade:** workflow de CI e GitHub Pages.
- **API:** `.github/workflows/ci.yml` (job `imagem-docs`) e `.github/workflows/pages.yml`.
- **Invariantes:** permissões mínimas; publicação só de `develop`.
- **Depende de:** `make doc-build`.
- **Testes:** build + publicação no CI.
- **Risco:** alto — é a publicação.

## `redirects`

- **Responsabilidade:** mapa origem → destino em `redirects.tsv`.
- **API:** `wyd-docs/redirects.tsv`.
- **Invariantes:** redirect obrigatório ao renomear; origem duplicada reprova na revisão.
- **Depende de:** build estrito.
- **Testes:** redirect válido/inválido.
- **Risco:** baixo.

## `metricas`

- **Responsabilidade:** definição e coleta da métrica do site (páginas, fontes, estado).
- **API:** `planejamento-0.1.0/wyd-docs/docs/planos/metricas.md`.
- **Invariantes:** uma fonte, um dono; números citados por seção.
- **Depende de:** revisão.
- **Testes:** métrica reproduzível.
- **Risco:** baixo.

## Árvore de código e de teste

```text
wyd-docs/
├── docs/ # páginas publicadas
├── zensical.toml # tema, Markdown, busca e strict
├── pyproject.toml # projeto uv do site
├── uv.lock
└── redirects.tsv
```

*Página de arquitetura. Não há pacote Python do projeto para o site; o build é o Zensical.*
