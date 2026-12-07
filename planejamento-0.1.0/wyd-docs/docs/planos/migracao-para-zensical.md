> Pergunta: "como o site saiu do MkDocs 2.0 para o Zensical, o que mudou, o que foi validado e o que falta?"
> Público: quem mantém o site, o gate e a documentação publicada
> Dono: equipe do wyd-docs
> Base: `wyd-docs/zensical.toml`; `wyd-ops/src/wyd_ops/docs/build.py`; `wyd-ops/src/wyd_ops/gate/checks/links.py`
> Revisado em: 2026-12-06

**Estado:** proposto (2026-12-06)

O site passou a ser montado pelo **Zensical** em 2026-12-06, no lugar do `mkdocs 2.0.dev6`. O
conteúdo publicado não foi reescrito para caber na ferramenta nova: as 302 páginas que já existiam
montaram sem um único aviso no primeiro build (`V`: `zensical 0.1.5`, `strict = true`, 2026-12-06).
Esta página registra o estado anterior, a decisão, as fases, a validação e o que fica em aberto —
inclusive a ratificação, que **não** aconteceu aqui.

## 1. Estado anterior (medido em 2026-11-19, `V`)

| Fato | Medição |
|---|---|
| gerador | `mkdocs==2.0.dev6`, pré-release sem data de versão estável |
| configuração | nenhuma: o CLI aborta se encontrar `mkdocs.yml` |
| plugin, tema, modo estrito | não existem; o pacote traz um único `theme/base.html` |
| tema do projeto | `base.html`, `estilo.css`, `site.js` e `mermaid.js` escritos à mão |
| navegação | gerada por código em `build.py`, com catálogo de rótulos em português |
| Markdown | sem admonition, sem abas, sem `attr_list`, sem `md_in_html` |
| validação | só o gate `links.py`, depois do build |
| Windows | não rodava (`PosixPath`); o build era sempre em container Linux |

Custo real desse arranjo: cada recurso editorial era código do projeto. O convenções de 2026-11-19
proibia `!!!`, aba, `attr_list`, grade e ícone **porque a ferramenta não renderizava** — não porque o
time tivesse decidido contra. O gate tinha uma lista de sintaxe proibida enorme para defender essa
limitação.

## 2. O que o Zensical muda (medido em 2026-12-06, `V`)

| Recurso | Antes | Agora |
|---|---|---|
| configuração | nenhuma | `wyd-docs/zensical.toml`, versionado e validado por `make layout` |
| tema | template + CSS + JS próprios | tema embutido, com paleta da marca em `wyd-css` |
| navegação | gerada em Python | automática a partir da árvore de Markdown |
| busca | filtro de links no cliente | índice real (`search.json`), com sugestão e realce |
| Markdown | GFM reduzido | admonition, abas, detalhe, `attr_list`, ícones, emoji, notas, definições, tarefas |
| diagramas | Mermaid no cliente, 31 páginas | Mermaid nativo do tema, com cor no claro e no escuro |
| avisos | `> [!TIPO]` injetado por JS | `pymdownx.quotes` com `callouts = true`, portátil para o GitHub |
| validação | só o gate, depois do build | `strict = true`: link e âncora reprovam o próprio build |
| Windows | build só em Linux | build roda no host, em ~23 s |

O ganho que importa não é visual: **a documentação passou a validar no build**. Um link para página
inexistente ou âncora renomeada aborta a montagem, antes de qualquer publicação.

## 3. Decisões tomadas

1. **Configuração única e versionada.** `wyd-docs/zensical.toml` é a fonte de tema, Markdown, busca e
   validação. Nada de configuração gerada por código.
2. **Build continua com área de trabalho isolada.** `build.py` copia `docs/` para `.build/docs`,
   acrescenta os stubs de `redirects.tsv` e publica em `site/`. A fonte nunca é editada pelo build, e
   o `site/` antigo só é trocado depois que o build passa. A publicação é **por sobrescrita**
   (2026-12-06): o build novo entra sobre o diretório existente e só os arquivos que sobraram do
   build anterior são removidos. Apagar `site/` antes de copiar falhava com `WinError 32` quando um
   servidor de prévia estava com a pasta aberta; e um arquivo antigo preso por outro processo não
   derruba a montagem — ele aparece no resumo como `N arquivo(s) antigo(s) em uso` (`V`, 2026-12-06).
3. **Tema próprio sai.** `wyd-docs/tema/` foi removido; o que é do projeto virou
   `wyd-docs/docs/assets/stylesheets/wyd.css` (paleta e cartões), carregado por `extra_css`.
