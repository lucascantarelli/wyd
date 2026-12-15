# ADR-OPS-0003 — Arquitetura híbrida de workflows por domínio

> Pergunta: "como o CI se organiza para ter paralelismo sem multiplicar checks e sem acoplar docs a código?"
> Público: Arquitetura, desenvolvimento e operação
> Dono: `wyd-ops`

**Estado:** aceito.

## Contexto

O CI precisa de paralelismo sem multiplicar checks e sem acoplar documentação a código. Um monolito único faria docs-only bloquear código e um workflow por job produziria 10–20 checks obrigatórios e setup repetido.

## Decisão

`ci.yml` concentra jobs paralelos por domínio, com **um job agregador por domínio** (`gate-code`, `gate-db`, `gate-docs`, `gate-security`) como check obrigatório; `pages.yml`, `code-stable.yml`, `images.yml`, `release.yml` e `issue-status.yml` são runs próprios.

## Consequências

- Positivas: paralelismo real; falha de docs não bloqueia código; a matriz pode crescer sem mudar a regra de branch; cache por domínio.
- Negativas/custos: mais jobs para revisar; setup repetido dentro do domínio; o agregador precisa tratar `skipped` com cuidado.
- Contratos afetados: a proteção de branch passa a exigir os agregadores, não os jobs internos.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Monolito único com `needs` | docs-only executaria (ou bloquearia) o pipeline de código; YAML grande e difícil de revisar |
| Workflow independente por job | 10–20 checks, setup e cache repetidos, proteção de branch ruidosa |
| `workflow_run` como agregador | atraso, permissões e dificuldade de provar o resultado no mesmo run |

## Como verificar

`ls .github/workflows`, a lista de checks do PR e os jobs `gate-code`, `gate-db`, `gate-docs` e `gate-security` verdes. A proteção de branch deve citar os mesmos checks.

## Referências

- Decisão do dono: Q2 do plano de DevOps
- Documentos donos: `docs/planos/pipeline-ci-cd.md`, `docs/devops/index.md`
- Workflows: `.github/workflows/{ci,pages,code-stable,images,release,issue-status}.yml`
