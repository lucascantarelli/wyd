# Prompt — análise de testes

Use para avaliar a suíte de um sistema, um PR com teste novo ou um DoD que precisa de prova. Não
aumente cobertura com teste trivial.

## Entrada

- DoD/requisito e comportamento esperado.
- Testes existentes, plano de teste do sistema e comando de execução.
- Cobertura atual, se houver, com fonte/data.

## O que pedir

> Carregue `escrever-testes` e `revisar-codigo` no eixo de teste. Mapeie cada critério para um caso e
> diga o que falta.
>
> 1. Liste caminho feliz, limite, erro e regressão relevante.
> 2. Escolha o nível mais barato que prova (unidade, contrato, sistema, E2E).
> 3. Verifique determinismo: sem `sleep`, ordem, estado global ou data real sem controle.
> 4. Verifique fixture/factory, isolamento e limpeza; sem segredo nem ID mágico.
> 5. Confirme que o teste falha sem a correção.
> 6. Compare cobertura de linha com capacidade provada; aponte critério sem caso.
> 7. Rode o comando e registre saída, duração e o que não rodou.
>
> Não escreva teste que repete a implementação; não use `#[ignore]`, `skip` ou asserção fraca; não
> mocke a regra que deveria ser provada.

## Saída obrigatória

| Critério | Caso existente | Nível | Falta | Prova |
|---|---|---|---|---|

Depois:

- **Cobertura:** número com fonte e o que ele não cobre.
- **Flaky/risco:** teste frágil e motivo.
- **Não executado:** ambiente ou dependência ausente.
- **Veredito:** cobre / falta caso / teste não prova.
