# WYD 0.1.0 — documentação oficial

**A reimplementação do WYD2 em Rust, PostgreSQL e Next.js.** Este site publica a documentação
oficial da `0.1.0`, sistema por sistema, para quem constrói, opera e testa o projeto.

> [!NOTE] Estado do projeto
> Planejamento com código em construção. Nenhuma página é promessa de release: o estado de cada
> documento aparece no cabeçalho dele (`proposto`, `aceito`).

## 🚪 Por onde entrar

<div class="grid cards" markdown>

-   :material-account-hard-hat:{.lg.middle } **Quero contribuir**

    ---

    O caminho de quem vai escrever uma página, os seis passos do fluxo e onde cada pergunta é
    respondida.

    [:octicons-arrow-right-24: Começar](contribuir/index.md)

-   :material-palette-swatch:{.lg.middle } **Quero ver exemplos**

    ---

    O catálogo vivo do que a página pode usar: avisos, abas, diagramas, ícones, tabelas, notas e
    cartões — cada recurso com o exemplo e a regra.

    [:octicons-arrow-right-24: Ver exemplos](contribuir/exemplos.md)

-   :material-book-open-page-variant:{.lg.middle } **Quero entender o site**

    ---

    Como a documentação é montada, validada e publicada, e quais são as convenções editoriais.

    [:octicons-arrow-right-24: Abrir o guia](sistemas/wyd-docs/index.md)

-   :material-map-search:{.lg.middle } **Quero me localizar**

    ---

    O mapa que separa a documentação comum do que é específico de cada sistema.

    [:octicons-arrow-right-24: Abrir o mapa](contribuir/mapa-da-documentacao.md)

</div>

## 🧱 Como o site é montado

O site roda em **Zensical**, o gerador estático do time do Material for MkDocs, com uma única
configuração versionada em `wyd-docs/zensical.toml`. A fonte é `wyd-docs/docs/`: cada página mora na
pasta do sistema dono e é publicada como está.

```mermaid
flowchart LR
  A["wyd-docs/docs/<br/>páginas por sistema"] --> B["zensical.toml<br/>tema, Markdown e validação"]
  B --> C["zensical build<br/>strict: link e âncora"]
  C --> D["wyd-docs/site<br/>HTML, busca e sitemap"]
  D --> E["imagem do CI<br/>e Pages"]
```

| Peça | Onde | O que faz |
|---|---|---|
| configuração | `wyd-docs/zensical.toml` | tema, cores, Markdown permitido, busca e `strict` |
| identidade visual | `wyd-docs/docs/assets/stylesheets/wyd.css` | paleta da marca sobre o tema |
| montagem | `wyd-ops/src/wyd_ops/docs/build.py` | prepara a área de trabalho e publica em `site/` |
| gate do site | `wyd-ops/src/wyd_ops/gate/checks/links.py` | link, âncora, navegação, cabeçalho e sintaxe |
| autoria | [`contribuir`](contribuir/index.md) | forma, processo e veredito de cada página |

O `planejamento-0.1.0/` (dashboards, lacunas, roadmap, planos e specs) não é publicado: é a fonte de
planejamento, preservada no repositório.

## 🗺️ Sistemas

| Sistema | Responsabilidade | Documentação |
|---|---|---|
| [`wyd-protocol`](sistemas/wyd-protocol/index.md) | pacotes CPSock, opcodes, offsets, goldens | aberta |
| [`wyd-net`](sistemas/wyd-net/index.md) | transporte async, sessão, rate-limit, hardening | inicial |
| [`wyd-core`](sistemas/wyd-core/index.md) | tick, ECS, combate, cena, IA | inicial |
| [`wyd-server`](sistemas/wyd-server/index.md) | composição do servidor; um processo por canal | inicial |
| [`wyd-sim`](sistemas/wyd-sim/index.md) | fórmulas, curvas e simulações determinísticas | inicial |
| [`wyd-db`](sistemas/wyd-db/index.md) | PostgreSQL 17, migrations, repositórios, filas | em andamento |
| [`wyd-admin`](sistemas/wyd-admin/index.md) | administração, HTTP/JSON interno, staff | inicial |
| [`wyd-portal`](sistemas/wyd-portal/index.md) | portal Next.js: site, login, cadastro, BFF | inicial |
| [`wyd-launcher`](sistemas/wyd-launcher/index.md) | launcher Tauri: patch, manifesto, serverlist/itemlist | inicial |
| [`wyd-client`](sistemas/wyd-client/index.md) | patches e arquivos de configuração do cliente | inicial |
| [`wyd-bots`](sistemas/wyd-bots/index.md) | bots de QA, carga e convivência | inicial |
| [`wyd-docs`](sistemas/wyd-docs/index.md) | este site: montagem, publicação e padrão editorial | aberto |
| [`wyd-ops`](sistemas/wyd-ops/index.md) | CI, imagens, deploy, ambientes, monitoramento | inicial |

## ▶️ Rodar localmente

```bash
uv run --project wyd-ops wyd-ops docs build     # monta o site em wyd-docs/site
make doc-build                                  # monta o site; link e âncora validados
uv run --project wyd-ops zensical serve -f wyd-docs/zensical.toml   # prévia com recarga
docker compose --profile gate run --rm gate     # caminho completo do CI (Linux)
```

> [!TIP] O build valida sozinho
> `strict = true` no `zensical.toml` aborta o build em link quebrado ou âncora inexistente. Se o
> site montou, os links internos resolvem — não existe etapa manual de conferência.

## 🙅 O que este site não publica

Plano diretor, `lacunas.md`, roadmap, planos, specs, `src/`, `tests/`, `prompts/` e `skills/` de cada
sistema continuam internos. `deprecated/` e os arquivos do cliente também ficam fora: são referência
e binário proprietário.

As regras do repositório para agentes e pessoas estão em `AGENTS.md`.
