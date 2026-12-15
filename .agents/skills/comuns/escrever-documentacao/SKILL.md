---
name: escrever-documentacao
description: Escreve documentação técnica do WYD — página do sistema, fluxo, diagrama Mermaid, ADR e explicação de funcionamento — com cabeçalho, dono único, evidência e navegação. Use ao criar página, explicar componente, documentar fluxo ou corrigir texto sem dono.
---

# Escrever documentação

Documentação do projeto é fonte de verdade com dono. O texto explica o porquê e o contrato; o número
publicado é do documento dono, não repetido de memória. Diagrama acompanha o texto, não o substitui.

## Quando usar

- Página nova ou reescrita em `wyd-docs/docs/` ou em `planejamento-0.1.0/<sistema>/`.
- Explicar componente, fluxo, contrato ou decisão que outra pessoa precisa executar.
- Diagrama de arquitetura, sequência ou entidade no documento dono.
- Corrigir página sem dono, duplicada, órfã ou com afirmação sem evidência.

## Quando não usar

- Abrir ou fechar sistema, requisito e roadmap: `planejar-sistema`.
- Auditar página e contagem: `auditar-planejamento`; revisar forma e link: `revisar-documentacao`.
- Decisão estrutural: `projetar-arquitetura` + `manter-adr`.
- Texto de issue ou PR: o template já é o formato.

## Pré-requisitos

- Dono do fato identificado. Se dois documentos disputam o valor, pare: um fato, um dono.
- Molde de página e cabeçalho lidos em `wyd-docs/docs/sistemas/wyd-db/convencoes.md`.
- Estado real medido: comando, arquivo ou link que prova a afirmação.

## Passos

1. **Decida o dono antes de escrever.** Página de sistema em `wyd-docs/docs/sistemas/<sistema>/`;
   planejamento, requisito e fatia em `planejamento-0.1.0/<sistema>/`; regra de contribuição em
   `wyd-docs/docs/contribuir/`.
2. **Abra com o cabeçalho completo.** Pergunta, público, dono, base e data de revisão; `**Estado:**`
   logo abaixo. Página sem esses campos não entra.
3. **Responda a pergunta do título.** Um assunto por página; se o texto responde três perguntas, são três
   páginas ou três seções com dono claro.
4. **Separe fato de decisão e de pendência.** Fato medido leva a marca e a fonte; decisão leva dono e
   data; o que falta vira lacuna com dono, nunca frase otimista.
5. **Diagrama em Mermaid no corpo.** `flowchart` para fluxo, `sequenceDiagram` para chamada entre
   sistemas, `erDiagram` para dado. Legenda diz o que está fora da fronteira; o texto continua sendo a
   fonte.
6. **Link relativo que funciona nos dois lugares.** GitHub e Zensical leem o mesmo caminho; link para
   pasta não substitui link para página. Página nova entra no mapa da pasta no mesmo commit.
7. **Não republique valor de outro dono.** Contagem de migration, limiar de cobertura, número de sistema
   e lista de ADR são citados com link e §, não copiados.
8. **Exemplo real do repositório.** Comando que roda, caminho que existe, saída que o leitor consegue
   repetir. Exemplo inventado é pior que ausência de exemplo.
9. **Feche com o que a página não cobre.** Limite explícito evita que o leitor invente o resto e aponta o
   dono seguinte.
10. **Rode o build estrito.** `make doc-build` (Zensical `--strict`) na árvore final; se o site e os links entram na entrega, rode antes de abrir o PR.

## Ferramentas

| Ferramenta | Uso | Limite |
|---|---|---|
| `documentation-writer` (cloud) | estrutura e redação técnica | a regra do projeto é esta skill e o molde |
| `excalidraw-diagram-generator` (cloud) | rascunho de diagrama para discussão | publicado é Mermaid ou `.excalidraw` no dono |
| `artifacts` (whiteboard/design) | quadro e diagrama de sessão via `load_tools` | rascunho; versão durável fica no repositório |
| `make doc-build` | forma, link e build | não prova que o texto está certo |
| GitHub | issue e PR da página | sem push sem pedido |
| `freebuff-memory` | retomada do que já foi decidido | pista; a página vence |

Contrato completo em `usar-ferramentas`.

## Como verificar

| Alegação | Prova |
|---|---|
| página no padrão | cabeçalho, estado e dono presentes |
| link válido | `make doc-build` verde (links e âncoras) |
| página alcançável | entrada no mapa e navegação montada |
| afirmação com fonte | comando, arquivo ou § citado no trecho |
| sem duplicação de dono | valor de outro documento citado por link |
| diagrama coerente | Mermaid renderiza e cobre o caminho de falha |

## Quando parar e perguntar

- O fato não tem dono ou dois documentos publicam o mesmo valor.
- A página exige sistema novo, mudança de `SISTEMAS` ou de navegação.
- A decisão ainda está aberta: registre a pergunta com dono, não a resposta.
- O texto precisa de número que ninguém mediu.

## Armadilhas

- **Enciclopédia**: página que repete o sistema inteiro e não responde a pergunta do título.
- **Número copiado** de outro dono e desatualizado na semana seguinte.
- **Link relativo que só abre no GitHub** e quebra no site.
- **Diagrama decorativo** sem fronteira, caminho de erro ou legenda.
- **"Em breve"** no lugar de lacuna com dono e data.
