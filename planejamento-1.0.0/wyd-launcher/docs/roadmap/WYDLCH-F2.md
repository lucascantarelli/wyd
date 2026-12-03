# WYDLCH-F2 — Serverlist e itemlist

> Pergunta: "o que a fatia F2 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-launcher`
> Base: `docs/roadmap/roadmap.md` fatia F2; `docs/specs/requisitos.md` (`RF-LCH-005`, `RF-LCH-006`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-11-25

**Estado:** aceito (2026-12-02)

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F2 — Serverlist e itemlist
**Fase:** 2


## Contexto

A fatia F2 do `wyd-launcher` cobre leitura de serverlist/itemlist, conexão ao canal e existe para
cumprir `RF-LCH-005`, `RF-LCH-006` sem antecipar a fatia seguinte.

## Entregável

leitura de serverlist/itemlist, conexão ao canal

## DoD

- [x] lista vazia mostra estado vazio. (`serverlist::canais_do_grid` devolve vetor vazio;
      `tests/serverlist_integracao.rs::lista_vazia_mostra_estado_vazio`, verde)
- [x] canal inválido é recusado. (`serverlist::validar_canal` recusa canal 0 e fora de
      `1..CHANNEL_COUNT`; `tests/serverlist_integracao.rs::canal_invalido_e_recusado`, verde)

A conexão ao canal do entregável continua fora: depende do transporte de `wyd-net`, que o
leiaute de fio do `wyd-protocol` bloqueia (captura S7). Esta fatia entrega leitura e validação.

## Fora de escopo

telemetria

## Depende de

F1

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F2 concluída em `docs/roadmap/roadmap.md`.
