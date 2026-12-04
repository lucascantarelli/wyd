# WYDCLI-F0 — Inventário e captura

> Pergunta: "o que a fatia F0 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-client`
> Base: `docs/roadmap/roadmap.md` fatia F0; `docs/specs/requisitos.md` (`RF-CLI-001`, `RF-CLI-002`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-11-25

**Estado:** aceito (2026-12-01)
**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-01, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F0 — Inventário e captura
**Fase:** 1


## Contexto

A fatia F0 do `wyd-client` cobre inventário item a item (`docs/specs/inventario-da-arvore.md`), pacote do pedido (`docs/specs/pedido-ao-titular.md`) e existe para
cumprir `RF-CLI-001`, `RF-CLI-002` sem antecipar a fatia seguinte.

## Entregável

inventário item a item (`docs/specs/inventario-da-arvore.md`), pacote do pedido (`docs/specs/pedido-ao-titular.md`)

## DoD

- [ ] inventário com hash/tamanho por arquivo.
- [ ] pedido enviado e protocolado.

## Prova e pendência (2026-12-04)

- [x] inventário com hash/tamanho por arquivo — `registro-do-cliente.md` §3, §4 e §5 mede a árvore e a
  identidade de `WYD.exe`, e `docs/specs/inventario-da-arvore.md` é o inventário item a item (`V`,
  2026-11-22).
- [ ] pedido enviado e protocolado — **substituído por decisão do dono**: `LCLI-05` fechou em
  2026-12-04 declarando o uso técnico do cliente 7662 autorizado **sem pedido formal**, e
  `pedido-ao-titular.md` permanece como registro do que seria pedido. Não há protocolo de terceiro a
  exibir, então a célula fica aberta com o motivo em vez de marcada por suposição.

O `aceito` do cabeçalho é o estado editorial da página, autorizado pelo dono em 2026-12-01; a fatia
aparece como `aceita` com a captura pendente no `roadmap.md`. A captura A1 e a segunda leitura
(`LCLI-03`) não pertencem a esta fatia.

## Fora de escopo

patches

## Depende de

A1 autorizada; pedido ao titular

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F0 concluída em `docs/roadmap/roadmap.md`.
