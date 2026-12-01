# Prompt — análise de performance

Use para investigar lentidão, memória, consulta cara ou proposta de otimização. Não altere código sem
pedido; primeiro meça.

## Entrada

- Cenário e carga (passos, usuários, volume, ambiente).
- Baseline: latência, CPU, memória, I/O ou plano de consulta.
- Comando de perfil/benchmark disponível.

## O que pedir

> Carregue `revisar-performance` e `revisar-linguagem`. Responda com baseline, gargalo medido e ganho
> só quando houver antes/depois no mesmo cenário.
>
> 1. Descreva o cenário reproduzível e o que será medido.
> 2. Registre o baseline com comando, amostra, ambiente e data.
> 3. Localize o gargalo: CPU, memória, I/O, rede, lock, consulta ou algoritmo.
> 4. Proponha a menor mudança; diga o custo em complexidade e o risco.
> 5. Meça depois no mesmo cenário; se não melhorou, diga e reverta a recomendação.
> 6. Aponte o que não foi medido e o que depende de produção.
>
> Não afirme speedup sem número; não troque clareza por ganho irrelevante; não use cache sem
> invalidação; não altere produção.

## Saída obrigatória

| Métrica | Antes | Depois | Cenário/comando | Variação |
|---|---:|---:|---|---:|

Depois:

- **Gargalo:** componente e evidência.
- **Recomendação:** mudança mínima, custo e risco.
- **Não medido:** ambiente, carga ou ferramenta ausente.
- **Veredito:** otimizar / investigar mais / não compensa.
