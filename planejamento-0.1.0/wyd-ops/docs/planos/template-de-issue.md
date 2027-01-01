# Template de issue/fatia — padrão único

> Pergunta: "qual é o formato único de uma especificação de issue/fatia, quais skills o agente carrega antes de executar e como a issue prova que terminou?"
> Público: arquitetura, `wyd-ops`, desenvolvimento, QA e agentes
> Dono: `wyd-ops` (forma); cada sistema é dono do conteúdo da sua issue
> Base: `.github/ISSUE_TEMPLATE/*`; `docs/github-mapping.md` §7; `docs/estrutura-de-pastas-e-modulos.md` §3.1; `AGENTS.md` §7
> Revisado em: 2026-11-27

**Estado:** proposto (2026-11-26). Este é o molde único das issues/fatias do projeto; a aprovação
editorial é do `wyd-ops` e não muda o conteúdo de nenhuma fatia. As páginas derivadas citam este
arquivo e não repetem o padrão.

## 1. Onde o padrão vale

Vale para toda página de issue de `planejamento-0.1.0/<sistema>/docs/` e para as issues
`ADM-01`–`ADM-10` do `wyd-admin`. A pasta `docs/roadmap/` foi removida em 2026-12-14; o trabalho
fatiado vive nas issues do GitHub (`planejamento-0.1.0/README.md` §4) e a página de issue mora em
`planejamento-0.1.0/<sistema>/docs/`. O roadmap do sistema é catálogo: ele cita a página da issue e o
`§Skills`; não repete fase, requisitos, dependência, entregável, DoD ou fora de escopo.

Os arquivos de `.github/ISSUE_TEMPLATE/` são formulários de entrada do GitHub, não uma segunda
especificação. Ao abrir uma issue já especificada, use o formulário do tipo (`tarefa.yml`,
`decisao.yml`, `planejamento.yml` ou `bug.yml`) e linke a página dona; o formulário coleta o mesmo
`skill_principal` e os `skills_complementares` deste padrão, mais **MCP usado**, **integrações
tocadas** (GitHub, Slack, GHCR) e **evidência de verificação** com link de run/artefato.

## 2. Esqueleto obrigatório

Toda página de issue/fatia segue esta ordem. Campo opcional pode ser omitido; seção obrigatória não.

```markdown
# <ID> — <título curto>

> Pergunta: "<o que esta issue entrega e como sei que terminou?>"
> Público: <quem lê>
> Dono: <equipe do sistema>
> Base: <páginas donas, requisitos e decisões>
> Revisado em: <AAAA-MM-DD>

**Estado:** <proposto|aceito|substituído> (<AAAA-MM-DD>)

**Fase:** <fase ou marco; quando houver>
**Fatia:** <identificador da fatia; quando houver>
**Prioridade:** <P1|P2|P3; quando definida>
**Verificação de verificação:** comandos do `## DoD` desta página + `make doc-build` na raiz; o PR só fecha com os dois verdes.

## Contexto

<por que a issue existe e qual página/requisito ela serve>

## Entregável

<o que existe ao final, em arquivo, comando ou artefato>

## DoD

- [ ] <critério observável com comando ou arquivo>
- [ ] <critério observável com comando ou arquivo>

## Fora de escopo

<o que não entra nesta issue>

## Depende de

<issues, lacunas, capturas ou decisões; escreva "nada" quando não houver>

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `<uma skill da lista fechada da §3>` |
| `skills_complementares` | `<zero ou mais skills da §3>` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

