---
name: provar-carga
description: Prova o robô de carga do wyd-bots — cenário de login e entrada em cena com critério, degraus de carga, saturação, coexistência, relatório P50/P99 e isolamento por execução. Use ao fechar cenário de estresse, medir capacidade e reproduzir queda sob carga.
---

# Provar carga

## Quando usar

- `implementar-bot` terminou e a prova é de carga ou estabilidade.
- Uma queda de servidor sob carga precisa ser reproduzida.

Não use para regra de jogo (`provar-regra-de-dominio`) nem para protocolo (`provar-contra-cliente`).

## Pré-requisitos

- `planejamento-0.1.0/wyd-bots/docs/planos/reorganizacao-em-camadas.md` §5–§6 lido.
- Servidor de teste em `127.0.0.1`; bot apontando para produção é proibido.

## Passos

1. **Cenário de fio** — login e entrada em cena com critério de sucesso explícito; `wyd-protocol` é o codec.
2. **Degraus** — carga sobe por passo, não de uma vez; cada degrau registra conexões e recusas.
3. **Saturação** — primeiro degrau com recusa ou P99 sem retorno é o ponto medido, com data.
4. **Coexistência** — jogador de teste e bots no mesmo ambiente não se derrubam.
5. **Relatório** — P50/P99, taxa de sucesso, duração e CPU/RSS em formato estável para diff.
6. **Isolamento** — ambiente descartável por execução; nenhuma credencial real em arquivo versionado.

## Recursos do projeto

| Recurso | Caminho | Papel |
|---|---|---|
| Plano | `planejamento-0.1.0/wyd-bots/docs/planos/reorganizacao-em-camadas.md` | alvos, casos e fases |
| Código | `crates/wyd-bots/` | robô |
| Testes | `crates/wyd-bots/tests/` | prova, hoje vazia |
| Codec | `wyd-protocol/` | frames e handshake |

## Como verificar

```bash
cargo test --manifest-path crates/wyd-bots/Cargo.toml --all-targets
```

`LBOT-03` continua aberta até a primeira medição; nenhum P50/P99 é afirmado antes. Relatório sem
segredo de jogador e sem `sleep` como sincronização.

## Quando parar e perguntar

- A carga precisa rodar contra ambiente compartilhado ou produção.
- O limiar depende de máquina que você não controla.

## Armadilhas

- **Apontar bot para produção** e chamar de teste.
- **Credencial de jogador real** em configuração.
- **Sem limite de taxa**, transformando prova em ataque.
