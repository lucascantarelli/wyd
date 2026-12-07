---
name: provar-simulacao
description: Prova o wyd-sim por determinismo — mesma seed e mesma versão de conteúdo devolvem a mesma saída, aritmética inteira, arredondamento único, overflow verificado e fixture versionada. Use ao fechar cenário de balanceamento, ao comparar duas configurações e ao investigar resultado que não se repete.
---

# Provar simulação

## Quando usar

- `implementar-simulacao` criou ou mudou cenário, seed ou agregação.
- Duas execuções com a mesma seed divergiram.

Não use para regra de jogo (`provar-regra-de-dominio`) nem para banco (`provar-schema`).

## Pré-requisitos

- Regra em `wyd-core`; o sim importa a fórmula, não reimplementa.
- `planejamento-0.1.0/wyd-sim/docs/planos/plano-de-testes.md` §2–§4 lido.

## Passos

1. **Seed explícita** — semente informada e registrada na saída; sem RNG global.
2. **Golden versionado** — entrada, saída esperada e `formula_version` no cabeçalho; versão nova exige golden novo.
3. **Aritmética inteira** — nenhum `f64` em estado/economia; percentual em bps.
4. **Arredondamento** — meio-para-longe-do-zero uma vez por fórmula, no ponto declarado.
5. **Overflow** — operação verificada; estouro vira erro, não número silencioso.
6. **Agregação** — média, p95 e total em formato estável; custo em iterações e tempo.

## Recursos do projeto

| Recurso | Caminho | Papel |
|---|---|---|
| Plano | `planejamento-0.1.0/wyd-sim/docs/planos/plano-de-testes.md` | alvos e casos |
| Código | `crates/wyd-sim/` | simulação |
| Testes | `crates/wyd-sim/tests/` | prova, hoje vazia |
| Regra | `crates/wyd-core/` | dono da fórmula |

## Como verificar

```bash
cargo test --manifest-path crates/wyd-sim/Cargo.toml --all-targets
```

Duas rodadas com a mesma seed precisam dar o mesmo hash da saída. `LSIM-01`–`LSIM-04` seguem em
implementação até o primeiro golden.

## Quando parar e perguntar

- O cenário exige conteúdo que não foi medido no cliente.
- O resultado só faz sentido com decisão de produto (meta de progressão, taxa).

## Armadilhas

- **Aleatoriedade sem seed** e conclusão que não se reproduz.
- **Reimplementar a regra** dentro da simulação.
- **Número de balanceamento inventado** sem fonte e sem `H`.
