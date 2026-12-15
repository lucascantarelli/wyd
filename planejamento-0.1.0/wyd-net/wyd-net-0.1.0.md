> Pergunta: "em que estado está o `wyd-net` hoje e o que falta para fechar as fases `N3`–`N5`?"
> Público: desenvolvimento, arquitetura e QA do `wyd-net`
> Dono: equipe do `wyd-net`
> Base: [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md); [`lacunas.md`](lacunas.md); [`requisitos.md`](docs/specs/requisitos.md); [`proposta-decisoes-net.md`](docs/proposta-decisoes-net.md); `crates/wyd-net/`
> Revisado em: 2026-12-15

**Estado:** execução. As fatias `F1`–`F4` foram entregues em **2026-12-04**: transporte Tokio, sessão
única, limites, backpressure e métricas. O plano de camadas foi aceito em 2026-12-15 e as fases `N0`,
`N1` e `N2` foram aplicadas no mesmo dia (`reconnect`/`routing` removidos, `modelo/` e `dominio/{sessao,taxa,pressao}`
puros sem Tokio e 36 testes verdes: 23 lib, 12 integração, 1 carga); `N3`–`N5` seguem pendentes.

## 1. Escopo

Transporte e sessão: separa política de sessão, caso de uso de conexão e adaptador Tokio, sem duplicar o
codec do `wyd-protocol`. Não decide regra de jogo e não escreve SQL.

## 2. O que existe

As medições de módulo, função pública, alvo de teste e bloco `#[test]` estão na §2 do
[`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) (`V`, 2026-12-15: 36 testes
verdes, 19 `.rs` em `src/`). Esta página não repete número.

## 3. Decisões do dono (2026-12-14)

| Decisão | Como fica |
|---|---|
| Camadas | `dominio`, `aplicacao`, `adaptadores`, `infra`, `bootstrap` |
| Fases | `N0`–`N5` |
| Piso de cobertura | 80% no ramo, lido do `lcov.info` |
| `LNET-01` | medir antes da `N3`, sem valor provisório: janela com o server no Compose e os bots em loopback |
| Teto de arquivo | 300 linhas, com guarda |

## 4. O que falta

- **Aceite do plano**: concluído em 2026-12-15; `N0`, `N1` e `N2` executadas (36 testes verdes; `dominio/sessao.rs` ganhou 2 testes síncronos sem socket).
- **`LNET-01`**: a medição de limite é a única lacuna aberta do sistema, e ela destrava a `N3`.
- **Handshake de fio** (`LPRT-03`/`LPRT-06`): sem captura, o cenário de fio fica em `H`.

## 5. Páginas do sistema

| Página | O que guarda |
|---|---|
| [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) | fonte: camadas, fases `N0`–`N5`, alvos de teste e critério de saída |
| [`lacunas.md`](lacunas.md) | registro de lacuna e decisão |
| [`requisitos.md`](docs/specs/requisitos.md) | requisitos `RF-NET` e `RNF-NET` |
| [`proposta-decisoes-net.md`](docs/proposta-decisoes-net.md) | registro das decisões `Q-NET-*` |

## 6. Como verificar

```bash
cargo nextest run -p wyd-net --tests        # alvos integracao e carga
make doc-build                               # link e âncora do site
```

O registro do que saiu desta árvore em 2026-12-14 está em
o corte documental §8.13.
