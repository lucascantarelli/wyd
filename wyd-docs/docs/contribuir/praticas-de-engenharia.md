# Práticas de engenharia — visão comum

> Pergunta: "quais práticas valem para todo o projeto e onde está o dono de cada padrão?"
> Público: Desenvolvimento, operação, arquitetura, QA e agentes
> Dono: `wyd-ops` (visão comum); cada sistema é dono do artefato e do critério específico
> Base: `AGENTS.md`; `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md`; `wyd-docs/docs/sistemas/wyd-ops/devops/index.md`; `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`; `planejamento-0.1.0/wyd-ops/docs/github-mapping.md`; `planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md`
> Revisado em: 2026-12-01

**Estado:** proposto (2026-12-01)

Esta página é a porta comum. Ela não substitui a norma dona nem repete contagem, limiar, cabeçalho ou
comando: aponta a página que decide. Se a norma mudar, esta visão continua correta porque não copiou o
valor.

## 1. Comum e específico

| Camada | O que cobre | Onde mora |
|---|---|---|
| comum | como o trabalho circula, como se revisa, como se prova, padrões que valem para todos | `wyd-docs/docs/contribuir/`, `wyd-docs/docs/sistemas/wyd-ops/`, `.agents/skills/comuns/` |
| específico | regra, schema, protocolo, componente, teste e risco de um sistema | `wyd-docs/docs/sistemas/<sistema>/`, `planejamento-0.1.0/<sistema>/` |

Mapa detalhado e regras de mudança: [mapa da documentação](mapa-da-documentacao.md).

## 2. Estrutura, nomes e arquivos

- Pasta e artefato seguem `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md`; código
  executável não entra em `planejamento-0.1.0/`.
- Nome de página, arquivo, crate, branch e issue segue `planejamento-0.1.0/wyd-ops/docs/github-mapping.md`
  e o template da issue.
- Página publicada segue a forma do sistema dono; no `wyd-db`, o contrato de leitura é
  `wyd-docs/docs/sistemas/wyd-db/convencoes.md`.
- Skill e prompt moram em `.agents/`; a skill de sistema não substitui a comum.

## 3. Qualidade, arquitetura e SOLID

| Pergunta | Skill comum | Evidência mínima |
|---|---|---|
| complexidade, duplicação, dead code, refatoração | `revisar-codigo` (eixo design) | teste preservado e lint verde |
| fronteira, dependência, pattern e anti-padrão | `revisar-codigo` (eixo design) | contrato/grafo e cenário |
| SRP, OCP, LSP, ISP, DIP, coesão e acoplamento | `revisar-codigo` (eixo design) | cenário de mudança e teste |
| requisito, rastreabilidade e DoD | `revisar-entrega` | requisito → issue → teste |
| linguagem, sintaxe e erro comum | `revisar-codigo` (eixo linguagem) | compilador/lint e reprodução |
| ganho de performance | `revisar-codigo` (eixo performance) | antes/depois no mesmo cenário |

Decisão estrutural não se resolve em revisão de código: vira ADR ou issue própria.

## 4. Segurança e dependências

- Segurança: o eixo de segurança de `revisar-codigo` cobre identidade, autorização, entrada, segredo,
  criptografia e superfície de ataque. O achado precisa de cenário e teste de negação.
- Dependência: o eixo de dependência de `revisar-codigo` cobre versão, duplicata, licença, CVE e plano de upgrade. Não se
  atualiza lockfile sem ler o diff e provar o gate. Patch seguro pode entrar no PR; major/minor com
  breaking change vira issue própria, com changelog e rollback.
- Política, auditoria e permissão de CI: `wyd-docs/docs/sistemas/wyd-ops/devops/index.md`.
- Segredo não aparece em documento, log, issue, PR ou chat; o valor nunca é lido nem citado.

## 5. Testes

- O padrão transversal é `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md`; o plano de
  cada sistema é dono dos alvos, do dado e do comando.
- `escrever-testes` escolhe o nível e confere caso, fixture, determinismo e cobertura de capacidade.
- Teste que não falha sem a correção não prova a correção. Teste que só compila não conta.
- Proibido `#[ignore]`, `skip` ou asserção enfraquecida para destravar o gate.

## 6. ADR e documentação

- ADR registra decisão aprovada, com alternativas, consequências e como verificar; o índice e o
  processo são de `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`.
- `manter-adr` cria, revisa e supersede; não apaga história.
- `revisar-documentacao` confere cabeçalho, estado, evidência, links, navegação, contagem e órfã.
- O fato tem um dono. Página comum que precisa do fato aponta o dono; não o copia.

## 7. CI/CD, deploy e observabilidade

- Workflows, checks, imagem, deploy e rollback: `wyd-docs/docs/sistemas/wyd-ops/devops/index.md`.
- `revisar-infra` confere gatilho, permissão, pin, cache, check obrigatório, falha e rollback.
- `revisar-infra` confere também log, métrica, trace, alerta, dashboard e health/ready.
- Check verde prova o que o job mede, não o escopo inteiro. Falha se conserta na causa; não se mascara
  com `continue-on-error`, timeout maior ou teste desabilitado.

## 8. Processo: issue, branch, PR e versão

| Pergunta | Dono |
|---|---|
| forma da issue/fatia, DoD, skills e evidência | `planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` |
| título, label, milestone, branch e transição de estado | `planejamento-0.1.0/wyd-ops/docs/github-mapping.md` |
| corpo do PR, impacto, segurança, rollback e métricas | `.github/pull_request_template.md` |
| release, imagem, tag e rollback | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` |

Regras comuns:

- uma issue, um PR, um assunto; mudança de passagem vira issue nova;
- branch nasce de `develop` e o merge é por PR com checks verdes;
- versão e release seguem o dono de DevOps, não um número inventado no PR;
- label, milestone e board são ato explícito do dono; o agente não cria em massa.

### 8.1 Épico, subtarefa e MR

O padrão único, com a fonte de cada regra e as decisões abertas, está em
[padrões de engenharia](padroes-de-engenharia.md). Esta visão não mantém segunda cópia.

## 9. Como manter

Mudança de prática atualiza a norma dona e esta página apenas quando a **porta comum** mudar. Se a
mudança for de um sistema, fica no sistema. Se for uma decisão estrutural, vira ADR. O revisor cobra a
norma dona, não esta visão.

## 10. O que esta página não cobre

- Conteúdo técnico de sistema, schema, protocolo ou componente.
- Criação de issue, label, milestone, board ou release.
- Limiar, contagem, comando de gate ou formato de cabeçalho: cada um tem dono citado acima.
