---
name: provar-tick
description: Prova o laço de tick do wyd-server — passo sem I/O, orçamento de tempo, fila de entrega limitada, drenagem fora do tick, shutdown sem perder evento e `/health`/`/ready` distintos. Use ao fechar issue de tick, ao investigar travamento e ao validar drenagem.
---

# Provar tick

## Quando usar

- `implementar-tick` mudou o laço, a fila ou o encerramento.
- `ready` responde antes da fila estar pronta ou o shutdown perde lote.

Não use para contrato HTTP (`revisar-codigo`) nem para schema (`provar-schema`).

## Pré-requisitos

- `wyd-db/docs/arquitetura/fronteira-hot-cold.md`: sem I/O dentro do tick.
- `planejamento-0.1.0/wyd-server/docs/planos/plano-de-testes.md` §2–§4 lido.

## Passos

1. **Passo sem I/O** — fila falsa recebe o evento e o passo não bloqueia; nenhum `await` de banco ou rede.
2. **Orçamento** — meça pior caso do passo e registre; estouro do orçamento é defeito, não ruído.
3. **Fila limitada** — enche e recusa de forma explícita, sem perder evento aceito.
4. **Drenagem fora do tick** — o consumo da fila roda no worker e o save chega ao repositório falso.
5. **Shutdown** — `SIGTERM` para de aceitar, drena, salva e sai; nada aceito some.
6. **`/health` × `/ready`** — `health` 200 com o processo vivo; `ready` 503 sem banco/fila e 200 com tudo.

## Recursos do projeto

| Recurso | Caminho | Papel |
|---|---|---|
| Plano | `planejamento-0.1.0/wyd-server/docs/planos/plano-de-testes.md` | alvos e casos |
| Código | `crates/wyd-server/` | laço e prontidão |
| Testes | `crates/wyd-server/tests/` | prova, hoje vazia |
| Fronteira | `wyd-db/docs/arquitetura/fronteira-hot-cold.md` | regra sem I/O |

## Como verificar

```bash
cargo test --manifest-path crates/wyd-server/Cargo.toml --all-targets
```

Processo efêmero por teste; sem `sleep` como sincronização. `LSRV-01` e `LSRV-05` seguem abertas até
a primeira medição e a captura de peer.

## Quando parar e perguntar

- A solução exige I/O dentro do tick: é decisão de arquitetura.
- O prazo de tick depende de máquina que você não controla.

## Armadilhas

- **`/ready` antes da fila pronta** e “funciona na minha máquina”.
- **Shutdown abrupto** que perde save em lote.
- **`await` de banco no tick** com teste verde por sorte.
