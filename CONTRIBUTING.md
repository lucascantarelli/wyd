# Contribuir com o WYD 0.1.0

Este repositório é público e usa a branch `develop` como padrão. O planejamento do projeto está em
`planejamento-0.1.0/` (não publicado); a documentação oficial está em `wyd-docs/docs/` e é publicada
pelo Zensical em https://lucascantarelli.github.io/wyd/ .

## Antes de começar

Leia, nesta ordem:

1. `AGENTS.md` — regras para pessoas e agentes: hierarquia de fontes, invariantes, evidência `V`/`H`/`P`, o que não se escreve fora do pedido.
2. `planejamento-0.1.0/revisao-do-planejamento-2026-12-15.md` — estado validado do planejamento e o que falta.
3. O plano do sistema que você vai tocar: `planejamento-0.1.0/<sistema>/docs/planos/reorganizacao-em-camadas.md`.
4. O guia de contribuição do site: `wyd-docs/docs/contribuir/index.md`.

## Fluxo de trabalho

1. Abra ou escolha uma issue; use o template com `skill_principal` e `skills_complementares`.
2. Faça a mudança em uma branch curta e um PR pequeno; o merge é por squash em `develop`.
3. Antes do push, rode as verificações que a mudança cobre (ex.: `make doc-build` para páginas;
   `cargo fmt --check` e `cargo clippy` para Rust; `npm --prefix wyd-portal run typecheck` para o portal).
4. Registre no PR as skills, o MCP e as integrações usados, conforme o template.

## Regras que não se negociam

- Nada de código, migration ou teste antes da página que o descreve estar `aceita`.
- A referência do jogo (`acervo de referência do jogo`) inspira hipótese, não é fonte de verdade.
- Um fato, um dono: número, DDL e regra moram em um arquivo; os demais citam.
- Segredo (DSN, token, hash, senha, PIN) nunca aparece em documento, log, issue ou chat.
- Não rode nem altere CI, deploy, release ou recurso do GitHub sem pedido explícito.
- Mudança estrutural nasce como proposta com alternativas; ADR só existe depois da decisão do dono.

## Documentação

A documentação publicada vive em `wyd-docs/docs/sistemas/<sistema>/`. Use um dos quatro quadrantes
(Diátaxis): guia passo a passo, guia de tarefa, referência ou explicação. Toda página tem cabeçalho de
cinco linhas (`Pergunta`, `Público`, `Dono`, `Base`, `Revisado em`) e `**Estado:**` com data. O padrão
completo está em `wyd-docs/docs/sistemas/wyd-db/convencoes.md`. `make doc-build` reprova link quebrado
e âncora inexistente (`strict = true`).

## Licença

Conteúdo sob GPL-2.0. Cliente e assets do jogo pertencem aos seus donos e ficam fora do repositório.
