---
name: revisar-convencoes
description: Revisa aderência do diff às convenções do WYD — nomenclatura, organização de pastas, cabeçalho de página, templates de issue/PR, branch, commit e documentação — e aponta a norma dona. Use em revisão de PR, auditoria de repositório ou antes de abrir issue/PR.
---

# Revisar convenções

Convenção existe para o próximo leitor achar o fato sem adivinhar. O achado cita a norma dona; esta
skill não inventa estilo.

## Quando usar

- Revisão antes do merge, sobretudo em estrutura, docs e GitHub.
- Auditoria de pasta, nome de arquivo ou template.
- Dúvida sobre branch, título, label ou cabeçalho.

## Quando não usar

- Conteúdo técnico da mudança: use a skill do domínio.
- Preferência pessoal sem norma escrita: registre como observação, não bloqueio.

## Passos

1. Identifique o sistema e a norma dona: `AGENTS.md`, `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md`,
   `wyd-docs/docs/sistemas/wyd-db/convencoes.md` ou `planejamento-1.0.0/wyd-ops/docs/github-mapping.md`.
2. Confira nome e lugar: pasta do sistema, arquivo em `docs/`, `src/` ou `tests/`, sem artefato executável
   em `planejamento-1.0.0/`.
3. Confira forma: cabeçalho, estado, marcas de evidência, links relativos e seção obrigatória.
4. Confira processo: título, label, branch, corpo do PR e rastreabilidade da issue.
5. Rode o gate que mede a convenção (`make gate-fast`, `make gate` ou check do sistema) antes de listar
   o que ele já reprova.
6. Classifique: **quebra** (norma escrita), **risco** (norma ambígua ou exceção sem registro) ou
   **observação**. Aponte arquivo:linha e a norma.

## Como verificar

| Alegação | Prova |
|---|---|
| pasta e arquivo estão no lugar | árvore e norma de estrutura |
| cabeçalho e estado estão completos | página lida contra a convenção dona |
| issue/PR segue o template | formulário e corpo do PR |
| branch e commit seguem o padrão | `git status`, `git log` e `github-mapping.md` |
| o gate concorda | saída de `make gate-fast`/`make gate` |

## Quando parar e perguntar

- A norma não cobre o caso ou duas normas divergem.
- A correção exige mover pasta, renomear contrato ou mudar template.
- A exceção precisa de decisão registrada.

## Armadilhas

- Corrigir o gate em vez da causa.
- Copiar convenção de outro sistema sem o dono.
- Bloquear por estilo que nenhuma norma exige.
- Renomear arquivo sem atualizar links e navegação.
