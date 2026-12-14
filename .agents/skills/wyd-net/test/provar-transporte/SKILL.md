---
name: provar-transporte
description: Prova o transporte do wyd-net contra o protocolo — enquadramento, pacote truncado, overflow, timeout, backpressure e queda no meio do frame — usando socket efêmero e golden do protocolo. Use antes de fechar issue de conexão, ao reproduzir falha de recebimento e ao validar pacote acima do limite.
---

# Provar transporte

## Quando usar

- `implementar-transporte` terminou e a prova é de conexão, frame ou recuperação.
- Falha de CI em `wyd-net` não se explica por regra de jogo.

Não use para regra de jogo (`implementar-regra-de-dominio`) nem para DDL (`provar-schema`).

## Pré-requisitos

- Layout de opcode e campo em `wyd-protocol/docs/`; pacote é contrato, não byte inventado.
- `planejamento-0.1.0/wyd-net/docs/planos/reorganizacao-em-camadas.md` §5–§6 lido.

## Passos

1. **Pacote válido** — golden do `wyd-protocol`, sem offset cru: mesmo frame entra e sai.
2. **Pacote truncado** — corte em cada fronteira de campo; erro tipado, sem panic e sem tarefa vazada.
3. **Acima do limite** — cabeçalho anuncia acima do máximo; conexão fecha com erro, sem alocar o tamanho.
4. **Backpressure** — fila enche; política é bloquear leitura ou derrubar sessão, sempre registrada.
5. **Timeout ocioso** — socket mudo fecha no prazo declarado, sem laço infinito de retry.
6. **Queda no meio do frame** — servidor falso envia metade e fecha; nada chega ao `wyd-core` e a sessão é limpa.

## Recursos do projeto

| Recurso | Caminho | Papel |
|---|---|---|
| Plano | `planejamento-0.1.0/wyd-net/docs/planos/reorganizacao-em-camadas.md` | alvos, casos e fases |
| Código | `crates/wyd-net/` | transporte |
| Testes | `crates/wyd-net/tests/` | prova, hoje vazia |
| Protocolo | `wyd-protocol/docs/` | golden e layout |

## Como verificar

```bash
cargo test --manifest-path crates/wyd-net/Cargo.toml --all-targets
```

Nenhum teste usa `sleep` como sincronização; timeout é explícito. `LNET-01` continua aberta até a
medição de P99 e limite em CI efêmero.

## Quando parar e perguntar

- A mudança exige alterar o protocolo: é `wyd-protocol`, com captura que prove.
- O limite ou a política de reconexão é decisão de operação.

## Armadilhas

- **Confiar no tamanho do cabeçalho** sem validar contra o máximo.
- **Retry infinito** escondendo servidor fora do ar.
- **Somar regra de jogo** ao handler de rede.
