# Mapa da documentação — comum e por sistema

> Pergunta: "o que é documentação comum do projeto, o que é específico de cada sistema e onde procurar?"
> Público: Desenvolvimento, operação, arquitetura, QA e agentes
> Dono: `wyd-ops` (organização); cada sistema é dono da própria pasta
> Base: `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md`; `AGENTS.md`; `planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md`
> Revisado em: 2026-12-01

**Estado:** proposto (2026-12-01)

O site publica `wyd-docs/docs/`. O planejamento vive em `planejamento-1.0.0/`. O mapa abaixo separa o
que serve a qualquer sistema do que só faz sentido no sistema dono; ele não move página nem cria uma
segunda fonte para o mesmo fato.

## 1. Critério

Uma página é **comum** quando a pergunta vale para mais de um sistema e a resposta não depende de
schema, protocolo ou componente de um deles. É **específica** quando o leitor precisa da regra, do
contrato ou do teste daquele sistema para agir.

## 2. Comum

| Área | Página/porta | Dono do fato |
|---|---|---|
| como contribuir, revisar e publicar | [contribuir](index.md) | `wyd-docs` |
| práticas de engenharia e portas por tema | [práticas de engenharia](praticas-de-engenharia.md) | `wyd-ops` (visão) + norma dona |
| padrões de issue, branch, label, milestone, MR, versão, teste e observabilidade | [padrões de engenharia](padroes-de-engenharia.md) | `wyd-ops` (processo) + norma dona |
| layout de pasta, artefato e módulo | `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md` | `wyd-ops` |
| CI/CD, imagem, deploy e rollback | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` | `wyd-ops` |
| ADR: índice, template e processo | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` | arquitetura + sistema afetado |
| IA, skills, MCP e integrações | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/ia-e-skills.md` | `wyd-ops` + arquitetura |
| issue, branch, label e milestone | `planejamento-1.0.0/wyd-ops/docs/github-mapping.md` | `wyd-ops` |
| forma da issue/fatia e skills | `planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` | `wyd-ops` |
| corpo e impacto do PR | `.github/pull_request_template.md` | `wyd-ops` |

## 3. Específico

| Sistema | Porta | O que o leitor encontra |
|---|---|---|
| `wyd-db` | `wyd-docs/docs/sistemas/wyd-db/index.md` | schema, migrations, dicionário, runner |
| `wyd-ops` | `wyd-docs/docs/sistemas/wyd-ops/index.md` | operação, CI, ambiente, gate, segredo |
| `wyd-docs` | `wyd-docs/docs/sistemas/wyd-docs/index.md` | site, tema, autoria, publicação |
| `wyd-protocol` | `wyd-docs/docs/sistemas/wyd-protocol/index.md` | pacote, opcode, layout, captura |
| `wyd-net` | `wyd-docs/docs/sistemas/wyd-net/index.md` | transporte, sessão, limites |
| `wyd-core` | `wyd-docs/docs/sistemas/wyd-core/index.md` | regra pura, domínio, invariantes |
| `wyd-server` | `wyd-docs/docs/sistemas/wyd-server/index.md` | composição, tick, fila, saúde |
| `wyd-admin` | `wyd-docs/docs/sistemas/wyd-admin/index.md` | painel, ação administrativa, auditoria |
| `wyd-portal` | `wyd-docs/docs/sistemas/wyd-portal/index.md` | BFF, sessão, telas, DTO |
| `wyd-launcher` | `wyd-docs/docs/sistemas/wyd-launcher/index.md` | manifesto, patch, updater |
| `wyd-client` | `wyd-docs/docs/sistemas/wyd-client/index.md` | captura, inventário, direitos |
| `wyd-bots` | `wyd-docs/docs/sistemas/wyd-bots/index.md` | carga, QA, convivência |
| `wyd-sim` | `wyd-docs/docs/sistemas/wyd-sim/index.md` | fórmulas, curvas, cenário |

Se a porta do sistema não existir, a página de módulo/componente é o ponto de entrada; o mapa não
inventa pasta.

## 4. Regras de mudança

1. Fato novo de um sistema nasce na pasta do sistema; só sobe para comum quando serve a mais de um.
2. Página comum aponta o dono; não copia número, limiar, cabeçalho ou comando.
3. Página nova entra no mapa da pasta/sistema e no índice; página órfã reprova no gate.
4. Mover pasta exige decisão registrada e atualização de links, navegação e referências do planejamento.
5. Decisão estrutural vira ADR; prática operacional vira norma do `wyd-ops`.

## 5. Questões abertas

As alternativas de organização, com recomendação e descrição, estão em
`planejamento-1.0.0/wyd-ops/docs/planos/organizacao-da-documentacao.md`. Nenhuma pasta foi movida por
esta página.
