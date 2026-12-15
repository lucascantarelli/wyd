> Pergunta: "em que estado está o `wyd-protocol` hoje e o que falta para fechar as fases de camadas?"
> Público: desenvolvimento, arquitetura e QA do `wyd-protocol`
> Dono: equipe do `wyd-protocol`
> Base: [`reorganizacao-em-camadas.md`](docs/planos/reorganizacao-em-camadas.md); [`metricas.md`](docs/planos/metricas.md); [`requisitos.md`](docs/specs/requisitos.md); [`lacunas.md`](lacunas.md); `crates/wyd-protocol/`
> Revisado em: 2026-12-14

**Estado:** execução. O catálogo tem 198 opcodes e 23 layouts de payload portados; o build-alvo é
**7662** (`ADR-PRT-0001`). Nenhuma das 5 famílias de golden de captura foi aceita. O plano de camadas
foi aceito em 2026-12-15 e as fases `P0`, `P1` e `P2` foram executadas no mesmo dia (83 testes
verdes: 59 lib, 20 contrato, 4 integração); `P3`–`P5` seguem pendentes.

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
| Teto de arquivo | 300 linhas com guarda; nenhum arquivo manual acima do teto; tabela gerada é exceção |

## 4. O que falta

- **Aceite do plano**: concluído em 2026-12-15; `P0`, `P1` e `P2` executadas (83 testes: 59 lib, 20 contrato, 4 integração); `P3`–`P5` pendentes.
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
o corte documental §8.18.
