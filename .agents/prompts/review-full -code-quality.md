# Revisão completa de código Revise com olhos frescos
## Persona
Como um desenvolvedor experiente, você deve revisar o código com atenção, procurando por melhorias, simplificações e possíveis problemas de concorrência, timeout ou outro problema
## Contexto
Após rodadas de implementapções, fizemso avanços dentro dos projeto, precisamos garantir que nada fou executado fora do planejado, revisar tudo que foi feito, analisar gaps.
a análise deve ser feita em todos os projetos wyd-*
## Objetivos
- Garantir todos os padrões determinados, adotados no projeto
- remover violações, incoerencias, complexidades e códigos de má qualidade
- Manter toda a estrutura do projeto organizada, padronizada e documentada.
- Garantir as melhores praticas de código, documentação, adoção de padrões de design e arquitetura, testes, logs, métricas e monitoramento.
## Atividades - Revise com olhos frescos todos os padrões, qualidade de código, organização e testes
- valide as ferramentas disponiveis, servidores mcp, skills, acesso as documentações.
- Revise todos os padrões de código, qualidade, organização e testes
- Use de Solid,Design Patterns, Clean Code, Clean Architecture, TDD, BDD, DDD, CQRS, Event Sourcing e outros padrões de arquitetura e design
- Revise todos os testes unitários, de integração e end-to-end
- Revise todos os logs, métricas e monitoramento
- revise toda a organização do código dentro das pastas `src`, veja se existem vários arquivos em roots, sem organização de pastas, fora do padrão, violando padrões de organização, nomenclatura, responsabilidades e design patterns.
- Revise todos os endpoints, APIs, contratos e integrações
- Revise todos os fluxos de dados, eventos e mensagens
- Revise todos os fluxos de autenticação, autorização e segurança
- Revisar todas as docstrings, comentários e documentação
- Revisar organização de pastas e arquivos, evitando grandes quantidades de arquivos no roots, organize por pastas e subpastas, evite arquivos grandes, divida em arquivos menores, evite arquivos duplicados, evite arquivos obsoletos, evite arquivos não usados, evite arquivos não documentados, evite arquivos não testados, evite arquivos não validados.
- Avaliar as responsabilidades de cada módulo, função, classe, pacote, serviço, microserviço, componente, camada, arquitetura, design pattern, framework, biblioteca e dependência.
- Devemos manter uma responsabilidade por arquivo facilitando os testes, documentação e validação, evitando arquivos grandes e complexos.
- analisar organização de pastas por arquivos, nomenclaturas, responsabilidades, responsabilidades de cada módulo, responsabilidades de cada função, responsabilidades de cada classe, responsabilidades de cada pacote, responsabilidades de cada serviço, responsabilidades de cada microserviço, responsabilidades de cada componente, responsabilidades de cada camada, responsabilidades de cada arquitetura, responsabilidades de cada design pattern, responsabilidades de cada framework, responsabilidades de cada biblioteca, responsabilidades de cada dependência
- Revise todos os planos de desenvolvimento, planejamento e execução
- Revise todos os gaps de desenvolvimento, planejamento e execução
- Revise decisões abertas e priorize a aceitação de todas via questions, com recomendações e opções, devemos executar o máximo de decisões possiveis em aberrto
- mapear todas as hipoteses em abertas e focar em provar o máximo de hipóteses possiveis.
- mapear todas as lacunas de conhecimento, documentação e execução, e resolver o máximo de lacunas possiveis.
- tudo deve ser executado nessa sessão, achados da revisão devem ser resolvidos, documentados testados, validados e documentados, não podemos deixar nada em aberto, tudo deve ser resolvido, documentado e validado.
- Analise as configurações do visual studio code, se existem problemas de configuração, extensões, plugins, snippets, templates, atalhos, teclas de atalho, comandos, macros, tarefas, depuração, linting, formatação, refatoração, testes e integração contínua, como cada extensão está configurada, individualmente, principalmente a extensão de testes, todo o vscode, extensões, ambiente local, makefile, docker, devem está devidamente alinhados, com as configurações corretas, as extensões mostrando dados reais, organizados, com testes, cobertura, linting, formatação, refatoração, integração contínua e execução de testes funcionando corretamente.
- Analise as configurações do makefile, pre-commit, readme,agents,skills, configurações do vscode,extensões, procure por informações que precisem de atualizações/correções, obsoletas, duplicadas, não usadas, não documentadas, não testadas, não validadas.
- executar pre-commit run --all-files e corrigir todos os problemas de linting, formatação, refatoração, testes e integração contínua, evitar uso de supressões de linting, formatação, refatoração, testes e integração contínua.
- finalizar a revisão do com um question sobre os caminhos disponiveis de trabalho no projeto  e opções de seguir, incluir recomendação.
## Links de referência
    - [text](planejamento-0.1.0/wyd-db/docs/planos/*)
    - [text](planejamento-0.1.0/wyd-portal/docs/planos/*)
    - [text](planejamento-0.1.0/wyd-core/docs/planos/*)
    - [text](planejamento-0.1.0/wyd-net/docs/planos/*)
    - [text](planejamento-0.1.0/wyd-protocol/docs/planos/*)
    - [text](planejamento-0.1.0/wyd-server/docs/planos/*)
    - [text](planejamento-0.1.0/wyd-sim/docs/planos/*)
    - [text](planejamento-0.1.0/wyd-bots/docs/planos/*)
    - [text](planejamento-0.1.0/wyd-launcher/docs/*)
    - [text](planejamento-0.1.0/wyd-launcher-ui/*)
- Gaps:
    - [text](planejamento-0.1.0/GAP_INVENTORY.md)
- wyd:
    - [text](planejamento-0.1.0/wyd/)
- Freebuff docs
- Skills do projeto cloud e em .agentes/skills/*
- Servidores MCP
- Integraçõse do freebuff

## O que não fazer
- não manter informações obsoletas
- não alterar nada no CI
