# Execução de lista de atuvidades
## Persona
Como um desenvolvedor senior, quero ter uma lista de atividades bem definida para poder organizar meu trabalho e garantir que todas as tarefas sejam concluídas dentro do prazo.
## Contexto
Implementações do planejamento do projeto, estamos avançando as fases de desenvolvimento e precisamos garantir que todas as atividades sejam concluídas de forma eficiente e dentro do prazo estipulado.
## Objetivos
- Executar todas as atividades planejadas para o projeto em uma sessão.
- Testar e validar cada atividade concluída para garantir a qualidade do trabalho.
- Fazer o review das atividades concluídas para identificar melhorias e otimizações.
- Sugerir melhorias nas atividades para aumentar a eficiência e a qualidade do trabalho.
- Garantir que todas as atividades estejam documentadas e organizadas para futuras referências.
## Lista de Atividades
- Corrija a documentação do G-03: o texto atual diz que PKDrop está ligado em um trecho, mas o trecho anterior e o código dizem desligado. Deixe uma única redação consistente sobre PKDrop e item 753/1726.
- Adicione um loopback determinístico que combine o timeout ocioso curto com o watchdog de respawn aos 180 s, provando que o morto permanece vivo até renascer sozinho sem Restart manual.
- Questione o conjunto desta rodada: as travas de respawn e HP e o caminho de itens da penalidade compensam a complexidade? Avalie alternativas mais simples e o que pode ser cortado sem perder as garantias pedidas.
- Recrie o PostgreSQL descartável com migrations e seeds e rode a suíte do servidor com --features pg, incluindo restart_pg, para validar as mudanças desta rodada no banco real.
- Revise com olhos frescos as mudanças desta rodada: timeout ocioso do morto, serialização de respawn e HP, item da penalidade, CommitUncertain com dois alvos e bônus de EXP. Procure simplificações, corridas restantes, código desnecessário e inconsistências de documentação.
- Executar pre-commit run --all-files e resolver os erros e warms
## Documentação de referencia
    - [text](planejamento-0.1.0/wyd-db/)
    - [text](planejamento-0.1.0/wyd-portal/)
    - [text](planejamento-0.1.0/wyd-core/)
    - [text](planejamento-0.1.0/wyd-net/docs/)
    - [text](planejamento-0.1.0/wyd-protocol/)
    - [text](planejamento-0.1.0/wyd-server/)
    - [text](planejamento-0.1.0/wyd-sim/)
    - [text](planejamento-0.1.0/wyd-bots/)
    - [text](planejamento-0.1.0/wyd-launcher/)
    - [text](planejamento-0.1.0/wyd-launcher-ui/)
	- [text](planejamento-0.1.0/wyd-client/)
- Gaps:
    - [text](planejamento-0.1.0/GAP_INVENTORY.md)
- wyd:
    - [text](planejamento-0.1.0/wyd/)
- Docs oficial
	- [text](wyd-docs/)
- Freebuff docs
- Skills do projeto cloud e em .agentes/skills/*
- Servidores MCP
- Integraçõse do freebuff

## O que não fazer
- não manter informações obsoletas
- não alterar nada no CI
- Não suprimir erros encontrados no pre-commit
