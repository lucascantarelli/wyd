# Verificação de skills e integrações — planejamento

> Pergunta: "como verificar que as skills do agente e as integrações do Freebuff estão documentadas, carregadas e usadas corretamente?"
> Público: Desenvolvimento, arquitetura e agentes
> Dono: `wyd-ops` (organização) + arquitetura
> Base: `AGENTS.md` §5, §7 e §9; `wyd-ops/docs/arquitetura/ia-e-skills.md`; `wyd-ops/docs/github-mapping.md`; `wyd-ops/docs/specs/requisitos.md`; `wyd-ops/auditoria-de-organizacao.md`
> Revisado em: 2026-11-29

**Estado:** proposto (2026-11-26; contrato de skills verificado; guia de uso em 2026-11-28; cobertura
de declaração medida em 2026-11-29; skills de revisão especializada em 2026-12-01). Planejamento;
nenhuma integração de produção foi alterada. A verificação automatizada do contrato está em `wyd-ops/tests/test_skill_contract.py`; o
passo a passo de carga, uso e registro está em `ia-e-skills.md` §4.

## 1. Escopo e dono

Este documento planeja a verificação de skills e integrações. Ele não implementa skill, não conecta integração e não altera configuração do Freebuff. O dono da organização é `wyd-ops`; a arquitetura é dona da regra de uso. A lista fechada e o dono do valor são de `template-de-issue.md` §3; esta página apenas inventaria onde cada skill existe e como é verificada.

## 2. Inventário de skills

As 28 skills da lista fechada, com a mesma grafia do template:

| Skill | Onde vive | Quando carregar | Verificação |
|---|---|---|---|
| `auditar-planejamento` | `.agents/skills/comuns/auditar-planejamento/SKILL.md` | antes de marcar `aceito`, depois de lote, número divergente | skill carregada antes de escrever; achados por severidade |
| `documentation-writer` | conta do usuário (cloud skill) | redação e revisão técnica | carga via `cloud_read_skill` quando aplicável |
| `escrever-migration` | `.agents/skills/wyd-db/execution/escrever-migration/SKILL.md` | arquivo da série de migrations e a página dele | skill carregada antes de escrever; série aplicada do zero |
| `finishing-a-development-branch` | conta do usuário (cloud skill) | fechar branch de implementação | carga via `cloud_read_skill`; checklist de merge |
| `frontend-design` | conta do usuário (cloud skill) | UI nova ou reformulação visual | carga via `cloud_read_skill` quando aplicável |
| `github-actions-docs` | conta do usuário (cloud skill) | workflow, action, permissão, cache ou OIDC | carga via `cloud_read_skill`; workflow revisado contra a doc oficial |
| `executar-issue` | `.agents/skills/comuns/executar-issue/SKILL.md` | executar issue com DoD acordado de ponta a ponta | skill carregada antes de escrever; PR com checks verdes |
| `planejar-sistema` | `.agents/skills/comuns/planejar-sistema/SKILL.md` | abrir/fechar sistema, contrato, requisito, roadmap | skill carregada antes de escrever |
| `provar-mudanca` | `.agents/skills/comuns/provar-mudanca/SKILL.md` | provar a mudança no nível de teste certo | teste executado, com saída e determinismo |
| `revisar-entrega` | `.agents/skills/comuns/revisar-entrega/SKILL.md` | revisar entrega antes do merge | diff, evidência, doc e segredo conferidos |
| `python-testing-patterns` | conta do usuário (cloud skill) | teste Python, fixture, mock ou cobertura | carga via `cloud_read_skill`; teste e fixture revisados |
| `revisar-documentacao` | `.agents/skills/wyd-db/review/revisar-documentacao/SKILL.md` | revisar página contra cabeçalho, marcas e o que reprova | skill carregada antes de escrever; página revisada |
| `skill-creator` | conta do usuário (cloud skill) | criar, revisar ou medir skill | carga via `cloud_read_skill`; skill avaliada antes de entrar na lista; a origem na conta não é pressuposto — a **decisão A de 2026-11-29** de [`ia-e-skills.md`](../arquitetura/ia-e-skills.md) §4.6 fixou a permanência no cloud, com a condição de inversão e a medição da leitura truncada registradas lá |
| `writing-plans` | conta do usuário (cloud skill) | tarefa multi-etapa antes de tocar código | carga via `cloud_read_skill`; plano com tarefas e verificação |
| `avaliar-arquitetura-e-padroes` | `.agents/skills/comuns/avaliar-arquitetura-e-padroes/SKILL.md` | fronteira, dependência, pattern ou anti-padrão | skill carregada antes da revisão; achado com cenário e dono |
| `avaliar-qualidade-de-codigo` | `.agents/skills/comuns/avaliar-qualidade-de-codigo/SKILL.md` | complexidade, code smell, duplicação ou refatoração | skill carregada antes da revisão; teste preservado |
| `avaliar-solid-e-acoplamento` | `.agents/skills/comuns/avaliar-solid-e-acoplamento/SKILL.md` | SOLID, coesão, acoplamento ou contrato de trait | skill carregada antes da revisão; cenário de mudança citado |
| `auditar-documentacao` | `.agents/skills/comuns/auditar-documentacao/SKILL.md` | cabeçalho, link, nav, contagem, duplicação ou órfã | skill carregada antes da auditoria; gate verde |
| `manter-adr` | `.agents/skills/comuns/manter-adr/SKILL.md` | criar, revisar ou superseder ADR | skill carregada antes de escrever; índice atualizado |
| `revisar-ci-cd` | `.agents/skills/comuns/revisar-ci-cd/SKILL.md` | workflow, action, permissão, cache ou deploy | skill carregada antes do edit; check e rollback provados |
| `revisar-convencoes` | `.agents/skills/comuns/revisar-convencoes/SKILL.md` | nome, pasta, template, branch ou commit | skill carregada antes da revisão; norma dona citada |
| `revisar-dependencias` | `.agents/skills/comuns/revisar-dependencias/SKILL.md` | versão, licença, duplicata ou supply chain | skill carregada antes da auditoria; comando e data |
| `revisar-linguagem` | `.agents/skills/comuns/revisar-linguagem/SKILL.md` | Rust, Python, TypeScript/JavaScript ou SQL | skill carregada antes da revisão; compilador/lint verde |
| `revisar-observabilidade` | `.agents/skills/comuns/revisar-observabilidade/SKILL.md` | log, métrica, alerta, dashboard ou health | skill carregada antes da revisão; sinal amostrado |
| `revisar-performance` | `.agents/skills/comuns/revisar-performance/SKILL.md` | baseline, perfil, latência, memória ou hot path | skill carregada antes da revisão; antes/depois medido |
| `revisar-requisitos` | `.agents/skills/comuns/revisar-requisitos/SKILL.md` | requisito, rastreabilidade, dependência ou DoD | skill carregada antes de abrir/fechar issue; matriz preenchida |
| `revisar-seguranca` | `.agents/skills/comuns/revisar-seguranca/SKILL.md` | authz, entrada, segredo, criptografia ou CVE | skill carregada antes da revisão; teste de negação |
| `revisar-testes` | `.agents/skills/comuns/revisar-testes/SKILL.md` | caso, fixture, cobertura ou determinismo | skill carregada antes da revisão; teste falha sem a correção |

Regra: o agente carrega a skill relevante **antes** de escrever, não depois. Issue templates têm campo
"Skills que o agente deve carregar". Como carregar cada origem (disco ou cloud) e o que registrar no
PR: `ia-e-skills.md` §4.1 e §4.4.

### 2.1 Cobertura: 28 nomes declaráveis e 44 `SKILL.md` em disco

Medição de 2026-12-01: `find .agents/skills -name SKILL.md | wc -l` devolve 44 arquivos contra 28 nomes
na lista fechada — 21 em disco e sete cloud. A lista é de **declaração** (`skill_principal` e
`skills_complementares` na página e no formulário), não de existência: skill fora dela está em disco,
tem caminho no roteador e não pode ser pedida por nenhum desses dois campos.

