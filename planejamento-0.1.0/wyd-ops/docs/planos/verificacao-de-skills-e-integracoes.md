# Verificação de skills e integrações — planejamento

> Pergunta: "como verificar que as skills do agente e as integrações do Freebuff estão documentadas, carregadas e usadas corretamente?"
> Público: Desenvolvimento, arquitetura e agentes
> Dono: `wyd-ops` (organização) + arquitetura
> Base: `AGENTS.md` §5, §7 e §9; `wyd-ops/docs/arquitetura/ia-e-skills.md`; `wyd-ops/docs/github-mapping.md`; `wyd-ops/docs/specs/requisitos.md`; `wyd-ops/auditoria-de-organizacao.md`
> Revisado em: 2026-12-01

**Estado:** proposto (2026-11-26; contrato de skills verificado; guia de uso em 2026-11-28; cobertura
de declaração medida em 2026-11-29; revisão consolidada em quatro donos e geração por linguagem em
2026-12-01, `Q-SKILL-3`). Planejamento;
nenhuma integração de produção foi alterada. A verificação automatizada do contrato está em `wyd-ops/tests/test_skill_contract.py`; o
passo a passo de carga, uso e registro está em `ia-e-skills.md` §4.

## 1. Escopo e dono

Este documento planeja a verificação de skills e integrações. Ele não implementa skill, não conecta integração e não altera configuração do Freebuff. O dono da organização é `wyd-ops`; a arquitetura é dona da regra de uso. A lista fechada e o dono do valor são de `template-de-issue.md` §3; esta página apenas inventaria onde cada skill existe e como é verificada.

## 2. Inventário de skills

As **19 skills da lista fechada**, com a mesma grafia do template: 15 de disco e 4 cloud.

| Skill | Onde vive | Quando carregar | Verificação |
|---|---|---|---|
| `auditar-planejamento` | `.agents/skills/comuns/auditar-planejamento/SKILL.md` | antes de marcar `aceito`, depois de lote, número divergente | skill carregada antes de escrever; achados por severidade |
| `escrever-codigo-nextjs` | `.agents/skills/comuns/escrever-codigo-nextjs/SKILL.md` | rota, página, BFF ou server action do portal | skill carregada antes do edit; build e checagem de sessão |
| `escrever-codigo-python` | `.agents/skills/comuns/escrever-codigo-python/SKILL.md` | CLI, check de gate ou script de operação | skill carregada antes do edit; ruff e pytest |
| `escrever-codigo-rust` | `.agents/skills/comuns/escrever-codigo-rust/SKILL.md` | módulo, erro, async ou correção em crate | skill carregada antes do edit; build, clippy e teste |
| `escrever-documentacao` | `.agents/skills/comuns/escrever-documentacao/SKILL.md` | página, fluxo, diagrama e explicação técnica | skill carregada antes de escrever; gate e navegação |
| `escrever-infra` | `.agents/skills/comuns/escrever-infra/SKILL.md` | Makefile, Compose, workflow, imagem e sinal | skill carregada antes do edit; run e rollback |
| `escrever-testes` | `.agents/skills/comuns/escrever-testes/SKILL.md` | unidade, integração, contrato e ponta a ponta | skill carregada antes do teste; falha sem a correção |
| `executar-issue` | `.agents/skills/comuns/executar-issue/SKILL.md` | executar issue com DoD acordado de ponta a ponta | skill carregada antes de escrever; PR com checks verdes |
| `manter-adr` | `.agents/skills/comuns/manter-adr/SKILL.md` | criar, revisar ou superseder ADR | skill carregada antes de escrever; índice atualizado |
| `planejar-sistema` | `.agents/skills/comuns/planejar-sistema/SKILL.md` | abrir/fechar sistema, contrato, requisito, roadmap | skill carregada antes de escrever |
| `projetar-arquitetura` | `.agents/skills/comuns/projetar-arquitetura/SKILL.md` | fronteira, fluxo, padrão e diagrama de arquitetura | skill carregada antes de desenhar; decisão com dono |
| `revisar-codigo` | `.agents/skills/comuns/revisar-codigo/SKILL.md` | diff de código antes do PR | skill carregada antes da revisão; achado com arquivo:linha |
| `revisar-documentacao` | `.agents/skills/comuns/revisar-documentacao/SKILL.md` | página, link, nav, contagem e site montado | skill carregada antes da revisão; gate verde |
| `revisar-entrega` | `.agents/skills/comuns/revisar-entrega/SKILL.md` | fechar PR: escopo, DoD, evidência, CI e board | skill carregada antes do merge; veredito explícito |
| `revisar-infra` | `.agents/skills/comuns/revisar-infra/SKILL.md` | workflow, Compose, imagem, log, métrica e alerta | skill carregada antes da revisão; run e amostra |
| `finishing-a-development-branch` | conta do usuário (cloud skill) | fechar branch de implementação | carga via `cloud_read_skill`; checklist de merge |
| `frontend-design` | conta do usuário (cloud skill) | UI nova ou reformulação visual | carga via `cloud_read_skill` quando aplicável |
| `skill-creator` | conta do usuário (cloud skill) | criar, revisar ou medir skill | carga via `cloud_read_skill`; skill avaliada antes de entrar na lista |
| `writing-plans` | conta do usuário (cloud skill) | tarefa multi-etapa antes de tocar código | carga via `cloud_read_skill`; plano com tarefas e verificação |

