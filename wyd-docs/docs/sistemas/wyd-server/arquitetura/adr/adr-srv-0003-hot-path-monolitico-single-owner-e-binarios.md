# ADR-SRV-0003 — Hot path monolítico por nó, dono único do estado e binários de serviço (adoção de `0001`/`0022`/`0026` e OW-1)

> Pergunta: \"por que a `0.1.0` mantém o hot path monolítico por nó, um único dono do estado de mundo e binários de serviço separados, e como isso se verifica?\"
> Público: Arquitetura, `wyd-server`, `wyd-net` e `wyd-core`
> Dono: equipe do `wyd-server` (com aprovação de arquitetura)
> Base: `deprecated/docs/arquitetura/adr/0001-hot-path-monolitico.md`, `0022-binarios-de-servico.md`, `0026-arvore-por-dominio-no-wyd-server.md`; OpenWYD OW-1; `planejamento-0.1.0/wyd-server/wyd-server-0.1.0.md`; `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §4, §5, §8 (P0-2)
> Revisado em: 2026-12-05

**Estado:** proposto (2026-12-07) — aceito em 2026-12-06; sem implementação concluída (issue #405 aberta) — aprovado pelo dono do `wyd-server` (com aprovação de arquitetura) em 2026-12-06,
**Implementação:** [#405](https://github.com/lucascantarelli/wyd/issues/405)
após questionamento nativo (opção “Adotar”).

## Contexto

O `deprecated` decidiu que o **hot path é monolítico por nó**, que a **árvore do `wyd-server` é por domínio**
e que existem **binários de serviço** (`ecap`, `peer-a1`) (`H`: leitura dos ADRs `0001`, `0022`, `0026`).
O OpenWYD reforça a invariante de **um único dono do estado de mundo**, sem lock (OW-1). A `0.1.0` implementou
`lifecycle`/`composition` e `tick` em `wyd-core`, mas **não registrou a regra**; `LPRT-03`/`LPRT-06` seguem
bloqueados como prova de fio (`V`, 2026-12-05).

Medição (`V`, 2026-12-05):

| Fato | Medição |
|---|---|
| Hot path monolítico por nó | `crates/wyd-server/src/{lifecycle,composition}`; tick em `crates/wyd-core/src/tick` |
| Árvore por domínio no `wyd-server` | `crates/wyd-server/src/{auth,capture,channel,control,health,lifecycle,login,metrics,peer}` |
| Binários de serviço | `crates/wyd-server/src/bin/{ecap,peer-a1}.rs` |
| ADR de hot path/single owner na `0.1.0` | **nenhum** |
| Prova de fio (handshake) | **nenhuma** (`LPRT-03`/`LPRT-06` bloqueados) |

## Decisão

A `0.1.0` **propõe adotar o hot path monolítico por nó com dono único do estado de mundo e binários de
serviço separados**: um único nó dono do estado vivo por partição, I/O fora do tick, e `ecap`/`peer-a1` como
binários distintos do servidor de jogo.

## Consequências

- **Positivas:** fecha a lacuna de autoridade (P0-2); evita segundo escritor do mundo e I/O no tick.
- **Negativas/custos:** exige teste que falhe com I/O no tick e captura do cliente 7662 para provar fio.
- **O que muda nos outros sistemas:** `wyd-net` consome o contrato de tick; `wyd-core` não escreve estado
  vivo; `wyd-portal` só lê. Nenhum contrato de fio muda até haver captura.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Estado compartilhado com lock | é o defeito que OW-1 recusa |
| I/O de banco dentro do tick | quebra a latência do hot path, como no legado antes de `0001` |
| Binário único com modos | mistura hot path com cold path, como antes de `0022` |
| Manter como está e não registrar | deixa a regra sem dono e sem prova |

## Como verificar

```bash
# 1. hot path e árvore por domínio existem
ls crates/wyd-server/src/{lifecycle,composition} crates/wyd-server/src/bin/{ecap,peer-a1}.rs

# 2. nenhum ADR de hot path/single owner existe hoje (prova do estado atual)
grep -rn 'single.owner\|dono único do estado\|hot path monolítico' wyd-docs/docs/sistemas/wyd-server/arquitetura/adr --include='*.md' | grep -v 'adr-srv-0003'   # sem saída relevante

# 3. lacunas relacionadas
grep -n 'LPRT-03\|LPRT-06\|hot path\|single owner' planejamento-0.1.0/wyd-server/lacunas.md | head
```

A decisão entra em vigor quando existir ADR aceito e teste que falhe com I/O no tick.

## Referências

- `deprecated/docs/arquitetura/adr/0001-hot-path-monolitico.md`, `0022-binarios-de-servico.md`,
  `0026-arvore-por-dominio-no-wyd-server.md` (nível 4, `H`).
- OpenWYD OW-1 (dono único do estado de mundo).
- `planejamento-0.1.0/wyd-server/wyd-server-0.1.0.md`; `LPRT-03`/`LPRT-06` (bloqueados como prova).
- `ADR-SRV-0001` (captura S7); `ADR-SRV-0002` (autoridade server-side).
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.1.
