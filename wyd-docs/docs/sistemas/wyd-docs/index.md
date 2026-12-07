> Pergunta: "o que é o site oficial da documentação e como ele é montado?"
> Público: Desenvolvedor novo
> Dono: equipe do wyd-docs
> Base: —
> Revisado em: 2026-11-25

**Estado:** proposto (2026-11-19)

O `wyd-docs` publica a documentação oficial da `0.1.0` como site estático em **Zensical**
(`V`: `zensical 0.1.5`, build estrito do site inteiro em 2026-12-06). Ele não escreve conteúdo de
domínio: monta o site a partir de `wyd-docs/docs/` e publica com verificação própria
(`V`, 2026-12-06: o build passou com 302 páginas e nenhum aviso; total e censo em
`wyd-docs-0.1.0.md` §9.1).

**Superado em 2026-12-06:** até 2026-11-19 o site rodava em **MkDocs 2.0** (`2.0.dev6`, pré-release)
com tema próprio, porque aquela versão não tinha plugin, tema, configuração de Markdown nem modo
estrito. A troca para o Zensical aposenta o tema e a navegação gerada em código.

> [!ABSTRACT] Regra que vale para todo o site
> A página é escrita no sistema dono e publicada como está. O site não edita, não resume e não
> reescreve link: se a publicação precisa de correção, a correção é no arquivo de origem.

## O que o site tem

| Peça | Onde |
|---|---|
| versão fixada da ferramenta | `wyd-ops/pyproject.toml` |
| configuração do site: tema, cores, Markdown, busca e `strict` | `wyd-docs/zensical.toml` |
| identidade visual sobre o tema | `wyd-docs/docs/assets/stylesheets/wyd.css` |
| montagem: cópia da fonte, stubs de redirect e publicação | `wyd-ops/src/wyd_ops/docs/build.py` |
| gate de link, âncora, navegação, título, cabeçalho e sintaxe | `wyd-ops/src/wyd_ops/gate/checks/links.py` |
| página inicial, catálogo de exemplos e guia do autor | `wyd-docs/docs/` |

O caminho de uma página até o leitor:

```mermaid
flowchart LR
  A["docs/sistemas/<sistema>/pagina.md"] --> B[".build/docs<br/>cópia + stubs"]
  B --> C["zensical build<br/>strict"]
  C --> D["site/<br/>HTML + search.json"]
  D --> E["gate links<br/>href, âncora, navegação"]
```

## Em que fase o site está

A ordem de produção é do plano diretor (`wyd-docs-0.1.0.md` §9) e o critério de saída da fase 4 é do
mapa do sistema (`roadmap-fase-3-para-4.md`); nenhum dos dois é publicado, e esta página aponta para
eles sem repetir fase nem critério.

O estado cruzado de planejamento e código de todos os projetos está no
`mapa de gaps` (`planejamento-0.1.0/wyd-docs/docs/planos/mapa-de-gaps.md`).

## O que o Zensical entrega sem código do projeto

**Superado em 2026-12-06.** A seção anterior media o `mkdocs 2.0.dev6`, que não tinha `mkdocs.yml`,
plugin, tema embutido, configuração de Markdown nem modo estrito; cada ausência era suprida por
código do projeto (tema próprio, navegação gerada, catálogo de rótulos). Nada disso existe mais.

| Recurso | Onde é configurado |
|---|---|
| tema, navegação, sumário, busca e tema claro/escuro | `wyd-docs/zensical.toml` |
| validade de link e âncora, com build que aborta | `strict = true` e `[project.validation]` |
| admonition, abas, detalhe, ícones, emoji, notas e definições | `[project.markdown_extensions]` |
| diagramas Mermaid no tema claro e no escuro | cerca `mermaid` em `pymdownx.superfences` |
| avisos no formato do GitHub, portáteis para PR | `pymdownx.quotes.callouts` |
| redirect de página movida | `redirects.tsv`, lido pela montagem |

O `mkdocs.yml` continua não existindo: a configuração do site é `zensical.toml`, e o gate confere
que ele está versionado (`make layout`).

## O que o site não publica

Plano diretor, `lacunas.md`, `src/`, `tests/`, `prompts/` e `skills/` ficam fora; a regra completa,
com origem e destino de cada pasta, é a de `wyd-docs-0.1.0.md` §3.

O teto de páginas e o gate são do plano diretor (`wyd-docs-0.1.0.md`); as decisões pendentes têm
dono e estado em `lacunas.md` §1.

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

### planos

- `wyd-docs — métrica do site` (`planejamento-0.1.0/wyd-docs/docs/planos/metricas.md`)
- `plano-de-testes` (`planejamento-0.1.0/wyd-docs/docs/planos/plano-de-testes.md`)

### roadmap

- `index` (`planejamento-0.1.0/wyd-docs/docs/roadmap/index.md`)
- `roadmap` (`planejamento-0.1.0/wyd-docs/docs/roadmap/roadmap.md`)

### specs

- `requisitos` (`planejamento-0.1.0/wyd-docs/docs/specs/requisitos.md`)