Regra: o agente carrega a skill relevante **antes** de escrever, não depois. Issue templates têm campo
"Skills que o agente deve carregar". Como carregar cada origem (disco ou cloud) e o que registrar no
PR: `ia-e-skills.md` §4.1 e §4.4.

`documentation-writer`, `github-actions-docs` e `python-testing-patterns` saíram da lista em 2026-12-01
por dono duplicado com `escrever-documentacao`, `escrever-infra` e `escrever-testes`; continuam como
referência cloud citada dentro dessas skills, não como skill declarável.

### 2.1 Cobertura: 19 nomes declaráveis e 43 `SKILL.md` em disco

Medição de 2026-12-01, depois da consolidação: `find .agents/skills -name SKILL.md | wc -l` devolve 43
arquivos contra 19 nomes na lista fechada — 15 em disco e quatro cloud. A lista é de **declaração**
(`skill_principal` e `skills_complementares` na página e no formulário), não de existência: skill fora
dela está em disco, tem caminho no roteador e não pode ser pedida por nenhum desses dois campos.

| Situação | Quantas | Quais |
|---|---|---|
| declarável, em disco | 15 | as 15 primeiras da tabela acima |
| declarável, cloud | 4 | `finishing-a-development-branch`, `frontend-design`, `skill-creator`, `writing-plans` |
| não declarável, apoio carregado pelo ciclo | 3 | `usar-memoria`, `pensar-em-etapas`, `usar-ferramentas` |
| não declarável, sistema carregado por `executar-issue` | 25 | `atualizar-manifesto`, `decodificar-binario`, `escrever-migration`, `escrever-spec-de-pacote`, `implementar-bot`, `implementar-regra-de-dominio`, `implementar-rota-admin`, `implementar-rota-portal`, `implementar-simulacao`, `implementar-tick`, `implementar-transporte`, `levantar-requisito`, `medir-cliente`, `operar-ci-e-imagem`, `planejar-onda`, `provar-carga`, `provar-contra-cliente`, `provar-regra-de-dominio`, `provar-schema`, `provar-simulacao`, `provar-tick`, `provar-transporte`, `provisionar-dados-de-teste`, `publicar-pagina`, `revisar-schema` |

**Decisão de 2026-12-01, `Q-SKILL-3`** (dono: `wyd-ops`): a revisão foi consolidada de 14 skills
especializadas para **quatro donos** — `revisar-codigo`, `revisar-documentacao`, `revisar-infra` e
`revisar-entrega` — e a geração por produto entrou como skill de disco (`escrever-codigo-rust`,
`escrever-codigo-python`, `escrever-codigo-nextjs`, `escrever-testes`, `escrever-infra`,
`escrever-documentacao`, `projetar-arquitetura`). A lista caiu de 28 para 19 nomes. O motivo: as 14 de
revisão repetiam o mesmo procedimento com um eixo cada, e nenhuma cobria a tarefa mais frequente, que é
escrever código com o padrão do projeto. O eixo virou seção da revisão, não skill própria.

**Decisão de 2026-11-29, alternativa B** (dono: `wyd-ops`): a lista da época ficou com 14 nomes e as 23
restantes como **recurso interno**, cada uma com carregador nomeado (`Q-SKILL-1`). A decisão de
2026-12-01 preserva o que ela protegia: um dono só para o catálogo, o roteador, e a lista fechada como
menu do *como executar*, não inventário do *que o trabalho precisa*.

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
| `usar-ferramentas` | `executar-issue` |
| `atualizar-manifesto`, `decodificar-binario`, `escrever-migration`, `escrever-spec-de-pacote`, `implementar-bot`, `implementar-regra-de-dominio`, `implementar-rota-admin`, `implementar-rota-portal`, `implementar-simulacao`, `implementar-tick`, `implementar-transporte`, `operar-ci-e-imagem`, `provar-carga`, `provar-contra-cliente`, `provar-regra-de-dominio`, `provar-simulacao`, `provar-tick`, `provar-transporte`, `publicar-pagina` | `executar-issue`, que escolhe a skill de sistema no roteador pela área da issue |

