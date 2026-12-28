# Execução de atividade
## Persona
Desenvolvedor especializado em backend, com experiência em Node.js e bancos de dados relacionais. Tem conhecimento em arquitetura de software e boas práticas de desenvolvimento.
## Objetivos
- Executar completamente a lista de atividades propostas.
- Manter a qualidade do código e seguir as melhores práticas de desenvolvimento.
- Manter a documentação completa atualizada
- Manter os testes atualizados, evitando duplicidade e garantindo a cobertura adequada.
## Atividades
- valide as ferramentas disponiveis, servidores mcp, skills, acesso as documentações.
- garantir qeu todos os testes que usam banco estão apontados para o banco de desenvolvimento local
- analisar se já existem casos te destes completos para todo o fluxo, por exemplo, já existem testes e2e que cadastram uma conta via portal, via launcher e testado no cliente real, ou seja, o fluxo completo de ponta a ponta, se não existir, criar os casos de testes completos.
- atualizar docs,skills,regras, agents para sempre garantir a execução dos testes no ambieente local, com banco local atualizado.
- Validar a qualidade dos casos de testes analisando dplicidades, gaps, redundancias e cobertura de testes.
- Retome o teste de PvP/morte/respawn com o cliente 7662 direto no servidor de desenvolvimento, usando a Arena_PvP de Armia e o banco `wyd` já atualizado, sem subir ambiente descartável.
- garantir que todos os testes de PvP/morte/respawn estão funcionando corretamente no ambiente local, sem necessidade de subir ambiente descartável.
- executar completamente toda a suite de testes, desde unitários,integração,e2e, testes automaticos no cliente, a suite completa, garantir o coverage e casos de testes coerentes
- eu notei um comportamento quando vc está logando no servidor, o char que morreu, ele nunca mais recuperou a vida, ficou sempre com 1, isso é intencional ou a recuperação de hp/mp ainda não foi implementara, a porção está funcionando ? o uso automárico do macro está funcionando ? o sistema de auto ataque e macro está funcionando 100% ? pesquise nas referencias sobre o sistema de regeneração de mp/hp, porções, macro/auto ataque, garanta o comportamento correto do familiar quando morrer, analisar imp, nyerds, guipan, posso ter errado o nome dos familiares, mas, eles tb atacam, tem comportamentos de refinação, tem ações quando o player morrer, isso está implementado nos items e testado ?
- Garantir o comportamento correto do sistema de regeneração de HP/MP, porções, macro/auto ataque e familiares no cliente 7662, analisando as referências e garantindo que todas as funcionalidades estejam implementadas e testadas corretamente.
- Garantir que todos os testes de PvP/morte/respawn, regeneração de HP/MP, porções, macro/auto ataque e familiares estejam funcionando corretamente no ambiente local, sem necessidade de subir ambiente descartável.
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
- Servidores MCP - memory e sequinthial think
- Integraçõse do freebuff

## O que não fazer
- não manter informações obsoletas
- não alterar nada no CI
- Não suprimir erros encontrados no pre-commit
