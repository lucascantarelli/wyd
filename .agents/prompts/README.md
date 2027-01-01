# Prompts — roteador

Um prompt diz **o que pedir** a um agente: entrada, passos, saída e critério de parada. Como executar
é responsabilidade da skill correspondente.

| Prompt | Para quê | Skill que executa |
|---|---|---|
| [`auditoria-de-cenario.md`](auditoria-de-cenario.md) | medir o repositório e atualizar o panorama sem alterar nada | `auditar-planejamento` |
| [`review-completo.md`](review-completo.md) | revisar PR/entrega com escopo, DoD, prova e CI | `revisar-entrega` + `revisar-codigo` |
| [`analise-de-performance.md`](analise-de-performance.md) | medir baseline, gargalo e ganho antes/depois | `revisar-codigo` |
| [`analise-de-seguranca.md`](analise-de-seguranca.md) | achar cenário, controle ausente e teste de negação | `revisar-codigo` |
| [`analise-de-testes.md`](analise-de-testes.md) | mapear critério, caso, nível, determinismo e cobertura | `escrever-testes` |
| [`analise-de-documentacao.md`](analise-de-documentacao.md) | conferir forma, evidência, links, nav e duplicação | `revisar-documentacao` |
| [`analise-de-arquitetura.md`](analise-de-arquitetura.md) | revisar fronteira, padrões e acoplamento | `revisar-codigo` + `projetar-arquitetura` |
| [`analise-de-adr.md`](analise-de-adr.md) | revisar/criar/superseder ADR com dono e prova | `manter-adr` |
| [`executar-atividade.md`](executar-atividade.md) | atividade de jogo: itens, skills, classes, raças, NPCs, quests, mapas e captura | `executar-issue` + `escrever-documentacao` |
| [`executar-atividade-base.md`](executar-atividade-base.md) | atividade do agente e das ferramentas do projeto (prompt de sessão vigente) | `usar-ferramentas` + `revisar-entrega` |
| [`review-novos-olhos.md`](review-novos-olhos.md) | revisão de código com olhos novos e correção dos apontamentos | `revisar-codigo` + `revisar-entrega` |
| [`review-full -code-quality.md`](<review-full -code-quality.md>) | revisão completa de qualidade em todos os projetos `wyd-*` | `revisar-codigo` + `revisar-entrega` |

## Onde cada prompt mora

- **Repositório:** `.agents/prompts/` — vale para qualquer sistema, como auditoria de cenário.
- **Sistema:** `planejamento-0.1.0/<sistema>/prompts/` — procedimento exclusivo daquele sistema.
  Não crie prompt genérico lá.

## Regras

1. Prompt é específico do WYD. Nada de "escreva documentação de qualidade".
2. Todo prompt declara o que **não** fazer (escrever no GitHub, fechar lacuna, copiar referência).
3. Saída tem formato fixo: tabela, lista ou arquivo — nunca "um resumo".
4. Prompt que depende de decisão não pede para decidir: pede para registrar a decisão pendente com
   dono.
5. Não duplique skill: se o prompt precisar de 10 passos de execução, ele aponta a skill.
6. Ferramenta listada no prompt confere a disponibilidade real antes do uso: nesta instalação Desktop o
   `spawn_agents` só aceita `researcher-web` (sonda de 2027-01-01 com `file-picker` devolveu
   `Agent "file-picker" is not available to spawn`); os demais nomes são do CLI/Fast/Projects do
   Freebuff e não existem aqui.
7. Não há pasta de prompts de referência no repositório: prompt novo nasce em `.agents/prompts/` e o
   de sistema em `planejamento-0.1.0/<sistema>/prompts/`.
