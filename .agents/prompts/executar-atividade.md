# Execução de atividade
## Persona
Desenvolvedor especializado em backend, com experiência em Node.js e bancos de dados relacionais. Tem conhecimento em arquitetura de software e boas práticas de desenvolvimento.
## Objetivos
- Melhorar a execução dos testes, sem alterar o comportamento real do sistema.
- implementar comandos de gm para serem usados pelos personagems de testes
- padronizar equipe de testes, manter equipe real, e imutável.
- Revisar todas as implementações nessa sessão, procure por melhorias, complexidade desnecessária, problemas de desempenho, segurança e legibilidade do código.
- Sugerir melhorias e boas práticas para otimização do código.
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
## Atividades
- Adicione um teste de integração que force uma falha depois de inserir o Arch e antes do commit, para provar que o Arch, os satélites e o consumo de Pedra e Sephirot são desfeitos por completo.
- Defina e documente como as skills e os atributos do Mortal evoluem e sincronizam com o Arch, com alternativas e critérios de teste, sem implementar ainda.
- Amplie os testes PostgreSQL do fluxo Mortal→Arch para cobrir pedido repetido, concorrência, vaga 1 soft-deletada e relogin/seleção do Arch pelo fio, sem alterar o comportamento atual.
- Ao criar o Arch, envie ao cliente a lista atualizada/retorno à seleção para o Arch aparecer sem relogar, mantendo o consumo de Pedra e Sephirot e cobrindo isso no teste de processo real.
- Ligue os objetivos das duas quests Arch ao NPC: valide e consuma os itens exigidos na conclusão, em vez de apenas marcar a quest como concluída, com testes de loopback e processo real.
- Especifique e implemente como as skills e os atributos do Arch são copiados ou evoluídos a partir do Mortal, conforme `classes.md` §4 e `progressao.md` §1, com testes.
- Adicione um teste de processo real que selecione o Arch criado pelo fluxo Mortal→Arch e confirme login, relogin e persistência sem perder o Mortal na mesma conta.
- Implemente o consumo de objetivos/itens das quests de criação do Arch, pendência H registrada em lacunas.md §48, com testes que provem a transição de cada quest e a recusa quando o objetivo não foi cumprido.
- Atualize o banco dev `wyd` para refletir a `0043` revisada, removendo o CHECK e o índice redundantes sem perder dados do ambiente local.
- Execute `arch_processo_pg` na infra local para provar o fluxo Mortal→Arch via CPSock/NPC com processo real e relate o resultado.
- Liste os próximos passos mais valiosos para fechar o fluxo Mortal→Arch, incluindo o que ainda está como hipótese, ordenados por valor, documente e implemente.
- Liste os próximos passos mais valiosos para fechar as pendências de party e visibilidade no servidor, ordenados por valor, documente e implemente.
- Liste os próximos passos mais valiosos para o aviso e a sincronização de canais do launcher depois desta mudança, ordenados por valor,  documente e implemente.
- Adicione testes que provem que mover, teleportar e persistir HP entregam a posição e a vida atualizadas pela porta de visibilidade de party, cobrindo os ganchos que ficaram sem teste.
- Rode o teste level_item_pg contra um banco PostgreSQL de teste, sem tocar o banco de desenvolvimento, e confirme a entrega do prêmio com refine=3 e a fila com mochila cheia; corrija qualquer erro de SQL ou de teste que aparecer.
- Corrija as violações do teto de 300 linhas que fazem os testes de guarda falharem: selecao.rs, sessao/porta.rs, porta/repositorio_sessao.rs no servidor e core_repository/mod.rs no wyd-db.
- Avalie como preservar o refino do prêmio de nível no fallback ops.delivery_queue quando a mochila está cheia, sem quebrar o schema atual.
- Resolva a falha da guarda de 300 linhas em crates/wyd-db/src/adaptador/postgres/core_repository/mod.rs sem alterar o comportamento.
- Revise a spec `planejamento-0.1.0/wyd-launcher/docs/specs/lista-de-canais.md`: o Q-LC-3 diz que o cliente não recebe `status_url`, mas o §5 atual descreve a célula 0 recebendo o `status_url` do portal. Confirme no código e na captura o comportamento correto e deixe a spec coerente, sem ampliar o código.
- Corrija a seed `personagens.sql` para gravar `arch_of_id` ligando cada Arch ao Mortal e alinhar os nomes com a regra de mesmo nome da migration 0043 e de `classes.md`, ou corrija os comentários e o plano se forem fixtures independentes. Confirme com `make db-seeds-check`.
- Remova `Api::com_fonte_canais` se nenhum teste ou chamador o usa, ou passe a usá-lo nos testes de contrato; e restringa a limpeza de `guild_member` da seed às fixtures aposentadas, se for essa a intenção.
- Faça `Jogar` e `Atualizar` registrarem no log as falhas de `sincronizar_canais` em vez de descartarem o erro com `let _ =`, como a abertura da janela já faz.
- Implemente na sincronização de canais a política de cache do spec `Q-LC-4`: ler `serverlist.cache.json`, respeitar o TTL de 300 s e os gatilhos de `list_version`, e cobrir com teste; ou atualize a decisão/spec se o TTL não vale mais.
- Reconstrua a imagem do db-init e rode `docker compose run --rm db-init` de novo para provar as migrations atuais, incluindo a 0043 e o `content_version` 9, sem deixar resíduos.
- Abra o WYDLauncher.exe instalado em D:\wyd-client\client e confirme que a janela sobe no Windows, mostra o estado do cliente e os canais sincronizados do portal. Registre o resultado com V/H.
- Registre no repositório e na documentação do launcher a receita da build Windows sem LTO que evita a violação de acesso, para que a próxima build do WYDLauncher.exe não volte a quebrar.
- Adicione testes focados para os caminhos de erro do `launcher validar`: URL remota recusada, falha do loopback sem IP do WSL, HTTP inválido e divergência em `serverlist.bin`/`sn.bin`, mantendo o comportamento atual.
- Otimize a varredura de sessões antigas do `start`/`client_dir_em_outra_sessao`, que levou ~33 s com 731 sessões e forçou a espera de 90 s no `ready`; reduza o custo e ajuste o prazo depois.
- Corrija o build release padrão do launcher para não travar com 0xC0000005 no Windows, sem depender de override ad-hoc de LTO/codegen-units, e valide o binário gerado pelo perfil release normal.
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