4. **Aviso continua no formato do GitHub.** `> [!NOTE]` é portátil para PR, issue e editor; o
   `!!! note` do Material fica disponível para quando o aviso precisa de título e aninhamento.
5. **Sintaxe superada, não sintaxe proibida.** O gate deixou de reprovar `!!!`, aba, `attr_list`,
   grade e ícone — todos renderizam agora. Passou a exigir o cabeçalho `> Pergunta:` + `**Estado:**`
   em página de sistema. A checagem do marcador `<div class="cartoes">` saiu em 2026-12-06, junto com
   o tema: era regra sobre uma classe que não existe mais no repositório.
6. **Link absoluto do build é resolvido pelo gate.** O `site_url` publica em `/wyd/`, e o Zensical
   emite `href` absoluto a partir desse prefixo. O check `links` descarta o prefixo antes de procurar
   o arquivo, em vez de o build reescrever URL.
7. **Nada de plugin de terceiro na primeira fase.** Busca, tags e minify nativos entram quando houver
   conteúdo que os use; instalar plugin antes é dívida sem uso.

## 4. Fases da migração

| Fase | Entrega | Validação | Estado |
|---|---|---|---|
| 1. Provar compatibilidade | build das 302 páginas existentes com `strict` | `No issues found`, 0 link quebrado | feito em 2026-12-06 |
| 2. Trocar o pipeline | `build.py`, `zensical.toml`, dependência no `pyproject.toml`, `uv.lock` | `wyd-ops docs build` passa e publica `site/` | feito |
| 3. Alinhar o gate | navegação `md-sidebar--primary`, base do `site_url`, cabeçalho e sintaxe superada | `gate check links` verde e testes do domínio | feito |
| 4. Padronizar a escrita | convenções dos três sistemas, catálogo de exemplos, índices com cartões | `make gate-fast` verde | feito |
| 5. Ratificar | ADR ou norma do `wyd-docs` aceitando a troca | decisão registrada com dono e data | **aberto** |

A fase 5 é a única pendente: esta página é `proposto` de propósito. O código já roda no Zensical; o
que falta é o ato de aceite, que pertence ao dono da documentação e não ao autor da migração.

## 5. O que foi validado, e como repetir

```bash
uv run --project wyd-ops wyd-ops docs build                    # build estrito + publicação
uv run --project wyd-ops wyd-ops gate check links --root .      # link, âncora, navegação, cabeçalho
make gate-fast                                                  # 17 domínios, sem build
```

| Verificação | Resultado em 2026-12-06 |
|---|---|
| build estrito das 302 páginas existentes | `No issues found` |
| build depois do catálogo de exemplos | 303 páginas, 0 aviso |
| `gate check links` | PASS, 304 páginas de site e 303 fontes |
| testes do build e do domínio `links` | 42 casos verdes |
| `rgba`/cartões/abas/ícones no HTML gerado | presentes em `index.html` e `contribuir/exemplos` |

O número de páginas do site é o de `wyd-docs-0.1.0.md` §9.1; os valores acima são a medição da
migração, não uma segunda fonte.

## 6. Riscos e o que vigia

| Risco | Mitigação |
|---|---|
| Zensical ainda é 0.1.x e muda API | versão fixada no `uv.lock`; atualizar é decisão registrada, não `uv lock --upgrade` |
| plugin de terceiro não suportado | nenhum plugin externo na primeira fase; só o que o tema implementa |
| link absoluto quebrar no Pages por prefixo | base do `site_url` lida do `zensical.toml` pelo gate, com teste |
| página nova sem cabeçalho | o check `links` reprova página de sistema sem `> Pergunta:` + `**Estado:**` |
| sintaxe antiga voltar por copiar e colar | catálogo de exemplos é a referência; `<div class="cartoes">` reprova |
| busca pior que a do Material | índice nativo com sugestão e realce; medir quando o conteúdo crescer |

## 7. O que fica fora, de propósito

- **Tags e blog**: exigem `tags:` no front matter de cada página; sem uso, é metadado morto.
- **Minify de HTML**: economiza bytes e esconde erro de markup; entra só com medição.
- **Versionamento de site (mike)**: a `0.1.0` ainda não tem release; versionar agora criaria a
  expectativa que o rótulo `0.1.0` evita.
- **Tema `classic`**: preserva a aparência do Material antigo; aqui a aparência antiga era do tema
  próprio, não do Material.
- **Conversão de 302 páginas para front matter**: o cabeçalho `> Pergunta:` é o contrato já validado
  pelo gate e pelo censo; trocar por YAML agora quebraria as duas verificações sem ganho.
