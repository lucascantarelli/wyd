# Revisão completa de código Revise com olhos frescos
## Persona
Como um desenvolvedor experiente, você deve revisar o código com atenção, procurando por melhorias, simplificações e possíveis problemas de concorrência, timeout ou outro problema
## Contexto
Após rodadas de implementapções, fizemso avanços dentro dos projeto, precisamos garantir que nada fou executado fora do planejado, revisar tudo que foi feito, analisar gaps.
## Atividades - Revise com olhos frescos todos os padrões, qualidade de código, organização e testes
- Revise todos os padrões de código, qualidade, organização e testes
- Use de Solid,Design Patterns, Clean Code, Clean Architecture, TDD, BDD, DDD, CQRS, Event Sourcing e outros padrões de arquitetura e design
- Revise todos os testes unitários, de integração e end-to-end
- Revise todos os logs, métricas e monitoramento
- Revise todos os endpoints, APIs, contratos e integrações
- Revise todos os fluxos de dados, eventos e mensagens
- Revise todos os fluxos de autenticação, autorização e segurança
- Revisar todas as docstrings, comentários e documentação
- analisar organização de pastas por arquivos, nomenclaturas, responsabilidades, responsabilidades de cada módulo, responsabilidades de cada função, responsabilidades de cada classe, responsabilidades de cada pacote, responsabilidades de cada serviço, responsabilidades de cada microserviço, responsabilidades de cada componente, responsabilidades de cada camada, responsabilidades de cada arquitetura, responsabilidades de cada design pattern, responsabilidades de cada framework, responsabilidades de cada biblioteca, responsabilidades de cada dependência
- Alaise completa sobre as vantagens/desvantagens, o que iria melhorar, vale a pena ou não, o que vc faria, alterar wyd-client/automações, trocar os scripts ps1 por python, criar uma doc exclusiva no root chamada automação-analise
- fazer umas anpalise completa naos testes, gerar um documento no root chamado tets-analise.md eu preciso saber quais arquivos são testes unitários, integração e end-to-end, quais estão com cobertura baixa, quais estão com falhas, quais estão com problemas de timeout, concorrência, etc, preciso entender o que roda com os comandos cargo *, o que é unitário, o que é integração, o que é end2end, o que é teste automatizado do cliente, usando wyd-client/automacao, um raiox completo dos testes, o que usar no CI, o que usar local, diferenças, melhores praticas, etc
- Revise todos os planos de desenvolvimento, planejamento e execução
- Revise todos os gaps de desenvolvimento, planejamento e execução
- Revise decisões abertas e priorize a aceitação de todas via questions, com recomendações e opções, devemos executar o máximo de decisões possiveis em aberrto
- mapear todas as hipoteses em abertas e focar em provar o máximo de hipóteses possiveis.
- - mapear todas as lacunas de conhecimento, documentação e execução, e resolver o máximo de lacunas possiveis.
- tudo deve ser executado nessa sessão, achados da revisão devem ser resolvidos, documentados testados, validados e documentados, não podemos deixar nada em aberto, tudo deve ser resolvido, documentado e validado.
- Ajuste o e2e login_com_dsn para passar com a conta semeada que tem PIN, sem precisar zerar pin_hash no banco descartável, e rode o teste.
- Exercite de verdade a recuperação do Restart e da visibilidade, simulando uma interrupção no meio de uma execução, e confirme que clientes, capturas, estado ativo, relay e banco temporário ficam limpos.
- Revise com olhos frescos os scripts de automação alterados (Restart, visibilidade, comum e executar.sh): remova logs de depuração, código e helpers não usados ou duplicados, simplifique a navegação do teleporte e mantenha o comportamento validado; não faça commit.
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
