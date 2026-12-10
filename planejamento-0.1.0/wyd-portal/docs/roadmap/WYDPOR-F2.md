# WYDPOR-F2 — Portal público: home, notícias e rankings

> Pergunta: "o que a fatia F2 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-portal`
> Base: `docs/roadmap/roadmap.md` fatia F2; `docs/specs/requisitos.md` (`RF-POR-005`, `RF-POR-006`, `RF-POR-007`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-11-25
> DoD remedido em: 2026-12-11 (caixas fechadas com prova ou com escopo registrado)

**Estado:** aceito (2026-12-02)

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F2 — Portal público: home, notícias e rankings
**Fase:** 3


## Contexto

A fatia F2 do `wyd-portal` cobre home, `/noticias*`, `/rankings`, `/download` e existe para
cumprir `RF-POR-005`, `RF-POR-006`, `RF-POR-007` sem antecipar a fatia seguinte.

## Entregável

home, `/noticias*`, `/rankings`, `/download`

## DoD

- [x] home publica a contagem do banco e a hora da medição. — `V`, 2026-12-11: `wyd-portal/tests/e2e/planejamento.mjs` F2 exige `200` e a marca `Medido agora` na home; a contagem é a do banco do teste, não um zero fixo. O caso “banco vazio” não tem asserção própria porque o E2E nunca roda com o banco vazio, e o texto antigo prometia algo que o teste não mede.
- [x] ranking exclui `deleted_at`. — `V`, 2026-12-11: o mesmo bloco reprova se o personagem com `deleted_at` aparece em `/rankings`.
- [x] rascunho de notícia não aparece. — `V`, 2026-12-11: o bloco publica uma notícia e grava um rascunho; o teste exige a publicada na home e reprova a presença do rascunho.

## Fora de escopo

WYDpedia e atlas

## Depende de

F0; views de `0029`; lote das tabelas `portal.news`/`banner` para notícias

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `escrever-infra` |
| `skills_complementares` | `writing-plans` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F2 concluída em `docs/roadmap/roadmap.md`.
