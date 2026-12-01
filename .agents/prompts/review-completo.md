# Prompt — review completo do projeto

Use para revisar um PR, uma entrega ou um conjunto de arquivos antes do merge. O prompt não altera
código; ele produz achados priorizados.

## Entrada

- Issue/página dona e DoD.
- Diff completo (`gh pr diff <n>` ou `git diff <base>...HEAD`).
- Comandos já executados e saída; se não houver, diga o que falta.

## O que pedir

> Revise a entrega contra o escopo, o DoD e os padrões do WYD. Carregue `revisar-entrega` e
> `revisar-requisitos`; carregue as skills de revisão especializada que o risco do diff exigir:
> `revisar-seguranca`, `avaliar-arquitetura-e-padroes`, `avaliar-solid-e-acoplamento`,
> `avaliar-qualidade-de-codigo`, `revisar-testes`, `revisar-convencoes`, `manter-adr`,
> `auditar-documentacao`, `revisar-ci-cd`, `revisar-observabilidade`, `revisar-dependencias`,
> `revisar-performance` e `revisar-linguagem`.
>
> 1. Confirme escopo: cada arquivo serve à issue? Há mudança de passagem?
> 2. Confirme evidência: cada afirmação tem comando/saída ou link de run/artefato?
> 3. Confirme teste no nível certo e que falha sem a correção.
> 4. Confira segurança, segredo, permissão e dado.
> 5. Confira documentação dona, links, ADR e contagem.
> 6. Confira CI, rollback, observabilidade e dependência quando tocados.
> 7. Dê veredito: **bloqueia**, **corrige antes do merge** ou **aprova com observações**.
>
> Não edite arquivo, não feche issue, não faça push, não crie label/milestone e não invente prova.

## Saída obrigatória

| Severidade | Arquivo:linha | Achado | Norma/skill | Correção mínima | Prova |
|---|---|---|---|---|---|

Depois:

- **Veredito:** bloqueia / corrige / aprova com observações.
- **Verificado:** comandos e saídas lidos.
- **Não verificado:** o que depende de ambiente, cliente, produção ou decisão.
- **Risco residual:** o que fica mesmo após a correção.

## Proibido

- Aprovar por check verde sem ler o diff.
- Listar preferência pessoal como bloqueio.
- Copiar segredo, DSN, token ou dado de jogador para o relatório.
- Corrigir o código durante o review sem pedido explícito.
