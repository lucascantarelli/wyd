---
name: avaliar-arquitetura-e-padroes
description: Avalia fronteiras, dependências, design patterns e anti-padrões de um sistema ou diff do WYD, com impacto em evolução e contrato. Use ao rever arquitetura, propor refatoração estrutural, investigar acoplamento entre sistemas ou decidir se um padrão resolve o problema.
---

# Avaliar arquitetura e padrões

Arquitetura é decisão com custo de reversão. O parecer separa o que é fato do código, o que é hipótese e
o que exige ADR.

## Quando usar

- PR que muda fronteira, contrato, dependência entre sistemas ou fluxo de dados.
- Issue de melhoria estrutural ou suspeita de anti-padrão.
- Revisão de componentes antes de nova fase.

## Quando não usar

- Bug local sem impacto estrutural.
- Decisão já aprovada em ADR: confira aderência, não reabra.

## Entrada

- Página de arquitetura/components do sistema, ADRs e diff.
- Grafo de dependências do crate/módulo e contratos públicos.

## Passos

1. Declare a fronteira: o que este sistema é dono, o que consome e o que publica.
2. Liste dependências novas ou invertidas e diga o custo (build, deploy, teste, falha).
3. Identifique o padrão real usado e o problema que ele resolve; padrão sem problema é decoração.
4. Procure anti-padrões: serviço onisciente, dependência circular, contrato implícito, estado global,
   camada que só repassa, abstração prematura.
5. Compare com a alternativa mais simples e registre o custo de migrar depois.
6. Se a mudança for decisão estrutural, produza proposta de ADR; não a declare aceita.
7. Entregue achados com arquivo/linha, cenário e recomendação.

## Como verificar

| Alegação | Prova |
|---|---|
| fronteira não mudou | contratos e imports antes/depois |
| dependência é acíclica | grafo do crate/módulo ou busca de imports |
| padrão resolve o problema | cenário concreto e teste/contrato que o demonstra |
| decisão é estrutural | proposta de ADR com alternativas e como verificar |

## Quando parar e perguntar

- A mudança exige aprovação de fronteira, nova dependência de sistema ou ADR.
- O padrão proposto não tem caso de uso medido.
- O custo de migração não pode ser estimado com o código atual.

## Armadilhas

- Aplicar pattern de livro sem problema real.
- Chamar de "arquitetura" uma preferência de pasta.
- Ignorar o contrato publicado e olhar só o módulo interno.
- Recomendar micro-serviço, fila ou cache sem medir o gargalo.