| Situação | Quantas | Quais |
|---|---|---|
| declarável, em disco | 21 | as 21 com caminho na tabela acima |
| declarável, cloud | 7 | as sete carregadas por `cloud_read_skill` |
| não declarável, carregada por outra skill | 5 | `usar-memoria` e `pensar-em-etapas` (por `executar-issue`); `medir-cliente` (por `decodificar-binario`); `provar-schema` (por `provisionar-dados-de-teste`); `revisar-schema` (por `revisar-documentacao`) |
| não declarável, só roteador e catálogo | 18 | `atualizar-manifesto`, `decodificar-binario`, `escrever-spec-de-pacote`, `implementar-bot`, `implementar-regra-de-dominio`, `implementar-rota-admin`, `implementar-rota-portal`, `implementar-simulacao`, `implementar-tick`, `implementar-transporte`, `levantar-requisito`, `operar-ci-e-imagem`, `planejar-onda`, `provar-contra-cliente`, `provisionar-dados-de-teste`, `publicar-pagina`, `revisar-pagina-publicada`, `revisar-workflow` |

As 18 da última linha chegam ao agente pelo roteador `.agents/skills/README.md`, dono do catálogo, e
pela coluna "Dono do critério" da tabela *Checklist por sistema* de `revisar-entrega`, que aponta o
critério de revisão. Efeito medido: uma página de issue de `wyd-server` não tem como pedir
`implementar-tick` — o campo `skill_principal` só aceita nome da lista fechada.

**Decisão de 2026-11-29, alternativa B** (dono: `wyd-ops`): a lista ficou com os **14 nomes** e as **23**
restantes são **recurso interno**, cada uma com carregador nomeado. Cadastrada como `Q-SKILL-1` em
`lacunas.md` §4. Os motivos: o catálogo tem um dono só, o roteador; a lista fechada é o menu do *como
executar o trabalho*, não o inventário do *que o trabalho precisa*; e ampliar custaria 8 a 23 parágrafos
novos de "quando usar" que nenhum check compara com a `description` do `SKILL.md` — duplicação com dois
donos.

**Decisão de 2026-12-01, `Q-SKILL-2`** (dono: `wyd-ops`): a lista foi ampliada de 14 para **28 nomes**.
As 14 skills de revisão especializada — qualidade, segurança, arquitetura/padrões, SOLID/acoplamento,
testes, convenções, ADR, documentação, CI/CD, observabilidade, dependências, requisitos, performance e
linguagem — passam a ser declaráveis, porque a issue precisa pedir a revisão que o diff exige e não
apenas a skill que executa o trabalho. As **23** restantes continuam recursos internos, com a
classificação da tabela abaixo. A alternativa A de `Q-SKILL-1` foi adotada sem desfazer o que ela
protegia: a lista continua com um dono só e o gate compara as duas fontes.

| Skill | Carregador nomeado |
|---|---|
| `levantar-requisito` | `planejar-sistema` |
| `planejar-onda` | `planejar-sistema` |
| `provisionar-dados-de-teste` | `provar-schema` (par: cada uma cita a outra) |
| `medir-cliente` | `decodificar-binario` |
| `provar-schema` | `provisionar-dados-de-teste` |
| `revisar-schema` | `revisar-documentacao` |
| `usar-memoria` | `executar-issue` |
| `pensar-em-etapas` | `executar-issue` |
| `atualizar-manifesto`, `decodificar-binario`, `escrever-spec-de-pacote`, `implementar-bot`, `implementar-regra-de-dominio`, `implementar-rota-admin`, `implementar-rota-portal`, `implementar-simulacao`, `implementar-tick`, `implementar-transporte`, `operar-ci-e-imagem`, `provar-contra-cliente`, `publicar-pagina`, `revisar-pagina-publicada`, `revisar-workflow` | `executar-issue`, que escolhe a skill de sistema no roteador pela área da issue |

As três que estavam sem carregador (`levantar-requisito`, `planejar-onda` e
`provisionar-dados-de-teste`) passam a ter dono de carga na tabela acima; nenhuma skill fica sem
caminho até o agente.

