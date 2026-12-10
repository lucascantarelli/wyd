# WYDPOR-F7 — Armaria read-only

> Pergunta: "o que a fatia F7 entrega, do que ela depende e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-portal`
> Base: `docs/roadmap/roadmap.md` fatia F7; `docs/specs/requisitos.md` (`RF-POR-019` a `RF-POR-022`, `RNF-POR-008`); `docs/arquitetura/componentes.md`
> Revisado em: 2026-11-25
> DoD remedido em: 2026-12-10

**Estado:** aceito (2026-12-02)

**Aceite:** o dono autorizou a execução e o aceite desta página em 2026-12-02, nesta sessão.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fatia:** F7 — Armaria read-only
**Fase:** 6


## Contexto

A fatia F7 do `wyd-portal` cobre `/personagem/[id]` com cabeçalho, os 16 slots, habilidades, ficha do item, filtro e ordenação e existe para
cumprir `RF-POR-019` a `RF-POR-022`, `RNF-POR-008` sem antecipar a fatia seguinte.

## Entregável

`/personagem/[id]` com cabeçalho, os 16 slots, habilidades, ficha do item, filtro e ordenação

## DoD

Cada caixa marcada nomeia a prova; caixa sem prova continua aberta (`V`, 2026-12-09).

- [x] rota responde sem sessão. — `wyd-portal/tests/e2e/planejamento.mjs` F7: `GET /personagem/{id}` sem cookie devolve `200`, e a ficha é lida por `portal.v_character_armory` e `portal.v_character_equipment` (`0038`). O `200` só vale como prova do papel real desde o PR #506: antes dele o servidor do E2E subia com a DSN de superusuário e passava por cima do `42501`; hoje ele sobe com a DSN de `wyd_portal`, `provePapelDoRuntime()` reprova antes da primeira rota se `current_user` não for `wyd_portal`, `proveSerieAplicadaNoPortal()` consulta os treze objetos de `portal` que o BFF lê (sem tocar em `game`) e `proveHomeERankings()` exige `200` na home e em `/rankings` (`V`, 2026-12-11).
- [x] personagem apagado devolve `404`. — mesmo bloco: `deletedChar` (`deleted_at` preenchido) devolve `404`.
- [x] resposta sem `account_id`, e-mail, IP ou ouro. — `wyd-portal/src/bff/dominio/armaria.ts` lê só as views do perfil; o E2E reprova quando o e-mail da conta ou `coin` aparecem na resposta.
- [x] slot vazio e item não catalogado não quebram a página. — E2E F7: a resposta traz `vazio` e `não catalogado`.
- [ ] a ficha exibe habilidades especiais pelo símbolo e, quando houver origem provada, dano e alcance. — **falta**: a ficha lista nome, categoria e maestria; símbolo, dano e alcance não existem no código.
- [x] durabilidade não aparece como número. — E2E F7 reprova `/durabilidade/i` no perfil; F3 já reprovava a ficha do item em `/wydpedia/item/[id]`.
- [x] `stat_source` declara o que não foi medido e nenhum número é inventado. — `/wydpedia/item/[id]` publica `stat_source` e o aviso de que dano, alcance e durabilidade não são medidos; o E2E F3 confere `effect_names`.
- [x] nenhuma escrita do portal em `game`. — `crates/wyd-db/migrations/0001_bootstrap.sql` não dá `USAGE` de `game` a `wyd_portal`, então o papel não lê nem escreve lá direto; `proveFronteiraDoPapel()` confere `has_schema_privilege('wyd_portal','game','USAGE') = false` pela conexão de teste (superusuário), e `proveSerieAplicadaNoPortal()` consulta home e ranking por `portal` com a conexão do próprio papel. O E2E não usa `SET ROLE`: ele sobe com a DSN de `wyd_portal` e `provePapelDoRuntime()` reprova antes da primeira rota se `current_user` não for `wyd_portal`, o que é mais estrito que trocar de papel na sessão (`V`, 2026-12-10).

## Fora de escopo

edição de perfil, importação manual de dado, simulador de build

## Depende de

F2; views de `wyd-db/armaria-e-mercado.md` §2 no lote; `LAC-POR-08` fechada em 2026-11-22 (ficha publica só o provado; captura em `P-POR-08`)

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída do comando do DoD no PR, com a fatia F7 concluída em `docs/roadmap/roadmap.md`.
