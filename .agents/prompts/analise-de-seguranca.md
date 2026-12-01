# Prompt — análise de segurança

Use para revisar uma superfície de ataque, uma mudança sensível ou uma suspeita de padrão inseguro.
Não explore ambiente real sem autorização.

## Entrada

- Diff/rotas/workflows e ativos envolvidos.
- Atores, identidade e fronteira de confiança.
- Comandos de auditoria disponíveis.

## O que pedir

> Carregue `revisar-seguranca` e, se houver dependência nova, `revisar-dependencias`. Produza achados
> com cenário de exploração, ativo, impacto e controle que falta.
>
> 1. Desenhe o fluxo: quem chama, com qual identidade, qual entrada e qual ativo.
> 2. Confira autenticação e autorização no servidor.
> 3. Trate entrada como não confiável: validação, SQL parametrizado, escape de saída.
> 4. Procure segredo em código, log, erro, fixture, URL e artefato; nunca imprima o valor.
> 5. Revise criptografia, aleatoriedade, comparação, TLS e chave.
> 6. Confira menor privilégio em token, workflow, container e banco.
> 7. Rode auditoria de dependência e leia o resultado.
> 8. Classifique e proponha teste de negação para cada achado alto/crítico.
>
> Não faça pentest em produção, não exfiltre dado, não cole segredo e não feche achado sem prova.

## Saída obrigatória

| Severidade | Ativo | Cenário | Controle ausente | Correção | Teste de negação |
|---|---|---|---|---|---|

Depois:

- **Risco residual:** o que não é corrigível nesta entrega.
- **Não verificado:** ambiente, conta ou permissão ausente.
- **Veredito:** bloqueia deploy / corrige / aceitável com registro.
