> Pergunta: "em que estado está o `wyd-server` hoje e o que falta para fechar a fila de camadas até a `0.1.0`?"
> Público: desenvolvimento, arquitetura e QA do `wyd-server`
> Dono: equipe do `wyd-server`
> Base: [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md); [`esqueleto-de-ponta-a-ponta.md`](docs/planos/esqueleto-de-ponta-a-ponta.md); [`metricas.md`](docs/planos/metricas.md); [`lacunas.md`](lacunas.md); `crates/wyd-server/`
> Revisado em: 2026-12-15

**Estado:** execução (2026-12-15). As fatias `F1`–`F3` foram entregues em **2026-12-04**: `/health`, `/ready`,
`/serv00.htm`, sonda UDP, `POST /internal/v1/control` (kick/broadcast com token, ack e auditoria), o
ECAP e o peer de A1. O plano de reorganização em camadas foi aceito em 2026-12-15; `R0`, `R1`, `R2`,
`R3`, `R4`, `R5`, `R6` e `R7` estão aplicados (domínio puro, aplicação/portas, adaptadores em `adaptador/`, `infra/` e
`bootstrap/`, login nos dois canais, `wyd-core` ligado em `bootstrap/composicao`, contas no bootstrap,
healthcheck `--ready`, Compose com cinco serviços healthy e prova de ponta a ponta dos dois canais e do
portal com 158 testes verdes); a `R7` fechou as guardas de importação e de teto por nome, revisou o
`.env.example` e atualizou as páginas do servidor.

## 1. Escopo

Composição do processo e dos canais: login, controle, entrega e adaptadores HTTP/CPSock/Postgres. O
`wyd-server` compõe `wyd-net`, `wyd-core` e `wyd-db`; não decide regra de jogo, não calcula fórmula e
não fala com o navegador.

## 2. O que existe

As medições de módulo, teste e canal estão na §2 do
[`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) e na
[`metricas.md`](docs/planos/metricas.md) (`V`, 2026-12-15). Esta página não repete número.

## 3. O que falta

- **Plano de camadas**: aceito em 2026-12-15; `R0`–`R7` aplicados, com a guarda final fechada. A `R4`
  deixou os adaptadores e o bootstrap separados, todos os `.rs` com até 300 linhas e o core ligado na
  composição (`MotorDoCanal`, cena 0×0 até o catálogo de mapas); a `R5` fez o bootstrap preparar
  `contas.dev`, o healthcheck real usar `--ready` e o Compose ligar os dois canais a `db-init`,
  `WYD_DB_URL_GAME` (`wyd_game`), contas e feature flags; a `R6` provou na stack o login real nos dois
  canais, health/ready/métricas/controle 200 de dentro da rede e o monitoramento do portal sem
  “Não medido”; a `R7` adicionou o teste de importação entre camadas, provou a reprovação da guarda de
  300 linhas pelo nome do módulo e revisou o `.env.example` e as páginas.
- **Passo 0 / `EPROD`**: o login CPSock real está implementado e provado nos dois canais, com recusas de
  credencial e estado inválidos (`tests/e2e/login_dois_canais.rs`); mundo, personagem, seleção e sessão
  persistida continuam fora.
- **Handshake de fio** (`LPRT-03`/`LPRT-06`): o cenário de fio fica em `H` até a captura; `LCLI-03`
  também bloqueia a operação com `WYD.exe` real.

## 4. Páginas do sistema

| Página | O que guarda |
|---|---|
| [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) | fonte: camadas, fases `R0`–`R7` e critério de saída |
| [`esqueleto-de-ponta-a-ponta.md`](docs/planos/esqueleto-de-ponta-a-ponta.md) | qual fatia prova qual canal |
| [`metricas.md`](docs/planos/metricas.md) | medição do planejamento e do crate |
| [`plano-de-testes.md`](docs/planos/plano-de-testes.md) | alvos e o que cada teste prova |
| [`endpoint-de-captura.md`](docs/specs/endpoint-de-captura.md) | contrato do ECAP |
| [`requisitos.md`](docs/specs/requisitos.md) | requisitos `RF-SRV` e `RNF-SRV` |
| [`lacunas.md`](lacunas.md) | registro de lacuna e decisão |
| [`proposta-decisoes-server.md`](docs/proposta-decisoes-server.md) | registro das decisões `Q-SRV-*` |

## 5. Como verificar

```bash
cargo nextest run -p wyd-server --tests
curl -s localhost:8080/health          # processo no Compose
make doc-build                          # link e âncora do site
```

O registro do que saiu desta árvore em 2026-12-14 está em
o corte documental §8.15.
