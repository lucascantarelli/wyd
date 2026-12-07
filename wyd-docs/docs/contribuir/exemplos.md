> Pergunta: "que recurso de escrita esta documentação usa, com que sintaxe e quando vale a pena?"
> Público: quem escreve ou revisa páginas publicadas
> Dono: equipe do wyd-docs
> Base: `wyd-docs/zensical.toml`; `convencoes.md`
> Revisado em: 2026-12-06

**Estado:** aceito (2026-12-06)

# Exemplos — o catálogo do que a página pode usar

Esta é a página viva da escrita: cada recurso aparece com a sintaxe e uma frase dizendo **quando**
ele resolve. A regra de forma continua em [convenções](../sistemas/wyd-docs/convencoes.md); aqui é o
exemplo funcionando, que serve de molde e de prova.

> [!TIP] Comece pelo mais simples
> Parágrafo, lista e tabela resolvem a maior parte das páginas. Aviso, abas e diagrama entram quando
> a informação **muda de tipo** — alerta, alternativa ou relação —, não para enfeitar.

## 💬 Avisos: quatro tons, um significado

Use aviso para o que o leitor **não pode perder**: uma regra, um risco, uma decisão. O tipo escolhe
a cor e o ícone; escolher `WARNING` para tudo apaga a diferença.

> [!NOTE] Nota
> Contexto ou explicação que ajuda a entender, mas não bloqueia nenhuma ação.

> [!TIP] Dica
> O caminho mais curto, o atalho ou o hábito que evita retrabalho.

> [!WARNING] Atenção
> O que dá errado se o leitor seguir em frente sem conferir.

> [!CAUTION] Cuidado
> Ação destrutiva ou irreversível: perda de dado, deploy em produção, sobrescrita de arquivo.

A sintaxe é a do GitHub, portátil para PR e issue:

```markdown
> [!NOTE] Título opcional
> Texto do aviso.
```

## 🗂️ Abas: alternativas do mesmo passo

Abas servem para caminhos equivalentes — Windows e Linux, `uv` e `docker` — nunca para esconder
conteúdo que o leitor precisa ler em sequência.

=== "Linux ou macOS"

    ```bash
    uv run --project wyd-ops wyd-ops docs build
    ```

=== "Windows (Git Bash)"

    ```bash
    uv run --project wyd-ops wyd-ops docs build
    ```

## 🧜 Diagramas: relação que a tabela não mostra

Um diagrama por relação. Fluxo é `flowchart`; troca entre componentes é `sequenceDiagram`; estado é
`stateDiagram-v2`. Rótulo em português, caixa curta, sem cor manual — o tema aplica a paleta.

```mermaid
flowchart LR
  P["Página no sistema dono"] --> G["gate: forma e link"]
  G --> B["build: strict"]
  B --> S["site publicado"]
```

## 🎨 Ícones e emoji

Ícone marca **tipo de conteúdo** e só aparece em título, cartão ou rótulo. Emoji vai no título da
seção, um por título, nunca no meio da frase.

| Uso | Sintaxe | Exemplo |
|---|---|---|
| ícone Material | `:material-database:` | :material-database: banco |
| ícone Lucide | `:lucide-terminal:` | :lucide-terminal: terminal |
| ícone Octicons | `:octicons-check-16:` | :octicons-check-16: conferido |
| emoji Unicode | direto no texto | 🗄️ 🧪 ⚙️ |

## 🔗 Link, caminho e âncora

| Alvo | Como escrever |
|---|---|
| outra página publicada | link relativo: `[convenções](../sistemas/wyd-docs/convencoes.md)` |
| arquivo interno não publicado | caminho em `code`, sem link: `planejamento-0.1.0/wyd-docs/lacunas.md` |
| seção desta página | âncora: `#avisos-quatro-tons-um-significado` |
| fonte externa | link com o nome do documento, não "clique aqui" |

> [!WARNING] Link para fora de `docs/` reprova
> O gate confere cada link do site gerado. Se o alvo não é publicado, ele vira caminho em `code` —
> trocar por link só para o build passar é o erro que o próprio gate precisa pegar.

## 📊 Tabela: comparar, não listar

| Recurso | Quando usar | Quando evitar |
|---|---|---|
| tabela | comparar 2+ itens por atributo | lista de um item por linha |
| lista | sequência ou conjunto sem atributo comum | quando as colunas se repetem |
| definição | termo e significado | frases longas com vários termos |

## 📝 Notas de rodapé e definições

A fonte externa citada no texto desce para o rodapé e não interrompe a leitura.[^1]

[^1]: Formato de nota de rodapé do Python Markdown; a fonte aparece no fim da página.

Termo
:   Definição curta, na lista de definição (`Termo` e `:   definição`).

## ✅ Tarefas e teclas

- [x] Recurso que o leitor deve conferir
- [ ] Recurso que ainda falta
- Atalho: ++ctrl+shift+p++ para abrir a paleta de comandos.

## 🃏 Cartões: índice com destino

Cartão é para **navegação**, não para texto corrido: cada cartão leva a uma pasta com 4+ páginas.

<div class="grid cards" markdown>

-   :material-file-document-check:{ .lg .middle } **Forma da página**

    ---

    Cabeçalho, estado, evidência e o que reprova uma publicação.

    [:octicons-arrow-right-24: Convenções](../sistemas/wyd-docs/convencoes.md)

-   :material-account-edit:{ .lg .middle } **Processo de autoria**

    ---

    Teto de páginas, gate, PR e pedido de revisão.

    [:octicons-arrow-right-24: Guia do autor](../sistemas/wyd-docs/guia-autor/index.md)

</div>

## 💻 Código: comando que o leitor executa

Toda cerca declara a linguagem; comando copiável não tem `$` nem saída inventada.

```bash
uv run --project wyd-ops wyd-ops gate fast
```

```python
def pagina_publicada(caminho: str) -> bool:
    """Exemplo de bloco com realce e número de linha."""
    return caminho.startswith("docs/")
```

## ✍️ Linguagem: clara e inclusiva

| Em vez de | Escreva |
|---|---|
| "o usuário deve" | "quem usa a página deve" / "você deve" |
| "o desenvolvedor" (como se houvesse um só) | "quem desenvolve" |
| "simplesmente rode" | "rode o comando abaixo" |
| "óbvio", "fácil" | diga o passo e o resultado esperado |
| "ele/ela" para pessoa genérica | segunda pessoa ("você") ou voz ativa sem sujeito |

Frase curta, voz ativa e exemplo concreto valem mais que adjetivo. "Rápido" sem medida não é
afirmação: diga o número e a data da medição.

## 🚫 O que não entra na página

- Placeholder: `TODO`, "em construção", seção vazia, tabela "a preencher".
- Índice escrito à mão no topo: a navegação e o sumário já o geram.
- Segredo, DSN, token, hash ou dado de jogador — nem em exemplo, nem em log citado.
- Número sem fonte e data.
- Conteúdo de domínio copiado do sistema dono em vez de publicado nele.
