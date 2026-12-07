# ADR-OPS-0016 — Estrutura de módulos, nomenclatura e padrões por crate (adoção da decisão `0002`)

> Pergunta: \"por que a `0.1.0` adota a árvore por domínio e os padrões por crate do legado, e como isso se verifica?\"
> Público: Arquitetura e todos os sistemas
> Dono: equipe do `wyd-ops` (com aprovação de arquitetura)
> Base: `deprecated/docs/arquitetura/adr/0002-estrutura-modulos.md`; `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §4; `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`
> Revisado em: 2026-12-05

**Estado:** proposto (2026-12-07) — aceito em 2026-12-06; sem implementação concluída (issue #414 aberta) — **adota** a decisão do `deprecated` (`0002`, nível 4, `H`), aprovada pelo dono em 2026-12-06.
**Implementação:** [#414](https://github.com/lucascantarelli/wyd/issues/414)

## Contexto

O `deprecated` decidiu a **estrutura de módulos por domínio** com `mod.rs` apenas declarativo,
tabelas geradas isoladas em `generated/`, testes de integração em `tests/` e padrões listados
(Facade, Newtype, enum+match, Typestate, Strategy, Repository, State machine, Builder, Adapter)
(`H`: leitura do ADR `0002`). A `0.1.0` tem árvore por domínio em `wyd-core`, `wyd-server`,
`wyd-admin` e `wyd-net`, mas **sem ADR** registrado (`V`, 2026-12-05).

Medição (`V`, 2026-12-05):

| Fato | Medição |
|---|---|
| Árvore por domínio | `crates/wyd-server/src/{auth,capture,channel,control,health,lifecycle,login,metrics,peer}` |
| `mod.rs` declarativo | verificado por `make layout` |
| ADR de estrutura de módulos na `0.1.0` | **nenhum** |
| Proibição de `utils.rs`/`helpers.rs`/`misc.rs` | não registrada como ADR |

## Decisão

A `0.1.0` **propõe adotar a estrutura de módulos por domínio e os padrões por crate do legado**:
diretório por domínio, `mod.rs` apenas declarativo, tabelas geradas isoladas em `generated/`, testes
de integração em `tests/`, nomes em `snake_case` por domínio, e os padrões listados. Nenhum arquivo
novo fora dessa árvore sem ADR.

## Consequências

- **Positivas:** fecha a lacuna de estrutura; fronteiras claras e revisão previsível.
- **Negativas/custos:** exige revisão da árvore existente e atualização da norma quando uma crate
  precisar de estrutura diferente.
- **O que muda nos outros sistemas:** todos os crates passam a seguir a mesma norma. Nenhum
  contrato de fio muda.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Manter módulos planos na raiz da crate | mistura domínios, cresce sem limite |
| Um arquivo por opcode | fragmentação sem ganho |
| `build.rs` gerando tabelas | etapa de build e falha silenciosa |

## Como verificar

```bash
# 1. árvore por domínio existe
ls crates/wyd-server/src/{auth,capture,channel,control,health,lifecycle,login,metrics,peer}

# 2. nenhum ADR de estrutura de módulos existe hoje (prova do estado atual)
grep -rn 'estrutura de módulos\|padrões por crate' wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr --include='*.md' | grep -v 'adr-ops-0016'   # sem saída relevante

# 3. gate de árvore
make layout
```

A decisão entra em vigor quando existir ADR aceito e `make layout` verde.

## Referências

- `deprecated/docs/arquitetura/adr/0002-estrutura-modulos.md` (nível 4, `H`).
- `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` §4.
- `ADR-OPS-0001` (workspace Cargo único).
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.1.
