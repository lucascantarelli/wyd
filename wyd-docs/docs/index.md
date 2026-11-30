# WYD 1.0.0 — documentação oficial

**A reimplementação do WYD2 em Rust, PostgreSQL e Next.js.** Este site publica a documentação
oficial da `1.0.0`, sistema por sistema.

> [!NOTE] Estado do projeto
> Planejamento, sem código de produção. Nenhuma página publicada aqui é promessa de release: o
> estado de cada documento está declarado no cabeçalho dele (`proposto`, `aceito`).

## Sistemas

| Sistema | Responsabilidade | Documentação |
|---|---|---|
| [`wyd-protocol`](sistemas/wyd-protocol/index.md) | pacotes CPSock, opcodes, offsets, goldens | aberta |
| `wyd-net` | transporte async, sessão, rate-limit, hardening | inicial |
| `wyd-core` | tick, ECS, combate, cena, IA | inicial |
| `wyd-server` | composição do servidor; um processo por canal | inicial |
| `wyd-sim` | fórmulas, curvas e simulações determinísticas | inicial |
| [`wyd-db`](sistemas/wyd-db/index.md) | PostgreSQL 17, migrations, repositórios, filas | em andamento |
| `wyd-admin` | administração, HTTP/JSON interno, staff | inicial |
| `wyd-portal` | portal Next.js: site, login, cadastro, BFF | inicial |
| `wyd-launcher` | launcher Tauri: patch, manifesto, serverlist/itemlist | inicial |
| `wyd-client` | patches e arquivos de configuração do cliente | inicial |
| `wyd-bots` | bots de QA, carga e convivência | inicial |
| [`wyd-docs`](sistemas/wyd-docs/index.md) | este site: montagem, publicação e padrão editorial | aberto |
| `wyd-ops` | CI, imagens, deploy, ambientes, monitoramento | inicial |

## Como este site é montado

O site roda em **MkDocs 2.0** (`2.0.dev6`) com **Python 3.15**. O MkDocs 2.0 não tem `mkdocs.yml`,
plugin, tema embutido nem configuração de Markdown: ele converte um diretório de Markdown com um
template Jinja e nada mais. Por isso o projeto tem quatro peças:

| Peça | O que faz |
|---|---|
| `wyd-ops docs build` | copia `wyd-docs/docs/` para `.build/docs`, aplica o tema e gera a navegação |
| `wyd-docs/tema/base.html` | o tema inteiro: topo, navegação, sumário, conteúdo e rodapé |
| `wyd-docs/tema/estilo.css` e `tema/site.js` | apresentação, tema claro e escuro, cópia de código, destaque e avisos |
| `wyd-ops gate full` | o gate: link interno, âncora, navegação, título e regras editoriais |

A fonte de cada página é `wyd-docs/docs/sistemas/<sistema>/`. O `planejamento-1.0.0/` (dashboards,
`lacunas.md`, roadmap, planos, specs) não é publicado.

## Rodar localmente

```bash
uv run --project wyd-ops wyd-ops docs build   # monta o site em wyd-docs/site
uv run --project wyd-ops wyd-ops gate fast    # checks rápidos, sem build
docker compose --profile gate run --rm gate   # caminho completo do CI (Linux)
```

## O que este site não publica

Plano diretor, `lacunas.md`, roadmap, planos, specs, `src/`, `tests/`, `prompts/` e `skills/` de cada
sistema continuam internos. `deprecated/` e os arquivos do cliente também ficam fora: são referência
e binário proprietário.

O ponto de entrada para quem vai escrever é o [guia de contribuição](contribuir/index.md). As regras
do repositório para agentes e pessoas estão em `AGENTS.md`.
