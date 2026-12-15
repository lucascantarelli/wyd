> Pergunta: "qual regra de escrita eu procuro?"
> Público: Quem escreve ou revisa página do `wyd-db`
> Dono: equipe do `wyd-db`

**Estado:** proposto.

Esta pasta é o **manual de escrita** da documentação: onde o assunto mora, como a frase é escrita, como se
ilustra, revisa e publica. Ela não substitui o contrato de **leitura** — marcas `V`/`H`/`P`, estados e
cabeçalho são de [`convencoes.md`](../convencoes.md) — nem o molde de cada tipo de página, que é de
`wyd-db-0.1.0.md` §6.

As regras de Markdown, diagrama e link ficam em [`convencoes.md`](../convencoes.md); esta pasta não mantém página própria para esses recursos.

## 1. Mapa dos quatro guias

| Tarefa | Guia | Pergunta | Estado |
|---|---|---|---|
| criar página e pasta | [`estrutura-e-navegacao.md`](estrutura-e-navegacao.md) | onde este assunto mora? | escrito |
| escrever | [`estilo-e-linguagem.md`](estilo-e-linguagem.md) | como escrevo? | escrito |
| ilustrar e provar | [`imagens-e-evidencias.md`](imagens-e-evidencias.md) | como provo com imagem? | escrito |
| revisar e publicar | [`revisao-e-publicacao.md`](revisao-e-publicacao.md) | como isto é aprovado e publicado? | escrito |

Recurso de Markdown, diagrama e link **não têm página própria**: a regra é de
[`convencoes.md`](../convencoes.md) §Links e citações, §Diagramas e §Recursos do site. Aqui só se aponta
para lá; repetir a tabela seria o defeito que a decisão evitou.

## 2. Ordem de leitura

1. **Antes de escrever:** [`estrutura-e-navegacao.md`](estrutura-e-navegacao.md) (onde mora) e
   [`estilo-e-linguagem.md`](estilo-e-linguagem.md) (como se escreve).
2. **Durante:** as seções de [`convencoes.md`](../convencoes.md) sobre links, diagramas e recursos do site;
   imagem, só se o objeto for visual, por [`imagens-e-evidencias.md`](imagens-e-evidencias.md).
3. **Antes de abrir PR:** [`revisao-e-publicacao.md`](revisao-e-publicacao.md) e o
   [`checklist de PR`](../guia-desenvolvedor/checklist-de-pr.md).

## 3. O que esta pasta não cobre

- **O contrato de leitura:** marcas, estados e cabeçalho são de [`convencoes.md`](../convencoes.md).
- **O molde de cada tipo de página:** é de `wyd-db-0.1.0.md` §6; o de migration, em especial, é de
  `migrations-checklist.md` §5.
- **A verificação de link, build e contagem:** é de `make doc-build` e do `wyd-docs`.
- **A fila de páginas e o teto:** são de `proposta-paginas.md` §6 e `lacunas.md` §1, na
  raiz de `planejamento-0.1.0/wyd-db/` — caminho em `code`, porque o site publica só `docs/`.
