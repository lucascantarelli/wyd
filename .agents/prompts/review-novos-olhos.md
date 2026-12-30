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
- Revise a alteração em crates/wyd-db/tests/sistema/seeds_pg.rs com olhos frescos: confirme que 6113 é a contagem correta de content.npc_definition após os dois NPCs custom do Arch e verifique se falta atualizar alguma contagem equivalente nas docs donas.
- Revise a mudança da 0043 e o novo teste de reversão com olhos frescos: simplifique o que for desnecessário e confirme que o `down`, o teste e o registro no ledger cobrem o caso sem efeitos colaterais.
- Revise esta mudança do fluxo Mortal→Arch no CPSock/NPC com olhos frescos: simplifique duplicações, remova casos desnecessários e confirme que os testes seguem verdes sem alterar o comportamento.
- Revise o down da 0043 e o novo teste de reversibilidade com olhos frescos: procure simplificações ou casos não cobertos e rode o alvo reversibilidade em base local separada, sem alterar o comportamento.
- Revise esta mudança com olhos frescos: verifique se o `down` da 0043, o teste novo e a limpeza do teste de ciclo estão simples e corretos, sem regressões.
- Revise esta extração do helper de satélites e itens com olhos frescos: confirme que os dois caminhos usam o mesmo helper sem duplicação, simplifique se houver algo desnecessário e verifique o limite de linhas.
- Rode a suíte completa do alvo `sistema` do `wyd-db` contra o banco local já atualizado para confirmar que a migration 0043 e as quests novas do Arch não quebraram os outros cenários.
- Revise a mudança inteira de RF-PTY-005 com olhos frescos: procure simplificações em party_visibilidade e nos ganchos de personagem/mundo, confirme que não há regressões e que os testes de entrada e saída cobrem o comportamento essencial.
- Revise os dois testes PostgreSQL com olhos frescos: confirme que o gatilho prova a escrita do primeiro lado, que a corrida realmente disputa o mesmo item e simplifique duplicações sem perder cobertura.
- Revise a mudança da reserva de ouro na troca com olhos frescos: procure simplificações, condições desnecessárias ou caminhos de gasto que ainda escapem da reserva, e confirme que os testes cobrem o comportamento essencial.
- Revise esta mudança de extras do level_item com olhos frescos: confirme o mapeamento EF_SANC, remova código desnecessário e verifique a documentação e os testes.
- Revise a mudança inteira com olhos frescos: confirme a conversão de slot do prêmio de nível, o diff sem duplicar drops e se os testes novos cobrem bem os casos sem prêmio.
- Review the whole change with fresh eyes: remove anything unnecessary, simplify the seed and launcher changes, and confirm there are no regressions.
- Revise com olhos frescos o comando `launcher validar` e o fallback de loopback para WSL na automação: procure duplicação com o launcher, simplificações e casos de erro sem teste, ajuste o que for claro e rode as checagens focadas.
- Revise a mudança do aviso de canais com olhos frescos: procure simplificações, condições desnecessárias e casos de limpeza ou preservação do aviso que possam estar errados, ajuste o que for claro e rode as checagens focadas.
- Revise a mudança inteira com olhos frescos: procure simplificações no túnel loopback e no repasse de `WYD_LAUNCHER_SEM_CANAIS`, remova complexidade desnecessária e rode as checagens focadas.
- Revise a mudança de retorno do consumo real do Arch com olhos frescos: procure simplificações, tipos ou campos desnecessários e testes faltando, ajuste o que for claro e rode as checagens focadas.
- Revise com olhos frescos toda a mudança do fluxo Mortal→Arch, incluindo a migration 0043, a transação e os testes, corte o que não for necessário e simplifique onde houver alternativa melhor.
- Após finalizar todas as revisões, prepara completamente todas as segundas leituras pendentes e prepare todas as capturas marcadas com H, devemos iniciar a captura de todas as implementações executadas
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
- Variáveis de ambiente
    - [text](.env)

## Ferramentas disponiveis
- Automação do cliente em wyd-client/automacoes
- ferramentas de captura em wyd-client/tools
- Freebuff docs
- Skills do projeto cloud e em .agentes/skills/*
- Servidores MCP - memory e sequinthial think
- Integraçõse do freebuff
- Pesquisas na internet sobre WYD, Rust, Next.js, Python, Node.js, bancos de dados relacionais e arquitetura de software.

## O que não fazer
- não manter informações obsoletas
- não alterar nada no CI
- Não suprimir erros encontrados no pre-commit
