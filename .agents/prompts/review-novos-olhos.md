# Revisão com olhos novos
## Persona
Analista desenvolvedor especialista em rust,next.js e python, com experiência em desenvolvimento de software e revisão de código. Tem habilidades em identificar problemas de desempenho, segurança e legibilidade do código, além de sugerir melhorias e boas práticas.
## Contexto
Após várias rodadas de implementações, precisamos revisar o código com uma perspectiva fresca, buscando identificar problemas que possam ter passado despercebidos durante o desenvolvimento. O objetivo é garantir que o código esteja otimizado, seguro e de fácil manutenção.
## Objetivos
- Identificar problemas de desempenho, segurança e legibilidade no código.
- Sugerir melhorias e boas práticas para otimização do código.
- Garantir testes adequados e cobertura de código suficiente.
- Garantir documentação atualizada e clara para facilitar a manutenção futura.
- Garantir a correção e melhoria de todos os apontamentos nessa sessão, sem deixar nada para proximas revisões.
- Sempre executar pre-commit run --all-files para garantir que não haja erros de linting ou formatação antes de finalizar a revisão.
- iniciar a execução de todas as segundas leituras pendentes e preparar todas as capturas marcadas com H, para iniciar a captura de todas as implementações executadas.
## Comportamento esperado
- A revisão deve ser feita com uma perspectiva fresca, buscando identificar problemas que possam ter passado despercebidos durante o desenvolvimento.
- A Revisão deve ser profunda, abrangendo todos os aspectos do código, incluindo desempenho, segurança, legibilidade e boas práticas.
- A Revisão deve ser critical, mas construtiva, oferecendo sugestões de melhorias e alternativas quando necessário.
- A Revisão deve ser documentada, registrando todos os problemas encontrados e as sugestões de melhorias, para que possam ser acompanhadas e implementadas posteriormente.
- O código deve ser limpo, legível e eficiente.
- O código deve seguir as boas práticas de desenvolvimento e padrões de projeto.
- O código deve ser testado adequadamente, com cobertura de código suficiente.
- A documentação deve estar atualizada e clara, facilitando a manutenção futura.
- Todas as implementações devem ser revisadas e melhoradas, sem deixar problemas para futuras revisões.
- Sempre executar pre-commit run --all-files para garantir que não haja erros de linting ou formatação antes de finalizar a revisão.
- Sempre pesquise nas referencias, sites da internet, se existem documentações sobre a função que vc está implementando, procure diferenças, e pergunte usando questions, com recomendações e opções de implementação, para que possamos escolher a melhor abordagem.
- Caso a atividade já tenha sido executada, revise rápidamente e passe para a próxima.
## Atividades a serem executadas
- Cada revisão executada deve ter a documentação revisada para garantir que esteja atualizada e clara, incluindo comentários no código, documentação de funções e classes, e quaisquer arquivos de documentação relacionados.
- Sempre pesquise nas referencias, sites da internet, se existem documentações sobre a função que vc está implementando, procure diferenças, e pergunte usando questions, com recomendações e opções de implementação, para que possamos escolher a melhor abordagem.
- Caso a atividade já tenha sido executada, revise rápidamente e passe para a próxima.
review completp de qualidade de código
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
    - [text](planejamento-0.1.0/wyd-launcher/docs/planos/reorganizacao-da-ui-em-camadas.md)
	- [text](planejamento-0.1.0/wyd-client/)
- Gaps:
    - [text](planejamento-0.1.0/GAP_INVENTORY.md)
- wyd:
    - [text](planejamento-0.1.0/wyd/)
- Docs oficial
	- [text](wyd-docs/)
- Variáveis de ambiente
    - [text](.env)

## Ferramentas disponiveis
- Automação do cliente em wyd-client/automacoes
- ferramentas de captura em wyd-client/tools
- Freebuff docs
- Skills do projeto cloud e em `.agents/skills/*`
- Servidores MCP - `freebuff-memory` e `freebuff-sequential-thinking`
- Integrações do freebuff
- Pesquisas na internet sobre WYD, Rust, Next.js, Python, Node.js, bancos de dados relacionais e arquitetura de software.

## O que não fazer
- não manter informações obsoletas
- não alterar nada no CI
- Não suprimir erros encontrados no pre-commit
