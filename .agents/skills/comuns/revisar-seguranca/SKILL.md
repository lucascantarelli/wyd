---
name: revisar-seguranca
description: Revisa segurança de código, configuração, workflow e dependências do WYD — autenticação, autorização, entrada não confiável, segredos, injeção, criptografia, logs e supply chain. Use em PR com superfície de ataque, issue de segurança, revisão antes de deploy ou suspeita de padrão inseguro.
---

# Revisar segurança

O objetivo é achar o caminho de exploração e o controle que falta, não listar siglas. Achado sem
cenário, ativo e impacto é ruído.

## Quando usar

- PR que toca autenticação, autorização, sessão, banco, rede, upload, HTML ou workflow.
- Nova dependência, action, imagem ou permissão de token.
- Issue `risco/seguranca` ou revisão antes de deploy.

## Quando não usar

- Correção de estilo sem superfície de ataque.
- Pentest ou análise de cliente real sem autorização: pare e peça o escopo.

## Entrada

- Diff, fronteira do sistema, ativos e atores; página de requisitos.
- Comandos de auditoria disponíveis (`cargo audit`, `cargo deny`, `npm audit`, CodeQL).

## Passos

1. Desenhe o fluxo: quem chama, com qual identidade, qual dado entra e qual ativo é tocado.
2. Confira autenticação **e** autorização no servidor; identidade do cliente não é confiança.
3. Trate toda entrada como não confiável: valide tipo, tamanho e origem; use parâmetro de SQL, não
   concatenação; escape a saída no contexto certo.
4. Procure segredo em código, log, erro, fixture, URL e artefato. Nunca imprima o valor encontrado.
5. Revise criptografia, aleatoriedade, comparação de segredo, TLS e gestão de chave pelo dono.
6. Confira menor privilégio em workflow, token, container e banco.
7. Rode auditoria de dependência e leia o resultado; não atualize às cegas.
8. Classifique: **crítico** (exploração direta), **alto** (controle ausente), **médio** (defesa em
   profundidade), **baixo** (higiene). Dê o caminho de correção e a prova.

## Como verificar

| Alegação | Prova |
|---|---|
| rota exige identidade | teste/contrato que reprova sem sessão e passa com ela |
| autorização é do servidor | teste com outro usuário/recurso e resposta negada |
| SQL é parametrizado | trecho da query e teste com entrada hostil |
| não há segredo no diff | busca por padrão e revisão do log/erro; valor nunca citado |
| dependência é aceitável | `cargo audit`/`cargo deny`/`npm audit` e justificativa da licença |

## Quando parar e perguntar

- A correção exige mudar modelo de ameaça, chave, permissão de produção ou provedor.
- O achado depende de acesso a ambiente real ou dado de jogador.
- A exploração não pode ser reproduzida sem criar risco.

## Armadilhas

- Confundir autenticação com autorização.
- Sanitizar no cliente e confiar no servidor.
- Logar payload, DSN, token ou PIN "para depurar".
- Atualizar dependência sem ler breaking change.
- Fechar achado sem teste que reproduza a falha.
