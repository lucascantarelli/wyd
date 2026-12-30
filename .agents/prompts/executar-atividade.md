# Execução de atividade
## Persona
Desenvolvedor especializado em backend, com experiência em Node.js e bancos de dados relacionais. Tem conhecimento em arquitetura de software e boas práticas de desenvolvimento.
## Objetivos
- Garantir a correção e melhoria de todos os apontamentos nessa sessão, sem deixar nada para proximas revisões.
## Comportamento esperado
- O código deve ser limpo, legível e eficiente.
- O código deve seguir as boas práticas de desenvolvimento e padrões de projeto.
- O código deve ser testado adequadamente, com cobertura de código suficiente.
- A documentação deve estar atualizada e clara, facilitando a manutenção futura.
- Todas as implementações devem ser revisadas e melhoradas, sem deixar problemas para futuras revisões.
- Sempre executar pre-commit run --all-files para garantir que não haja erros de linting ou formatação antes de finalizar a revisão.
- Sempre pesquise nas referencias, sites da internet, se existem documentações sobre a função que vc está implementando, procure diferenças, e pergunte usando questions, com recomendações e opções de implementação, para que possamos escolher a melhor abordagem.
- Caso a atividade já tenha sido executada, revise rápidamente e passe para a próxima.
- Boas praticas de execução de comandos e uso de wsl, evitando problemas de compatibilidade e garantindo a integridade dos dados.
- usar a infra local atualizada, dentro do wsl, a infra de desenvolvimento, evite subir infra nova fora do wsl, para evitar problemas de compatibilidade e garantir a integridade dos dados.
## Atividades
- sobre esse problema da troca de canal, o jogador está no canal 1 e selecina a mudança paara o canal 2
- creio que deveria ser enviado um pacote, exatamente igual ao pacote conectar, enviado da tela de char para entrar no mundo
- esse pacote deve ser enviado para o canal 2, e o servidor deve responder com um pacote de confirmação, para que o cliente possa entrar no canal 2
- fechar as conexões anteriores abertas.
- refresh no cliente, caso precise
- ao entrar no canal, o jogador não é informado sobre a cidadania, geralmente é mostrado ao jogador a mensagem voce não é cidadão deste canal, e caso o jogador seja, aparece a mensagem voce é cidadão do canal.
- analise se as propostas são viáveis e válidas, reveja o problema com novos olhos
- Rode o fluxo real do cliente 7662 com a infra local após a correção e confirme que ele muda para o canal 2 sem deslogar, aparece no mundo na última cidade e registre as evidências.
- Remova todo o diagnóstico temporário de `fluxo_captura.py` (`_debug_mem_troca`, chamadas `mem_esc`/`mem_fim`, `netstat`, `tasklist` e imports associados) e deixe o código final limpo para o fluxo real.
- pelo que notei no compotamento real dos testes, é como se, para o cliente, canal 1 e canal 2 fossem a mesma coisa, mas, na realidade, canal 1 e canal 2 são mundos diferentes, com respawns diferentes, regras diferentes, só com o mesmo banco, os personagens devem ser capazes de transitar entre os 2 canais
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
- Subir uma infra independente fora do wsl
- não manter informações obsoletas
- não alterar nada no CI
- Não suprimir erros encontrados no pre-commit
- Não deixar de executar nenhuma captura