A classificação é conferida pelo gate `skills` desde 2026-11-29 (`wyd-ops/src/wyd_ops/gate/checks/skills.py`,
`recursos_internos`), contra três direções: a §3 do template igual aos quatro formulários, esta
tabela igual ao disco — nome classificado existe em `.agents/skills/`, skill de disco fora da lista
fechada está na tabela — todo carregador nomeado existindo em disco ou na lista fechada, e **o
carregador citando a skill** que carrega, por nome ou pelo roteador `.agents/skills/README.md`.
Medição de 2026-12-01: **23** recursos internos conferidos com carregador citado, nenhum problema; os
18 pares que só existiam no papel foram corrigidos em 2026-11-29 (15 em `executar-issue`, 2 em
`planejar-sistema`, 1 em `provar-schema`). A decisão não deixa ponta aberta.

A checagem não se desliga por ausência: esta página faltando reprova, e faltando a §2.1 ou a tabela
também; `.agents/skills/` faltando reprova por nome, porque o disco é lido como vazio.

### 2.2 Vínculo skill → issue (2026-12-01)

As 14 skills de revisão têm uma issue de rastreabilidade cada uma. Todas foram criadas em
2026-12-01 com `skill_principal` igual à própria skill, labels `enhancement`, `area/wyd-ops` e
`estado/proposta`, e milestone `M4 — 1.0.0`. O caso de aceitação de cada uma é o da §5.1.

