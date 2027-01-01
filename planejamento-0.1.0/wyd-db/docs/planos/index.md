> Pergunta: "qual plano eu leio, e qual vale agora?"
> Público: Produto, arquitetura e operação do `wyd-db`
> Dono: equipe do `wyd-db`
> Base: `wyd-db-0.1.0.md` §6.9; `proposta-paginas.md` §6 e §8; `docs/convencoes.md`; `lacunas.md` §6.6
> Revisado em: 2026-12-31

**Estado:** proposto (2026-11-22)

Plano é **decisão de como fazer**, não decisão de arquitetura: ele diz a ordem, o critério de saída e
quem executa, e não substitui o dono do schema, da migration ou do requisito. Esta página é o mapa
dos treze planos da pasta e responde qual deles governa a fase atual.

## 1. Os treze planos

| Plano | Pergunta | Estado |
|---|---|---|
| [`plano-de-documentacao.md`](plano-de-documentacao.md) | como esta documentação é produzida? | escrito |
| [`plano-de-testes.md`](plano-de-testes.md) | como provamos o banco? | recorte (§5) |
| [`plano-de-implantacao.md`](plano-de-implantacao.md) | como isto entra no ar? | escrito |
| [`plano-de-dados-e-seeds.md`](plano-de-dados-e-seeds.md) | que dado inicial existe? | escrito |
| [`plano-de-manutencao.md`](plano-de-manutencao.md) | o que fazer toda semana/mês? | escrito (2026-11-24) |
| [`plano-de-qualidade-e-gates.md`](plano-de-qualidade-e-gates.md) | quando uma mudança é aceita? | escrito |
| [`metricas.md`](metricas.md) | quanto já está pronto? | escrito (2026-11-29) |
| [`riscos.md`](riscos.md) | o que pode dar errado? | escrito |
| [`registro-de-execucao.md`](registro-de-execucao.md) | o que já foi entregue? | escrito |
| [`proposta-reorganizacao-em-camadas.md`](proposta-reorganizacao-em-camadas.md) | como o crate se divide em domínio, porta, aplicação e adaptador? | proposto (2026-12-11; `D5`–`D7` respondidas) |
| [`proposta-auditoria-do-banco.md`](proposta-auditoria-do-banco.md) | o banco está modelado, indexado, íntegro e seguro, e como ficam a série nova e os seeds? | **aceito (2026-12-12)**; `B1`–`B4` entregues, `B5` sem pendência executável (2026-12-17) |
| [`plano-seeds-dev.md`](plano-seeds-dev.md) | que dado de desenvolvimento entra nos quatro seeds de ambiente, com vínculo? | **aceito (2026-12-13)**; quatro seeds aplicados pelo `db-init` |
| [`perfil-dos-personagens-admin.md`](perfil-dos-personagens-admin.md) | o que exatamente a seed de personagens das contas admin grava no banco? | **aceito (2026-12-31)**; D-P1..D-P13 fechadas |

As treze páginas estão escritas: a auditoria foi aceita em 2026-12-12, o plano de seeds em 2026-12-13,
o perfil dos personagens admin foi aceito em 2026-12-31 e a proposta de reorganização
em camadas registra `W0`–`W5` concluídas; as demais fecharam até 2026-11-29. O estado de recorte ou
de escrita é o de `proposta-paginas.md` §6; esta página só o reflete.

## 2. Qual plano é vigente

**Hoje, o plano vigente é o de documentação** — `plano-de-documentacao.md`, escrito em 2026-11-22 —,
porque a fase é **planejamento**, não execução da série (`wyd-0.1.0.md` §4). A fila executável
continua em `proposta-paginas.md` §8, que distribui as páginas em lotes; a página de documentação é a
timeline única (`D-A`, fechada em 2026-11-19).

| Fase | Plano que governa | Por quê |
|---|---|---|
| planejamento (2026-11-22) | `plano-de-documentacao.md` + `proposta-paginas.md` §8 | a entrega é página, não schema aplicado |
| execução da série | [`plano-de-implantacao.md`](plano-de-implantacao.md), [`plano-de-dados-e-seeds.md`](plano-de-dados-e-seeds.md) e [`plano-de-qualidade-e-gates.md`](plano-de-qualidade-e-gates.md) | ordem, dado inicial e aceite |
| operação | [`plano-de-manutencao.md`](plano-de-manutencao.md) | rotina, vacuum, backup e crescimento |

Nem todo plano é `aceito`: a auditoria, o plano de seeds e o perfil dos personagens admin estão
aceitos; os demais são `proposto`/`P` ou recorte. A fase muda por decisão do dono, não por esta tabela.

## 3. Como um plano é aprovado e revisado

| Etapa | Regra | Fonte |
|---|---|---|
| escrita | o plano nasce `proposto`, com data e pergunta no cabeçalho | `docs/convencoes.md` §Estados |
| aprovação | o dono diz “sim”; o estado passa a `aceito` com a data | `docs/convencoes.md`; `AGENTS.md` §7 |
| revisão | muda o corpo e a data de `Revisado em`; o histórico fica no git | `docs/convencoes.md` |
| decisão estrutural | se muda schema, fronteira ou operação, vira ADR; plano não é ADR | `AGENTS.md` §7; `wyd-db-0.1.0.md` §6.4 |
| defeito | entra em [`riscos.md`](riscos.md), dono do registro | `docs/convencoes.md` §Quando a página está errada |

## 4. O que esta página não cobre

- **A fila de escrita e o estado de cada página:** é de `proposta-paginas.md` §8 e §4–§6.
- **O aceite de uma mudança:** é de [`plano-de-qualidade-e-gates.md`](plano-de-qualidade-e-gates.md).
- **O risco e o defeito:** são de [`riscos.md`](riscos.md).
- **A contagem de páginas e o percentual:** são de [`metricas.md`](metricas.md) e do censo do site.
- **O quadro de fechamento com ID, dono e desbloqueio:** é de `lacunas.md`, na raiz de
  `planejamento-0.1.0/wyd-db/`; esta página só aponta os planos.