<saída dos comandos do DoD, arquivos e verificação verde no PR>
```

## 3. Skills — lista fechada

A lista tem 19 nomes: 15 de disco e 4 cloud. Ela é de **declaração** (`skill_principal` e
`skills_complementares`), não de existência: o inventário do disco é o roteador
`.agents/skills/README.md` e a §2 de `verificacao-de-skills-e-integracoes.md`.

| Skill | Onde existe | Quando usar |
|---|---|---|
| `auditar-planejamento` | `.agents/skills/comuns/` (disco) | página, contagem, ADR ou afirmação sem evidência |
| `escrever-codigo-nextjs` | `.agents/skills/comuns/` (disco) | rota, página, BFF ou server action do portal |
| `escrever-codigo-python` | `.agents/skills/comuns/` (disco) | CLI, check de verificação, script de operação |
| `escrever-codigo-rust` | `.agents/skills/comuns/` (disco) | módulo, erro, async ou correção em crate |
| `escrever-documentacao` | `.agents/skills/comuns/` (disco) | página, fluxo, diagrama e explicação técnica |
| `escrever-infra` | `.agents/skills/comuns/` (disco) | Makefile, Compose, workflow, imagem e sinal |
| `escrever-testes` | `.agents/skills/comuns/` (disco) | unidade, integração, contrato e ponta a ponta |
| `executar-issue` | `.agents/skills/comuns/` (disco) | executar uma issue de ponta a ponta |
| `manter-adr` | `.agents/skills/comuns/` (disco) | criar, revisar, superseder e indexar ADR |
| `planejar-sistema` | `.agents/skills/comuns/` (disco) | abrir sistema, fronteira, requisito ou fatia |
| `projetar-arquitetura` | `.agents/skills/comuns/` (disco) | fronteira, fluxo, padrão e diagrama de arquitetura |
| `revisar-codigo` | `.agents/skills/comuns/` (disco) | diff de código antes do PR |
| `revisar-documentacao` | `.agents/skills/comuns/` (disco) | página, link, navegação, contagem e site montado |
| `revisar-entrega` | `.agents/skills/comuns/` (disco) | fechar PR: escopo, DoD, evidência, CI e board |
| `revisar-infra` | `.agents/skills/comuns/` (disco) | workflow, Compose, imagem, log, métrica e alerta |
| `finishing-a-development-branch` | cloud skill do projeto | fechar uma branch de implementação |
| `frontend-design` | cloud skill do projeto | interface, tema ou experiência visual |
| `skill-creator` | cloud skill do projeto | criar, revisar ou medir skill |
| `writing-plans` | cloud skill do projeto | transformar decisão em plano executável |

As skills em disco moram em `.agents/skills/` e as cloud são carregadas por `cloud_read_skill`;
nenhuma página precisa repetir essa distinção. O inventário com caminho e verificação é de
`verificacao-de-skills-e-integracoes.md` §2. Skill fora desta lista reprova a verificação.

`documentation-writer`, `github-actions-docs` e `python-testing-patterns` **não entram** na lista
fechada: são cloud skills de referência, com dono duplicado com `escrever-documentacao`,
`escrever-infra` e `escrever-testes`. Continuam disponíveis como referência citada dentro dessas
skills, mas a página declara a skill do projeto, que é quem carrega a regra do WYD.

**Uma lista, duas fontes.** A dona do valor é esta tabela. O campo `skill_principal` dos quatro
formulários de `.github/ISSUE_TEMPLATE/` oferece exatamente estes nomes, e a verificação `skills` compara as
duas fontes nas duas direções: nome que o formulário oferece e esta tabela não tem reprova, e nome
desta tabela ausente de um formulário também. Alterar a lista é alterar as duas fontes no mesmo PR.

## 4. Regras de propriedade

1. **Uma issue, uma página.** A página é dona do estado, da fase/fatia, da prioridade, do entregável,
   do DoD, do fora de escopo, da dependência, das skills e da evidência.
2. **Fase e ordem não repetem a issue.** As páginas de fase e o plano do sistema apontam a issue e o
   `§Skills`; não repetem os campos da §2. As páginas de roadmap por fatia saíram na poda de
   2026-12-14 (`o corte documental` §8.21).
3. **Pré-requisito é explícito.** O que precisa existir antes fica em `## Depende de`; lacuna aberta
   bloqueia a issue e aponta o ID.
4. **DoD é observável.** "Funciona" não é critério; o item nomeia comando, arquivo, status HTTP ou
   teste.
5. **Verificação é único.** A verificação da issue é o comando do `## DoD` mais `make doc-build` na raiz; o ciclo curto
   usa `make doc-build`.
6. **Número não se antecipa.** Issue do GitHub recebe número na criação; a página usa a chave da
   fatia ou o ID já registrado (`WYDDB-nnn` ou `ADM-nn`).
7. **Sem cópia do padrão.** A página cita este template; não replica a explicação das skills.
8. **Sem segredo ou dado de jogador.** A issue descreve tipo e lugar, nunca valor.
9. **Formulário é entrada acionável.** Todo `.github/ISSUE_TEMPLATE/*.yml` declara `title:`,
   `labels:` não vazio e os campos `skill_principal`, `mcp`, `integracoes` e `evidencia`; a verificação
   `skills` reprova formulário sem eles, porque issue sem skill, sem serviço tocado ou sem prova de
   verificação não é executável.
10. **Changelog segue o mesmo molde.** A entrada de changelog — tipo, área, breaking, PR, créditos e
   prova — é a da §13.1 de `devops/index.md`; release publica com `gh release create --generate-notes`
   e não inventa ferramenta nova.

## 5. Verificação de verificação

```bash
# a partir da raiz
make doc-build          # Zensical --strict: reprova link quebrado e âncora inexistente
```

O gate de domínios (`skills`, `layout`, `provas`, `lacunas`, `contagens` e `workflows`) é o action
`docs-check` (`uv run --frozen wyd-ops gate full --root ...`). Neste HEAD o pacote `wyd-ops` não está na
árvore: o gate não roda localmente nem no action `docs-check` até a lacuna `T-5` de
`testes-analise.md` §7/§9 fechar (`GAP_INVENTORY.md` §Revisão de 2026-12-23). Enquanto isso, a
conferência do contrato de skill é leitura e revisão humanas (`revisar-entrega`). Quando o gate estiver
presente, a verificação `skills` confere o bloco `## Skills`, a linha `**Dono do valor:**`, a citação do
roadmap, a lista fechada e a igualdade entre a §3 e o campo `skill_principal` dos quatro formulários.
A verificação `links` confere a página publicada. Uma página de issue sem os campos da §2 reprova; a
correção é no arquivo, não na verificação.

## 6. O que esta página não cobre

- Criação de issue, label, milestone ou board — ato explícito do dono (`AGENTS.md` §5, item 9).
- Conteúdo técnico, requisito ou decisão de uma fatia — dono é o sistema.
- Numeração de `WYDDB-nnn` ou `WYDPRT-nnn` — dona é a página de criação.
