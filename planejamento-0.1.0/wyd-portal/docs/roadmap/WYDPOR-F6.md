# WYDPOR-F6 — CMS e launcher

> Pergunta: "o que a fatia F6 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-portal`
> Base: `docs/roadmap/roadmap.md` fatia F6; `docs/specs/requisitos.md` (`RF-POR-006` (edição)); `docs/arquitetura/componentes.md`
> Revisado em: 2026-11-25
> DoD remedido em: 2026-12-11 (caixas fechadas com prova ou com escopo registrado)

**Estado:** aceito (2026-12-02)

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F6 — CMS e launcher
**Fase:** 5


## Contexto

A fatia F6 do `wyd-portal` cobre `/admin/conteudo/noticias`, `/admin/conteudo/wydpedia`, `/admin/launcher` e existe para
cumprir `RF-POR-006` (edição) sem antecipar a fatia seguinte.

## Entregável

`/admin/conteudo/noticias`, `/admin/conteudo/wydpedia`, `/admin/launcher`

## DoD

- [x] publicar/despublicar notícia reflete no público. — `V`, 2026-12-11: `wyd-portal/tests/e2e/planejamento.mjs` F6 publica o rascunho e exige a notícia em `/noticias`; em seguida despublica e reprova se ela continua no público. A rota é `force-dynamic`, então o efeito é imediato, não “em até um ciclo”.
- [x] versão de launcher só publica manifesto íntegro. — `V`, 2026-12-11: o mesmo bloco envia SHA de 3 caracteres e recebe `400`; com 64 caracteres hexa recebe `201` e a versão aparece em `/download`.

## Fora de escopo

geração de patch e upload de binário (`wyd-ops`)

## Depende de

— (`0030` aprovado em 2026-11-20: `news`, `banner`, `guide`, `launcher_release`)

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F6 concluída em `docs/roadmap/roadmap.md`.
