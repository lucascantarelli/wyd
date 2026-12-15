# Prompt — análise de ADR

Use para revisar um ADR existente, preparar uma proposta ou verificar se uma decisão precisa de ADR.
Não crie ADR sem aprovação do dono.

## Entrada

- Decisão, dono, data e alternativas.
- Índice de ADR e template.
- Código/teste que depende da decisão.

## O que pedir

> Carregue `manter-adr`; se a decisão ainda estiver aberta, use `planejar-sistema` e registre a
> pergunta, não uma decisão inventada.
>
> 1. Confirme decisão, dono, data e alternativas descartadas.
> 2. Verifique ID único e sistema dono.
> 3. Confira contexto, decisão, consequências, o que não cobre e como verificar.
> 4. Confira se o ADR é estrutural; prática geral não vira ADR.
> 5. Verifique índice, links, status e decisão/lacuna correspondente.
> 6. Se substituir, remova o antigo do índice e da árvore.
> 7. Rode `make doc-build`.
>
> Não aceite decisão sem "sim" do dono; não duplique ADR; não escreva "como verificar" genérico; não
> mova pasta.

## Saída obrigatória

| ADR | Status | Decisão | Dono | Lacuna | Como verificar | Veredito |
|---|---|---|---|---|---|---|

Depois:

- **Pendência:** aprovação, alternativa ou evidência.
- **Não verificado:** link ou índice.
- **Veredito:** aceito / proposto / substituído / não é ADR.
