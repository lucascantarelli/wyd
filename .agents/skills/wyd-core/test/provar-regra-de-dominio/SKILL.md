---
name: provar-regra-de-dominio
description: Prova regra de domínio do wyd-core com testes puros — determinismo de tick, tabela de dano/XP/drop, fronteira com wyd-sim, persistência fora do core e UoW atômica — sem banco dentro da regra. Use ao fechar issue de combate, ao comparar com o sim e ao validar invariante.
---

# Provar regra de domínio

## Quando usar

- `implementar-regra-de-dominio` mudou cálculo, tick ou validação.
- O resultado do core divergiu do `wyd-sim` ou do valor esperado.

Não use para schema (`provar-schema`) nem para rede (`provar-transporte`).

## Pré-requisitos

- `planejamento-0.1.0/wyd-core/docs/planos/plano-de-testes.md` §2–§4 lido.
- Fórmula ou requisito numerado que fixe o valor esperado.

## Passos

1. **Tabela de caso** — fronteiras 0, negativo e máximo, com saída esperada nomeada.
2. **Determinismo** — mesma semente e mesma entrada dão a mesma sequência; nada de relógio.
3. **Fronteira com o sim** — a fórmula vive no core; mudar estado muda decisão do core, não a saída do sim.
4. **Persistência fora do core** — contrato com repositório falso; nenhum `sqlx`/`SELECT` no módulo.
5. **UoW atômica** — duas operações gravam ambas ou nenhuma; constraint vira erro tipado.
6. **Ausência é `None`** — sessão e personagem ausentes não viram default inventado.

## Recursos do projeto

| Recurso | Caminho | Papel |
|---|---|---|
| Plano | `planejamento-0.1.0/wyd-core/docs/planos/plano-de-testes.md` | alvos e casos |
| Código | `crates/wyd-core/` | regra pura |
| Testes | `crates/wyd-core/tests/` | prova, hoje vazia |
| Sim | `crates/wyd-sim/` | comparação, não dono da regra |

## Como verificar

```bash
cargo test --manifest-path crates/wyd-core/Cargo.toml --all-targets
```

Mundo em memória por teste e banco efêmero só no alvo de sistema; sem `sleep`. `LCORE-01`–`LCORE-04`
seguem em implementação até a prova de persistência.

## Quando parar e perguntar

- A regra não está escrita em requisito nem em página: é requisito, não implementação.
- O valor depende de dado do cliente que ninguém mediu.

## Armadilhas

- **Chamar banco dentro da regra** para “simplificar”.
- **Duplicar fórmula do sim** e divergir do servidor.
- **Sorteio não semeado** que deixa o teste instável.
