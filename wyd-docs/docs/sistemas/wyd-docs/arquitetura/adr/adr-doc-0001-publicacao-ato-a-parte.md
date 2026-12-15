# ADR-DOC-0001 — Publicação é ato à parte

> Pergunta: "quem aprova e quem publica o site?"
> Público: Arquitetura e desenvolvimento
> Dono: `wyd-docs`

**Estado:** aceito.

## Contexto

`LPDOC-08` fechou: arquitetura aprova o sistema novo (nome, fronteira e entrada na montagem
do site, hoje o Zensical com `make doc-build`); documentação publica.

## Decisão

Aprovação de sistema novo é da arquitetura; publicação no site é da documentação. Os dois atos são
separados.

## Consequências

- Positivas: build estrito de qualidade antes de publicar.
- Negativas: mais um passo no fluxo.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Publicar sem aprovação | risco de conteúdo não revisado |

## Como verificar

`LPDOC-08` fechada + fluxo documentado em `wyd-docs-0.1.0.md`.

## Referências

- Lacuna: `LPDOC-08`.
