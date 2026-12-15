# Organização da documentação — proposta e questionário

> Pergunta: "como separar documentação comum de documentação específica de sistema sem duplicar fato nem quebrar links?"
> Público: Arquitetura, `wyd-ops`, desenvolvimento e agentes
> Dono: `wyd-ops` (organização) + arquitetura
> Base: `wyd-docs/docs/contribuir/index.md`; `wyd-docs/docs/contribuir/mapa-da-documentacao.md`; `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md`; `AGENTS.md` §5
> Revisado em: 2026-12-01

**Estado:** proposto (2026-12-01)

Esta página propõe a organização; não move pasta, não cria sistema e não substitui a norma dona. As
questões têm opções, recomendação e efeito. A decisão continua com o dono.

## 1. Estado medido

O site tem uma porta comum em `wyd-docs/docs/contribuir/` e uma pasta por sistema em
`wyd-docs/docs/sistemas/`. O planejamento fica em `planejamento-0.1.0/`, com dashboard, lacunas,
roadmap e planos por sistema. Skills comuns e de sistema ficam em `.agents/skills/`; prompts em
`.agents/prompts/`.

O problema não é falta de pasta: é que a porta comum não dizia onde cada prática mora. A página
`wyd-docs/docs/contribuir/praticas-de-engenharia.md` passa a fazer esse papel; o mapa
`wyd-docs/docs/contribuir/mapa-da-documentacao.md` classifica o que é comum e o que é específico.

## 2. Proposta

1. **Manter a árvore publicada.** `docs/contribuir/` é a porta comum; `docs/sistemas/<sistema>/` é a
   pasta específica. Não criar `docs/comum/` paralelo.
2. **Porta comum aponta, não copia.** Número, limiar, cabeçalho e comando continuam no dono; a página
   comum só responde "onde está" e "quem decide".
3. **Uma página por pergunta.** Página comum nova só nasce quando a pergunta serve a mais de um
   sistema; caso contrário, fica no sistema.
4. **Planejamento não é site.** `planejamento-0.1.0/` continua dono de estado, lacuna, DoD e roadmap;
   o site publica a norma operacional e a porta de leitura.
5. **Mudança de pasta é decisão.** Mover exige atualizar links, navegação, redirecionamento e
   referências; não é efeito colateral de reorganização editorial.

## 3. Questionário

### Q-DOC-1 — Onde fica a porta comum?

- **A (recomendada):** manter `wyd-docs/docs/contribuir/` e acrescentar práticas/mapa.
  Efeito: zero link quebrado; a porta já é publicada e tem dono.
- **B:** criar `wyd-docs/docs/comum/` e mover a porta.
  Efeito: exige redirect, atualização de navegação e revisão de todos os links; ganho só nominal.
- **C:** deixar cada sistema com sua própria porta, sem página comum.
  Efeito: repete prática e aumenta divergência; não resolve a pergunta do leitor novo.

### Q-DOC-2 — Onde ficam os padrões de processo (issue, branch, PR, versão)?

- **A (recomendada):** o dono continua em `planejamento-0.1.0/wyd-ops/docs/github-mapping.md` e
  `template-de-issue.md`; a página comum aponta e explica o fluxo.
  Efeito: um dono por fato; o site não disputa a fonte.
- **B:** mover os padrões para uma página de processo em `wyd-docs/docs/contribuir/`, ainda planejada.
  Efeito: duplica um fato que a verificação e os formulários já referenciam; exige migração ampla.
- **C:** manter só no GitHub, sem documentação pública.
  Efeito: o time perde a explicação; o template continua sendo a única entrada.

### Q-DOC-3 — Onde ficam ADR, CI/CD e observabilidade?

- **A (recomendada):** continuar em `docs/sistemas/wyd-ops/` (ADR, DevOps) e ligar pela porta comum.
  Efeito: preserva o dono e o histórico; a página comum só roteia.
- **B:** criar `docs/contribuir/arquitetura/`, `docs/contribuir/ci/` e `docs/contribuir/observabilidade/`.
  Efeito: mais uma camada para o mesmo fato; exige mover índice e links.
