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
- as refinações dos equipamentos estão incorretas, estão todas +1, quando deveriam está +11
- o Brinco e está no local incorreto, está no slot errado, ajustei o personagem Aegis, com o slot correto.
- a velocidade do personagem montado está incorreta, a montaria deve aumentar a velocidade de movimento do personagem.
- os personagems das contas admin ainda estão sem gold e com slots de itens vazios, preciso que vc coloque gold e slots de itens preenchidos com os melhores equipamentos para cada personagem, para que possamos testar as funcionalidades do jogo.
- existem tb baus temporários, que são itens que aumentam o inventário, chamado bolsa do andarilho, pesquise sobre elas, seu uso e ative elas dentro dos personagens de admin, evite deixar slot vazio, as refinações devem ser ajustadas para o máximo que cada item suporta, diferente das armas e sets, os itens como brinco, pedra do sábio, amuletos, entre outros, não refinam mais que +9, com exceção dos brincos, eles podem ir até +11, confirme todos os apontamentos nas referencias e em web search, para validar informações e ajustar os itens corretamente.
- existem informações divergentes, na tela do personagem quando vamos selecionar o personagem para entrar no mundo, aparecem informações incorretas, ex: gold,pontos de skil, apenas os pontos em FOR,INT,DEX,CON estão aparecendo corretamente, diz que o personagem tem 1000 pontos de skills, mas ele não teem, diz que o personagem tem gold, mas, não tem, ele está sendo alimentado com informações incorretas.
- analisar se os pontos de FOR,INT,DEX,CON estão de acordo com o level do personagem, se os pontos de skill estão disponiveis para distribuir, evite distribuir pontos, deixe os pontos disponiveis, as quantidades padrões do char novo, para o admin logar e distribuir os pontos, aprenda todas as skills possiveis, aprenda todas as skills sephira, soul, ressurreição, vinhas, canhão, spectral, entre outras, para que possamos testar todas as skills do jogo, as skills da classe do jogador, vc deve aprender todas, e aprender a 8 skills apenas da classe escolhida, pesquise referencias sobre o sistema de skills, distribuição de pontos, calculos de pontos por level, isso deve está funcionando corretamente e alimentado no banco de forma correta
- ao apertar o botão "esc" que chama o menu de opções, estou selecionando "personagem" que deveria me mandar para a tela de seleção de personagems e isso não está acontecendo
- o canal 2 está indisponivel,tentei conectar diretamente nele e deu indisponivel e tentei trocar de canal via "esc" -> "servidor" -> selecionar outro canal e apareceu a mensagem, troca de canal desativada, e isso não deveria acontecer, o canal 2 deveria estar disponível.
- os adicionais dos itens estão incorretos, adicionais como dano, ataque magico, defesa, imunidade, aprendizagem de skill. todos os itens do wyd possuem adicionais, preciso que vc mapeio todos os tipos de adicionais, quais os corretos para cada item, e ajustar os adicionais de todos os itens das contas admin, eles precisam está com os melhores adicionais para cada item, e não com adicionais aleatórios, que é o que está acontecendo atualmente.
- mantenha a infralocal atualizada com as ultimas alterações do repositório, para que possamos testar as alterações de forma correta, analise o makefile para fazer o deploy local da infra atualizada.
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
