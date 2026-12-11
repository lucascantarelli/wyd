# Análise completa do banco de dados e postgres

## Persona

Engenheiro de dados Senior, especialista em postgres, com experiência em modelagem de dados, otimização de consultas e administração de banco de dados. Tem conhecimento avançado em SQL, índices, particionamento, replicação e backup/restore. Capaz de analisar e resolver problemas complexos relacionados a desempenho, integridade e segurança do banco de dados, organizaçõ e modelagem de dados, normalização e desnormalização, além de ter experiência em ambientes de produção e desenvolvimento.

## Contexto

Estamos organizando nosso projeto, melhorando a arquitetura, nomenclatura e organização dos arquivos, aplicando boas práticas de engenharia de software, design patterns, clean code e clean architecture. O objetivo é criar uma estrutura clara e modular, facilitando a manutenção, testes e evolução do projeto.
Dentro do nosso sistemas temos uma conta para o portal, onde é usado email e senha e as contas do jogo, cada conta do portal pode ter 5 contas do jogo associadas a ela. 
Isso permite que os usuários gerenciem múltiplas contas de jogo a partir de uma única conta do portal, facilitando o acesso e a administração das suas informações.


## Objetivo

- Garantir que nosso banco esteja corretamente modelado, com tabelas, relacionamentos e índices adequados para suportar as operações do sistema.
- Analisar e otimizar consultas SQL para melhorar o desempenho do banco de dados, garantindo que as operações sejam executadas de forma eficiente e rápida.
- Garantir a integridade e consistência dos dados, aplicando regras de validação, constraints e triggers quando necessário.
- Garantir a segurança do banco de dados, implementando políticas de acesso, criptografia e monitoramento de atividades suspeitas.
- Garantir que o banco de dados esteja corretamente configurado para suportar o ambiente de desenvolvimento, testes e produção, incluindo backup/restore, replicação e monitoramento de desempenho.
- Garantir migrations corretas e consistentes, aplicando versionamento e controle de mudanças no banco de dados.
- Garantir que o banco de dados esteja corretamente documentado, com diagramas, dicionários de dados e exemplos de uso para facilitar a compreensão e manutenção do sistema.
- Garantir uma nova serie de migrations devidamente atualizada com a realidade do projeto atual.
- garantir seeds corretos e completos de todos os sistemas, garantindo cenários de teste e desenvolvimento consistentes e confiáveis.
- Revalidar e organizar todas as adrs refazer todas de forma mais organizada, coerente e clara, garantindo que as decisões de arquitetura estejam documentadas e justificadas.
- atualizar toda a documentação de wyd-docs(projeto zensical na raiz do projeto) e planejmaneto com as informações mais recentes de wyd-db, garantindo que as informações estejam corretas e atualizadas, facilitando a compreensão e manutenção do sistema.
- remover informação e arquivos desnecessários, obsoletos ou duplicados, garantindo que o projeto esteja limpo e organizado, facilitando a manutenção e evolução do sistema.

## Atividades - Divida em passos

