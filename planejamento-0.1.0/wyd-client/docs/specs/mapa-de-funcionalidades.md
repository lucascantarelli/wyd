# Mapa de funcionalidades do cliente WYD

> Pergunta: "quais funcionalidades do cliente estão mapeadas, documentadas e qual o estado de cada uma?"
> Público: Produto, arquitetura e desenvolvimento
> Dono: equipe do `wyd-client`
> Base: `docs/specs/requisitos.md` (RF-CLI/RNF-CLI); `docs/specs/inventario-da-arvore.md`; `docs/specs/pedido-ao-titular.md`; `docs/specs/propriedade-intelectual-e-distribuicao.md`
> Revisado em: 2026-11-25

**Estado:** proposto (2026-11-25). Mapa consolidado; captura e distribuição ainda em proposta.

## 1. Funcionalidades mapeadas

| # | Funcionalidade | Requisito | Estado | Onde |
|---|---|---|---|---|
| 1 | Inventário item a item da árvore do cliente | `RF-CLI-001` | proposto (hash/tamanho) | `docs/specs/inventario-da-arvore.md` |
| 2 | Pedido ao titular dos direitos | `RF-CLI-002` | pedido arquivado em 2026-12-04 (decisão de uso) | `docs/specs/pedido-ao-titular.md` |
| 3 | Patches e arquivos de configuração | `RF-CLI-003`,`RF-CLI-004` | CLI `wyd-captura` implementada (56 testes; `contas` gera `contas.seed`/`contas.dev` do `.env`; guarda de `--client-dir` já adaptado ou compartilhado entre sessões; cliente TCP de controle com prazos e erro tipificado); capturas reais executadas em 2026-12-20/21 (6 completas, 0 aceitas; sem segunda leitura independente) | `docs/specs/requisitos.md` |
| 4 | Uso e distribuição (IP) | `RF-CLI-005`,`RF-CLI-006` | `LCLI-05` fechada por decisão de uso (2026-12-04); distribuição congelada | `docs/specs/propriedade-intelectual-e-distribuicao.md` |
| 5 | Lacunas e fechamento | `RF-CLI-007` | fechado (7 fechadas, 0 bloqueadas; `LCLI-03`/`LCLI-05` em 2026-12-16/12-04; `LCLI-02` em 2026-11-25; `V`, 2026-12-17) | `wyd-client-0.1.0.md`, `lacunas.md` |

## 2. O que não está mapeado

- Captura datada do cliente 7662 (A1 autorizada 2026-11-23; execução pendente).
- Segunda leitura com QA e captura A1 (`LCLI-03` fechada como escopo/registro; ficha e golden pendentes como evidência operacional).
- Distribuição pública (congelada; escopo B).

## 3. O que esta página não cobre

- Conteúdo do cliente (binário proprietário, ~344 MB, ignorado pelo git).
- Regra de negócio de jogo (dono: `wyd-core`/`wyd-sim`).