- **C:** deixar cada sistema documentar sua própria prática, sem norma transversal.
  Efeito: cada sistema inventa um padrão; o revisor não tem critério comum.

### Q-DOC-4 — Como manter a página comum atualizada?

- **A (recomendada):** `wyd-ops` revisa a porta comum quando uma norma dona muda; o PR que muda a norma
  atualiza o link, não copia o valor.
  Efeito: uma revisão por mudança de prática, sem duplicação.
- **B:** revisão periódica trimestral, independentemente de mudança.
  Efeito: menos acoplamento ao PR, mas a página pode ficar velha até a janela.
- **C:** gerar a página automaticamente a partir das normas.
  Efeito: exige parser e formato estável; hoje não há necessidade medida.

### Q-PROC-1 — Épico e subtarefa — **decidida em 2026-12-01: A**

- **A (decidida):** usar os formulários existentes: épico no planejamento, subtarefa como tarefa
  filha com DoD próprio; a relação pai/filha é registrada no GitHub, sem novo formulário.
  Efeito: reaproveita `planejamento.yml`/`tarefa.yml` e não duplica o padrão de issue. Refletida em
  `wyd-docs/docs/contribuir/padroes-de-engenharia.md` §7.
- **B:** criar formulários próprios de épico e subtarefa.
  Efeito: exige manter mais dois formulários e repetir os campos de skill, MCP e evidência.
- **C:** não formalizar épico/subtarefa; cada issue fica isolada.
  Efeito: perde rastreabilidade de trabalho grande; não resolve o agrupamento.

### Q-PROC-2 — Padrão de observabilidade — **decidida em 2026-12-01: A**

- **A (decidida):** padrão transversal mínimo (log, métrica, trace, alerta e dono) com o detalhe
  técnico no F4 de `wyd-ops` e no plano de cada sistema.
  Efeito: um critério comum sem inventar limiar de produção. Refletida em
  `wyd-docs/docs/contribuir/padroes-de-engenharia.md` §11.
- **B:** cada sistema define o próprio padrão, sem baseline comum.
  Efeito: alertas e logs incompatíveis; revisão sem critério único.
- **C:** deixar tudo para o F4, sem padrão transversal.
  Efeito: o F4 decide sozinho; os sistemas podem divergir até lá.

### Q-PROC-3 — Milestone de issue de processo — **decidida em 2026-12-01: A**

- **A (decidida e aplicada):** issue de processo/qualidade entra em `M4 — 1.0.0`.
  Efeito: as 14 issues de skill ficam no marco do release; confirmada pelo dono em 2026-12-01.
  Refletida em `wyd-docs/docs/contribuir/padroes-de-engenharia.md` §6.
- **B:** issue de processo fica sem milestone, como a maioria das issues atuais.
  Efeito: não polui marco de release, mas perde o agrupamento de qualidade.
- **C:** criar um milestone próprio para processo/qualidade.
  Efeito: exige novo marco e revisão do board; não há necessidade medida.

## 4. O que não foi feito

- Nenhuma pasta foi movida.
- Nenhum link foi reescrito fora da porta comum.
- As 14 issues de rastreabilidade das skills foram criadas em 2026-12-01; nenhuma label, milestone ou board novo foi criado (foram usados `area/wyd-ops`, `estado/proposta`, `enhancement` e `M4 — 1.0.0`).
- Nenhum padrão foi duplicado: a página comum aponta o dono.

## 5. Próximo passo

As três decisões de processo (`Q-PROC-1`–`Q-PROC-3`) foram aceitas em A pelo dono em 2026-12-01 e já
estão refletidas em `wyd-docs/docs/contribuir/padroes-de-engenharia.md` §6, §7 e §11; não resta decisão
de processo em aberto neste questionário. Para a reorganização, o próximo trabalho continua sendo
revisar a porta comum contra as normas donas e abrir issues específicas para os sistemas cuja pasta
ainda não tem `index.md`. Se B ou C for escolhida para uma questão de documentação, a decisão precisa
de ADR e de um plano de migração de links antes de qualquer movimento.
