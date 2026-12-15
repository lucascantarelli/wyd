---
name: projetar-arquitetura
description: Desenha ou muda a arquitetura de um sistema WYD — fronteira, contrato, fluxo de dados, padrão de projeto e diagrama C4/Mermaid — antes de existir código. Use ao abrir sistema, dividir módulo, escolher padrão estrutural ou explicar fluxo entre componentes.
---

# Projetar arquitetura

Arquitetura aqui é decisão com dono, não desenho bonito. O produto é: fronteira explícita, contrato
entre sistemas, fluxo de dados, alternativas descartadas e o diagrama que outra pessoa consegue ler sem
o autor ao lado. Decisão que muda contrato vira ADR (`manter-adr`), não comentário no PR.

## Quando usar

- Sistema novo ou fatia que cria componente, camada ou contrato.
- Módulo que precisa dividir, unir ou trocar de dono.
- Padrão de projeto em disputa (adapter, strategy, repository, state) com impacto em mais de um crate.
- Diagrama de arquitetura, C4 ou fluxo de dados que a página do sistema vai publicar.

## Quando não usar

- Bug local sem mudança de fronteira: é `escrever-codigo-*` + `revisar-codigo`.
- Abrir o roadmap e o contrato do sistema: começa em `planejar-sistema`.
- Desenho de tela: é `frontend-design` com `escrever-codigo-nextjs`.

## Pré-requisitos

- Página do sistema e `planejamento-0.1.0/wyd-0.1.0.md` abertos: a fronteira já aceita é ponto de partida.
- `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` lido: decisão anterior não se contradiz em silêncio.
- Consumidor e produtor do contrato nomeados (quem lê, quem escreve, com que frequência).

## Passos

1. **Escreva a fronteira em uma frase.** O que entra, o que sai, o que este componente nunca faz. Se a
   frase precisa de "e também", são dois componentes.
2. **Nomeie o contrato.** Struct, tabela ou rota com campos e tipos; quem depende dele. Contrato novo
   entre sistemas passa por `wyd-protocol` quando for pacote.
3. **Desenhe o fluxo de dados.** Origem → transformação → destino, com o dono de cada etapa e o que
   acontece na falha. Dado que atravessa processo precisa de idempotência e ordem definidas.
4. **Escolha o padrão pelo problema, não pelo catálogo.** Adapter na borda de I/O, strategy quando a
   variação é de regra, state quando a transição é explícita. Padrão sem problema nomeado é custo.
5. **Compare no máximo três alternativas.** Uma linha cada: escopo, custo, prova, o que impede. A
   recomendação diz qual vence e por quê; a descartada fica registrada.
6. **Desenhe em Mermaid no documento dono.** `flowchart` para fluxo, `sequenceDiagram` para chamada,
   `erDiagram` para dado. Diagrama sem legenda de fronteira não substitui o texto; o texto é a fonte.
7. **Registre a decisão.** Contrato, fronteira, nomenclatura ou dependência estrutural → ADR com
   contexto, decisão, alternativas e como verificar. Aprovação é do dono.
8. **Deixe o teste de arquitetura.** O que prova a fronteira: dependência proibida no `cargo tree`, tipo
   que não compila fora do módulo, contrato exercitado por teste de integração.

## Prova por item

<!-- prova-por-item: arquitetura -->
| Critério | Norma dona | Prova |
|---|---|---|
| fronteira | `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md` §3 | `make doc-build` |
| dependência e custo | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | `cargo tree --manifest-path crates/wyd-core/Cargo.toml` |
| aciclicidade | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | `cargo tree --manifest-path crates/wyd-core/Cargo.toml` |
| padrão com problema | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | `make doc-build` |
| anti-padrões | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | `git grep -n "static mut" -- crates/` |
| alternativa mais simples | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §1 | `make doc-build` |
| superfície pública | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | `cargo doc --manifest-path crates/wyd-core/Cargo.toml` |
| decisão estrutural | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2 | `make doc-build` |

## Ferramentas

| Ferramenta | Uso | Limite |
|---|---|---|
| `freebuff-sequential-thinking` | comparar alternativas com `branchFromThought` | o plano aprovado vai para a página/ADR |
| `excalidraw-diagram-generator` (cloud) | diagrama solto para discussão | o publicado é Mermaid no documento dono |
| `code_search` / `cargo tree` | provar dependência e acoplamento reais | leitura, não decisão |
| GitHub | issue de arquitetura e ADR no PR | sem push/deploy por esta skill |

O contrato geral de ferramentas é de `usar-ferramentas`; aqui só entra o que a decisão estrutural exige.

## Como verificar

| Alegação | Prova |
|---|---|
| fronteira definida | frase de entrada/saída e "nunca faz" na página ou ADR |
| contrato fechado | campos, tipos e consumidores nomeados |
| fluxo sem buraco | diagrama com caminho de falha e dono de cada etapa |
| padrão justificado | problema nomeado + alternativa descartada |
| decisão registrada | ADR com dono e data |
| fronteira protegida | check de dependência ou teste de contrato |

## Quando parar e perguntar

- A decisão muda contrato entre sistemas, nomenclatura pública ou dono de dado.
- O padrão exige dependência nova, crate novo ou serviço externo.
- A alternativa recomendada aumenta custo de operação sem ganho medido.

## Armadilhas

- **Diagrama sem decisão**: desenho que repete o óbvio e não diz o que é proibido.
- **Padrão de catálogo**: repository em cima de ORM, factory para um produto só.
- **Contrato implícito**: campo que o consumidor descobre lendo o código do produtor.
- **ADR retroativo** para justificar o que já foi mergeado sem decisão.
- **Camada a mais** sem consumidor real: abstração que só existe para o teste.
