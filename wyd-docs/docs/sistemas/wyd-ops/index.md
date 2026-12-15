# wyd-ops — visão geral

> Pergunta: "o que o `wyd-ops` entrega, o que ele já decidiu e por onde começo a ler?"
> Público: Desenvolvedor novo, arquitetura e quem opera
> Dono: frente `wyd-ops`

**Estado:** proposto.

O `wyd-ops` é a frente de **processo e infraestrutura**: CI, imagens, deploy, observabilidade,
topologia de ambiente e provisionamento. Ele não implementa regra de jogo nem fala o protocolo;
ele garante que o que existe seja construível, publicável, observável e reproduzível.

## O que ele já decidiu

| Decisão | Onde |
|---|---|
| CI usa apenas `run:` e action própria; nenhuma action de terceiro sem SHA | `docs/devops/index.md` |
| deploy é `docker compose` em host com systemd; runtime é Compose, não Kubernetes | `arquitetura/adr/adr-ops-0002-hospedagem-producao.md` |
| versões por linha de release e a cobertura funcional por versão | `proposta-versoes-e-cobertura-funcional.md` §7 |
| elo de controle admin → servidor com segredo próprio e ack antes de escrita | `wyd-admin/docs/arquitetura/autenticacao-e-controle.md` §3 |
| imagem do site é construída pelo CI e consumida pelo Compose | `plano-imagem-e-compose-do-site.md` |
| CI híbrido por domínio, com uma verificação agregadora por domínio | `docs/arquitetura/adr/adr-ops-0003-arquitetura-hibrida-de-workflows.md` |
| verificação de documentação por `make doc-build` | `docs/arquitetura/adr/index.md` |
| deploy sobre Compose, fornecedor de VPS ainda a definir | `docs/arquitetura/adr/adr-ops-0007-deploy-sobre-compose-com-provedor-a-definir.md` |
| layout do repositório: artefato executável na pasta real do projeto; Compose, `.dockerignore` e workflows na raiz | `planejamento-0.1.0/wyd-0.1.0.md` §8 |
| hospedagem de produção: VPS paga com processo persistente e Compose (A); contrato e backup pendentes | `proposta-decisoes-ops.md` §4 e §6 |

## O que ele não faz

| Fora | Dono |
|---|---|
| regra de jogo | `wyd-core` / `wyd-sim` |
| layout do fio | `wyd-protocol` |
| escrita administrativa e auditoria | `wyd-admin` |
| conteúdo de notícia e conta de jogador | `wyd-portal` |
| patch do cliente | `wyd-client` / `wyd-launcher` |

## Onde os artefatos dele moram

O layout do repositório — qual pasta, qual sistema é dono e por que Compose, `.dockerignore` e
`.github/workflows/` ficam na raiz — tem um dono único: `planejamento-0.1.0/wyd-0.1.0.md` §8 (no
repositório; o panorama não é publicado no site). O Dockerfile da imagem do site está em
`wyd-ops/wyd-docs.Dockerfile`; a decisão e o DoD, em `plano-imagem-e-compose-do-site.md`.

## Qual frente vem agora

O ranking publicado das frentes do projeto — finalizar o `wyd-db`, expandir os outros sistemas e resolver
as lacunas abertas — e a trajetória recomendada estão em `Prioridade do projeto` (`planejamento-0.1.0/wyd-ops/docs/prioridade-do-projeto.md`).
É o único lugar publicado que ranqueia as frentes com número e fonte; a decisão continua do dono do produto.

## O que falta

O planejamento de organização está fechado: dashboard (`wyd-ops-0.1.0.md`), `RF-OPS`/`RNF-OPS`, plano de
teste e roadmap com DoD existem. O CI, o cache e a matriz PostgreSQL foram implementados
em F0+F1; o estado real e o que falta (imagem, deploy, observabilidade e governança) estão
em [DevOps](devops/index.md). Os contratos O1–O5 estão aprovados (O4 em `ADR-OPS-0011`, O5 no
`ADR-OPS-0007` revisado); restam a aplicação de `OPS-04` e a escolha do fornecedor de VPS. O registro
único é `lacunas.md` (`planejamento-0.1.0/wyd-ops/docs/lacunas.md`).

