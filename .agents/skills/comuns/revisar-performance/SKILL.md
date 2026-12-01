---
name: revisar-performance
description: Analisa performance do WYD com baseline, perfil, complexidade, alocação, consultas, cache e carga, e só afirma ganho com medição antes/depois. Use em issue de lentidão, revisão de hot path, consulta cara ou proposta de otimização.
---

# Revisar performance

Sem baseline não há ganho. O parecer separa gargalo medido de suspeita e custo de otimização de
legibilidade.

## Quando usar

- Lentidão, timeout, consumo de memória ou consulta cara.
- PR que muda hot path, algoritmo, cache ou índice.
- Proposta de otimização sem número.

## Quando não usar

- Micro-otimização sem impacto medido.
- Correção de segurança que também melhora performance: a segurança manda.

## Entrada

- Carga/cenário, baseline, ambiente e métrica (latência, CPU, memória, I/O).
- Ferramenta de perfil disponível no sistema.

## Passos

1. Defina a pergunta e o cenário reproduzível; sem isso, não meça.
2. Registre baseline com comando, ambiente, amostra e data.
3. Meça antes de mudar: perfil, trace, plano de consulta ou benchmark.
4. Identifique o gargalo real; separe CPU, memória, I/O, rede e lock.
5. Proponha a menor mudança que ataca o gargalo; diga o custo em complexidade.
6. Meça depois no mesmo cenário e compare; se não melhorou, reverta.
7. Entregue tabela antes/depois e o que não foi medido.

## Como verificar

| Alegação | Prova |
|---|---|
| existe gargalo | perfil/trace/plano com amostra |
| o ganho é real | mesma carga antes/depois, com número |
| não houve regressão | teste funcional e benchmark/gate |
| o custo é aceitável | complexidade/diff e revisão |
| o cenário é reproduzível | script/comando e ambiente |

## Quando parar e perguntar

- O ambiente de produção não é acessível.
- A otimização exige mudar contrato, schema ou arquitetura.
- O ganho depende de cache com invalidação não definida.

## Armadilhas

- "Otimizar" sem medir.
- Comparar cenários diferentes.
- Trocar clareza por ganho irrelevante.
- Cache sem invalidação ou com dado sensível.
- Declarar speedup com uma execução só.
