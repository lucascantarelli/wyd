# Execução de atividade
## Persona
Desenvolvedor especializado em backend, com experiência em Node.js e bancos de dados relacionais. Tem conhecimento em arquitetura de software e boas práticas de desenvolvimento.
## Objetivos
- Garantir a correção e melhoria de todos os apontamentos nessa sessão, sem deixar nada para proximas revisões.
- Garantir que todas as implementações estejam de acordo com as boas práticas de desenvolvimento e padrões de projeto.
- Garantir que todas as implementações estejam testadas adequadamente, com cobertura de código suficiente
- Garantir que toda a documentação esteja atualizada e clara, facilitando a manutenção futura.
- Garantir que todas as implementações sejam revisadas e melhoradas, sem deixar problemas para futuras revisões.
- Garantir todos os padrões adotados nas documentações, como padronização de nomes, organização de arquivos, padrões de projeto, boas práticas de desenvolvimento, entre outros.
- Garantir o SOLID, Design Patterns, Clean Code, Clean Architecture, entre outros padrões de desenvolvimento.
- Garantir responsábilidade unica por arquivo, com quebras de arquivos para facilitar testes unitários, integração e e2e, e facilitar a manutenção futura.
- Garantir código limpo, documentado e comentado.
- Garantir nomenclarura padronizada, com nomes de arquivos, pastas, funções, variáveis, classes, métodos, entre outros, seguindo as boas práticas de desenvolvimento.
- Garantir que as raises das pastas não fiquem com muitos arquivos soltos, organizar em pastas com nomenclatura padronizada, para facilitar a manutenção futura.
- expandir todas as diretrizes de qualidade de código a todos os projetos e testes, os arquiovos de testes devem seguir padroes de qualidade estabelecidos
- Garanta que todos os projetos segue as regras comuns e as regras customizadas para cada projeto, como por exemplo, regras de nomenclatura, organização de arquivos, padrões de projeto, boas práticas de desenvolvimento, entre outros.
- nem todos os projetos seguem as mesmas regras, então é importante analisar cada projeto individualmente e aplicar as regras corretas para cada um.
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
- estou analisando o doc perfil-dos-personagens.md, existem muitos erros
- inclui todas as contas admin no .env, admin1..admin30, para que possamos testar todas as contas admin, e não apenas 5, toda a matriz de classes linhagens
- os danos iniciais e hps estão completamente errados, os personagens iniciais não começam com esses numeros, está muito inflado, analise o dano/defesa/hp/mp/ e outros atributos iniciais corretos.
- analise as reeferencias pra ver os danos, atualmente com esses numeros, tem referencia com o fato dos chars estarem level 400 ? isso deveria ser nivelado exatamente como o jogo oficial, esse dano todo é a soma dos itens, level, etc ? ou realmente está errado, diferente dos numeros iniciais + quantidade ganha por level + itens equipados + refinação + adicionais, etc, analise e corrija.
- troque Orb Sagrada por pedra espiritual, tem exemplos nos npcs de armia com atributos corretos
- troque Amuleto dos Amantes por outra pedra espiritual com outros atributos, tem exemplos nos npcs de armia com atributos corretos
- configure as skills soul(limite da alma) de todos os personagens, pesquise na internet como deve ser configurada, questão de kibita, cidadania no canal, etc
- valide toda a matemática implementada atualmente e analise o que precisa ser implementado completamente, execute todas as implementações, tudo deve ser validado, testado e revisado, não deixe nada para depois.
- toda a matemática deve ser o mais proximo possivel do jogo oficial, não podemos ter diferenças, isso é muito importante, analise e corrija.
- analise o combate,ganho de xp, ganho de pontos para distribuir, pesquyise o máximo de referencias que conseguir nos códigos,docs e internet, para que possamos ter o máximo de informações possiveis, e corrigir tudo que estiver errado.
- existe uma documentação somente sobre o wyd dentro do projeto, sempre mantenha ela atualizada, e sempre que encontrar algo errado, corrija, não deixe para depois.
- fechar todas as decisões, via questions, não devemos deixar nenhuma decisão aberta do doc perfil-dos-personagens.md
- Antes de mexer nos seeds, quero decidir a pendência dos adicionais full do set Mortal: compare o teto do código com os valores atuais e proponha a tabela final para o 7662.
- Revise `planejamento-0.1.0/wyd-db/docs/planos/index.md`: a página diz doze planos, mas a tabela tem treze. Corrija a contagem e o estado para manter o índice coerente.
- tudo deve ser decidido via questions, não podemos deixar decisões abertas, tudo deve ser fechado e documentado.
- analise lacunas e inclua nas implementações que causem bloqueios para execução da tarefa completa, não deixe nada para depois.
- pesquise sobre todos os itens que devem ser inclusos nas formulas, como porções que aumentam dano, equipamentos que tem adicionais de dano,defesa, entre outros atributos, analise itens que dão xp, gold, refinação, etc, e inclua nas formulas de ganho de atributos, xp, gold, refinação, etc.
- mapeie outras matemáticas que eu não consegui verificar, ver e deixei passar, como por exemplo, a matemática de refinação, que é muito importante, e não está implementada corretamente, analise e corrija.
- analisar combate, como todos os atributos vão interagir, como o dano é calculado, como a defesa é calculada, como o hp/mp são calculados, como os adicionais de equipamentos vão interagir com os atributos, como a refinação vai interagir com os atributos, como os itens vão interagir com os atributos, como as skills vão interagir com os atributos, como as porções vão interagir com os atributos, como o level vai interagir com os atributos, como o gold vai interagir com os atributos, entre outros fatores que influenciam na matemática do jogo.
- analise todas as skills e inclua dentro dos calculos os efeitos de todas as skills e o reflexo no ambiente, evocações, buffs, debuffs, etc, analise e corrija.
- documente tudo que for implementado, corrigido e alterado, para que possamos ter um histórico completo das mudanças e decisões tomadas.
- garanta que todos os comandos de gm estão funcionando corretamente, testados, validados, provados e revisados, não deixe nada para depois.
- testes unitários, integração, e2e e no cliente via automação, completamente atualizados com o estado atual do projeto, reveja os casos de testes, analise reduncias, corrija e inclua novos casos de teste para cobrir todas as implementações, correções e alterações feitas.
- remover testes que estão obsoletos, ou que vc julgue redundantes, sem sentido.
- notei uma coisa, em alguns projetos dentro de crates, temos um teste que testa a quantidade máxima de linhas de cada arquivo, ele geralmentee fica dentro da pasta contrados, creio que isso está errado, ele deveria ter uma pasta especifica, chamada qualidade, com esse teste dentro, ele faz paste da qualidade de código, ele não existe em todos os projetos, então estamos deixando passar esse erro em alguns projetos.
- crie a pasta de teste chamada qualidade, inclua o teste que conta o numero de linhas por arquivo, no limite de 300, remova o teste da pasta contratos, e inclua o teste de qualidade em todos os projetos, para que possamos ter uma padronização de qualidade de código.
- analise quais outros testes devem ser inclusos dentro de qualidade, lembrando que cada projeto tem suas proprias especificações, definidas nas skills, padroes de projetos adotados, organização de arquivos, etc, e inclua os testes que vc julgar necessario para manter a qualidade de código.
- Atualize todas as documentações, de todos os projetos, use os mcps para dividir as atividades e salvar os estados, para que possamos ter um histórico completo das mudanças e decisões tomadas.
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
