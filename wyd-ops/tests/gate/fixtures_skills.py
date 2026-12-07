"""Fixtures do domínio `skills` do gate.

Cada dicionário é `caminho relativo -> conteúdo`: `arvore._repo` monta a árvore
em diretório temporário e nenhuma fixture depende do repositório real. Espelha
`wyd_ops/gate/checks/skills.py`.
"""

SKILLS_OK = {
    ".agents/skills/aposentadas.md": '{"versao": 1, "aposentadas": []}',
    "planejamento-0.1.0/wyd-ops/docs/planos/verificacao-de-skills-e-integracoes.md": """# Verificação — fixture

### 2.1 Cobertura

| Skill | Carregador nomeado |
|---|---|

## 3. Matriz
""",
    ".agents/skills/README.md": """# Skills — roteador

| Tarefa | Skill |
|---|---|
| planejar | [`planejar-sistema`](comuns/planejar-sistema/SKILL.md) |
| auditar | [`auditar-planejamento`](comuns/auditar-planejamento/SKILL.md) |
""",
    ".agents/skills/comuns/planejar-sistema/SKILL.md": """---
name: planejar-sistema
description: fixture do gate
---

# Planejar sistema

Fixture.
""",
    ".agents/skills/comuns/auditar-planejamento/SKILL.md": """---
name: auditar-planejamento
description: fixture do gate
---

# Auditar planejamento

Fixture.
""",
    "planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md": """# Template

## 3. Skills — lista fechada

| Skill | Onde existe |
|---|---|
| `planejar-sistema` | `.agents/skills/` |
| `auditar-planejamento` | `.agents/skills/` |

## 4. Regras

Uma issue, uma página.
""",
    ".github/pull_request_template.md": """## Resumo

## Skills carregadas (e MCP/integrações)

- **Skill obrigatória da issue:**
- **Complementares usadas:**
- **MCP usado:**
- **Memória lida/gravada:**
- **Integrações usadas:**
- **Como foi verificado:**
""",
    ".github/ISSUE_TEMPLATE/tarefa.yml": """name: Tarefa
description: fixture do gate
title: "[tarefa] "
labels: ["enhancement"]
body:
  - type: dropdown
    id: skill_principal
    attributes:
      options:
        - auditar-planejamento
        - planejar-sistema
    validations:
      required: true
  - type: dropdown
    id: mcp
    attributes:
      options:
        - nenhum
  - type: checkboxes
    id: integracoes
    attributes:
      options:
        - label: Nenhuma
  - type: textarea
    id: evidencia
    attributes:
      label: Evidência de verificação
""",
    "planejamento-0.1.0/wyd-teste/docs/roadmap/roadmap.md": """# Roadmap

| Página |
|---|
| [`WYDX-F1`](WYDX-F1.md) §Skills |
""",
    "planejamento-0.1.0/wyd-teste/docs/roadmap/WYDX-F1.md": """# WYDX-F1 — fatia de teste

> Pergunta: "a fatia de teste entrega o contrato mínimo?"
> Público: Desenvolvimento e agentes
> Dono: `wyd-teste`
> Base: fixture do gate
> Revisado em: 2026-01-01

**Estado:** proposto
**Fase:** F1
**Gate de verificação:** `python -m gate fast --root ..`

## Contexto

Fixture mínima para a regra de skills.

## Entregável

Uma página de issue no padrão único.

## DoD

- [ ] o gate `skills` passa.

## Fora de escopo

Implementação de produção.

## Depende de

Nada.

## Skills

| campo | valor |
|---|---|
| `skill_principal` | `planejar-sistema` |

**Dono do valor:** equipe de teste

## Evidência ao fechar

Saída verde do gate `skills`.
""",
}


SKILLS_REPETE_FASE = {
    **SKILLS_OK,
    "planejamento-0.1.0/wyd-teste/docs/roadmap/roadmap.md": """# Roadmap

| Página |
|---|
| [`WYDX-F1`](WYDX-F1.md) §Skills |

| Fase | F1 |
""",
}


SKILLS_FORMULARIO_DIVERGENTE = {
    **SKILLS_OK,
    ".github/ISSUE_TEMPLATE/tarefa.yml": """name: Tarefa
description: fixture divergente
title: "[tarefa] "
labels: ["enhancement"]
body:
  - type: dropdown
    id: skill_principal
    attributes:
      options:
        - planejar-sistema
        - skill-inventada
    validations:
      required: true
  - type: dropdown
    id: mcp
    attributes:
      options:
        - nenhum
  - type: checkboxes
    id: integracoes
    attributes:
      options:
        - label: Nenhuma
  - type: textarea
    id: evidencia
    attributes:
      label: Evidência de verificação
""",
}
