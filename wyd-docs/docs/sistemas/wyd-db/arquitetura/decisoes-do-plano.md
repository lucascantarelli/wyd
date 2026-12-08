> Pergunta: "quais decisões D-1–D-8 do plano do `wyd-db` estão aprovadas, com que data e onde conferir?"
> Público: arquitetura, produto e revisores do planejamento
> Dono: equipe do `wyd-db`
> Base: `wyd-db-0.1.0.md` §12; `lacunas.md` §2; `plano-migrations.md` §3
> Revisado em: 2026-11-29

**Estado:** proposto (2026-11-29)

# Decisões do plano — `WYDDB-D-1`–`WYDDB-D-8`

Este é o ledger canônico das oito decisões de plano do `wyd-db`. A tabela da §12 do
`wyd-db-0.1.0.md` permanece o registro do texto aprovado; esta página
materializa a linha conferível de cada decisão, com estado, data, dono e evidência. A §12 aponta
para cá e mantém os mesmos estados.

O ledger **não** é registro de lacuna: `lacunas.md` continua dono do estado das lacunas, e nenhuma
linha `D-*` entra no placar global. As referências `P5`, `P6` e `P7` são apenas ligações para as
lacunas que já mencionam essas decisões.

## 1. Ledger

| Chave | Decisão | Estado | Data | Dono | Evidência | Ref. lacuna |
|---|---|---|---|---|---|---|
| `WYDDB-D-1` | escopo da `0.1.0` = série reescrita do zero, com a identidade em `0001_bootstrap.sql` (schemas + `content_version`) e `0003_portal_person.sql` (pessoa), e os demais domínios escritos inteiros na mesma ordem: **36 arquivos**, **109 tabelas** e `SCHEMA_VERSION = 36` na troca — planejado, fonte `plano-migrations.md` §3 (recontado em 2026-11-22, `M30`/`M31`, em 2026-12-02, `0035`, e em 2026-12-06, `0036`) | aprovada | 2026-11-19 | — (não registrado na fonte) | `wyd-db-0.1.0.md` §1.2; `plano-migrations.md` §3 | `P5`, `P6` |
| `WYDDB-D-2` | dicionário em duas camadas: 19 páginas de domínio + **109** geradas | aprovada | 2026-11-22 | — (não registrado na fonte) | — (não registrado na fonte) | `P6` |
| `WYDDB-D-3` | **revista em 2026-11-18:** 58 páginas de módulo (§6.16) — 24 no restante do crate e, em `src/migrate/` e `src/provision/`, **uma página por arquivo** (34), com `mod.rs` incluído; o espelho 1:1 continua proibido no resto do crate | aprovada | 2026-11-22 | — (não registrado na fonte) | `wyd-db-0.1.0.md` §6.16 | `P7` |
| `WYDDB-D-4` | uma página por arquivo da série nova (**34** arquivos, `0001`–`0034`), sem SQL na pasta | aprovada | 2026-11-22 | — (não registrado na fonte) | `plano-migrations.md` §3 | `P6` |
| `WYDDB-D-5` | prefixos de ID de §9.1, independentes de qualquer numeração anterior | aprovada | 2026-11-22 | — (não registrado na fonte) | `wyd-db-0.1.0.md` §9.1 | — |
| `WYDDB-D-6` | `docs/` é a fonte do site; `migrations/`, `src/`, `tests/`, `prompts/`, `skills/` não são publicados | aprovada | 2026-11-22 | — (não registrado na fonte) | — (não registrado na fonte) | — |
| `WYDDB-D-7` | 40 issues iniciais distribuídas nas 7 fases de §6.10 | aprovada | 2026-11-22 | — (não registrado na fonte) | ``docs/roadmap/fases.md`` (`planejamento-0.1.0/wyd-db/docs/roadmap/fases.md`); `wyd-ops/docs/github-mapping.md` §7 | — |
| `WYDDB-D-8` | o teto de páginas autorais é o medido em `planos/metricas.md` (a série reescrita muda a contagem); página que não responder a §2 é descartada | aprovada | 2026-11-22 | — (não registrado na fonte) | ``docs/planos/metricas.md`` (`planejamento-0.1.0/wyd-db/docs/planos/metricas.md`) | — |

**`D-7`:** o estado é `aprovada` porque o que foi aprovado é a **distribuição** das 40 issues; a
criação das issues #82–#121 é evidência de execução, não um segundo estado. **`D-8`:** o teto medido
é evidência; a decisão não é reaberta nem reclassificada por causa da medição.

## 2. O que este ledger não faz

- Não decide lacuna, não fecha `P5`/`P6`/`P7` e não entra no placar de `lacunas.md`.
- Não substitui o texto integral da §12; a decisão literária continua lá.
- Não registra dono ou evidência que a fonte não declare: onde a §12 silencia, a célula diz
  `— (não registrado na fonte)`.
