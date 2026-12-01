---
name: avaliar-solid-e-acoplamento
description: Verifica princípios SOLID, coesão e acoplamento em módulos e tipos do WYD, com achados acionáveis e sugestões de melhoria. Use em revisão de design de classe/módulo, refatoração, dificuldade de teste ou suspeita de responsabilidade misturada.
---

# Avaliar SOLID e acoplamento

SOLID é ferramenta de diagnóstico, não checklist religioso. Cada achado precisa de um cenário em que o
desenho atual dificulta mudar ou testar.

## Quando usar

- Módulo com muitas responsabilidades, dependências concretas ou testes difíceis.
- Revisão de API interna, trait ou tipo que será reutilizado.
- Refatoração que promete "desacoplar" sem dizer de quê.

## Quando não usar

- Script descartável ou função pura pequena sem sinal de rigidez.
- Preferência de estilo sem impacto em teste, mudança ou dependência.

## Passos

1. Descreva a responsabilidade do módulo em uma frase. Se precisar de "e", investigue SRP.
2. Liste dependências de entrada/saída e quem conhece quem; marque dependência concreta, ciclo e
   vazamento de detalhe.
3. Verifique os cinco princípios com um exemplo do código, não em abstrato:
   - SRP: mais de um motivo para mudar;
   - OCP: extensão exige editar o núcleo;
   - LSP: implementação quebra contrato do trait;
   - ISP: interface obriga método que o cliente não usa;
   - DIP: regra de domínio depende de adapter concreto.
4. Meça coesão e acoplamento de forma simples: responsabilidades por módulo, fan-in/fan-out, ciclos e
   superfície pública.
5. Proponha a menor mudança que melhora o cenário; diga o custo e o teste que prova.
6. Separe violação real de escolha aceitável; registre a decisão se ela for estrutural.

## Como verificar

| Alegação | Prova |
|---|---|
| responsabilidade única | lista de motivos de mudança e diff de teste |
| dependência invertida | trait/porta no domínio e adapter fora |
| contrato do trait é respeitado | teste de contrato para cada implementação |
| acoplamento caiu | imports/fan-out antes/depois e build do módulo |
| refatoração preserva comportamento | testes existentes e `make gate-fast` |

## Quando parar e perguntar

- A correção exige nova camada, trait público ou mudança de contrato.
- O módulo é legado sem teste e a mudança não pode ser provada.
- O ganho de SOLID conflita com simplicidade exigida pelo sistema.

## Armadilhas

- Criar interface para cada tipo "por SOLID".
- Confundir coesão com "arquivo pequeno".
- Introduzir injeção de dependência sem segundo uso.
- Refatorar arquitetura e comportamento no mesmo PR.