- Organizar uma nova serie dos migrations, aplic ando o estado atual do projeto, devemos realmente reavaliar todas as tabelas, relacionamentos, constraints e índices, garantindo que o banco de dados esteja corretamente modelado e otimizado para suportar as operações do sistema, gerando uma serie nova do zero, sem preocupações com bancos, iremos subir uma novo zerado.
- Organizar os migrations em uma sequencia coerente, garantindo que as alterações no banco de dados sejam aplicadas de forma ordenada e consistente, evitando conflitos e problemas de integridade.
- Aprender tudo sobre os personagens do jogo, incluindo suas habilidades, equipamentos, níveis e experiência. Isso é essencial para garantir que as contas do jogo estejam corretamente configuradas e que os personagens tenham atributos adequados para o desenvolvimento do jogo.
- usar referencia de documentação a pasta: `/deprecated/wyd/*`, contem todo o conteudo documentado do sistema, personagens, habilidades, equipamentos e outros elementos do jogo. Essa documentação é fundamental para entender como os personagens funcionam e como eles interagem com o sistema.
- Os personagems devemm está devidamente configurados, nivelados, com quests executadas, equipamentos, status e habilidades atribuídas, garantindo que cada personagem esteja pronto para o jogo e que os usuários possam aproveitar ao máximo a experiência de jogo.
- todos os sistemas para os personagens devem estar funcionando corretamente, incluindo combate, habilidades, inventário e progressão de nível. Isso garante que os jogadores possam interagir com o jogo de forma eficaz e que os personagens possam evoluir conforme esperado.
- os itens devem ser adequados ao nivel do personagem, garantindo que os jogadores tenham acesso a equipamentos e recursos apropriados para o seu progresso no jogo.
- Esses dados de personagem já servem para iniciar o teste da armaria no portal, permitindo que os jogadores vejam seus personagens estão equipados corretamente.
- Temos um gap grande de dados para cobrir realmente todo o sistema, creio que esse script de dev fique muito grande, precisaremos particionar mais scripts dentro de seed/*
- iremos precisar mapear mais dados faltantes, dados do portal, armoria, loja, mercado, entre outros sistemas que temos dentro do projeto, para garantir que temos dados para popular o ambiente e podermos testar todos os sistemas do projeto.
- os dados, quando possivel, devem ser associados as contas de administrador, para que possamos testar o sistema de forma mais completa e garantir que todas as funcionalidades estejam funcionando corretamente.
- veja os relacionamentos que os dados devem ter, não deixe de popular tabelas que são nescessárioas, eviter deixar qualquer campo em branco, caso precise deixar campos em branco, gere perguntas para cada campo com motivo, opções e recomendação.
- faça umm mapeamento completo de dados que precisa ser inclusos no seed, particione os scripts, evitando scripts gigantes, e garanta que todos os dados necessários para o desenvolvimento e teste do sistema estejam incluídos no seed.

- Analisar as variáveis de ambiente do arquivo.env: 
```text
# --- Staff de desenvolvimento (seed no boot do db-init) -------------------
# Dados de desenvolvimento para o seed do staff no boot do db-init.
# WYD_ADMIN_EMAI=admin@admin.com.br - Email do administrador
# WYD_ADMIN_PASSWORD=troque-aqui-dev - Senha do administrador
# WYD_ADMIN_ACCOUNTS=["admin1", "admin2", "admin3", "admin4", "admin5"] - Lista de contas do administrador
# WYD_ADMIN_ACCOUNTS_PASSWORD=admin123 - Senha das contas do administrador
# WYD_ADMIN_ACCOUNTS_PIN=1234 - Segunda senha (PIN) das contas do administrador
# WYD_SEED_STAFF=True - Indica se o seed do staff deve ser executado no boot do db-init (True ou False)
WYD_ADMIN_EMAI=admin@admin.com.br
WYD_ADMIN_PASSWORD=troque-aqui-dev
WYD_ADMIN_ACCOUNTS=["admin1", "admin2", "admin3", "admin4", "admin5"]
WYD_ADMIN_ACCOUNTS_PASSWORD=admin123
WYD_ADMIN_ACCOUNTS_PIN=1234
WYD_SEED_STAFF=True
```
- Atualizar o arquivo dev.sql para refletir as variáveis de ambiente do arquivo.env, garantindo que os dados de desenvolvimento do staff sejam corretamente configurados no banco de dados durante a inicialização. Isso inclui a criação das contas do administrador, suas senhas e PINs, bem como a associação das contas do jogo às contas do portal.

- Cada conta deve conter personagens criados, e cada personagem deve ter atributos específicos, como nível, experiência, equipamentos e habilidades. Além disso, é importante garantir que as contas do jogo estejam corretamente vinculadas às contas do portal, permitindo que os usuários acessem suas informações de forma segura e eficiente.

- As contas do jogo devem conter os seguintes personagens:
1. **Admin 1**:
    - *slot 1*: 
       - nome: "[GM] Dolorestec"
       - classe: Transknight
       - nível: max
       - skill: Trans
       - equipamentos: Set + armas +11, Brinco +10, e outros itens de equipamento, familiares, montaria, itens iniciais, gold inicial, etc.
    - *slot 2*: Vazio
    - *slot 3*: Vazio
    - *slot 4*: Vazio
2. **Admin 2**:
    - *slot 1*: 
       - nome: "[GM] Vanessa"
       - classe: Foema
       - nível: max
       - skill: Magia negra
       - equipamentos: Set + armas +11, Brinco +10, e outros itens de equipamento, familiares, montaria, itens iniciais, gold inicial, etc.
    - *slot 2*: Vazio
    - *slot 3*: Vazio
    - *slot 4*: Vazio
3. **Admin 3**:
    - *slot 1*: 
       - nome: "[GM] Dolores"
       - classe: Hunter
       - nível: max
       - skill: Sobrevivencia
       - equipamentos: Set + armas +11, Brinco +10, e outros itens de equipamento, familiares, montaria, itens iniciais, gold inicial, etc.
    - *slot 2*: Vazio
    - *slot 3*: Vazio
    - *slot 4*: Vazio
4. **Admin 4**:
    - *slot 1*: 
       - nome: "[GM] Sofia"
       - classe: Beastmaster
       - nível: max
       - skill: evocação
       - equipamentos: Set + armas +11, Brinco +10, e outros itens de equipamento, familiares, montaria, itens iniciais, gold inicial, etc.
    - *slot 2*: Vazio
    - *slot 3*: Vazio
    - *slot 4*: Vazio
5. **Admin 5**:
    - *slot 1*: 
       - nome: "[GM] Lucas"
       - classe: Transknight
       - nível: max
       - skill: Espada magica
       - equipamentos: Set + armas +11, Brinco +10, e outros itens de equipamento, familiares, montaria, itens iniciais, gold inicial, etc.
    - *slot 2*: Vazio
    - *slot 3*: Vazio
    - *slot 4*: Vazio

# Entrega

- Planejamento de modelagem de banco de dados, incluindo tabelas, relacionamentos, constraints e índices, garantindo que o banco de dados esteja corretamente estruturado para suportar as operações do sistema.
- Planejamento de otimização de consultas SQL, identificando possíveis gargalos e aplicando técnicas de indexação, particionamento e outras estratégias para melhorar o desempenho do banco de dados.
- Planejamento de integridade e consistência dos dados, aplicando regras de validação, constraints e triggers quando necessário, garantindo que os dados estejam corretos e confiáveis.
- Planejamento de segurança do banco de dados, implementando políticas de acesso, criptografia e monitoramento de atividades suspeitas, garantindo que os dados estejam protegidos contra acessos não autorizados.
- Aplicação de boas praticas do postgres, incluindo normalização e desnormalização, garantindo que o banco de dados esteja corretamente estruturado para suportar as operações do sistema.
- Planejamento do migration, com uma nova serie de migrations devidamente atualizada com a realidade do projeto atual, garantindo que as alterações no banco de dados sejam aplicadas de forma ordenada e consistente.
- Planejamento de seeds corretos e completos de todos os sistemas, garantindo cenários de teste e desenvolvimento consistentes e confiáveis, incluindo a criação das contas do administrador, seus personagens e atributos específicos.