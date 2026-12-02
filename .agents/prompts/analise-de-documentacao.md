# Prompt — análise de documentação

Use para auditar páginas publicadas e planejamento antes de publicar ou depois de mover conteúdo. Não
reescreva o fato em outra página.

## Entrada

- Páginas/diff e sistema dono.
- Gate de documentação disponível.
- Pergunta que a página deveria responder.

## O que pedir

> Carregue `revisar-documentacao` e, se for redigir, `escrever-documentacao`. Confira forma, evidência,
> links, navegação, contagem, duplicação e página órfã.
>
> 1. Leia cabeçalho, estado e pergunta; sem pergunta, não há dono claro.
> 2. Confira cada número/afirmação: comando, arquivo, data ou marca `V`/`H`/`P`.
> 3. Procure fato repetido e aponte o dono e a cópia.
> 4. Verifique links relativos, âncoras, mapa de páginas e navegação.
> 5. Rode o gate e leia o primeiro erro, não o resumo.
> 6. Classifique: quebrado, divergente ou melhoria; dê a correção mínima e o arquivo:linha.
>
> Não corrija HTML gerado, não copie número de outra página, não crie link para arquivo não publicado,
> não aceite órfã porque o build passou.

## Saída obrigatória

| Severidade | Arquivo:linha | Achado | Dono | Correção | Prova |
|---|---|---|---|---|---|

Depois:

- **Gate:** comando e resultado.
- **Não verificado:** site, link externo ou ambiente.
- **Veredito:** publica / corrige / bloqueia.
