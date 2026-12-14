> Pergunta: "em que estado está o `wyd-protocol` hoje e o que falta para ele fechar a fase `P0`?"
> Público: desenvolvimento, arquitetura e QA do `wyd-protocol`
> Dono: equipe do `wyd-protocol`
> Base: [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md); [`metricas.md`](docs/planos/metricas.md); [`requisitos.md`](docs/specs/requisitos.md); [`lacunas.md`](lacunas.md); `crates/wyd-protocol/`
> Revisado em: 2026-12-14

**Estado:** execução. O catálogo tem 198 opcodes e 23 layouts de payload portados; o build-alvo é
**7662** (`ADR-PRT-0001`). Nenhuma das 5 famílias de golden de captura foi aceita. A reorganização em
camadas é **proposta** de 2026-12-14; as fases `P0`–`P5` abrem com o aceite do dono.

## 1. Escopo

Modelo de fio, codec, validação e tabelas geradas. O `wyd-protocol` é a fonte do contrato de bytes que
`wyd-net` transporta e `wyd-core` interpreta; não abre socket e não decide regra de jogo.

## 2. O que existe

As medições de módulo, teste e catálogo estão na §2 do
[`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) e na
[`metricas.md`](docs/planos/metricas.md) (`V`, 2026-12-04). Esta página não repete número.

## 3. Decisões do dono (2026-12-14)

| Decisão | Como fica |
|---|---|
| Camadas | `dominio`, `aplicacao`, `adaptadores`, `infra`, `bootstrap` |
| Fases | `P0`–`P5` |
| Cobertura | 85% na fase `P0`, sem os arquivos `generated` |
| Teto de arquivo | 300 linhas com guarda; 3 arquivos acima hoje viram dívida em `P2`–`P3` |

## 4. O que falta

- **Aceite do plano**: o dono marca a linha do `wyd-protocol` na §1 do `checklist-aceite-donos.md`.
- **Goldens de captura**: 0 de 5 famílias aceitas; sem captura, o cenário de fio fica em `H`
  (`LPRT-03`/`LPRT-06`).
- **Lacunas de prova**: 2 das 20 seguem bloqueadas por prova (`lacunas.md` §1).

## 5. Páginas do sistema

| Página | O que guarda |
|---|---|
| [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md) | fonte: camadas, fases `P0`–`P5`, contratos de fio |
| [`metricas.md`](docs/planos/metricas.md) | medição do planejamento e do crate |
| [`plano-de-testes.md`](docs/planos/plano-de-testes.md) | alvos e o que cada teste prova |
| [`requisitos.md`](docs/specs/requisitos.md) | requisitos `RF-PRT` e `RNF-PRT` |
| [`lacunas.md`](lacunas.md) | registro de lacuna e decisão |
| [`proposta-decisoes-protocol.md`](docs/proposta-decisoes-protocol.md) | registro das decisões `Q-PRT-*` |

## 6. Como verificar

```bash
cargo nextest run -p wyd-protocol --tests
make doc-build                              # link e âncora do site
```

O registro do que saiu desta árvore em 2026-12-14 está em
[`LIMPEZA-2026-12-14.md`](../LIMPEZA-2026-12-14.md) §8.18.
