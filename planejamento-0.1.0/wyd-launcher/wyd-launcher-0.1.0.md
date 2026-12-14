> Pergunta: "em que estado está o `wyd-launcher` hoje e o que falta para ele abrir a primeira fase do plano de camadas?"
> Público: desenvolvimento, arquitetura e QA do `wyd-launcher`
> Dono: equipe do `wyd-launcher`
> Base: [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md); [`reorganizacao-da-ui-em-camadas.md`](docs/planos/reorganizacao-da-ui-em-camadas.md); [`metricas.md`](docs/planos/metricas.md); [`lacunas.md`](lacunas.md); `crates/wyd-launcher/`
> Revisado em: 2026-12-14

**Estado:** execução. As fatias `F1`–`F3` foram entregues em **2026-12-04**: launcher funcional com
atualização por manifesto e patch, verificação de integridade e UI. Os dois planos de reorganização em
camadas são **proposta** de 2026-12-14; abrem com o aceite do dono.

## 1. Escopo

Launcher do jogo: download, verificação e aplicação de patch, termos de aceite e atalho, e a UI que o
acompanha. Não decide regra de jogo, não fala com o servidor de jogo e não escreve SQL.

## 2. O que existe

As medições de módulo, teste e cobertura estão na §2 do
[`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) e na
[`metricas.md`](docs/planos/metricas.md) (`V`, 2026-12-04). Esta página não repete número.

## 3. Decisões do dono (2026-12-14)

| Decisão | Como fica |
|---|---|
| Camadas | `dominio`, `aplicacao`, `adaptadores`, `infra`, `bootstrap` |
| UI | plano próprio, [`reorganizacao-da-ui-em-camadas.md`](docs/planos/reorganizacao-da-ui-em-camadas.md) |
| `G-19` | aceite de termos e atalho aceito em 2026-12-07 |

## 4. O que falta

- **Aceite dos planos**: o dono marca a linha do `wyd-launcher` e a do `wyd-launcher-ui` na §1 do
  `checklist-aceite-donos.md`.
- **Canais** (`Q-LC-1`/`Q-LC-2`): a lista de canais espera captura de tráfego.
- **Manifesto e patch**: o formato está escrito; a origem das versões segue em `lacunas.md`.

## 5. Páginas do sistema

| Página | O que guarda |
|---|---|
| [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) | fonte: camadas, fases e critério de saída |
| [`reorganizacao-da-ui-em-camadas.md`](docs/planos/reorganizacao-da-ui-em-camadas.md) | fonte da UI |
| [`metricas.md`](docs/planos/metricas.md) | medição do planejamento e do crate |
| [`plano-de-testes.md`](docs/planos/plano-de-testes.md) | alvos e o que cada teste prova |
| [`g-19-aceite-de-termos-e-atalho.md`](docs/specs/g-19-aceite-de-termos-e-atalho.md) | aceite de termos e atalho |
| [`lista-de-canais.md`](docs/specs/lista-de-canais.md) | canais do launcher |
| [`manifesto-e-patch.md`](docs/specs/manifesto-e-patch.md) | formato do manifesto e do patch |
| [`requisitos.md`](docs/specs/requisitos.md) | requisitos `RF-LCH` e `RNF-LCH` |
| [`lacunas.md`](lacunas.md) | registro de lacuna e decisão |
| [`proposta-decisoes-launcher.md`](docs/proposta-decisoes-launcher.md) | registro das decisões `Q-LC-*` |

## 6. Como verificar

```bash
cargo nextest run -p wyd-launcher --tests
make doc-build                               # link e âncora do site
```

O registro do que saiu desta árvore em 2026-12-14 está em
[`LIMPEZA-2026-12-14.md`](../LIMPEZA-2026-12-14.md) §8.17.
