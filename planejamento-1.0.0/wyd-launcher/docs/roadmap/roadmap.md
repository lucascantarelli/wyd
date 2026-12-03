> Pergunta: "em que ordem o `wyd-launcher` é construído?"
> Público: produto, arquitetura e desenvolvedor novo
> Dono: equipe do `wyd-launcher`
> Base: `docs/specs/requisitos.md`; `docs/arquitetura/componentes.md`; `wyd-portal/docs/roadmap/roadmap.md` (molde, não conteúdo)
> Revisado em: 2026-12-02

**Estado:** proposto (2026-11-25). F0 aceita em 2026-12-01; F1 e F2 concluídas em 2026-12-02; F3
concluída em 2026-12-03.

## 1. Regras do fatiamento

1. Fatia só entra se o DoD tiver comando ou arquivo verificável.
2. Toda fatia de patch inclui verificação de integridade do manifesto.
3. Toda fatia administrativa inclui teste de permissão negada.
4. Dependência de `wyd-ops` (upload) é explícita.

## 2. Fatias

Fase, requisitos, dependência, entregável, DoD e fora de escopo de cada fatia têm **dono único na
página da issue**; esta página cita o link e não repete. A ordem abaixo é a do roadmap, e a prova
de término é o `## DoD` da página citada.

| Ordem | Fatia | Página (detalhe e §Skills) | Estado em 2026-12-03 |
|---:|---|---|---|
| 1 | F0 — Fundação Tauri | [`WYDLCH-F0`](WYDLCH-F0.md) §Skills | aceita |
| 2 | F1 — Manifesto e patch | [`WYDLCH-F1`](WYDLCH-F1.md) §Skills | concluída (`aceito` em 2026-12-02; download HTTPS fora) |
| 3 | F2 — Serverlist e itemlist | [`WYDLCH-F2`](WYDLCH-F2.md) §Skills | concluída (`aceito` em 2026-12-02; leitura e validação; conexão ao canal bloqueada por `wyd-net`/S7) |
| 4 | F3 — Suíte, E2E e anti-skip | [`WYDLCH-F3`](WYDLCH-F3.md) §Skills | concluída (`aceito` em 2026-12-02; suíte sem `SKIP`, cobertura 89,70%) |

## 3. Ordem e dependências

A sequência de execução é a da tabela de §2, na ordem das linhas. O que cada fatia exige antes
de começar — outra fatia, lote de schema, lacuna, captura ou decisão — é o campo `## Depende de`
da página dela; esta página não repete aresta nem grafo.

## 4. Riscos por fatia

| Fatia | Risco | Mitigação |
|---|---|---|
| F1 | manifesto corrompido aplicado | verificação de hash obrigatória |
| F2 | canal errado | validação de URL |
| F3 | SKIP silencioso | gate de anti-skip |

## 5. O que este roadmap não faz

- Não estima prazo em dias.
- Não cria issue, milestone ou board.
