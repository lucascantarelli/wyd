---
name: revisar-testes
description: Revisa testes do WYD — casos, níveis, fixtures, determinismo, cobertura e aderência ao plano — e propõe casos faltantes. Use ao escrever teste, rever PR com teste novo, investigar cobertura fraca ou transformar DoD em prova executável.
---

# Revisar testes

Teste existe para provar capacidade e impedir regressão. Cobertura de linha é sinal, não veredito.

## Quando usar

- PR com teste novo, alterado ou ausente.
- Issue que promete comportamento e precisa de prova.
- Suspeita de teste frágil, dependente de ordem ou que só compila.

## Quando não usar

- DDL ou schema: carregue `provar-schema`.
- Cliente real: carregue `provar-contra-cliente`.
- Correção de formatação sem comportamento.

## Entrada

- DoD, comportamento esperado, teste existente e plano de teste do sistema.
- Comando do alvo (`cargo test`, `pytest`, `node --test`).

## Passos

1. Converta o DoD em casos: caminho feliz, limite, erro e regressão relevante.
2. Escolha o nível mais barato que prova: unidade para regra pura, contrato para API, sistema para
   banco/rede, E2E só quando o risco exige.
3. Verifique determinismo: sem `sleep`, sem ordem entre testes, sem estado global, sem data/hora real
   sem controle.
4. Confira fixture e factory: dado nomeado, isolamento e limpeza; sem segredo nem ID mágico.
5. Teste que o teste falha sem a correção ou sem a implementação; se não falhar, ele não prova.
6. Compare cobertura com capacidade: quais critérios do DoD ficaram sem caso?
7. Rode o comando e registre saída, duração e o que não foi executado.

## Como verificar

| Alegação | Prova |
|---|---|
| o teste prova o comportamento | falha antes da correção e passa depois |
| o teste é determinístico | execuções repetidas e isolamento de fixture |
| o nível é o mais barato | teste não depende de serviço desnecessário |
| a cobertura é relevante | critério do DoD mapeado para caso, não só percentual |
| o gate está verde | saída do comando do sistema e `make gate-fast` |

## Quando parar e perguntar

- O caso exige ambiente, cliente ou dado que você não tem.
- O comportamento não está definido no DoD.
- O teste ideal é E2E e o custo não foi aceito.

## Armadilhas

- Teste que repete a implementação e nunca falha.
- Mockar a regra que deveria ser provada.
- Aumentar cobertura com getter/trivial.
- `#[ignore]`, `skip` ou asserção enfraquecida para "destravar".
