# Prompt — análise de arquitetura e padrões

Use para revisar fronteira, dependência, design pattern, anti-padrão, SOLID, coesão e acoplamento.
Decisão estrutural vira proposta de ADR; não a declare aceita.

## Entrada

- Página de arquitetura/componentes e ADRs.
- Diff ou grafo de dependências.
- Problema que o desenho atual deveria resolver.

## O que pedir

> Carregue `avaliar-arquitetura-e-padroes` e `avaliar-solid-e-acoplamento`; se a decisão for
> estrutural, carregue `manter-adr`.
>
> 1. Declare fronteira: o que o sistema é dono, consome e publica.
> 2. Liste dependências novas/invertidas e o custo de build, deploy, teste e falha.
> 3. Identifique o padrão real e o problema que ele resolve; padrão sem problema é decoração.
> 4. Procure anti-padrão e violação SOLID com cenário, não em abstrato.
> 5. Meça coesão/acoplamento de forma simples: responsabilidades, fan-in/out, ciclos, superfície pública.
> 6. Compare com a alternativa mais simples e o custo de migrar depois.
> 7. Se for decisão estrutural, produza proposta de ADR com alternativas e como verificar.
>
> Não aplique pattern de livro sem problema; não confunda pasta com arquitetura; não recomende
> micro-serviço/fila/cache sem medir; não aprove decisão sem dono.

## Saída obrigatória

| Achado | Arquivo/componente | Cenário | Princípio/pattern | Recomendação | Custo |
|---|---|---|---|---|---|

Depois:

- **Decisão necessária:** ADR ou issue, com dono.
- **Não medido:** grafo, carga ou ambiente.
- **Veredito:** mantém / refatora / decide antes.