| Skill | Issue |
|---|---|
| `avaliar-qualidade-de-codigo` | [#272](https://github.com/lucascantarelli/wyd/issues/272) |
| `avaliar-arquitetura-e-padroes` | [#273](https://github.com/lucascantarelli/wyd/issues/273) |
| `avaliar-solid-e-acoplamento` | [#274](https://github.com/lucascantarelli/wyd/issues/274) |
| `revisar-seguranca` | [#275](https://github.com/lucascantarelli/wyd/issues/275) |
| `revisar-testes` | [#276](https://github.com/lucascantarelli/wyd/issues/276) |
| `revisar-convencoes` | [#277](https://github.com/lucascantarelli/wyd/issues/277) |
| `manter-adr` | [#278](https://github.com/lucascantarelli/wyd/issues/278) |
| `auditar-documentacao` | [#279](https://github.com/lucascantarelli/wyd/issues/279) |
| `revisar-ci-cd` | [#280](https://github.com/lucascantarelli/wyd/issues/280) |
| `revisar-observabilidade` | [#281](https://github.com/lucascantarelli/wyd/issues/281) |
| `revisar-dependencias` | [#282](https://github.com/lucascantarelli/wyd/issues/282) |
| `revisar-requisitos` | [#283](https://github.com/lucascantarelli/wyd/issues/283) |
| `revisar-performance` | [#284](https://github.com/lucascantarelli/wyd/issues/284) |
| `revisar-linguagem` | [#285](https://github.com/lucascantarelli/wyd/issues/285) |

## 3. Matriz de skill-loading por trabalho

| Trabalho | Skill mínima | Quando é obrigatória |
|---|---|---|
| Abrir ou fechar sistema | `planejar-sistema` | antes de escrever ou alterar planejamento |
| Auditar página ou decisão | `auditar-planejamento` | antes de declarar `aceito` |
| Redação de documentação | `documentation-writer` | ao redigir ou revisar docs |
| Decisão de arquitetura ou fronteira | `planejar-sistema` + revisão humana | antes de ADR ou mudança de contrato |
| Criação ou revisão de skill | `skill-creator` | antes de alterar `.agents/skills/` |
| Trabalho de UI | `frontend-design` | ao criar ou reformular interface |
| Workflow ou action | `github-actions-docs` | antes de editar `.github/workflows` ou `.github/actions` |
| Teste Python, fixture ou gate | `python-testing-patterns` | antes de escrever teste ou fixture |
| Arquivo da série de migrations | `escrever-migration` | antes de tocar `crates/wyd-db/migrations/` |
| Execução de issue aprovada | `executar-issue` | antes de abrir a branch da issue |
| Revisão antes do merge | `revisar-entrega` | com o PR aberto, antes do squash merge |
| Prova de uma mudança | `provar-mudanca` | ao escrever teste ou fechar DoD |
| Retomada de sessão | `usar-memoria` | no início e no fim de toda execução |
| Decomposição de tarefa | `pensar-em-etapas` | quando houver três ou mais etapas dependentes |
| Revisão de página do `wyd-db` | `revisar-documentacao` | antes de declarar a página revisada |
| Plano multi-etapa | `writing-plans` | antes de implementação |
| Fechamento de branch | `finishing-a-development-branch` | antes de merge ou limpeza da branch |

## 4. Integrações (Freebuff)

| Integração | Estado hoje | Uso planejado |
|---|---|---|
| GitHub | contas do mantenedor listadas no prompt inicial | notificação ou automação futura, com decisão registrada |
| Slack | conta do mantenedor listada no prompt inicial | notificação ou automação futura, com decisão registrada |
| Outras integrações | nenhuma usada no código | descobrir via `search_integration_tools` quando uma frente precisar |

Regra: segredos só via secret do GitHub ou `.env` local ignorado. Nenhum token, DSN, hash, senha ou PIN aparece em documento, log, issue ou chat.

### 4.1 Servidores MCP

Servidor MCP não é integração: é ferramenta do agente, fora do repositório, e não entra no CI.

| Servidor | Estado hoje | Uso planejado |
|---|---|---|
| `sequential-thinking` | disponível no cliente; nada configurado no repositório | decompor tarefa multi-etapa antes de decidir (`pensar-em-etapas`) |
| `server-memory` | em uso: grafo local do mantenedor, sem arquivo no repositório | memória entre sessões — ler no início, gravar no fim (`usar-memoria`); nunca fonte de verdade |

Quem não tem esses servidores roda `make gate` do mesmo jeito: nada no projeto depende deles.
Inventário e regra de uso em `ia-e-skills.md` §3; configuração do cliente, exemplo de chamada de cada
servidor e formato do registro no PR em `ia-e-skills.md` §4.2–§4.4.

## 5. Verificação mínima

| Item | Como verificar | Dono |
|---|---|---|
| skill carregada antes de escrever | revisão de fluxo e issue template; passo a passo em `ia-e-skills.md` §4.1 | `wyd-ops` |
| skill documentada | `ia-e-skills.md` e este documento | `wyd-ops` |
| campo de skill-loading nos templates | gate `skills`: igualdade entre `template-de-issue.md` §3 e o campo `skill_principal` dos 4 formulários de `.github/ISSUE_TEMPLATE/` | `wyd-ops` |
| integração registrada quando usada | `decisoes-registradas.md` | arquitetura |
| segredo fora do repositório | varredura de segredo | `wyd-ops` |
| cloud skill disponível | `cloud_read_skill` quando aplicável | agente |
| servidor MCP disponível | `search_mcp_tools` antes de usar; inventário em `ia-e-skills.md` §3 | `wyd-ops` |

### 5.1 Casos de teste das skills de revisão

Cada caso é uma entrada real de revisão e a skill que deve ser carregada; o critério é o que o
relatório precisa conter. O gate não executa o agente, então estes casos são o roteiro de aceitação
manual do PR que altera skill.

| Entrada | Skill esperada | Critério de aceitação |
|---|---|---|
| PR com função longa, duplicada e sem teste | `avaliar-qualidade-de-codigo` | achado com arquivo:linha, refatoração mínima e teste preservado |
| rota que aceita `id` do cliente e consulta o banco | `revisar-seguranca` | autorização no servidor e consulta parametrizada provadas |
| novo módulo que importa adapter concreto | `avaliar-arquitetura-e-padroes` | fronteira, dependência e alternativa mais simples registradas |
| tipo que implementa trait e quebra contrato | `avaliar-solid-e-acoplamento` | violação LSP/ISP com cenário e teste de contrato |
| teste com `sleep` e ordem implícita | `revisar-testes` | caso determinístico e falha sem a correção |
| arquivo novo fora da pasta do sistema | `revisar-convencoes` | norma dona citada e correção de caminho |
| decisão de persistência sem registro | `manter-adr` | proposta com dono, alternativas e como verificar |
| página publicada com link morto e contagem velha | `auditar-documentacao` | link/contagem corrigidos no dono e gate verde |
| workflow com action sem SHA e permissão ampla | `revisar-ci-cd` | pin, permissão mínima e rollback provados |
| log com DSN em texto claro | `revisar-observabilidade` | segredo removido, sinal útil preservado e teste/amostra |
| `sha2` desatualizado e `sqlx` com major novo | `revisar-dependencias` | patch separado do major, changelog e rollback |
| issue sem requisito ou DoD observável | `revisar-requisitos` | requisito → issue → teste e lacuna com dono |
| consulta lenta sem baseline | `revisar-performance` | antes/depois no mesmo cenário ou "não compensa" |
| `unwrap` novo em entrada de biblioteca | `revisar-linguagem` | erro tratado e teste de entrada inválida |

## 6. Anti-padrões proibidos

- Escrever antes de carregar a skill relevante.
- Tratar skill como substituto de decisão do dono.
- Conectar integração sem registrar a decisão.
- Colocar token, DSN, hash, senha ou PIN em documento, log, issue ou chat.
- Usar skill cloud sem verificar disponibilidade.
- Criar skill nova sem necessidade real do projeto.
- Tratar saída de MCP como fonte de verdade sem documento dono.

## 7. Cruzamento com auditoria e especificação

| Referência | Relação |
|---|---|
| `wyd-ops/auditoria-de-organizacao.md` §2–§3 | 13 sistemas organizados; `wyd-ops` tem os contratos O1–O5 aprovados; este documento não fecha organização por si só |
| `wyd-ops/docs/arquitetura/ia-e-skills.md` | organização de pastas, skills e integrações |
| `wyd-ops/docs/github-mapping.md` | convenções de issue, branch, PR e label |
| `wyd-ops/docs/specs/requisitos.md` | requisitos de CI, monitoramento, segredos e deploy |
| `AGENTS.md` §5, §7 e §9 | invariantes, segredo e operação |
| `.github/ISSUE_TEMPLATE/*` | campo "Skills que o agente deve carregar" |

## 8. Decisões abertas

1. **Skills adicionais do projeto** — a árvore tem 44 skills em disco (21 comuns + 23 de sistema),
   consolidadas em 2026-11-29 e ampliadas com 14 skills de revisão em 2026-12-01; nenhum sistema tem
   skill de revisão e de teste própria em toda parte.
   - Opções: A) manter as comuns cobrindo a lacuna; B) criar revisão/teste por sistema; C) criar só quando repetir.
   - Recomendação: A + C — skill de sistema nova nasce de repetição real, não para preencher tabela.
2. **Integração externa no código** — hoje nenhuma é usada.
   - Opções: A) manter nenhuma; B) notificação via GitHub/Slack; C) integração de monitoramento.
   - Recomendação: A até existir necessidade; B/C com decisão registrada.
3. **Verificação automatizada de skill-loading** — **C implementado em 2026-11-26** para o contrato verificável: o gate `skills` lê a lista da §3 do template, compara com o campo `skill_principal` dos quatro formulários nas duas direções e usa esses nomes para validar as páginas; `wyd-docs/tests/test_skill_contract.py` (hoje `wyd-ops/tests/test_skill_contract.py`) cobre o contrato e as skills em disco; o carregamento em si continua sendo ato do agente e é cobrado pelo checklist do PR.
   - Opções: A) manter revisão humana; B) checklist no PR; C) teste de template.
   - Recomendação: B + C; C já cobre a lista e os formulários, B cobre a execução.
4. **Skills de revisão especializada** — **`Q-SKILL-2` implementado em 2026-12-01**: 14 skills comuns
   de revisão entraram na lista fechada, no roteador e nos quatro formulários. A decisão preserva a
   regra de um dono por fato: a lista e a `description` da skill continuam separadas; o gate confere a
   igualdade entre template e formulários.
   - Opções consideradas: A) manter tudo como recurso interno; B) ampliar só a lista de revisão;
     C) criar skill de sistema por área.
   - Recomendação: B; C fica para quando um sistema tiver critério próprio que a skill comum não cubra.

## 9. O que esta página não cobre

- Conteúdo integral das skills: ler cada `SKILL.md`.
- Skills cloud gerenciadas na conta do usuário.
- Implementação de integração.
- Pipeline de CI/CD detalhado: ver `pipeline-ci-cd.md`.