A tabela tem **28 nomes** (3 de apoio + 25 de sistema) e cada um é citado pelo carregador. A
classificação é conferida pelo gate `skills` (`wyd-ops/src/wyd_ops/gate/checks/skills.py`,
`recursos_internos`), contra três direções: a §3 do template igual aos quatro formulários, esta tabela
igual ao disco — nome classificado existe em `.agents/skills/`, skill de disco fora da lista fechada
está na tabela — e todo carregador nomeado existindo em disco ou na lista fechada, **citando** a skill
que carrega.

A checagem não se desliga por ausência: esta página faltando reprova, e faltando a §2.1 ou a tabela
também; `.agents/skills/` faltando reprova por nome, porque o disco é lido como vazio.

O mesmo domínio resolve toda referência de skill por nome no corpo de documento, prompt, issue e
configuração: o token em crase com prefixo de verbo (`revisar-…`, `escrever-…`) tem de ser exatamente
uma skill em disco ou uma cloud desta §2.1. Nome renomeado reprova com `arquivo:linha`. Nome
aposentado só é aceito quando o mapa versionado `.agents/skills/aposentadas.md` traz `atual`
existente em disco e evidência real; não há região de isenção por comentário no texto.

### 2.2 Vínculo skill → issue (2026-12-01)

As issues abertas em 2026-12-01 apontavam para as 14 skills de revisão. Depois de `Q-SKILL-3`, cada uma
tem destino explícito: a issue de `manter-adr` continua válida e as demais foram substituídas pela skill
que herdou o eixo. O fechamento das substituídas é ato do dono no GitHub, não desta página. Os nomes
antigos desta tabela estão no artefato `.agents/skills/aposentadas.md` e resolvem ao vivo para a
skill atual; sem essa linha o gate reprova a referência.