## Limite desta documentação

- Não afirma ambiente publicado: nenhum deploy existe.
- Não afirma imagem publicada: o workflow está no repositório; a primeira execução dirá se empurra.
## Decisão de hospedagem

A hospedagem de produção — `Q-OPS-2` — foi respondida em **A**: VPS paga com processo
persistente e Compose. Contrato, VPS, backup e operação continuam **não executados**. O registro e a
divergência de §3.2 estão em `Decisões do `wyd-ops (`planejamento-0.1.0/wyd-ops/docs/proposta-decisoes-ops.md`); §8 registra a ação 2
dos tipos/campos como.

## Mapa de páginas

Este mapa garante que toda página de `docs/` seja alcançável a partir deste índice; a pasta dona continua sendo a fonte do conteúdo.

### raiz

- [Estrutura de pastas e mapa de documentação por módulo](estrutura-de-pastas-e-modulos.md)
- `Mapeamento GitHub — labels, nomes e convenções` (`planejamento-0.1.0/wyd-ops/docs/github-mapping.md`)
- `Lacunas e decisões pendentes — registro único` (`planejamento-0.1.0/wyd-ops/docs/lacunas.md`)
- [Módulos do `wyd-ops` — detalhamento](modulos.md)
- `Pacote de aprovação — contratos O1–O5` (`planejamento-0.1.0/wyd-ops/docs/pacote-aprovacao-o1-o5.md`)
- `Pacote de aprovação — decisões fora dos contratos O1–O5` (`planejamento-0.1.0/wyd-ops/docs/pacote-aprovacao-decisoes-fora-o1-o5.md`)
- `Pauta de decisões pendentes — registro canônico das 11 pendências abertas` (`planejamento-0.1.0/checklist-aceite-donos.md`)

### arquitetura

- [componentes](arquitetura/componentes.md)
- [Decisões registradas — projeto WYD 0.1.0](arquitetura/decisoes-registradas.md)
- [IA, skills e integrações — organização](arquitetura/ia-e-skills.md)

### arquitetura/adr

- [ADR-OPS-0001 — Workspace Cargo único, toolchain e versões](arquitetura/adr/adr-ops-0001-workspace-cargo-unico.md)
- [ADR-OPS-0002 — Hospedagem de produção em VPS paga com Compose](arquitetura/adr/adr-ops-0002-hospedagem-producao.md)
- [Índice de ADRs — projeto WYD 0.1.0](arquitetura/adr/index.md)
- [ADR-<SISTEMA>-NNNN — <título curto>](arquitetura/adr/template.md)

### devops

- [DevOps — CI/CD, containers e operação local](devops/index.md)

### planos

- `Baseline de segurança, monitoramento e deploy — planejamento` (`planejamento-0.1.0/wyd-ops/docs/planos/baseline-seguranca-monitoramento-deploy.md`)
- `Estratégia de testes — planejamento transversal` (`planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md`)
- `Tarefa de medição — `LNET-01` e `LBOT-03 (`planejamento-0.1.0/wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md`)
- `Pipeline de CI/CD — planejamento` (`planejamento-0.1.0/wyd-ops/docs/planos/pipeline-ci-cd.md`)
- `plano-de-testes` (`planejamento-0.1.0/wyd-ops/docs/planos/plano-de-testes.md`)
- `Template de issue/fatia — padrão único` (`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md`)
- `Verificação de skills e integrações — planejamento` (`planejamento-0.1.0/wyd-ops/docs/planos/verificacao-de-skills-e-integracoes.md`)

### roadmap

As páginas `index` e `roadmap` saíram.
A ordem e as etapas estão em `planejamento-0.1.0/wyd-ops/docs/planos/planejamento-do-projeto.md`.

### specs

- `requisitos` (`planejamento-0.1.0/wyd-ops/docs/specs/requisitos.md`)
