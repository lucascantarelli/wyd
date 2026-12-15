> Pergunta: "o que é o site oficial da documentação e como ele é montado?"
> Público: Desenvolvedor novo
> Dono: equipe do wyd-docs

**Estado:** proposto.

O `wyd-docs` publica a documentação oficial da `0.1.0` como site estático em **Zensical**. Ele não
escreve conteúdo de domínio: monta o site a partir de `wyd-docs/docs/` e publica com verificação
própria (`make doc-build`, com `strict = true`).

> [!ABSTRACT] Regra que vale para todo o site
> A página é escrita no sistema dono e publicada como está. O site não edita, não resume e não
> reescreve link: se a publicação precisa de correção, a correção é no arquivo de origem.

## O que o site tem

| Peça | Onde |
|---|---|
| versão fixada da ferramenta | `wyd-docs/pyproject.toml` |
| configuração do site: tema, cores, Markdown, busca e `strict` | `wyd-docs/zensical.toml` |
| identidade visual sobre o tema | `wyd-docs/docs/assets/stylesheets/wyd.css` |
| montagem e publicação | `make doc-build` (Zensical nativo) |
| verificação de link e âncora | `make doc-build` (`strict = true`) |
| página inicial, catálogo de exemplos e guia do autor | `wyd-docs/docs/` |

O caminho de uma página até o leitor:

```mermaid
flowchart LR
  A["docs/sistemas/<sistema>/pagina.md"] --> B["zensical build<br/>strict"]
  B --> C["site/<br/>HTML + search.json"]
 C --> D["GitHub Pages"]
```

## Em que fase o site está

O estado cruzado de planejamento e código de todos os projetos está em
`planejamento-0.1.0/GAP_INVENTORY.md`; a ordem das fases é do
`planejamento-0.1.0/wyd-ops/docs/planos/planejamento-do-projeto.md`.

## O que o Zensical entrega sem código do projeto

| Recurso | Onde é configurado |
|---|---|
| tema, navegação, sumário, busca e tema claro/escuro | `wyd-docs/zensical.toml` |
| validade de link e âncora, com build que aborta | `strict = true` e `[project.validation]` |
| admonition, abas, detalhe, ícones, emoji, notas e definições | `[project.markdown_extensions]` |
| diagramas Mermaid no tema claro e no escuro | cerca `mermaid` em `pymdownx.superfences` |
| avisos no formato do GitHub, portáteis para PR | `pymdownx.quotes.callouts` |

A configuração do site é `zensical.toml`, versionado no repositório, e `make doc-build` monta o site
com ele.

## O que o site não publica

Plano diretor, `lacunas.md`, `src/`, `tests/`, `prompts/` e `skills/` ficam fora; a montagem é a de
`zensical.toml` mais `make doc-build`.

As decisões pendentes têm dono e estado em `lacunas.md` §1.

## Mapa de páginas

Este mapa garante que toda página de `docs/` seja alcançável a partir deste índice; a pasta dona continua sendo a fonte do conteúdo.

### raiz

- [wyd-docs — convenções editoriais](convencoes.md)
- [Módulos do `wyd-docs` — detalhamento](modulos.md)
- [wyd-docs — critério de revisão](revisao.md)

### arquitetura

- [componentes](arquitetura/componentes.md)

### arquitetura/adr

- [ADR-DOC-0001 — Publicação é ato à parte](arquitetura/adr/adr-doc-0001-publicacao-ato-a-parte.md)
- [ADRs — `wyd-docs`](arquitetura/adr/index.md)

### guia-autor

- [wyd-docs — guia do autor](guia-autor/index.md)

### specs

- `requisitos` (`planejamento-0.1.0/wyd-docs/docs/specs/requisitos.md`)