| Issue | Skill da issue | Destino depois da consolidação |
|---|---|---|
| [#272](https://github.com/lucascantarelli/wyd/issues/272) | `avaliar-qualidade-de-codigo` | `revisar-codigo` (eixo design e qualidade) |
| [#273](https://github.com/lucascantarelli/wyd/issues/273) | `avaliar-arquitetura-e-padroes` | `revisar-codigo` + `projetar-arquitetura` |
| [#274](https://github.com/lucascantarelli/wyd/issues/274) | `avaliar-solid-e-acoplamento` | `revisar-codigo` (eixo design) |
| [#275](https://github.com/lucascantarelli/wyd/issues/275) | `revisar-seguranca` | `revisar-codigo` (eixo segurança) |
| [#276](https://github.com/lucascantarelli/wyd/issues/276) | `revisar-testes` | `escrever-testes` + `revisar-codigo` |
| [#277](https://github.com/lucascantarelli/wyd/issues/277) | `revisar-convencoes` | `revisar-entrega` |
| [#278](https://github.com/lucascantarelli/wyd/issues/278) | `manter-adr` | **permanece** |
| [#279](https://github.com/lucascantarelli/wyd/issues/279) | `auditar-documentacao` | `revisar-documentacao` |
| [#280](https://github.com/lucascantarelli/wyd/issues/280) | `revisar-ci-cd` | `revisar-infra` |
| [#281](https://github.com/lucascantarelli/wyd/issues/281) | `revisar-observabilidade` | `revisar-infra` |
| [#282](https://github.com/lucascantarelli/wyd/issues/282) | `revisar-dependencias` | `revisar-codigo` (eixo dependência) |
| [#283](https://github.com/lucascantarelli/wyd/issues/283) | `revisar-requisitos` | `revisar-entrega` |
| [#284](https://github.com/lucascantarelli/wyd/issues/284) | `revisar-performance` | `revisar-codigo` (eixo performance) |
| [#285](https://github.com/lucascantarelli/wyd/issues/285) | `revisar-linguagem` | `escrever-codigo-*` + `revisar-codigo` |

## 3. Matriz de skill-loading por trabalho

| Trabalho | Skill mínima | Quando é obrigatória |
|---|---|---|
| Abrir ou fechar sistema | `planejar-sistema` | antes de escrever ou alterar planejamento |
| Auditar página ou decisão | `auditar-planejamento` | antes de declarar `aceito` |
| Fronteira, fluxo e diagrama | `projetar-arquitetura` | antes de contrato ou mudança estrutural |
| Código Rust | `escrever-codigo-rust` | antes de editar `crates/<crate>/` |
| Código Python | `escrever-codigo-python` | antes de editar `wyd-ops/src/` |
| Código Next.js | `escrever-codigo-nextjs` | antes de editar `wyd-portal/` |
| Documentação técnica | `escrever-documentacao` | ao criar ou reescrever página |
| Pipeline, imagem e sinal | `escrever-infra` | antes de editar workflow, Compose ou Dockerfile |
| Teste e prova | `escrever-testes` | ao escrever teste ou fechar DoD |
| Execução de issue aprovada | `executar-issue` | antes de abrir a branch da issue |
| Revisão de código | `revisar-codigo` | com o diff pronto, antes do PR |
| Revisão de página | `revisar-documentacao` | antes de declarar a página revisada |
| Revisão de pipeline | `revisar-infra` | em PR que mexe em CI, imagem ou alerta |
| Revisão antes do merge | `revisar-entrega` | com o PR aberto, antes do squash merge |
| Decisão de arquitetura | `manter-adr` | ao registrar decisão estrutural |
| Retomada de sessão | `usar-memoria` | no início e no fim de toda execução |
| Decomposição de tarefa | `pensar-em-etapas` | quando houver três ou mais etapas dependentes |
| Ferramenta, MCP ou integração | `usar-ferramentas` | ao escolher ou registrar a prova |
| Plano multi-etapa | `writing-plans` | antes de implementação |
| Fechamento de branch | `finishing-a-development-branch` | antes de merge ou limpeza da branch |
| Criação ou revisão de skill | `skill-creator` | antes de alterar `.agents/skills/` |
| Trabalho de UI | `frontend-design` | ao criar ou reformular interface |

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
| integração registrada quando usada | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/decisoes-registradas.md` | arquitetura |
| segredo fora do repositório | varredura de segredo | `wyd-ops` |
| cloud skill disponível | `cloud_read_skill` quando aplicável | agente |
| servidor MCP disponível | `search_mcp_tools` antes de usar; inventário em `ia-e-skills.md` §3 | `wyd-ops` |

### 5.1 Casos de teste das skills de revisão

Cada caso é uma entrada real de revisão e a skill que deve ser carregada; o critério é o que o
relatório precisa conter. O gate não executa o agente, então estes casos são o roteiro de aceitação
manual do PR que altera skill.

| Entrada | Skill esperada | Critério de aceitação |
|---|---|---|
| PR com função longa, duplicada e sem teste | `revisar-codigo` | achado com arquivo:linha, refatoração mínima e eixo de qualidade |
| rota que aceita `id` do cliente e consulta o banco | `revisar-codigo` | autorização no servidor e consulta parametrizada provadas |
| novo módulo que importa adapter concreto | `revisar-codigo` | fronteira, dependência e alternativa mais simples registradas |
| teste com `sleep` e ordem implícita | `revisar-codigo` | caso determinístico e falha sem a correção |
| workflow com action sem SHA e permissão ampla | `revisar-infra` | pin, permissão mínima e rollback provados |
| log com DSN em texto claro | `revisar-infra` | segredo removido, sinal útil preservado e amostra |
| página publicada com link morto e contagem velha | `revisar-documentacao` | link/contagem corrigidos no dono e gate verde |
| issue sem requisito ou DoD observável | `revisar-entrega` | requisito → issue → teste e lacuna com dono |
| PR sem prova de teste e com doc desatualizada | `revisar-entrega` | DoD item a item e página dona alterada no PR |
| decisão de persistência sem registro | `manter-adr` | proposta com dono, alternativas e como verificar |
| `unwrap` novo em entrada de biblioteca | `escrever-codigo-rust` | erro tratado e teste de entrada inválida |
| teste de gate sem fixture real | `escrever-testes` | caso determinístico e falha sem a correção |

### 5.2 Aceite executado — `manter-adr` (#278, 2026-12-02)

O caso da §5.1 é **decisão de persistência sem registro** → proposta com dono, alternativas e como
verificar. O aceite de 2026-12-02 exercitou a skill e conferiu o vínculo rastreável da issue #278.

| Item do DoD de #278 | Prova medida em 2026-12-02 |
|---|---|
| `SKILL.md` existe, está no roteador e tem `description` de gatilho | `.agents/skills/comuns/manter-adr/SKILL.md` abre com `name` e `description` ("Cria, revisa, supersede e mantém ADRs…"); a linha está em `.agents/skills/README.md` §Revisar |
| Skill na lista fechada e nos quatro formulários | `template-de-issue.md` §3 linha `manter-adr`; `manter-adr` aparece em `bug.yml`, `decisao.yml`, `planejamento.yml` e `tarefa.yml` |
| Caso de aceitação coberto e executável | §5.1, linha "decisão de persistência sem registro"; saída no formato abaixo |
| Linha do inventário aponta para a issue | §2.2, linha [#278](https://github.com/lucascantarelli/wyd/issues/278), destino "permanece" |
| `make gate` verde | `gate check skills` PASS (43 skills no roteador, 1014 referências medidas) e `make gate-fast` PASS |

Saída esperada da skill para o caso, no formato de proposta (amostra de 2026-12-02; nenhuma decisão
foi tomada por esta amostra):

- **Pergunta:** a versão otimista do save de personagem é `version` na linha ou tabela de histórico?
- **Dono:** arquitetura + frente `wyd-db`.
- **Alternativas:** A) coluna `version` com CAS na linha; B) tabela de versões por personagem;
  C) sem controle otimista, só lock pessimista.
- **Como verificar:** teste de concorrência que force dois saves com a mesma versão e exija um único
  `UPDATE` vencedor (`crates/wyd-db/tests/`), mais o DDL conferido no arquivo de migration.
- **O que não cobre:** política de conflito visível ao jogador, que é de `wyd-server`.

A skill não registra ADR sem o "sim" do dono: a saída acima é proposta, não decisão.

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
| `planejamento-0.1.0/wyd-ops/auditoria-de-organizacao.md` §2–§3 | 13 sistemas organizados; `wyd-ops` tem os contratos O1–O5 aprovados; este documento não fecha organização por si só |
| `wyd-docs/docs/sistemas/wyd-ops/arquitetura/ia-e-skills.md` | organização de pastas, skills e integrações |
| `planejamento-0.1.0/wyd-ops/docs/github-mapping.md` | convenções de issue, branch, PR e label |
| `planejamento-0.1.0/wyd-ops/docs/specs/requisitos.md` | requisitos de CI, monitoramento, segredos e deploy |
| `AGENTS.md` §5, §7 e §9 | invariantes, segredo e operação |
| `.github/ISSUE_TEMPLATE/*` | campo "Skills que o agente deve carregar" |

## 8. Decisões abertas e registro

1. **Skills de sistema** — a árvore tem 43 skills em disco (18 comuns + 25 de sistema); a consolidação
   de 2026-12-01 (`Q-SKILL-3`) juntou a revisão em quatro donos e criou a geração por produto.
   - Opções: A) manter as comuns cobrindo a lacuna; B) criar revisão/teste por sistema; C) criar só quando repetir.
   - Recomendação: A + C — skill de sistema nova nasce de repetição real, não para preencher tabela.
2. **Integração externa no código** — hoje nenhuma é usada.
   - Opções: A) manter nenhuma; B) notificação via GitHub/Slack; C) integração de monitoramento.
   - Recomendação: A até existir necessidade; B/C com decisão registrada.
3. **Verificação automatizada de skill-loading** — **C implementado em 2026-11-26** para o contrato
   verificável: o gate `skills` lê a lista da §3 do template, compara com o campo `skill_principal` dos
   quatro formulários nas duas direções e usa esses nomes para validar as páginas;
   `wyd-ops/tests/test_skill_contract.py` cobre o contrato e as skills em disco; o carregamento em si
   continua sendo ato do agente e é cobrado pelo checklist do PR.
   - Opções: A) manter revisão humana; B) checklist no PR; C) teste de template.
   - Recomendação: B + C; C já cobre a lista e os formulários, B cobre a execução.
4. **Consolidação da revisão** — **`Q-SKILL-3` implementado em 2026-12-01**: 14 skills de revisão
   viraram quatro (`revisar-codigo`, `revisar-documentacao`, `revisar-infra`, `revisar-entrega`), com os
   eixos como seção e não como skill. A decisão não fecha eixo: achado de segurança, performance,
   dependência, teste e design continua obrigatório dentro de `revisar-codigo`.
   - Opções consideradas: A) manter as 14; B) consolidar em quatro e ampliar a geração; C) criar skill
     de sistema por área.
   - Recomendação: B; C fica para quando um sistema tiver critério próprio que a skill comum não cubra.
5. **Registro de decisão de skill** — `Q-SKILL-1` (2026-11-29), `Q-SKILL-2` (2026-12-01) e `Q-SKILL-3`
   (2026-12-01) vivem nesta página §2.1; o efeito de cada uma é medido pelo gate `skills`. O fechamento
   das issues substituídas está na §2.2 e é ato do dono no GitHub.

## 9. O que esta página não cobre

- Conteúdo integral das skills: ler cada `SKILL.md`.
- Skills cloud gerenciadas na conta do usuário.
- Implementação de integração.
- Pipeline de CI/CD detalhado: ver `pipeline-ci-cd.md`.

## 10. Verificação executada em 2026-12-07

Execução no repositório real, antes das issues: cada área abaixo tem comando do turno e saída medida.
Nada fechou por "o arquivo existe".

| Área | Comando executado | Saída medida | Veredito |
|---|---|---|---|
| MCP `sequential-thinking` | `call_mcp_tool` `sequentialthinking` | `thoughtHistoryLength: 1`, `isError: false` | FUNCIONANDO |
| MCP `server-memory` | `read_graph` com `observationLimit: 0`, `open_nodes`, `add_observations` | grafo lido com `projeto:WYD` em 251 observações; a primeira chamada devolveu `Connection cancelled` e a repetição respondeu | FUNCIONANDO — falha transitória de primeira chamada, já catalogada em `mcp:falha-leitura` |
| GitHub | `GITHUB_GET_A_REPOSITORY` owner `lucascantarelli` repo `wyd`, conta `github_jess-hone` | `private: false`, `default_branch: develop`, `permissions.admin: true`, 39 issues abertas | FUNCIONANDO |
| Slack | `SLACK_SEARCH_MESSAGES` query `on:2026-12-07`, conta `slack_quite-fub` | mensagens do canal `#wyd-ci` dos runs 47917366031, 47909833221, 47888868672 e 47860904035 | FUNCIONANDO |
| Skills de disco | `uv run --project wyd-ops wyd-ops gate check skills` | PASS em 2,8 s: 19 skills na lista fechada, 43 no roteador, 1035 referências (944 ao vivo, 91 aposentadas mapeadas, 0 isenta), 226 citações de caminho e 58 de nome | FUNCIONANDO |
| Skills cloud | `cloud_read_skill` `writing-plans` e `documentation-writer` | instruções completas devolvidas, com `resources` | FUNCIONANDO |
| Memória | `read_graph` + `open_nodes` + correção de observação vencida | grafo lido, `skills:arvore` corrigida (43 `SKILL.md`, 19 nomes) e entidade `auditoria:ferramentas-2026-12-07` gravada | FUNCIONANDO |

Correções feitas neste turno, por defeito do próprio repositório:

- §5 citava `decisoes-registradas.md` sem caminho; o arquivo real é `wyd-docs/docs/sistemas/wyd-ops/arquitetura/decisoes-registradas.md`.
- §7 citava `wyd-ops/auditoria-de-organizacao.md`, `wyd-ops/docs/arquitetura/ia-e-skills.md`, `wyd-ops/docs/github-mapping.md` e `wyd-ops/docs/specs/requisitos.md`; os caminhos não resolvem e foram trocados pelos reais (raiz-relativos, com `planejamento-0.1.0/` e `wyd-docs/`).
- `gate check caminhos` reprovava `wyd-docs/.build` no `ADR-OPS-0021` quando o build ainda não tinha rodado: o diretório é gerado pelo `docs build` e está no `.gitignore` (linha 41), mas `_fora_do_repositorio` não o isentava. Corrigido em `wyd-ops/src/wyd_ops/gate/checks/caminhos.py`, com a citação incluída na fixture `CAMINHOS_IGNORADO`.
- A memória estava vencida: `skills:arvore` dizia 30 `SKILL.md`, 14 nomes e caminhos `planejamento-1.0.0`; a medição de 2026-12-07 é 43 arquivos (18 comuns + 25 de sistema) e 19 nomes declaráveis.

Aberto: `ADR-OPS-0022` aguarda o dono; captura A1 é trabalho humano com o cliente 7662.
`Q-4` (módulos reserva) e `LSIM-08`–`LSIM-10` (economia, deslocamento, taxa efetiva de drop) foram
respondidos em 2026-12-14; a decisão está na §8.1 do plano dono e no `lacunas.md` §5 do sim.
