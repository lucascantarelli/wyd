# WYDPRT-0.9.0 — fatia 0.9.0 do fio

> Pergunta: "que issues entram na fatia 0.9.0 e como sei que ela terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-protocol`
> Base: `docs/roadmap/fases.md` §3; `wyd-protocol-0.1.0.md` §4, §9 e §9.1; `lacunas.md`
> Revisado em: 2026-11-25

**Estado:** proposto (2026-11-25)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** 0.9.0


## Contexto

A numeração `WYDPRT-nnn` de cada issue é aplicada por `wyd-protocol-0.1.0.md` §7 e não é antecipada
aqui; esta página fixa o escopo da fatia 0.9.0 e o que ela prova.

## Entregável

matriz de capacidade por variante (`LPRT-15`), fuzz agendado (`LPRT-14`) e fechamento das páginas `aceitas`

## DoD

- [ ] Todas as issues da fatia 0.9.0 fechadas com evidência e golden datado quando houver byte novo.
- [ ] `cargo test -p wyd-protocol` e o gate do sistema verdes.
- [ ] Nenhuma linha de fio sem prova (`V`) ou hipótese marcada (`H` com o ID da lacuna).

## Fora de escopo

Famílias e versões seguintes; captura em produção (`wyd-ops`); regra de jogo (`wyd-core`/`wyd-sim`).

## Depende de

Fase anterior de `docs/roadmap/fases.md` §3; captura `LPRT-03`/`LPRT-06` quando a fatia exigir byte novo.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `escrever-infra` |
| `skills_complementares` | `writing-plans` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

**Pendência de skill (2026-12-04).** O corpo da issue #180 pede `github-actions-docs`; esta página
declara `escrever-infra`. O fuzz agendado (`LPRT-14`) é job de CI e a matriz por variante (`LPRT-15`) é
spec de pacote, então cada skill cobre metade. **Candidata:** `escrever-spec-de-pacote` para a matriz,
com `escrever-infra` só para o agendamento. **Pergunta ao dono:** manter a `skill_principal` atual ou
trocar pela candidata? A decisão é do produto e nada foi alterado no campo até a resposta.

## Evidência ao fechar

Saída de `cargo test` e `goldens/catalogo.md` atualizado no PR.
