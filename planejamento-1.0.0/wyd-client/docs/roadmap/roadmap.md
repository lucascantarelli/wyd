> Pergunta: "em que ordem o `wyd-client` é construído?"
> Público: produto, arquitetura e desenvolvedor novo
> Dono: equipe do `wyd-client`
> Base: `docs/specs/requisitos.md`; `docs/arquitetura/componentes.md`; `wyd-portal/docs/roadmap/roadmap.md` (molde, não conteúdo)
> Revisado em: 2026-12-04

**Estado:** aceito (2026-12-04; F1 e F2 concluídas em 2026-12-04 dentro do escopo de patch, configuração e cobertura; F3 (decodificação dos binários) e a perna de captura seguem pendentes de `LCLI-03`/A1).

## 1. Regras do fatiamento

1. Fatia só entra se o DoD tiver comando ou arquivo verificável.
2. Nenhuma informação de IP/credencial do titular entra em documento.
3. Toda fatia de captura inclui hash e tamanho do artefato.
4. Dependência de pedido externo é explícita.

## 2. Fatias

Fase, requisitos, dependência, entregável, DoD e fora de escopo de cada fatia têm **dono único na
página da issue**; esta página cita o link e não repete. A ordem abaixo é a do roadmap, e a prova
de término é o `## DoD` da página citada.

| Ordem | Fatia | Página (detalhe e §Skills) | Estado |
|---:|---|---|---|
| 1 | F0 — Inventário e captura | [`WYDCLI-F0`](WYDCLI-F0.md) §Skills | aceita (`aceito` em 2026-12-01; captura A1 pendente em `LCLI-03`) |
| 2 | F1 — Patches e configuração do cliente | [`WYDCLI-F1`](WYDCLI-F1.md) §Skills | concluída (`aceito` em 2026-12-02; patch real aplicado em cópia, 3 casos verdes) |
| 3 | F2 — Fechamento | [`WYDCLI-F2`](WYDCLI-F2.md) §Skills | concluída (`aceito` em 2026-12-02; cobertura 86,09%) |
| 4 | F3 — Decodificação dos binários | [`WYDCLI-F3`](WYDCLI-F3.md) §Skills | pendente (depende de `LCLI-03`/A1) |

## 3. Ordem e dependências

A sequência de execução é a da tabela de §2, na ordem das linhas. O que cada fatia exige antes
de começar — outra fatia, lote de schema, lacuna, captura ou decisão — é o campo `## Depende de`
da página dela; esta página não repete aresta nem grafo.

## 4. Riscos por fatia

| Fatia | Risco | Mitigação |
|---|---|---|
| F0 | pedido não respondido | escopo B; responsável nominal |
| F1 | config quebra cliente | teste de regressão |
| F2 | lacuna sem dono | `lacunas.md` com owner+prazo |
| F3 | layout fechado por hipótese do legado | `decodificar-binario`: round-trip e domínio por campo; `SkillData`/`Mixlist`/`object` medidos; política de enum fechada em `LCLI-06` (2026-12-03; `LCLI-07` fechada) |

## 5. O que este roadmap não faz

- Não estima prazo em dias.
- Não cria issue, milestone ou board.
