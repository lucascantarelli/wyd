> Pergunta: "qual é a métrica do planejamento do `wyd-ops`?"
> Público: produto/gestão, arquitetura, `wyd-ops` e quem acompanha o fechamento
> Dono: equipe do `wyd-ops`
> Base: `GAP_INVENTORY.md`; `wyd-0.1.0.md` §1; `docs/planos/pipeline-ci-cd.md`; `lacunas.md`
> Revisado em: 2026-12-15

**Estado:** vigente.

# `wyd-ops` — métrica do planejamento

As contagens correntes de páginas, workflows, actions e scripts têm dono em
`planejamento-0.1.0/GAP_INVENTORY.md` e `planejamento-0.1.0/wyd-0.1.0.md` §1. Esta página não
replica contagem.

## O que a métrica não mede

- **Hospedagem de produção:** provedor, VPS, backup e RPO/RTO dependem de `OPS-04`
  (`lacunas.md`).
- **Cobertura e duração de CI:** não há piso de cobertura para os scripts nem histórico de minutos.
- **Verificação de documentação:** é de `wyd-docs` (`make doc-build`).
