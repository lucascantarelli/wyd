---
name: auditar-documentacao
description: Audita documentação técnica do WYD — cabeçalho, estado, evidência, links, navegação, contagens, duplicação e páginas órfãs — e propõe correções no documento dono. Use em revisão de docs, antes de publicar, após mover página ou quando o gate de documentação falhar.
---

# Auditar documentação

Documentação é confiável quando o leitor consegue rastrear a afirmação até a fonte. O achado aponta a
página dona e o que falta; não reescreve o fato em outra página.

## Quando usar

- PR que cria, move ou altera página publicada.
- Falha de link, âncora, navegação, contagem ou censo.
- Suspeita de página duplicada, órfã ou desatualizada.

## Quando não usar

- Revisão de conteúdo de schema: use `revisar-schema`/`revisar-documentacao`.
- Redação nova: use `documentation-writer` e a norma de autoria.

## Passos

1. Leia o cabeçalho, o estado e a pergunta da página. Página sem pergunta não tem dono claro.
2. Confira cada número e afirmação de comportamento: tem comando, arquivo, data ou marca `V`/`H`/`P`?
3. Procure fato repetido em duas páginas; aponte o dono e a cópia.
4. Verifique links relativos, âncoras, mapa de páginas e navegação; página nova precisa ser alcançável.
5. Rode o gate de documentação e leia o primeiro erro, não o resumo.
6. Classifique: **quebrado** (link/contagem/gate), **divergente** (fato sem fonte ou duplicado),
   **melhoria** (clareza sem erro).
7. Entregue a lista com arquivo:linha, dono e correção mínima.

## Como verificar

| Alegação | Prova |
|---|---|
| link e âncora resolvem | `make gate-fast`/`make gate` e inspeção do alvo |
| página é alcançável | mapa/índice e navegação do site |
| número tem fonte | comando/data ou arquivo citado |
| fato não está duplicado | busca pelo valor e dono único |
| página foi publicada | build do site e URL/artefato quando houver |

## Quando parar e perguntar

- O fato correto depende de decisão ou medição que você não tem.
- A correção exige mover página ou mudar navegação.
- Duas páginas donas divergem e nenhuma é claramente a fonte.

## Armadilhas

- Corrigir o HTML gerado ou o `.build`.
- Copiar número de outra página para "ficar igual".
- Criar link para arquivo que não é publicado.
- Aceitar página órfã porque o build passou.
